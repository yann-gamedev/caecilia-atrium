//! Log lokal untuk proses desktop.

use std::{error::Error, path::PathBuf};

use tracing::level_filters::LevelFilter;
use tracing_appender::{
    non_blocking::WorkerGuard,
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::{filter::Targets, layer::SubscriberExt, util::SubscriberInitExt};

pub(super) fn init() -> Result<WorkerGuard, Box<dyn Error + Send + Sync>> {
    let directory =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA tidak ada")?)
            .join("CaeciliaAtrium")
            .join("logs");
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("atrium")
        .filename_suffix("jsonl")
        .max_log_files(7)
        .build(directory)?;
    let (writer, guard) = tracing_appender::non_blocking(appender);

    let level = log_level(std::env::var("ATRIUM_LOG").ok().as_deref());
    // Dependensi luar tidak ikut tercatat ketika level log aplikasi dinaikkan.
    let filter = Targets::new()
        .with_target("atrium_", level)
        .with_target("caecilia_atrium", level);
    let subscriber = tracing_subscriber::registry().with(filter).with(
        tracing_subscriber::fmt::layer()
            .json()
            .with_writer(writer)
            .with_ansi(false),
    );
    #[cfg(debug_assertions)]
    let subscriber = subscriber.with(
        tracing_subscriber::fmt::layer()
            .json()
            .with_writer(std::io::stderr)
            .with_ansi(false),
    );

    subscriber.try_init()?;
    Ok(guard)
}

fn log_level(value: Option<&str>) -> LevelFilter {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse().ok())
        .unwrap_or(LevelFilter::INFO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_level_defaults_to_info_when_missing_or_invalid() {
        assert_eq!(log_level(None), LevelFilter::INFO);
        assert_eq!(log_level(Some("")), LevelFilter::INFO);
        assert_eq!(log_level(Some("invalid")), LevelFilter::INFO);
    }

    #[test]
    fn log_level_accepts_an_override() {
        assert_eq!(log_level(Some("DEBUG")), LevelFilter::DEBUG);
        assert_eq!(log_level(Some("off")), LevelFilter::OFF);
    }
}
