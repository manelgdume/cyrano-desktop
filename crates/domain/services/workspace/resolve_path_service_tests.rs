use super::*;

fn resolve(root: &str, path: &str) -> Result<String, WorkspaceError> {
    ResolvePathService::new()
        .execute(ResolvePathServiceRequest { root, path })
        .map(|response| response.path)
}

#[test]
fn a_relative_path_starts_at_the_root() {
    for (root, path, expected) in [
        ("c:/code/api", "src/./main.rs", "c:/code/api/src/main.rs"),
        ("/code/api", "a/../b.rs", "/code/api/b.rs"),
        ("/code/api", ".", "/code/api"),
        ("/", "a/b.rs", "/a/b.rs"),
        ("/", ".", "/"),
    ] {
        let resolved = resolve(root, path);

        assert_eq!(resolved.as_deref(), Ok(expected), "{path}");
    }
}

#[test]
fn a_path_that_leaves_the_root_is_refused() {
    for (root, path) in [
        ("/code/api", "../secrets"),
        ("/code/api", "../../../secrets"),
        ("/code/api", "/etc/passwd"),
        ("/code/api", "/code/api-other/x"),
        ("c:/code/api", "d:/x"),
    ] {
        let resolved = resolve(root, path);

        assert_eq!(
            resolved,
            Err(WorkspaceError::InvalidValue {
                field: "path",
                reason: format!("`{path}` is outside the workspace"),
            }),
            "{path}"
        );
    }
}

#[test]
fn an_absolute_path_inside_the_root_is_taken_and_case_only_matters_outside_windows() {
    let on_windows = resolve("c:/Code/api", r"C:\code\API\src\x.rs");
    let on_unix = resolve("/Code/api", "/code/api/src/x.rs");

    assert_eq!(on_windows.as_deref(), Ok("c:/Code/api/src/x.rs"));
    assert!(matches!(
        on_unix,
        Err(WorkspaceError::InvalidValue { field: "path", .. })
    ));
}
