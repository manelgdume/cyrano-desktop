//! Programs that are asked something and answer: `git` and `gh`.

use super::ProcessCommand;
use cyrano_domain::exceptions::{GitError, GitResult};
use std::process::Stdio;

/// Runs one program, which can not ask anything: it has no terminal nor editor.
pub(crate) struct CommandLine {
    program: &'static str,
}

/// What a program that ran said, whether it did what it was asked or not.
pub(crate) struct CommandOutput {
    pub ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

impl CommandLine {
    pub(crate) fn new(program: &'static str) -> Self {
        Self { program }
    }

    /// Runs it in `dir`, with extra environment variables (a private index, an author…).
    pub(crate) async fn run(
        &self,
        dir: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> GitResult<CommandOutput> {
        let output = ProcessCommand::create(self.program)
            .current_dir(dir)
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("LC_ALL", "C")
            // No editor can open here: messages are taken as git proposes them.
            .env("GIT_EDITOR", "true")
            .envs(env.iter().copied())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .map_err(|error| GitError::command_failed(format!("could not run {}: {error}", self.program)))?;
        Ok(CommandOutput {
            ok: output.status.success(),
            stdout: output.stdout,
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        })
    }
}

impl CommandOutput {
    /// What it said, or why it failed. `command` names it when it failed without a word.
    pub(crate) fn into_text(self, command: &str) -> GitResult<String> {
        let stdout = String::from_utf8_lossy(&self.stdout).into_owned();
        if self.ok {
            return Ok(stdout);
        }
        // Some (`git commit`, `git stash pop`) say why on stdout.
        Err(GitError::command_failed(
            match (self.stderr.as_str(), stdout.trim()) {
                ("", "") => format!("{command} failed"),
                ("", said) | (said, _) => said.to_string(),
            },
        ))
    }
}
