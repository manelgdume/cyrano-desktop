//! Each registry server becomes an entry Cyrano can install: a local package run with
//! `npx` (npm), `uvx` (PyPI) or `docker` (OCI), or a remote streamable-HTTP endpoint.
//! Servers that need something Cyrano cannot run (legacy SSE, templated URLs, NuGet, MCPB,
//! cargo, required arguments without a value) are left out.

use crate::clients::mcp_registry::{Argument, KeyValueInput, Package, Remote, ServerJson, ServerList};
use cyrano_domain::entities::{CatalogEntry, CatalogInput};
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use serde_json::Value;

/// The registry's servers, as entries the app can install.
pub(super) struct McpRegistryEntries;

impl McpRegistryEntries {
    const OFFICIAL_META: &str = "io.modelcontextprotocol.registry/official";

    /// Installable entries of one registry page, in its order.
    pub(super) fn read(list: ServerList) -> Vec<CatalogEntry> {
        list.servers
            .into_iter()
            .filter(|item| Self::is_active(&item.meta))
            .filter_map(|item| Self::entry_of(item.server))
            .collect()
    }

    /// Deprecated and deleted servers are not offered.
    fn is_active(meta: &Value) -> bool {
        meta.get(Self::OFFICIAL_META)
            .and_then(|m| m.get("status"))
            .and_then(Value::as_str)
            .is_none_or(|status| status == "active")
    }

