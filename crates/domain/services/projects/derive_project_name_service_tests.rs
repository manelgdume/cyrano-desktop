use super::*;

#[test]
fn it_is_the_last_folder_or_else_the_whole_path() {
    for (path, expected) in [
        ("/home/u/code/cyrano-api", "cyrano-api"),
        (r"C:\code\infra\", "infra"),
        (r"C:\", r"C:\"),
        (" / ", "/"),
    ] {
        let name = DeriveProjectNameService::new()
            .execute(DeriveProjectNameServiceRequest { path })
            .name;

        assert_eq!(name, expected, "{path}");
    }
}
