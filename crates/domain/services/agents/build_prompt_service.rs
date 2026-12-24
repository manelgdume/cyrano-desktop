//! Builds the request the agent sends each turn.

use crate::entities::{LlmRequest, Skill};
use crate::request::BuildPromptServiceRequest;
use crate::response::BuildPromptServiceResponse;
use crate::value_objects::{PromptVariable, SkillUse};

#[derive(Debug, Default, Clone, Copy)]
pub struct BuildPromptService;

impl BuildPromptService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, input: BuildPromptServiceRequest<'_>) -> BuildPromptServiceResponse {
        BuildPromptServiceResponse {
            request: LlmRequest {
                system: Self::system(&input),
                model: input.model,
                messages: input.history,
                attachments: input.attachments,
                tools: input.tools,
                max_tokens: input.max_tokens,
                effort: input.effort,
                fast: input.fast,
                compact_at: input.compact_at,
            },
        }
    }

    /// The mode's prompt (the user's, or the default) with its variables filled in. Skills go
    /// where `{{skills}}` is, or at the end. What a subagent has to know goes last, whatever the
    /// user wrote.
    fn system(input: &BuildPromptServiceRequest<'_>) -> String {
        let template = input
            .custom_prompt
            .map(str::to_string)
            .unwrap_or_else(|| input.agent_mode.default_prompt());
        let skills = Self::skills_section(input.skills);
        let skills_placeholder = PromptVariable::Skills.placeholder();
        let mut prompt = if template.contains(&skills_placeholder) {
            template
        } else {
            format!("{template}{skills_placeholder}")
        };
        for variable in PromptVariable::ALL {
            let value = match variable {
                PromptVariable::Project => input.project.name.clone(),
                PromptVariable::Workdir => input.workdir.to_string(),
                PromptVariable::Branch => input.branch.unwrap_or("none").to_string(),
                PromptVariable::Os => input.os.to_string(),
                PromptVariable::Permissions => input.permission_mode.prompt_instructions().to_string(),
                PromptVariable::Skills => skills.clone(),
            };
            prompt = prompt.replace(&variable.placeholder(), &value);
        }
        match input.role.prompt_instructions() {
            Some(instructions) => format!("{prompt}\n\n{instructions}"),
            None => prompt,
        }
    }

    /// Those for every prompt, whole; of the others, what they are for.
    fn skills_section(skills: &[Skill]) -> String {
        let (always, when_relevant): (Vec<&Skill>, Vec<&Skill>) =
            skills.iter().partition(|skill| skill.applies == SkillUse::Always);
        let mut section: String = always
            .iter()
            .map(|skill| format!("\n\n## Skill: {}\n{}", skill.name, skill.content.trim()))
            .collect();
        if !when_relevant.is_empty() {
            section.push_str(
                "\n\n## Skills\n\
                 Instructions for some kinds of work. When one fits what you are asked, or the user names \
                 it, read it with `use_skill` before you start, and follow it.",
            );
            for skill in when_relevant {
                section.push_str(&format!("\n- {}: {}", skill.name, skill.description));
            }
        }
        section
    }
}

#[cfg(test)]
#[path = "build_prompt_service_tests.rs"]
mod tests;
