use crate::entities::AgentRunId;
use async_trait::async_trait;

/// Completes when the run is asked to stop, at once if it already was (never, for a run that
/// is not going).
#[async_trait]
pub trait WaitAgentStopped: Send + Sync {
    async fn execute(&self, run_id: AgentRunId);
}

// Not `automock`: its calls answer at once, and a test may need a wait that goes on.
#[cfg(feature = "mocks")]
mockall::mock! {
    pub WaitAgentStopped {}

    impl WaitAgentStopped for WaitAgentStopped {
        fn execute<'life0, 'async_trait>(
            &'life0 self,
            run_id: AgentRunId,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait;
    }
}
