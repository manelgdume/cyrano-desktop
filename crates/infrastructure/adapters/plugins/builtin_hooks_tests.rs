use super::*;
use crate::adapters::process::ShellProcessesAdapter;
use crate::clients::git::TestRepository;
use cyrano_domain::ports::{RunProcess, RunProcessInput};

/// Whether the hook lets a tool work on this, in a repository, and what it says.
async fn runs_on(id: &str, repository: &TestRepository, target: &str) -> (bool, String) {
    let entry = BuiltinHooks::entries()
        .into_iter()
        .find(|entry| entry.id == id)
        .unwrap();
    let PluginSpec::Hook { command, .. } = entry.spec else {
        panic!("{id} is not a hook");
    };
    let output = ShellProcessesAdapter::new()
        .execute(RunProcessInput {
            command: &command,
            cwd: &repository.dir,
            timeout_ms: 60_000,
            env: &[("CYRANO_TOOL_TARGET".into(), target.into())],
        })
        .await
        .unwrap();
    (output.exit_code == Some(0), output.stderr.trim().into())
}

#[tokio::test]
async fn pushing_is_blocked_only_on_the_main_branch() {
    let repository = TestRepository::new().await;
    for (branch, allowed) in [("main", false), ("feature", true), ("master", false)] {
        repository.run(&["switch", "-qC", branch]).await;

        let (ran, said) = runs_on("hook-protect-main", &repository, "git push").await;

        assert_eq!(ran, allowed, "{branch}: {said}");
        assert_eq!(
            said.contains("pushing to main is blocked"),
            !allowed,
            "{branch}: {said}"
        );
    }
}

#[tokio::test]
async fn env_files_are_off_limits_but_not_their_examples() {
    let repository = TestRepository::new().await;
    for (file, allowed) in [(".env", false), ("api/.env.local", false), (".env.example", true)] {
        let (ran, said) = runs_on("hook-protect-env-files", &repository, file).await;

        assert_eq!(ran, allowed, "{file}: {said}");
        assert_eq!(said.contains("off limits"), !allowed, "{file}: {said}");
    }
}
