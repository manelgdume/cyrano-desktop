use std::error::Error;
use std::path::Path;
use tracing::level_filters::LevelFilter;
use tracing::Subscriber;
use tracing_appender::rolling::{InitError, RollingFileAppender, Rotation};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{fmt, registry};

/// The log of the app: a file per day in its log folder, for the last days. Nothing is sent
/// anywhere. In development it is also written to the terminal.
pub struct LogFiles;

impl LogFiles {
    const DAYS_KEPT: usize = 7;

    pub fn start(folder: &Path) -> Result<(), Box<dyn Error>> {
        Self::subscriber(folder)?.try_init()?;
        Self::log_panics();
        tracing::info!(
            "Cyrano {} started on {}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS
        );
        Ok(())
    }

    fn subscriber(folder: &Path) -> Result<impl Subscriber + Send + Sync + use<>, InitError> {
        let files = RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_prefix("cyrano")
            .filename_suffix("log")
            .max_log_files(Self::DAYS_KEPT)
            .build(folder)?;
        // Of the libraries, only what goes wrong.
        let levels = Targets::new()
            .with_default(LevelFilter::WARN)
            .with_target("cyrano", LevelFilter::INFO);
        Ok(registry()
            .with(levels)
            .with(fmt::layer().with_ansi(false).with_writer(files))
            .with(cfg!(debug_assertions).then(fmt::layer)))
    }

    /// A released app has no terminal where a panic would be read.
    fn log_panics() {
        let show = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            tracing::error!("{panic}");
            show(panic);
        }));
    }
}

#[cfg(test)]
#[path = "log_files_tests.rs"]
mod tests;
