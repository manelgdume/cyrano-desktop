use super::*;
use crate::services::MockCheckSkillNameService;
use cyrano_domain::entities::SkillFile;
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::{
    MockCurrentTime, MockDeleteSkillFiles, MockEmitEvent, MockGenerateId, MockReadSkillPackages,
    MockSaveSkillFiles,
};
use cyrano_domain::repositories::MockPluginRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const NEW: PluginId = PluginId(Uuid::from_u128(1));
const OLD: PluginId = PluginId(Uuid::from_u128(2));

#[derive(Default)]
struct Mocks {
    packages: MockReadSkillPackages,
    check_name: MockCheckSkillNameService,
    save_files: MockSaveSkillFiles,
    delete_files: MockDeleteSkillFiles,
    plugins: MockPluginRepository,
    events: MockEmitEvent,
}

impl Mocks {
    /// The source has the `pdf` skill, and these plugins are installed.
    fn with_installed(installed: Vec<Plugin>) -> Self {
        let mut mocks = Self::default();
        mocks
            .packages
            .expect_execute()
            .with(eq(SkillSource::parse("acme/skills").unwrap()))
            .times(1)
            .returning(|_| Ok(vec![package()]));
        mocks.plugins.expect_list().return_once(|| Ok(installed));
        mocks
    }

    /// Its name is free, its files are kept and it is announced in the end.
    fn expect_files_saved(&mut self, id: PluginId) {
        self.check_name
            .expect_execute()
            .withf(move |request| (request.name, request.id) == ("pdf", id))
            .times(1)
            .returning(|_| Ok(()));
        self.save_files
            .expect_execute()
            .withf(move |saved, files| *saved == id && files == package().files)
            .times(1)
            .returning(|_, _| Ok(()));
        self.events
            .expect_execute()
            .with(eq(DomainEvent::PluginsUpdated))
            .times(1)
            .return_const(());
    }

    async fn install(self, path: &str) -> Result<(), DomainError> {
        let mut ids = MockGenerateId::default();
        ids.expect_execute().return_const(NEW.0);
        let mut clock = MockCurrentTime::default();
        clock.expect_execute().return_const(now());
        let use_case = InstallSkillsUseCase::new(InstallSkillsUseCaseDeps {
            packages: Arc::new(self.packages),
            check_name: Arc::new(self.check_name),
            save_files: Arc::new(self.save_files),
            delete_files: Arc::new(self.delete_files),
            plugins: Arc::new(self.plugins),
            events: Arc::new(self.events),
            ids: Arc::new(ids),
            clock: Arc::new(clock),
        });
        let request = InstallSkillsUseCaseRequest {
            source: "acme/skills".into(),
            paths: vec![path.into()],
        };
        use_case.execute(request).await
    }
}

fn now() -> OffsetDateTime {
    OffsetDateTime::UNIX_EPOCH + Duration::days(1)
}

fn package() -> SkillPackage {
    SkillPackage {
        path: "skills/pdf".into(),
        name: "pdf".into(),
        description: "For PDFs".into(),
        content: "Run it.".into(),
        files: vec![SkillFile {
            path: "run.py".into(),
            bytes: vec![1],
        }],
    }
}

/// The plugin of [`package`].
fn installed(id: PluginId, applies: SkillUse, created_at: OffsetDateTime) -> Plugin {
    let spec = PluginSpec::Skill {
        content: "Run it.".into(),
        applies,
        files: vec!["run.py".into()],
    };
    let source = Some("https://github.com/acme/skills#skills/pdf".into());
    Plugin::new(id, "pdf", "For PDFs", spec, source, created_at).unwrap()
}

#[tokio::test]
async fn a_skill_is_installed_with_its_files_for_when_it_is_relevant() {
    let mut mocks = Mocks::with_installed(vec![]);
    mocks.expect_files_saved(NEW);
    mocks
        .plugins
        .expect_save()
        .with(eq(installed(NEW, SkillUse::WhenRelevant, now())))
        .times(1)
        .returning(|_| Ok(()));

    let result = mocks.install("skills/pdf").await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn one_that_is_installed_already_is_updated_and_stays_as_the_user_left_it() {
    let current = Plugin {
        enabled: false,
        ..installed(OLD, SkillUse::Always, OffsetDateTime::UNIX_EPOCH)
    };
    let outdated = Plugin {
        name: "old name".into(),
        ..current.clone()
    };
    let mut mocks = Mocks::with_installed(vec![outdated]);
    mocks.expect_files_saved(OLD);
    mocks
        .plugins
        .expect_save()
        .with(eq(current))
        .times(1)
        .returning(|_| Ok(()));

    let result = mocks.install("skills/pdf").await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn nothing_is_installed_when_a_skill_is_not_there_or_its_name_is_taken() {
    let missing = Mocks::with_installed(vec![]).install("skills/word").await;
    let mut mocks = Mocks::with_installed(vec![]);
    mocks
        .check_name
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::InvalidInput, "taken")));
    let taken = mocks.install("skills/pdf").await;

    assert_eq!(missing.unwrap_err().kind, ErrorKind::NotFound);
    assert_eq!(taken.unwrap_err().message, "taken");
}

#[tokio::test]
async fn a_new_skill_that_is_not_saved_leaves_no_files() {
    for (id, before, deletions) in [
        (NEW, vec![], 1),
        (OLD, vec![installed(OLD, SkillUse::Always, now())], 0),
    ] {
        let mut mocks = Mocks::with_installed(before);
        mocks.expect_files_saved(id);
        mocks
            .plugins
            .expect_save()
            .times(1)
            .returning(|_| Err(StorageError::unavailable("disk full")));
        mocks
            .delete_files
            .expect_execute()
            .with(eq(id))
            .times(deletions)
            .returning(|_| Ok(()));

        let error = mocks.install("skills/pdf").await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::Unavailable, "{id}");
    }
}
