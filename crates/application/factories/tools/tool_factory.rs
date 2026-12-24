use crate::request::ToolFactoryRequest;
use crate::response::ToolFactoryResponse;
use crate::services::{
    EditFileToolService, EditFileToolServiceDeps, GlobFilesToolService, GlobFilesToolServiceDeps,
    GrepFilesToolService, GrepFilesToolServiceDeps, ListDirectoryToolService, ListDirectoryToolServiceDeps,
    PresentPlanToolService, ReadFileToolService, ReadFileToolServiceDeps, RunBashToolService,
    RunBashToolServiceDeps, SpawnAgentToolService, SpawnAgentToolServiceDeps, UseSkillToolService,
    UseSkillToolServiceDeps, WriteFileToolService, WriteFileToolServiceDeps,
};
use cyrano_domain::ports::{
    FileExists, GlobFiles, GrepFiles, ListDirectory, ListSkills, LocateSkillFiles, ReadFile, ReadSkillFile,
    RunProcess, RunSubagent, RunTool, WriteFile,
};
use cyrano_domain::value_objects::BuiltinTool;
use std::sync::Arc;

/// What [`ToolFactory`] builds the tools from.
pub struct ToolFactoryDeps {
    pub read_file: Arc<dyn ReadFile>,
    pub write_file: Arc<dyn WriteFile>,
    pub file_exists: Arc<dyn FileExists>,
    pub list_directory: Arc<dyn ListDirectory>,
    pub glob: Arc<dyn GlobFiles>,
    pub grep: Arc<dyn GrepFiles>,
    pub run_process: Arc<dyn RunProcess>,
    pub run_subagent: Arc<dyn RunSubagent>,
    pub skills: Arc<dyn ListSkills>,
    pub read_skill_file: Arc<dyn ReadSkillFile>,
    pub locate_skill_files: Arc<dyn LocateSkillFiles>,
}

/// Gives the service of the built-in tool the model called, by name.
pub struct ToolFactory {
    deps: ToolFactoryDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ToolFactory {
    pub fn new(deps: ToolFactoryDeps) -> Self {
        Self { deps }
    }

    pub fn execute<'a>(&self, request: ToolFactoryRequest<'a>) -> ToolFactoryResponse {
        ToolFactoryResponse {
            tool: BuiltinTool::parse(request.name).map(|tool| self.build(tool)),
        }
    }
}

impl ToolFactory {
    fn build(&self, tool: BuiltinTool) -> Arc<dyn RunTool> {
        match tool {
            BuiltinTool::ReadFile => Arc::new(ReadFileToolService::new(ReadFileToolServiceDeps {
                read_file: self.deps.read_file.clone(),
            })),
            BuiltinTool::ListDir => Arc::new(ListDirectoryToolService::new(ListDirectoryToolServiceDeps {
                list_directory: self.deps.list_directory.clone(),
            })),
            BuiltinTool::Glob => Arc::new(GlobFilesToolService::new(GlobFilesToolServiceDeps {
                glob: self.deps.glob.clone(),
            })),
            BuiltinTool::Grep => Arc::new(GrepFilesToolService::new(GrepFilesToolServiceDeps {
                grep: self.deps.grep.clone(),
            })),
            BuiltinTool::EditFile => Arc::new(EditFileToolService::new(EditFileToolServiceDeps {
                read_file: self.deps.read_file.clone(),
                write_file: self.deps.write_file.clone(),
            })),
            BuiltinTool::WriteFile => Arc::new(WriteFileToolService::new(WriteFileToolServiceDeps {
                file_exists: self.deps.file_exists.clone(),
                read_file: self.deps.read_file.clone(),
                write_file: self.deps.write_file.clone(),
            })),
            BuiltinTool::Bash => Arc::new(RunBashToolService::new(RunBashToolServiceDeps {
                run_process: self.deps.run_process.clone(),
            })),
            BuiltinTool::PresentPlan => Arc::new(PresentPlanToolService::new()),
            BuiltinTool::SpawnAgent => Arc::new(SpawnAgentToolService::new(SpawnAgentToolServiceDeps {
                run_subagent: self.deps.run_subagent.clone(),
            })),
            BuiltinTool::UseSkill => Arc::new(UseSkillToolService::new(UseSkillToolServiceDeps {
                skills: self.deps.skills.clone(),
                read_file: self.deps.read_skill_file.clone(),
                locate_files: self.deps.locate_skill_files.clone(),
            })),
        }
    }
}

#[cfg(test)]
#[path = "tool_factory_tests.rs"]
mod tests;
