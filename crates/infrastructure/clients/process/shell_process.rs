//! A command run by the shell: PowerShell on Windows, `$SHELL -lc` elsewhere.

use super::ProcessCommand;
use cyrano_domain::exceptions::{ProcessError, ProcessResult};
use std::process::{Command as SystemCommand, Stdio};
use tokio::process::{Child, ChildStderr, ChildStdout, Command};

/// The shell and all it starts, which end with this unless the command ended by itself.
pub(crate) struct ShellProcess {
    child: Child,
}

impl ShellProcess {
    pub(crate) fn start(command: &str, cwd: &str, env: &[(String, String)]) -> ProcessResult<Self> {
        let variables = env.iter().map(|(name, value)| (name.as_str(), value.as_str()));
        Self::shell(command)
            .current_dir(cwd)
            .envs(variables)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map(|child| Self { child })
            .map_err(|error| ProcessError::failed(format!("could not start the shell: {error}")))
    }

    #[cfg(windows)]
    fn shell(command: &str) -> Command {
        let mut shell = ProcessCommand::create("powershell.exe");
        shell.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", command]);
        shell
    }

    /// In a process group of its own, to end it whole.
    #[cfg(not(windows))]
    fn shell(command: &str) -> Command {
        let program = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
        let mut shell = ProcessCommand::create(&program);
        shell.args(["-lc", command]).process_group(0);
        shell
    }

    /// Both can be taken once.
    pub(crate) fn take_output(&mut self) -> (ChildStdout, ChildStderr) {
        let stdout = self.child.stdout.take().expect("piped");
        (stdout, self.child.stderr.take().expect("piped"))
    }

    /// `None` once it has ended.
    pub(crate) fn id(&self) -> Option<u32> {
        self.child.id()
    }

    /// Its exit code, without one when it was killed.
    pub(crate) async fn wait(&mut self) -> ProcessResult<Option<i32>> {
        let status = self.child.wait().await.map_err(ProcessError::failed)?;
        Ok(status.code())
    }

    /// Ends the shell with that id and all it started. Killing only the shell would leave a server
    /// it started running, with its port taken.
    pub(crate) fn kill(id: u32) {
        #[cfg(windows)]
        let mut kill = {
            use std::os::windows::process::CommandExt;
            let mut kill = SystemCommand::new("taskkill");
            kill.args(["/PID", &id.to_string(), "/T", "/F"])
                .creation_flags(ProcessCommand::NO_WINDOW);
            kill
        };
        #[cfg(not(windows))]
        let mut kill = {
            let mut kill = SystemCommand::new("kill");
            kill.args(["-KILL", &format!("-{id}")]);
            kill
        };
        // It fails when the command has just ended by itself.
        let _ = kill.stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

impl Drop for ShellProcess {
    fn drop(&mut self) {
        if let Some(id) = self.id() {
            Self::kill(id);
        }
    }
}
