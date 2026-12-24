use super::*;
use tempfile::TempDir;
use uuid::Uuid;

const SKILL: PluginId = PluginId(Uuid::from_u128(1));

fn adapter() -> (TempDir, FsSkillFilesAdapter) {
    let folder = tempfile::tempdir().unwrap();
    let deps = FsSkillFilesAdapterDeps {
        folder: folder.path().join("skills"),
    };
    (folder, FsSkillFilesAdapter::new(deps))
}

fn file(path: &str, bytes: &[u8]) -> SkillFile {
    SkillFile {
        path: path.into(),
        bytes: bytes.into(),
    }
}

async fn save(adapter: &FsSkillFilesAdapter, files: &[SkillFile]) {
    SaveSkillFiles::execute(adapter, SKILL, files).await.unwrap();
}

async fn read(adapter: &FsSkillFilesAdapter, path: &str) -> PluginResult<String> {
    ReadSkillFile::execute(adapter, SKILL, path).await
}

#[tokio::test]
async fn what_is_saved_takes_the_place_of_what_was_there() {
    let (_folder, adapter) = adapter();
    save(&adapter, &[file("a.md", b"One"), file("old.md", b"Old")]).await;

    save(&adapter, &[file("a.md", b"Two"), file("docs/b.md", b"B")]).await;

    assert_eq!(read(&adapter, "a.md").await, Ok("Two".into()));
    assert_eq!(read(&adapter, "docs/b.md").await, Ok("B".into()));
    assert!(read(&adapter, "old.md").await.is_err());
}

#[tokio::test]
async fn the_folder_is_the_one_its_commands_run_in() {
    let (_folder, adapter) = adapter();

    save(&adapter, &[file("run.py", b"print()")]).await;

    let folder = LocateSkillFiles::execute(&adapter, SKILL);
    assert_eq!(std::fs::read(format!("{folder}/run.py")).unwrap(), b"print()");
    assert!(!folder.contains('\\'), "{folder}");
}

#[tokio::test]
async fn a_file_that_is_not_text_is_refused() {
    let (_folder, adapter) = adapter();
    save(&adapter, &[file("logo.png", &[0x89, 0xff])]).await;

    let error = read(&adapter, "logo.png").await.unwrap_err();

    assert_eq!(error.to_string(), "logo.png is not a text file");
}

#[tokio::test]
async fn the_files_are_deleted_and_a_skill_can_have_none() {
    let (folder, adapter) = adapter();
    save(&adapter, &[file("a.md", b"One")]).await;

    for _ in 0..2 {
        let deleted = DeleteSkillFiles::execute(&adapter, SKILL).await;

        assert_eq!(deleted, Ok(()));
    }
    save(&adapter, &[]).await;

    let left = std::fs::read_dir(folder.path().join("skills")).unwrap().count();
    assert_eq!(left, 0);
}
