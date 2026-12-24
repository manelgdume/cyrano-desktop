use crate::entities::PermissionRequestId;
use crate::value_objects::PermissionDecision;
use async_trait::async_trait;

/// Waits for the answer to a registered request. `None` when the request was dropped
/// (its session stopped).
#[async_trait]
pub trait WaitPermissionDecision: Send + Sync {
    async fn execute(&self, id: PermissionRequestId) -> Option<PermissionDecision>;
}

// Not `automock`: its calls answer at once, and a test may need a wait that goes on.
#[cfg(feature = "mocks")]
mockall::mock! {
    pub WaitPermissionDecision {}

    impl WaitPermissionDecision for WaitPermissionDecision {
        fn execute<'life0, 'async_trait>(
            &'life0 self,
            id: PermissionRequestId,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<PermissionDecision>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait;
    }
}
