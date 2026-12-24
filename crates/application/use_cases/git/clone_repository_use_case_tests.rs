use super::*;
use cyrano_domain::ports::MockCloneRepository;
use cyrano_shared::errors::ErrorKind;

/// Clones into `/code`, and gives the new folder.
async fn run(clone: MockCloneRepository, url: &str) -> Result<String, DomainError> {
    let use_case = CloneRepositoryUseCase::new(CloneRepositoryUseCaseDeps {
        clone: Arc::new(clone),
    });
    let request = CloneRepositoryUseCaseRequest {
        url: url.into(),
        parent: "/code".into(),
    };
    Ok(use_case.execute(request).await?.path)
}

#[tokio::test]
async fn it_is_cloned_into_a_folder_named_after_it() {
    let mut clone = MockCloneRepository::default();
    clone
        .expect_execute()
        .withf(|input| (input.url, input.parent, input.folder) == ("git@host:acme/shop.git", "/code", "shop"))
        .times(1)
        .returning(|_| Ok(()));

    let path = run(clone, " git@host:acme/shop.git ").await.unwrap();

    // As paths: the separator depends on the system.
    assert_eq!(Path::new(&path), Path::new("/code/shop"));
}

#[tokio::test]
async fn what_is_not_an_address_is_never_cloned() {
    for url in ["", "--upload-pack=x", "https://host/.."] {
        let error = run(MockCloneRepository::default(), url).await.expect_err(url);

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{url:?}");
        assert!(
            error.message.contains("must be the address of a repository"),
            "{error}"
        );
    }
}

#[tokio::test]
async fn one_that_can_not_be_cloned_has_no_folder() {
    let mut clone = MockCloneRepository::default();
    clone
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("repository not found")));

    let error = run(clone, "https://host/acme/shop").await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
