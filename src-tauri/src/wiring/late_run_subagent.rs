//! Breaks the circle of the agent loop: the loop runs tools, and one of the tools runs the loop.

use async_trait::async_trait;
use cyrano_application::services::RunSubagentService;
use cyrano_domain::ports::{RunSubagent, RunSubagentInput};
use cyrano_domain::value_objects::SubagentReport;
use cyrano_shared::errors::DomainError;
use std::sync::{Arc, OnceLock};

/// [`RunSubagent`] for the tools, which are built before the service that does it.
#[derive(Default)]
pub(super) struct LateRunSubagent {
    service: OnceLock<Arc<RunSubagentService>>,
}

impl LateRunSubagent {
    /// Called once, while the app starts and before any agent works.
    pub(super) fn set(&self, service: Arc<RunSubagentService>) {
        assert!(self.service.set(service).is_ok(), "set only once");
    }
}

#[async_trait]
impl RunSubagent for LateRunSubagent {
    async fn execute<'a>(&self, input: RunSubagentInput<'a>) -> Result<SubagentReport, DomainError> {
        let service = self.service.get().expect("set while the app starts");
        service.execute(input).await
    }
}
