use super::*;
use serde_json::json;

fn page(servers: Value) -> Vec<CatalogEntry> {
    McpRegistryEntries::read(serde_json::from_value(json!({ "servers": servers, "metadata": {} })).unwrap())
}

fn item(server: Value) -> Value {
    json!({ "server": server, "_meta": { McpRegistryEntries::OFFICIAL_META: { "status": "active", "isLatest": true } } })
}

#[test]
fn npm_packages_run_with_npx_and_ask_for_their_secrets() {
    let entries = page(json!([item(json!({
        "name": "io.github.acme/weather",
        "description": "Forecasts",
        "version": "1.2.0",
        "repository": { "url": "https://github.com/acme/weather" },
        "packages": [{
            "registryType": "npm", "identifier": "@acme/weather", "version": "1.2.0",
            "transport": { "type": "stdio" },
            "packageArguments": [{ "type": "named", "name": "--units", "default": "metric" }],
            "environmentVariables": [
                { "name": "WEATHER_KEY", "isRequired": true, "isSecret": true, "description": "API key" },
                { "name": "REGION", "value": "eu" }
            ]
        }]
    }))]));

    let entry = &entries[0];
    assert_eq!(entry.id, "io.github.acme/weather");
    assert_eq!(entry.name, "weather");
    assert_eq!(entry.homepage.as_deref(), Some("https://github.com/acme/weather"));
    assert_eq!(
        entry.spec,
        PluginSpec::Mcp {
            transport: McpTransport::Stdio {
                command: "npx".into(),
                args: vec![
                    "-y".into(),
                    "@acme/weather@1.2.0".into(),
                    "--units".into(),
                    "metric".into()
                ],
                env: vec![("REGION".into(), "eu".into())],
                secrets: vec!["WEATHER_KEY".into()],
            }
        }
    );
    assert_eq!(entry.inputs.len(), 1);
    assert!(entry.inputs[0].secret && entry.inputs[0].required);
    assert!(entry.spec.validate().is_ok());
}

#[test]
fn remotes_need_streamable_http_and_ask_for_templated_headers() {
    let entries = page(json!([
        item(json!({
            "name": "com.example/notes", "title": "Notes", "description": "d",
            "remotes": [
                { "type": "sse", "url": "https://example.com/sse" },
                { "type": "streamable-http", "url": "https://example.com/mcp",
                  "headers": [{ "name": "Authorization", "value": "Bearer {token}", "isSecret": true, "isRequired": true }] }
            ]
        })),
        item(json!({
            "name": "com.example/legacy", "description": "d",
            "remotes": [{ "type": "sse", "url": "https://example.com/sse" }]
        }))
    ]));

    assert_eq!(entries.len(), 1);
    let PluginSpec::Mcp {
        transport: McpTransport::Http {
            url,
            headers,
            secrets,
        },
    } = &entries[0].spec
    else {
        panic!("expected a remote server")
    };
    assert_eq!(url, "https://example.com/mcp");
    assert!(headers.is_empty());
    assert_eq!(secrets, &vec!["Authorization".to_string()]);
    assert_eq!(entries[0].inputs[0].prefix.as_deref(), Some("Bearer "));
}

#[test]
fn leaves_out_what_cannot_run() {
    let entries = page(json!([
        item(json!({
            "name": "a/npm", "description": "d",
            "packages": [{ "registryType": "npm", "identifier": "x", "transport": { "type": "stdio" } }]
        })),
        item(json!({
            "name": "a/nuget", "description": "d",
            "packages": [{ "registryType": "nuget", "identifier": "X", "transport": { "type": "stdio" } }]
        })),
        item(json!({
            "name": "a/needs-path", "description": "d",
            "packages": [{
                "registryType": "pypi", "identifier": "fs-server", "version": "0.3.0",
                "transport": { "type": "stdio" },
                "packageArguments": [{ "type": "positional", "isRequired": true, "valueHint": "path" }]
            }]
        })),
        json!({
            "server": {
                "name": "a/gone", "description": "d",
                "packages": [{ "registryType": "npm", "identifier": "x", "transport": { "type": "stdio" } }]
            },
            "_meta": { McpRegistryEntries::OFFICIAL_META: { "status": "deleted" } }
        })
    ]));

    let ids: Vec<_> = entries.iter().map(|entry| entry.id.as_str()).collect();
    assert_eq!(ids, ["a/npm"]);
}

#[test]
fn container_images_run_with_docker_and_get_their_variables() {
    let entries = page(json!([item(json!({
        "name": "a/docker", "description": "d",
        "packages": [{
            "registryType": "oci", "identifier": "ghcr.io/a/server", "version": "2.0.0",
            "transport": { "type": "stdio" },
            "environmentVariables": [{ "name": "TOKEN", "isSecret": true }]
        }]
    }))]));

    let PluginSpec::Mcp {
        transport: McpTransport::Stdio { command, args, .. },
    } = &entries[0].spec
    else {
        panic!("expected a local server")
    };
    assert_eq!(command, "docker");
    assert_eq!(
        args,
        &["run", "-i", "--rm", "-e", "TOKEN", "ghcr.io/a/server:2.0.0"]
            .map(String::from)
            .to_vec()
    );
}
