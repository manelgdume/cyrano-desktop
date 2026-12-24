//! Derives the git branch name an agent works on from its task title.

use crate::entities::Session;
use crate::request::BuildBranchNameServiceRequest;
use crate::response::BuildBranchNameServiceResponse;

#[derive(Debug, Default, Clone, Copy)]
pub struct BuildBranchNameService;

const MAX_SLUG: usize = 40;

impl BuildBranchNameService {
    pub fn new() -> Self {
        Self
    }

    /// `"Fix session refresh race!"` → `"agent/fix-session-refresh-race"`.
    /// Falls back to `agent/task` when the title has no usable characters.
    pub fn execute(&self, request: BuildBranchNameServiceRequest<'_>) -> BuildBranchNameServiceResponse {
        let BuildBranchNameServiceRequest { title } = request;
        BuildBranchNameServiceResponse {
            branch: format!("{}{}", Session::AGENT_BRANCH_PREFIX, Self::slug(title)),
        }
    }

    fn slug(title: &str) -> String {
        let mut slug = String::new();
        let mut pending_dash = false;
        for character in title.chars().flat_map(char::to_lowercase) {
            if character.is_ascii_alphanumeric() {
                let dash = pending_dash && !slug.is_empty();
                if slug.len() + usize::from(dash) + 1 > MAX_SLUG {
                    break;
                }
                if dash {
                    slug.push('-');
                }
                pending_dash = false;
                slug.push(character);
            } else {
                pending_dash = true;
            }
        }
        let slug = slug.trim_end_matches('-').to_string();
        if slug.is_empty() {
            "task".into()
        } else {
            slug
        }
    }
}

#[cfg(test)]
#[path = "build_branch_name_service_tests.rs"]
mod tests;
