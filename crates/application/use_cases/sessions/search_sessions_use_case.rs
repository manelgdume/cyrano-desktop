use crate::request::SearchSessionsUseCaseRequest;
use crate::response::SearchSessionsUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ListSessionOverviewsService;
use cyrano_domain::entities::{SessionId, SessionOverview};
use cyrano_domain::repositories::SessionRepository;
use cyrano_shared::errors::DomainError;
use std::collections::HashMap;
use std::sync::Arc;

/// What [`SearchSessionsUseCase`] needs.
pub struct SearchSessionsUseCaseDeps {
    pub list_overviews: Arc<ListSessionOverviewsService>,
    pub sessions: Arc<dyn SessionRepository>,
}

/// ⌘K: sessions whose title or conversation matches.
pub struct SearchSessionsUseCase {
    deps: SearchSessionsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl SearchSessionsUseCase {
    pub fn new(deps: SearchSessionsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: SearchSessionsUseCaseRequest<'a>,
    ) -> Result<SearchSessionsUseCaseResponse, DomainError> {
        let SearchSessionsUseCaseRequest { query } = request;
        let all = self.deps.list_overviews.execute().await?.sessions;
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            let mut recent = all;
            recent.sort_by_key(|session| std::cmp::Reverse(session.updated_at()));
            return Ok(SearchSessionsUseCaseResponse { sessions: recent });
        }
        let (mut found, rest): (Vec<SessionOverview>, Vec<SessionOverview>) = all
            .into_iter()
            .partition(|entry| entry.session.title.to_lowercase().contains(&needle));
        let mut rest: HashMap<SessionId, SessionOverview> =
            rest.into_iter().map(|entry| (entry.session.id, entry)).collect();
        for session in self.deps.sessions.search(query.trim(), 50).await? {
            found.extend(rest.remove(&session.id));
        }
        Ok(SearchSessionsUseCaseResponse { sessions: found })
    }
}

#[cfg(test)]
#[path = "search_sessions_use_case_tests.rs"]
mod tests;
