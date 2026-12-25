use super::*;
use cyrano_domain::exceptions::WorkspaceError;
use cyrano_domain::ports::MockReadFile;

/// What the agent gets from a project with these files.
async fn read(files: &[(&'static str, &str)]) -> Vec<(String, String)> {
    let files: Vec<(&str, String)> = files
        .iter()
        .map(|(name, text)| (*name, text.to_string()))
        .collect();
    let mut read_file = MockReadFile::default();
    read_file
        .expect_execute()
        .withf(|file| file.root == "/wt/a")
        .times(2)
        .returning(move |file| {
            let found = files
                .iter()
                .find(|(name, _)| file.path == format!("/wt/a/{name}"));
            found
                .map(|(_, text)| text.clone())
                .ok_or_else(|| WorkspaceError::io("not found"))
        });
    let service = ReadProjectInstructionsService::new(ReadProjectInstructionsServiceDeps {
        read_file: Arc::new(read_file),
    });
    let request = ReadProjectInstructionsServiceRequest { workdir: "/wt/a" };
    let found = service.execute(request).await.files;
    found.into_iter().map(|file| (file.name, file.content)).collect()
}

#[tokio::test]
async fn it_has_what_each_file_adds() {
    let agents = ("AGENTS.md", "Use pnpm.\n");
    let kept = |name: &str, text: &str| (name.to_string(), text.to_string());
    for (case, files, expected) in [
        ("none", vec![], vec![]),
        ("one", vec![agents], vec![kept("AGENTS.md", "Use pnpm.")]),
        (
            "only the other",
            vec![("CLAUDE.md", "Use npm.")],
            vec![kept("CLAUDE.md", "Use npm.")],
        ),
        (
            "both",
            vec![agents, ("CLAUDE.md", "@AGENTS.md\n\nBe brief.")],
            vec![kept("AGENTS.md", "Use pnpm."), kept("CLAUDE.md", "Be brief.")],
        ),
        (
            "a copy",
            vec![agents, ("CLAUDE.md", "Use pnpm.")],
            vec![kept("AGENTS.md", "Use pnpm.")],
        ),
        (
            "a mention",
            vec![agents, ("CLAUDE.md", "@AGENTS.md")],
            vec![kept("AGENTS.md", "Use pnpm.")],
        ),
        ("an empty one", vec![("AGENTS.md", " \n")], vec![]),
    ] {
        assert_eq!(read(&files).await, expected, "{case}");
    }
}

#[tokio::test]
async fn a_very_long_file_is_cut_and_says_so() {
    let long = "ñ".repeat(MAX_CHARS + 1);

    let found = read(&[("AGENTS.md", &long)]).await;

    assert!(found[0]
        .1
        .ends_with("ñ\n[It goes on: read the file for the rest.]"));
}
