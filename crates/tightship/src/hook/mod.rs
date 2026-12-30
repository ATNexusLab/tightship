//! Adapts incoming harness events and emits responses in the harness's format.

mod integrations;
mod output;
mod session;
mod update;

pub(crate) use integrations::{marketplace_auto_update, settings, status_line};
pub(crate) use output::emit;
pub(crate) use session::{
    Event, Kind, checkpoint, contract_part, export, map, session_context, start,
};
pub(crate) use update::run as update;

use std::io;
use std::path::PathBuf;

/// A failure reported by the hook module.
#[derive(Debug)]
pub(crate) enum Error {
    EnvUnwritable(PathBuf, io::Error),
    InputNoProject(String),
    SessionInputInvalid(String),
    OutputUnreadable(PathBuf, io::Error),
    OutputInvalid(PathBuf),
    ContractPartNameInvalid(String),
    ContractPartMissing(PathBuf),
    ContractPartUnreadable(PathBuf, io::Error),
    ContractIndexInvalid(PathBuf, serde_json::Error),
    SettingsUnreadable(PathBuf, io::Error),
    SettingsInvalid(PathBuf),
    SettingsUnwritable(PathBuf, io::Error),
    StatusRecordInvalid(PathBuf),
    StatusRecordUnwritable(PathBuf, io::Error),
    #[cfg(windows)]
    StatusLinePathUnreadable(PathBuf),
    Options(crate::options::Error),
    Vault(crate::vault::Error),
    Update(crate::update::Error),
    Environment(crate::system::env::MissingVariable),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EnvUnwritable(file, error) => write!(
                formatter,
                "cannot write the session's environment file {}: {error}",
                file.display()
            ),
            Self::InputNoProject(pointer) => write!(
                formatter,
                "the hook's input on stdin names no project folder at {pointer}"
            ),
            Self::SessionInputInvalid(detail) => {
                write!(formatter, "invalid session hook input: {detail}")
            }
            Self::OutputUnreadable(path, error) => {
                write!(formatter, "cannot read {}: {error}", path.display())
            }
            Self::OutputInvalid(path) => write!(
                formatter,
                "{} is not JSON with a \"{{text}}\" slot for the hook's output",
                path.display()
            ),
            Self::ContractPartNameInvalid(name) => {
                write!(formatter, "contract part name {:?} is invalid", name)
            }
            Self::ContractPartMissing(path) => {
                write!(formatter, "contract part {} is missing", path.display())
            }
            Self::ContractPartUnreadable(path, error) => write!(
                formatter,
                "cannot read contract part {}: {error}",
                path.display()
            ),
            Self::ContractIndexInvalid(path, error) => {
                write!(
                    formatter,
                    "cannot read the contract index in {}: {error}",
                    path.display()
                )
            }
            Self::SettingsUnreadable(path, error) => write!(
                formatter,
                "cannot read the settings file {}: {error}",
                path.display()
            ),
            Self::SettingsInvalid(path) => write!(
                formatter,
                "the settings file {} is not a JSON object; nothing changed",
                path.display()
            ),
            Self::SettingsUnwritable(path, error) => write!(
                formatter,
                "cannot write the settings file {}: {error}; nothing changed",
                path.display()
            ),
            Self::StatusRecordInvalid(path) => write!(
                formatter,
                "the status line record {} is damaged; delete it and start a new session",
                path.display()
            ),
            Self::StatusRecordUnwritable(path, error) => write!(
                formatter,
                "cannot write the status line record {}: {error}",
                path.display()
            ),
            #[cfg(windows)]
            Self::StatusLinePathUnreadable(path) => write!(
                formatter,
                "the status line cannot run {}: cmd reads a space or one of & ^ ( ) % ! ; = , in its path, and no 8.3 short name avoids it; move the plugin to a folder without them",
                path.display()
            ),
            Self::Options(error) => error.fmt(formatter),
            Self::Vault(error) => error.fmt(formatter),
            Self::Update(error) => error.fmt(formatter),
            Self::Environment(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for Error {}

impl From<crate::options::Error> for Error {
    fn from(error: crate::options::Error) -> Self {
        Self::Options(error)
    }
}

impl From<crate::vault::Error> for Error {
    fn from(error: crate::vault::Error) -> Self {
        Self::Vault(error)
    }
}

impl From<crate::update::Error> for Error {
    fn from(error: crate::update::Error) -> Self {
        Self::Update(error)
    }
}

impl From<crate::system::env::MissingVariable> for Error {
    fn from(error: crate::system::env::MissingVariable) -> Self {
        Self::Environment(error)
    }
}
