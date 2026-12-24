use cyrano_domain::entities::CatalogEntry;
use cyrano_domain::value_objects::{PluginCategory, PluginSpec};

/// The skills that come with the app.
pub(super) struct BuiltinSkills;

impl BuiltinSkills {
    pub(super) fn entries() -> Vec<CatalogEntry> {
        vec![
            Self::skill(
                "skill-conventional-commits",
                "Conventional commits",
                "Write commit messages as Conventional Commits.",
                "When you write commit messages, use the Conventional Commits format: \
                 `type(scope): summary` with types feat, fix, docs, refactor, test, chore. \
                 Keep the summary under 72 characters and in the imperative mood.",
            ),
            Self::skill(
                "skill-tests-first",
                "Tests first",
                "Ask the agent to add or update tests with every change and run them.",
                "For every behavior change, add or update tests first, then implement, then run the \
                 project's test command and report the result. Never claim tests pass without running them.",
            ),
        ]
    }

    fn skill(id: &str, name: &str, description: &str, content: &str) -> CatalogEntry {
        CatalogEntry {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            spec: PluginSpec::always_skill(content),
            category: Some(PluginCategory::Workflow),
            homepage: None,
            inputs: vec![],
        }
    }
}
