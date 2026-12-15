//! Checks the repository's documentation and identifies pages affected by a diff.

mod affected;
mod check;
mod coverage;
mod export;
mod folders;
mod front_matter;
mod markdown;
mod repository;

use std::{fmt, io, path::PathBuf};

pub(crate) use affected::run as affected;
pub(crate) use check::run as check;
pub(crate) use export::{ExportArguments, run as export};

/// A documentation command could not read its repository inputs.
#[derive(Debug)]
pub(crate) enum Error {
    NoRepository,
    GitFailed(String),
    Unreadable(PathBuf, io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRepository => write!(
                formatter,
                "the working folder is in no git repository; run the command inside the project"
            ),
            Self::GitFailed(message) => write!(formatter, "git failed: {message}"),
            Self::Unreadable(path, error) => {
                write!(formatter, "cannot read {}: {error}", path.display())
            }
        }
    }
}

impl std::error::Error for Error {}
