//! What the Inbox shows, most urgent first.

use crate::request::GetInboxPriorityServiceRequest;
use crate::response::GetInboxPriorityServiceResponse;
use crate::value_objects::SessionStatus;

#[derive(Debug, Default, Clone, Copy)]
pub struct GetInboxPriorityService;

impl GetInboxPriorityService {
    pub fn new() -> Self {
        Self
    }

    /// Sessions that need the user: permission requests, then questions, then work
    /// ready for review; newest first within each group.
    pub fn execute(&self, request: GetInboxPriorityServiceRequest) -> GetInboxPriorityServiceResponse {
        let GetInboxPriorityServiceRequest { sessions } = request;
        let mut inbox: Vec<_> = sessions
            .into_iter()
            .filter(|session| !session.session.archived)
            .filter_map(|session| Self::rank(session.status()).map(|rank| (rank, session)))
            .collect();
        inbox.sort_by(|(left_rank, left), (right_rank, right)| {
            left_rank
                .cmp(right_rank)
                .then(right.updated_at().cmp(&left.updated_at()))
        });
        GetInboxPriorityServiceResponse {
            sessions: inbox.into_iter().map(|(_, session)| session).collect(),
        }
    }

    fn rank(status: SessionStatus) -> Option<u8> {
        match status {
            SessionStatus::NeedsPermission => Some(0),
            SessionStatus::WaitingUser => Some(1),
            SessionStatus::Done => Some(2),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "get_inbox_priority_service_tests.rs"]
mod tests;
