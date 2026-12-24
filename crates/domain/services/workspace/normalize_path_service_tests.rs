use super::*;

#[test]
fn a_windows_path_is_compared_in_lower_case_and_shown_as_written() {
    let normalized = NormalizePathService::new().execute(NormalizePathServiceRequest {
        path: r"C:\Code\Api\",
    });

    assert_eq!(normalized.path, "c:/code/api");
    assert_eq!(normalized.display, "C:/Code/Api");
}

#[test]
fn a_unix_path_keeps_its_case() {
    let normalized = NormalizePathService::new().execute(NormalizePathServiceRequest { path: " /Home/x/ " });

    assert_eq!(normalized.path, "/Home/x");
    assert_eq!(normalized.display, "/Home/x");
}
