use async_trait::async_trait;
use cyrano_domain::entities::{PermissionRequest, PermissionRequestId, SessionId};
use cyrano_domain::ports::{
    AnswerPermissionRequest, AnswerPermissionRequestInput, DropSessionPermissions, ListPendingPermissions,
    RegisterPermissionRequest, WaitPermissionDecision,
};
use cyrano_domain::value_objects::PermissionDecision;
use std::collections::HashMap;
use std::sync::Mutex;
use tokio::sync::oneshot;

/// One leaves once it is answered and somebody waits for the answer, in either order.
struct Pending {
    request: PermissionRequest,
    /// Taken by the answer.
    answer: Option<oneshot::Sender<PermissionDecision>>,
    /// Taken by who waits.
    waiter: Option<oneshot::Receiver<PermissionDecision>>,
}

/// Permission requests waiting for an answer, kept in memory.
#[derive(Default)]
pub struct InMemoryPermissionRequestsAdapter {
    requests: Mutex<HashMap<PermissionRequestId, Pending>>,
}

impl InMemoryPermissionRequestsAdapter {
    pub fn new() -> Self {
        Self::default()
    }
}

impl RegisterPermissionRequest for InMemoryPermissionRequestsAdapter {
    fn execute(&self, request: PermissionRequest) {
        let (answer, waiter) = oneshot::channel();
        self.requests.lock().unwrap().insert(
            request.id,
            Pending {
                request,
                answer: Some(answer),
                waiter: Some(waiter),
            },
        );
    }
}

#[async_trait]
impl WaitPermissionDecision for InMemoryPermissionRequestsAdapter {
    async fn execute(&self, id: PermissionRequestId) -> Option<PermissionDecision> {
        let waiter = {
            let mut requests = self.requests.lock().unwrap();
            let pending = requests.get_mut(&id)?;
            let waiter = pending.waiter.take()?;
            if pending.answer.is_none() {
                requests.remove(&id);
            }
            waiter
        };
        waiter.await.ok()
    }
}

impl AnswerPermissionRequest for InMemoryPermissionRequestsAdapter {
    fn execute(&self, input: AnswerPermissionRequestInput) -> Option<PermissionRequest> {
        let mut requests = self.requests.lock().unwrap();
        let pending = requests.get_mut(&input.id)?;
        let answer = pending.answer.take()?;
        let request = pending.request.clone();
        let _ = answer.send(input.decision);
        if pending.waiter.is_none() {
            requests.remove(&input.id);
        }
        Some(request)
    }
}

impl ListPendingPermissions for InMemoryPermissionRequestsAdapter {
    fn execute(&self, session_id: SessionId) -> Vec<PermissionRequest> {
        self.requests
            .lock()
            .unwrap()
            .values()
            .filter(|p| p.request.session_id == session_id && p.answer.is_some())
            .map(|p| p.request.clone())
            .collect()
    }
}

impl DropSessionPermissions for InMemoryPermissionRequestsAdapter {
    fn execute(&self, session_id: SessionId) {
        self.requests
            .lock()
            .unwrap()
            .retain(|_, p| p.request.session_id != session_id);
    }
}

#[cfg(test)]
#[path = "in_memory_permission_requests_adapter_tests.rs"]
mod tests;
