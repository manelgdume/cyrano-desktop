use std::fmt::Display;
use std::panic::Location;

/// For a step whose failure must not stop the rest, such as cleaning up: instead of being lost,
/// the error goes to the log.
pub trait OrLog {
    /// `action` completes "could not …": `delete the checkpoints of a session`.
    fn or_log(self, action: &str);
}

impl<T, E: Display> OrLog for Result<T, E> {
    #[track_caller]
    fn or_log(self, action: &str) {
        if let Err(error) = self {
            tracing::warn!(at = %Location::caller(), "could not {action}: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Written(Arc<Mutex<Vec<u8>>>);

    impl Write for Written {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn log_of(result: Result<(), &str>) -> String {
        let written = Written::default();
        let writer = written.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, || result.or_log("close the door"));
        let bytes = written.0.lock().unwrap().clone();
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn a_failure_is_logged_with_the_place_it_comes_from() {
        let log = log_of(Err("it is stuck"));

        assert!(log.contains("could not close the door: it is stuck"), "{log}");
        assert!(log.contains("or_log.rs"), "{log}");
    }

    #[test]
    fn a_success_is_not_logged() {
        assert_eq!(log_of(Ok(())), "");
    }
}
