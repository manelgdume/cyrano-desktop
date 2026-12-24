use super::*;

#[test]
fn what_goes_wrong_is_written_to_the_file_of_the_day() {
    let folder = tempfile::tempdir().unwrap();
    let subscriber = LogFiles::subscriber(folder.path()).unwrap();

    tracing::subscriber::with_default(subscriber, || {
        tracing::warn!("could not close the door");
        tracing::info!(target: "a_library", "nothing worth keeping");
    });

    let files: Vec<_> = std::fs::read_dir(folder.path()).unwrap().collect();
    assert_eq!(files.len(), 1, "{files:?}");
    let log = std::fs::read_to_string(files[0].as_ref().unwrap().path()).unwrap();
    assert!(log.contains("could not close the door"), "{log}");
    assert!(!log.contains("nothing worth keeping"), "{log}");
}
