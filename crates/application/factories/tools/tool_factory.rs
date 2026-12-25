use crate::request::ToolFactoryRequest;
use crate::response::ToolFactoryResponse;
use crate::services::{
    EditFileToolService, EditFileToolServiceDeps, GlobFilesToolService, GlobFilesToolServiceDeps,
    GrepFilesToolService, GrepFilesToolServiceDeps, ListDirectoryToolService, ListDirectoryToolServiceDeps,
    PresentPlanToolService, ReadCommandOutputToolService, ReadCommandOutputToolServiceDeps,
    ReadFileToolService, ReadFileToolServiceDeps, RunBashToolService, RunBashToolServiceDeps,
    SpawnAgentToolService, SpawnAgentToolServiceDeps, StopCommandToolService, StopCommandToolServiceDeps,
    UpdateTasksToolService, UseSkillToolService, UseSkillToolServiceDeps, WriteFileToolService,
    WriteFileToolServiceDeps,
};
use cyrano_domain::ports::{
    FileExists, GlobFiles, GrepFiles, ListDirectory, ListSkills, LocateSkillFiles, ReadBinaryFile,
    ReadCommandOutput, ReadFile, ReadSkillFile, RunProcess, RunSubagent, RunTool, StartCommand, StopCommand,
    WriteFile,
};
use cyrano_domain::value_objects::BuiltinTool;
use std::sync::Arc;

/// What [`ToolFactory`] builds the tools from.
pub struct ToolFactoryDeps {
    pub read_file: Arc<dyn ReadFile>,
    pub read_binary_file: Arc<dyn ReadBinaryFile>,
    pub write_file: Arc<dyn WriteFile>,
    pub file_exists: Arc<dyn FileExists>,
    pub list_directory: Arc<dyn ListDirectory>,
    pub glob: Arc<dyn GlobFiles>,
    pub grep: Arc<dyn GrepFiles>,
    pub run_process: Arc<dyn RunProcess>,
    pub start_command: Arc<dyn StartCommand>,
    pub read_command_output: Arc<dyn ReadCommandOutput>,
    pub stop_command: Arc<dyn StopCommand>,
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
                read_binary_file: self.deps.read_binary_file.clone(),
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
                start_command: self.deps.start_command.clone(),
                read_output: self.deps.read_command_output.clone(),
            })),
            BuiltinTool::ReadCommandOutput => Arc::new(ReadCommandOutputToolService::new(
                ReadCommandOutputToolServiceDeps {
                    read_output: self.deps.read_command_output.clone(),
                },
            )),
            BuiltinTool::StopCommand => Arc::new(StopCommandToolService::new(StopCommandToolServiceDeps {
                stop_command: self.deps.stop_command.clone(),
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
            BuiltinTool::UpdateTasks => Arc::new(UpdateTasksToolService::new()),
        }
    }
}

#[cfg(test)]
#[path = "tool_factory_tests.rs"]
mod tests;
