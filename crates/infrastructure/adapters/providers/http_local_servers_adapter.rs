use crate::clients::llm::{LlmClient, OpenAiChatClient};
use async_trait::async_trait;
use cyrano_domain::entities::{ModelInfo, ServerProbe};
use cyrano_domain::ports::{ProbeLocalServer, ProbeLocalServerInput};
use cyrano_domain::value_objects::ModelFamily;
use std::time::Duration;

/// Model servers on this machine (Ollama, LM Studio, vLLM…), which all answer
/// `GET {base}/models`.
#[derive(Default)]
pub struct HttpLocalServersAdapter;

impl HttpLocalServersAdapter {
    const TIMEOUT: Duration = Duration::from_secs(3);

    pub fn new() -> Self {
        Self
    }

    /// The models of the server, or why there are none.
    async fn models(id: &str, base_url: &str) -> Result<Vec<ModelInfo>, String> {
        let client = OpenAiChatClient::new(id, id, ModelFamily::Open, base_url, None)
            .map_err(|error| error.to_string())?;
        match tokio::time::timeout(Self::TIMEOUT, client.list_models()).await {
            Ok(models) => models.map_err(|error| error.to_string()),
            Err(_) => Err("timed out".into()),
        }
    }
}

#[async_trait]
impl ProbeLocalServer for HttpLocalServersAdapter {
    async fn execute<'a>(&self, input: ProbeLocalServerInput<'a>) -> ServerProbe {
        let ProbeLocalServerInput { id, base_url } = input;
        let (models, error) = match Self::models(id, base_url).await {
            Ok(models) => (models, None),
            Err(error) => (Vec::new(), Some(error)),
        };
        ServerProbe {
            id: id.into(),
            base_url: base_url.into(),
            reachable: error.is_none(),
            models: models.into_iter().map(|model| model.model.model_id).collect(),
            error,
        }
    }
}

#[cfg(test)]
#[path = "http_local_servers_adapter_tests.rs"]
mod tests;
