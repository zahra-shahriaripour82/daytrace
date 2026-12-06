//! The single error type for the whole app, with user-friendly messages.

use std::path::PathBuf;
use thiserror::Error;

/// Everything that can go wrong in daytrace. Each message is shown to the user as-is.
#[derive(Debug, Error)]
pub enum DaytraceError {
    #[error("Couldn't find a data directory. Set DAYTRACE_DATA_DIR to choose one.")]
    NoDataDir,

    #[error("Couldn't read {}: {source}", .path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("{} isn't valid daytrace data ({source}). It was left untouched.", .path.display())]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },

    #[error("Couldn't save {}: {source}", .path.display())]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
}
