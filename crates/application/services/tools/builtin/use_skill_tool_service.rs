use async_trait::async_trait;
use cyrano_domain::entities::{Skill, ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{ListSkills, LocateSkillFiles, ReadSkillFile, RunTool};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::sync::Arc;

/// What [`UseSkillToolService`] needs.
pub struct UseSkillToolServiceDeps {
    pub skills: Arc<dyn ListSkills>,
    pub read_file: Arc<dyn ReadSkillFile>,
    pub locate_files: Arc<dyn LocateSkillFiles>,
}

/// `use_skill`: the instructions of a skill, or one of the files that came with it.
pub struct UseSkillToolService {
    deps: UseSkillToolServiceDeps,
}

impl UseSkillToolService {
    pub fn new(deps: UseSkillToolServiceDeps) -> Self {
        Self { deps }
    }

    fn find(skills: Vec<Skill>, name: &str) -> Result<Skill, String> {
        let names: Vec<String> = skills.iter().map(|skill| skill.name.clone()).collect();
        skills
            .into_iter()
            .find(|skill| skill.name.eq_ignore_ascii_case(name.trim()))
            .ok_or_else(|| format!("there is no skill called {name}. There are: {}", names.join(", ")))
    }

    /// The instructions, and where the files they talk about are.
    fn instructions(&self, skill: &Skill) -> String {
        if skill.files.is_empty() {
            return skill.content.clone();
        }
        // The whole call is spelled out: given only the names, small models look for them with
        // `read_file` in the project, where they are not.
        let example = json!({ "name": skill.name, "file": skill.files[0] });
        format!(
            "{}\n\n---\nFiles of this skill:\n{}\n\nThey are not in the project, so `read_file` does not \
             find them. To read one, call `use_skill` again with its `file`: {example}\n\
             To run one, use its full path. They are in {}",
            skill.content,
            skill.files.join("\n"),
            self.deps.locate_files.execute(skill.id),
        )
    }

    async fn file(&self, skill: &Skill, path: &str) -> Result<String, String> {
        let path = path.trim().replace('\\', "/");
        let path = path.trim_start_matches("./");
        // Only those that came with it: the path is the model's.
        if !skill.files.iter().any(|file| file == path) {
            let files = skill.files.join(", ");
            return Err(format!("{} has no file {path}. It has: {files}", skill.name));
        }
        let text = self.deps.read_file.execute(skill.id, path).await;
        text.map_err(|error| error.to_string())
    }
}

#[async_trait]
impl RunTool for UseSkillToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let args = ToolArguments::new(call.input);
        let skill = Self::find(self.deps.skills.execute().await, args.required_str("name")?)?;
        let file = args.optional_str("file").filter(|file| !file.trim().is_empty());
        let text = match file {
            Some(path) => self.file(&skill, path).await?,
            None => self.instructions(&skill),
        };
        Ok(ToolOutcome::ok(text, json!({ "name": skill.name, "file": file })))
    }
}

#[cfg(test)]
#[path = "use_skill_tool_service_tests.rs"]
mod tests;
