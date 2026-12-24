use serde::{Deserialize, Serialize};

/// How to reach an MCP server: a local process or an HTTP endpoint.
///
/// `secrets` names environment variables (stdio) or headers (HTTP) whose values live in the
/// OS keychain, never in the database; they are added only when the server is started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum McpTransport {
    Stdio {
        command: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        env: Vec<(String, String)>,
        #[serde(default)]
        secrets: Vec<String>,
    },
    Http {
        url: String,
        #[serde(default)]
        headers: Vec<(String, String)>,
        #[serde(default)]
        secrets: Vec<String>,
    },
}

impl McpTransport {
    /// Names of the values kept in the keychain.
    pub fn secret_names(&self) -> &[String] {
        match self {
            Self::Stdio { secrets, .. } | Self::Http { secrets, .. } => secrets,
        }
    }

    /// The transport with the keychain values added to its environment or headers.
    pub fn with_secret_values(&self, values: Vec<(String, String)>) -> Self {
        let mut transport = self.clone();
        match &mut transport {
            Self::Stdio { env, .. } => env.extend(values),
            Self::Http { headers, .. } => headers.extend(values),
        }
        transport
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_gets_its_secrets_in_the_environment() {
        let stdio = McpTransport::Stdio {
            command: "npx".into(),
            args: vec![],
            env: vec![("A".into(), "1".into())],
            secrets: vec!["TOKEN".into()],
        };
        assert_eq!(stdio.secret_names(), ["TOKEN".to_string()]);

        let McpTransport::Stdio { env, .. } = stdio.with_secret_values(vec![("TOKEN".into(), "t".into())])
        else {
            unreachable!()
        };

        assert_eq!(env, vec![("A".into(), "1".into()), ("TOKEN".into(), "t".into())]);
    }

    #[test]
    fn a_url_gets_its_secrets_in_the_headers() {
        let http = McpTransport::Http {
            url: "https://x/mcp".into(),
            headers: vec![],
            secrets: vec!["Authorization".into()],
        };

        let McpTransport::Http { headers, .. } =
            http.with_secret_values(vec![("Authorization".into(), "Bearer t".into())])
        else {
            unreachable!()
        };

        assert_eq!(headers, vec![("Authorization".into(), "Bearer t".into())]);
    }
}
