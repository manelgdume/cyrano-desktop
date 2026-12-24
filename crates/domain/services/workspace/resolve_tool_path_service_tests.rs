use super::*;

fn run(path: &str) -> Result<ResolveToolPathServiceResponse, String> {
    ResolveToolPathService::new().execute(ResolveToolPathServiceRequest {
        root: "/code/api",
        path,
    })
}

#[test]
fn it_gives_the_absolute_and_the_relative_path() {
    let resolved = run("src/main.rs").unwrap();

    assert_eq!(resolved.absolute, "/code/api/src/main.rs");
    assert_eq!(resolved.relative, "src/main.rs");
}

#[test]
fn a_path_outside_the_workspace_is_refused() {
    let error = run("../secrets").err().unwrap();

    assert!(error.contains("`../secrets` is outside the workspace"), "{error}");
}
