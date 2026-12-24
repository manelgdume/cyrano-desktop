use crate::entities::ServerProbe;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct ProbeLocalServerInput<'a> {
    pub id: &'a str,
    pub base_url: &'a str,
}

/// Probes a local model server ("Scan for servers").
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ProbeLocalServer: Send + Sync {
    async fn execute<'a>(&self, input: ProbeLocalServerInput<'a>) -> ServerProbe;
}