    fn entry_of(server: ServerJson) -> Option<CatalogEntry> {
        let (transport, inputs) = Self::installable_transport(&server)?;
        let name = server
            .title
            .clone()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| Self::short_name(&server.name));
        Some(CatalogEntry {
            id: server.name,
            name: name.chars().take(60).collect(),
            description: server.description,
            spec: PluginSpec::Mcp { transport },
            category: None,
            homepage: server.website_url.or(server.repository.and_then(|r| r.url)),
            inputs,
        })
    }

    /// `io.github.acme/weather` → `weather`.
    fn short_name(name: &str) -> String {
        name.rsplit('/').next().unwrap_or(name).to_string()
    }

    /// npm and PyPI packages first (no sign-in needed), then a remote endpoint, then Docker.
    fn installable_transport(server: &ServerJson) -> Option<(McpTransport, Vec<CatalogInput>)> {
        let local = |types: &[&str]| {
            server
                .packages
                .iter()
                .filter(|p| types.contains(&p.registry_type.as_str()))
                .find_map(Self::package_transport)
        };
        local(&["npm", "pypi"])
            .or_else(|| server.remotes.iter().find_map(Self::remote_transport))
            .or_else(|| local(&["oci"]))
    }

    fn package_transport(package: &Package) -> Option<(McpTransport, Vec<CatalogInput>)> {
        if package.transport.kind != "stdio" {
            return None;
        }
        let env = Self::values_of(&package.environment_variables);
        let (default_command, default_runtime_args, reference) = match package.registry_type.as_str() {
            "npm" => ("npx", vec!["-y".to_string()], Self::versioned(package, "@")),
            "pypi" => ("uvx", vec![], Self::versioned(package, "==")),
            "oci" => ("docker", Self::docker_run_args(&env), Self::image(package)),
            _ => return None,
        };
        let runtime_args = if package.runtime_arguments.is_empty() {
            default_runtime_args
        } else {
            Self::rendered_arguments(&package.runtime_arguments)?
        };
        let mut args = runtime_args;
        args.push(reference);
        args.extend(Self::rendered_arguments(&package.package_arguments)?);
        let transport = McpTransport::Stdio {
            command: package
                .runtime_hint
                .clone()
                .unwrap_or_else(|| default_command.into()),
            args,
            env: env.fixed,
            secrets: Self::secret_names(&env.inputs),
        };
        Some((transport, env.inputs))
    }

    fn remote_transport(remote: &Remote) -> Option<(McpTransport, Vec<CatalogInput>)> {
        if remote.kind != "streamable-http" || remote.url.contains('{') {
            return None;
        }
        let headers = Self::values_of(&remote.headers);
        let transport = McpTransport::Http {
            url: remote.url.clone(),
            headers: headers.fixed,
            secrets: Self::secret_names(&headers.inputs),
        };
        Some((transport, headers.inputs))
    }

    /// `name@1.2.0` (npm) or `name==1.2.0` (PyPI); the name alone without a version.
    fn versioned(package: &Package, separator: &str) -> String {
        match &package.version {
            Some(version) if !version.is_empty() && version != "latest" => {
                format!("{}{separator}{version}", package.identifier)
            }
            _ => package.identifier.clone(),
        }
    }

    /// The image with its tag; the identifier may already carry one.
    fn image(package: &Package) -> String {
        let tagged = package
            .identifier
            .rsplit('/')
            .next()
            .is_some_and(|last| last.contains(':'));
        match &package.version {
            Some(version) if !tagged && !version.is_empty() => format!("{}:{version}", package.identifier),
            _ => package.identifier.clone(),
        }
    }

    /// `docker run -i --rm -e NAME …`: the container only sees variables passed with `-e`.
    fn docker_run_args(env: &Values) -> Vec<String> {
        let mut args: Vec<String> = ["run", "-i", "--rm"].map(String::from).to_vec();
        let names = env
            .fixed
            .iter()
            .map(|(name, _)| name)
            .chain(env.inputs.iter().map(|input| &input.name));
        for name in names {
            args.push("-e".into());
            args.push(name.clone());
        }
        args
    }

    /// Command-line words of the arguments; `None` when a required one has no usable value.
    fn rendered_arguments(arguments: &[Argument]) -> Option<Vec<String>> {
        let mut words = Vec::new();
        for argument in arguments {
            let value = argument
                .value
                .clone()
                .or_else(|| argument.default.clone())
                .filter(|value| !value.contains('{'));
            match (argument.kind.as_str(), value) {
                ("positional", Some(value)) => words.push(value),
                ("named", Some(value)) => {
                    words.extend(argument.name.clone());
                    words.push(value);
                }
                _ if argument.is_required => return None,
                _ => {}
            }
        }
        Some(words)
    }

    /// A value written in the registry is used as is; anything else is asked for.
    fn values_of(items: &[KeyValueInput]) -> Values {
        let mut values = Values::default();
        for item in items {
            match &item.value {
                Some(value) if !value.contains('{') => values.fixed.push((item.name.clone(), value.clone())),
                template => {
                    let prefix = template.as_deref().and_then(Self::prefix);
                    let format = template.as_deref().filter(|_| prefix.is_none());
                    values.inputs.push(CatalogInput {
                        name: item.name.clone(),
                        description: Self::input_description(item, format),
                        required: item.is_required,
                        secret: item.is_secret,
                        default: item.default.clone(),
                        prefix,
                    });
                }
            }
        }
        values
    }

    /// What goes before the only value of a template: `Bearer ` of `Bearer {token}`.
    fn prefix(template: &str) -> Option<String> {
        let (prefix, value) = template.split_once('{')?;
        let name = value.strip_suffix('}')?;
        (!prefix.is_empty() && !name.contains('{')).then(|| prefix.into())
    }

    fn input_description(item: &KeyValueInput, template: Option<&str>) -> String {
        let description = item.description.clone().unwrap_or_default();
        match template {
            Some(template) if description.is_empty() => format!("Format: {template}"),
            Some(template) => format!("{description} (format: {template})"),
            None => description,
        }
    }

    fn secret_names(inputs: &[CatalogInput]) -> Vec<String> {
        inputs
            .iter()
            .filter(|input| input.secret)
            .map(|input| input.name.clone())
            .collect()
    }
}

/// Fixed values and values to ask the user for, of a server's environment or headers.
#[derive(Default)]
struct Values {
    fixed: Vec<(String, String)>,
    inputs: Vec<CatalogInput>,
}

#[cfg(test)]
#[path = "mcp_registry_entries_tests.rs"]
mod tests;
