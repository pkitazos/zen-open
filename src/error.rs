use std::{io, path::PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unknown profile '{name}'. Available: {}", available.join(", "))]
    UnknownProfile {
        name: String,
        available: Vec<String>,
    },

    #[error("no profile given. Usage: zen-open <profile> [URL...] or zen-open list")]
    NoProfile,

    #[error("Zen not found at {0}")]
    ZenNotFound(PathBuf),

    #[error("invalid ZEN_CMD: {0}")]
    InvalidZenCmd(String),

    #[error("profiles.ini not found at {0}")]
    IniNotFound(PathBuf),

    #[error("malformed profiles.ini: {0}")]
    MalformedIni(String),

    #[error("profile '{0}' is running but focus or URL handover failed")]
    HandoverFailed(String),

    #[error("failed to launch Zen: {0}")]
    LaunchFailed(String),

    #[error("could not determine the user data directory")]
    NoDataDir,

    #[error(transparent)]
    Io(#[from] io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

impl Error {
    pub fn exit_code(&self) -> u8 {
        match self {
            Error::UnknownProfile { .. } | Error::NoProfile | Error::InvalidZenCmd(_) => 2,
            Error::ZenNotFound(_) | Error::IniNotFound(_) => 3,
            Error::HandoverFailed(_) => 4,
            Error::MalformedIni(_)
            | Error::Io(_)
            | Error::Json(_)
            | Error::NoDataDir
            | Error::LaunchFailed(_) => 1,
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
