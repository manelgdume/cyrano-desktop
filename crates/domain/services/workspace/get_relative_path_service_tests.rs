use super::*;

fn relative(root: &str, path: &str) -> String {
    let service = GetRelativePathService::new();
    service.execute(GetRelativePathServiceRequest { root, path }).path
}

#[test]
fn a_path_inside_the_root_starts_after_it() {
    for (root, path, expected) in [
        ("/code/api", "/code/api/src/x.rs", "src/x.rs"),
        ("/code/api", "src/./x.rs", "src/x.rs"),
        ("c:/code/api", r"C:\code\api\src\x.rs", "src/x.rs"),
        ("/code/api", "/code/api", "."),
    ] {
        let relative = relative(root, path);

        assert_eq!(relative, expected, "{path}");
    }
}

#[test]
fn a_path_outside_the_root_stays_as_given() {
    let relative = relative("c:/code/api", r"D:\other\x.rs");

    assert_eq!(relative, "D:/other/x.rs");
}
