use super::*;

#[test]
fn a_path_stays_inside_however_it_is_written() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("project");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(parent.path().join("secret.txt"), "x").unwrap();
    let folder = WorkspaceFolder::new(&root.to_string_lossy());

    for (path, resolved) in [
        ("a.txt", Some("a.txt")),
        ("./new/../a.txt", Some("a.txt")),
        ("new/dir/a.txt", Some("new/dir/a.txt")),
        ("../secret.txt", None),
        ("new/../../secret.txt", None),
    ] {
        let expected = resolved.map(|path| root.join(path));
        assert_eq!(folder.resolve(&root.join(path)).ok(), expected, "{path}");
    }
}
