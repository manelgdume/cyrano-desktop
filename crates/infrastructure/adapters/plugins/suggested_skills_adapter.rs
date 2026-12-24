use cyrano_domain::entities::SuggestedSkill;
use cyrano_domain::ports::ListSuggestedSkills;
use cyrano_domain::value_objects::PluginCategory;

/// Skills many people use, whose licence lets anyone. They are not in the app: they come from
/// their repository when they are installed.
#[derive(Default)]
pub struct SuggestedSkillsAdapter;

struct Suggestion {
    /// On GitHub, with its skills in the folder `skills`.
    repository: &'static str,
    folder: &'static str,
    name: &'static str,
    description: &'static str,
    category: PluginCategory,
}

const SUGGESTIONS: [Suggestion; 11] = [
    Suggestion {
        repository: "anthropics/skills",
        folder: "frontend-design",
        name: "Frontend design",
        description: "Interfaces with a style of their own, that do not look made by an AI.",
        category: PluginCategory::Design,
    },
    Suggestion {
        repository: "vercel-labs/agent-skills",
        folder: "web-design-guidelines",
        name: "Web design guidelines",
        description: "Reviews an interface: accessibility, focus, forms, motion and more.",
        category: PluginCategory::Design,
    },
    Suggestion {
        repository: "vercel-labs/agent-skills",
        folder: "react-best-practices",
        name: "React best practices",
        description: "React and Next.js that load and render fast, from the engineers of Vercel.",
        category: PluginCategory::Code,
    },
    Suggestion {
        repository: "anthropics/skills",
        folder: "webapp-testing",
        name: "Web app testing",
        description: "Tries a local web app with Playwright: screenshots, logs and clicks.",
        category: PluginCategory::Code,
    },
    Suggestion {
        repository: "anthropics/skills",
        folder: "mcp-builder",
        name: "MCP builder",
        description: "Good MCP servers, in Python or TypeScript.",
        category: PluginCategory::Code,
    },
    Suggestion {
        repository: "obra/superpowers",
        folder: "brainstorming",
        name: "Brainstorming",
        description: "Turns an idea into a design by asking you about it, before any code.",
        category: PluginCategory::Workflow,
    },
    Suggestion {
        repository: "obra/superpowers",
        folder: "writing-plans",
        name: "Writing plans",
        description: "Plans in small steps that anyone could follow.",
        category: PluginCategory::Workflow,
    },
    Suggestion {
        repository: "obra/superpowers",
        folder: "test-driven-development",
        name: "Test-driven development",
        description: "A test that fails first, then the code that makes it pass.",
        category: PluginCategory::Workflow,
    },
    Suggestion {
        repository: "obra/superpowers",
        folder: "systematic-debugging",
        name: "Systematic debugging",
        description: "Finds the cause of a bug before trying to fix it.",
        category: PluginCategory::Workflow,
    },
    Suggestion {
        repository: "obra/superpowers",
        folder: "verification-before-completion",
        name: "Verification before completion",
        description: "Runs the checks and shows them before saying that it works.",
        category: PluginCategory::Workflow,
    },
    Suggestion {
        repository: "anthropics/skills",
        folder: "skill-creator",
        name: "Skill creator",
        description: "Writes skills of your own and improves the ones you have.",
        category: PluginCategory::Workflow,
    },
];

impl SuggestedSkillsAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ListSuggestedSkills for SuggestedSkillsAdapter {
    fn execute(&self) -> Vec<SuggestedSkill> {
        let skill = |suggestion: &Suggestion| {
            let repository = format!("https://github.com/{}", suggestion.repository);
            let path = format!("skills/{}", suggestion.folder);
            SuggestedSkill {
                id: format!("{repository}#{path}"),
                name: suggestion.name.into(),
                description: suggestion.description.into(),
                category: suggestion.category,
                source: format!("{repository}/tree/main/{path}"),
                path,
            }
        };
        SUGGESTIONS.iter().map(skill).collect()
    }
}

#[cfg(test)]
#[path = "suggested_skills_adapter_tests.rs"]
mod tests;
