use crate::entities::{LlmRequest, LlmTurn, ProviderConfig};
use crate::exceptions::ProviderResult;
use crate::value_objects::LlmEvent;
use async_trait::async_trait;

/// Callback for [`LlmEvent`]s.
pub type LlmEventFn<'a> = &'a (dyn Fn(LlmEvent) + Send + Sync);

pub struct StreamLlmTurnInput<'a> {
    pub config: &'a ProviderConfig,
    pub request: LlmRequest,
    pub on_event: LlmEventFn<'a>,
}

/// Streams one reply. Dropping the future cancels the request.
#[async_trait]
pub trait StreamLlmTurn: Send + Sync {
    async fn execute<'a>(&self, input: StreamLlmTurnInput<'a>) -> ProviderResult<LlmTurn>;
}

// Not `automock`: its calls answer at once, and a test may need a reply that does not come.
#[cfg(feature = "mocks")]
mockall::mock! {
    pub StreamLlmTurn {}

    impl StreamLlmTurn for StreamLlmTurn {
        fn execute<'a, 'life0, 'async_trait>(
            &'life0 self,
            input: StreamLlmTurnInput<'a>,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ProviderResult<LlmTurn>> + Send + 'async_trait>>
        where
            'a: 'async_trait,
            'life0: 'async_trait,
            Self: 'async_trait;
    }
}
