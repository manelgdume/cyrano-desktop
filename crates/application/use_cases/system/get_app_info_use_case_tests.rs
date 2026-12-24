use super::*;

#[test]
fn it_says_which_build_is_running() {
    let use_case = GetAppInfoUseCase::new(GetAppInfoUseCaseDeps {
        version: "0.1.0".into(),
    });

    let info = use_case.execute();

    let expected = GetAppInfoUseCaseResponse {
        name: "Cyrano".into(),
        version: "0.1.0".into(),
        license: "MIT".into(),
    };
    assert_eq!(info, Ok(expected));
}
