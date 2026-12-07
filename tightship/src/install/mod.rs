//! Manages the local installation and its versioned releases.

mod configuration;
mod lifecycle;
mod metadata;
mod provider;
mod removal;
mod setup;
mod store;

use std::path::Path;

pub(crate) use lifecycle::{context, dispatch, prepare_update, session};
pub(crate) use removal::{clean, uninstall};
pub(crate) use setup::{Arguments, run};

fn at(path: &Path, detail: impl std::fmt::Display) -> Error {
    problem(format!("{}: {detail}", path.display()))
}

fn problem(detail: impl Into<String>) -> Error {
    Error::LocalInstall(detail.into())
}

/// A failure reported by the install module.
#[derive(Debug)]
pub(crate) enum Error {
    LocalInstall(String),
    Options(crate::options::Error),
    Vault(crate::vault::Error),
    Hook(crate::hook::Error),
    Update(crate::update::Error),
    Environment(crate::system::env::MissingVariable),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LocalInstall(problem) => {
                write!(formatter, "local plugin installation: {problem}")
            }
            Self::Options(error) => error.fmt(formatter),
            Self::Vault(error) => error.fmt(formatter),
            Self::Hook(error) => error.fmt(formatter),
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

impl From<crate::hook::Error> for Error {
    fn from(error: crate::hook::Error) -> Self {
        Self::Hook(error)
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
