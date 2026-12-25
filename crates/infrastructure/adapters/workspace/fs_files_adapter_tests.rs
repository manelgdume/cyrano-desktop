use super::*;
use tempfile::TempDir;

/// `src/a.rs`, `b.txt` and an ignored `ignored/c.rs`, all with the word "token".
fn workspace() -> (TempDir, String) {
    let folder = tempfile::tempdir().unwrap();
    for (path, text) in [
        ("src/a.rs", "fn main() {}\nlet token = 1;\n"),
        ("b.txt", "token here\n"),
        (".gitignore", "ignored/\n"),
        ("ignored/c.rs", "token\n"),
    ] {
        let path = folder.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let root = folder.path().to_string_lossy().replace('\\', "/");
    (folder, root)
}

fn at<'a>(root: &'a str, path: &'a str) -> WorkspacePath<'a> {
    WorkspacePath { root, path }
}

async fn write(root: &str, path: &str) -> WorkspaceResult<()> {
    let content = "hi";
    WriteFile::execute(&FsFilesAdapter::new(), WriteFileInput { root, path, content }).await
}

async fn grep(root: &str, include: Option<&str>, limit: usize) -> Vec<(String, u64)> {
    let input = GrepFilesInput {
        root,
        pattern: "token",
        include,
        limit,
    };
    let matches = GrepFiles::execute(&FsFilesAdapter::new(), input).await.unwrap();
    matches
        .into_iter()
        .map(|found| (found.path, found.line))
        .collect()
}

/// Why the file is not read.
async fn unread(root: &str, path: &str) -> String {
    let result = ReadFile::execute(&FsFilesAdapter::new(), at(root, path)).await;
    result.unwrap_err().to_string()
}

#[tokio::test]
async fn glob_leaves_out_ignored_files() {
    let (_folder, root) = workspace();
    let input = GlobFilesInput {
        root: &root,
        pattern: "*.rs",
        limit: 10,
    };

    let paths = GlobFiles::execute(&FsFilesAdapter::new(), input).await.unwrap();

    assert_eq!(paths, ["src/a.rs"]);
}

#[tokio::test]
async fn grep_leaves_out_ignored_files() {
    let (_folder, root) = workspace();

    let mut found = grep(&root, None, 10).await;

    found.sort_unstable();
    assert_eq!(found, [("b.txt".into(), 1), ("src/a.rs".into(), 2)]);
}

#[tokio::test]
async fn grep_can_look_at_some_files_only_and_stop_early() {
    let (_folder, root) = workspace();

    assert_eq!(grep(&root, Some("*.rs"), 10).await, [("src/a.rs".into(), 2)]);
    assert_eq!(grep(&root, None, 1).await.len(), 1);
}

#[tokio::test]
async fn a_pattern_that_makes_no_sense_is_an_error() {
    let (_folder, root) = workspace();
    let input = GrepFilesInput {
        root: &root,
        pattern: "(",
        include: None,
        limit: 1,
    };

    let error = GrepFiles::execute(&FsFilesAdapter::new(), input)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("invalid regex"), "{error}");
}

#[tokio::test]
async fn a_folder_lists_what_it_holds() {
    let (_folder, root) = workspace();
    std::fs::create_dir(Path::new(&root).join(".git")).unwrap();

    let entries = ListDirectory::execute(&FsFilesAdapter::new(), at(&root, &root))
        .await
        .unwrap();

    let mut seen: Vec<_> = entries
        .iter()
        .map(|entry| (entry.name.as_str(), entry.is_dir))
        .collect();
    seen.sort_unstable();
    assert_eq!(
        seen,
        [
            (".gitignore", false),
            ("b.txt", false),
            ("ignored", true),
            ("src", true)
        ]
    );
}

#[tokio::test]
async fn writing_a_file_creates_its_folders() {
    let (_folder, root) = workspace();
    let path = format!("{root}/new/dir/x.txt");

    write(&root, &path).await.unwrap();

    let files = FsFilesAdapter::new();
    assert!(FileExists::execute(&files, at(&root, &path)).await.unwrap());
    assert_eq!(ReadFile::execute(&files, at(&root, &path)).await.unwrap(), "hi");
}

#[tokio::test]
async fn what_is_not_text_is_not_read() {
    let (_folder, root) = workspace();
    std::fs::write(Path::new(&root).join("binary"), b"a\0b").unwrap();

    for (path, reason) in [("src", "is a directory"), ("binary", "is a binary file")] {
        let error = unread(&root, &format!("{root}/{path}")).await;
        assert!(error.ends_with(reason), "{path}: {error}");
    }
}

#[tokio::test]
async fn reading_outside_the_workspace_is_refused() {
    let (_folder, root) = workspace();

    let error = unread(&root, &format!("{root}/../outside.txt")).await;

    assert!(error.ends_with("is outside the workspace"), "{error}");
}

#[tokio::test]
async fn writing_outside_through_a_folder_that_does_not_exist_is_refused_and_creates_nothing() {
    let (folder, root) = workspace();

    let error = write(&root, &format!("{root}/not-yet/../../outside.txt"))
        .await
        .unwrap_err()
        .to_string();

    assert!(error.ends_with("is outside the workspace"), "{error}");
    assert!(!folder.path().join("../outside.txt").exists());
    assert!(!folder.path().join("not-yet").exists());
}

#[tokio::test]
async fn going_up_without_leaving_the_workspace_is_fine() {
    let (folder, root) = workspace();

    write(&root, &format!("{root}/not-yet/../inside.txt"))
        .await
        .unwrap();

    assert!(folder.path().join("inside.txt").exists());
}

#[tokio::test]
async fn a_binary_file_is_read_as_it_is_but_not_outside_the_workspace() {
    let (folder, root) = workspace();
    std::fs::write(folder.path().join("a.png"), b"\x89PNG\0").unwrap();
    let files = FsFilesAdapter::new();

    let inside = ReadBinaryFile::execute(&files, at(&root, &format!("{root}/a.png"))).await;
    let outside = ReadBinaryFile::execute(&files, at(&root, &format!("{root}/../a.png"))).await;

    assert_eq!(inside, Ok(b"\x89PNG\0".to_vec()));
    assert!(outside.is_err(), "{outside:?}");
}
