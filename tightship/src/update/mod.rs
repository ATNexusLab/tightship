//! `tightship update`: checks GitHub Releases for a newer plugin, verifies it, and swaps it in.

mod background;
mod in_place;
mod release;

pub(crate) use background::{check_when_due, spawn as spawn_update};
pub(crate) use release::{Manifest, Version};
pub(crate) mod state;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;

use crate::system::files::remove_folder_if_present;
use release::acquire;
use state::Notice;

/// Installs a newer release when there is one, recording the check and a notice for the next session.
///
/// # Errors
///
/// When the manifest is invalid, or a download, the checksum, the extraction, or the swap fails.
pub(crate) fn run(data: &Path, root: &Path) -> Result<(), Error> {
    let manifest_path = crate::system::env::variable("TIGHTSHIP_MANIFEST")?;
    let harness = crate::system::env::variable("TIGHTSHIP_HARNESS")?;
    let Some(_lock) = state::lock(data)? else {
        println!("Another tightship update is running.");
        return Ok(());
    };
    let mut checked = state::read(data);
    checked.checked_at = Some(Timestamp::now());
    let manifest = Manifest::read(&manifest_path);
    checked.error = manifest.as_ref().err().map(ToString::to_string);
    state::write(data, &checked)?;
    let manifest = manifest?;
    let outcome = check(data, root, &manifest, &harness.to_string_lossy());
    let mut ended = state::read(data);
    ended.error = outcome.as_ref().err().map(ToString::to_string);
    let notice = match &outcome {
        Ok(Some(version)) => Some(Notice::updated(*version, ended.notice.as_ref(), &manifest)),
        Err(error) => Notice::refusal(error, &manifest),
        Ok(None) => None,
    };
    if let Some(notice) = notice {
        ended.notice = Some(notice);
    }
    state::write(data, &ended)?;
    match outcome? {
        Some(version) => println!(
            "Updated tightship from {} to {version}. The next session loads it.",
            manifest.version
        ),
        None => println!("tightship {} is the latest release.", manifest.version),
    }
    Ok(())
}

/// Downloads and extracts a verified candidate to a private work directory.
///
/// # Errors
///
/// When release metadata, the download, integrity checks, or extraction fails.
pub(crate) fn stage_local(
    work: &Path,
    manifest: &Manifest,
    harness: &str,
) -> Result<Option<(Version, PathBuf)>, Error> {
    let Some(candidate) = acquire(work, manifest, harness)? else {
        return Ok(None);
    };
    let staging = work.join("candidate");
    candidate.extract(&staging)?;
    Ok(Some((candidate.version(), staging)))
}

fn check(
    data: &Path,
    root: &Path,
    manifest: &Manifest,
    harness: &str,
) -> Result<Option<Version>, Error> {
    let work = data.join("update");
    let unwritable = |error| Error::StateUnwritable(work.clone(), error);
    remove_folder_if_present(&work).map_err(unwritable)?;
    fs::create_dir_all(&work).map_err(unwritable)?;
    let Some(candidate) = acquire(&work, manifest, harness)? else {
        // The work folder is scratch, emptied again at the start of the next check.
        let _ = fs::remove_dir_all(&work);
        return Ok(None);
    };
    let staging = root.join(in_place::STAGING);
    remove_folder_if_present(&staging)
        .map_err(|error| Error::ApplyFailed(staging.clone(), error))?;
    let applied = in_place::install(root, &staging, &candidate);
    // The work folder is scratch, emptied again at the start of the next check.
    let _ = fs::remove_dir_all(&work);
    applied?;
    Ok(Some(candidate.version()))
}

/// A failure reported by the update module.
#[derive(Debug)]
pub(crate) enum Error {
    ManifestInvalid(PathBuf),
    ToolMissing(&'static str),
    DownloadFailed(String, String),
    ReleaseInvalid(String),
    NoArchive {
        tag: String,
        harness: String,
    },
    ChecksumFailed(String, String),
    Integrity {
        archive: String,
        actual: String,
        tag: String,
        expected: String,
    },
    ExtractFailed(String, String),
    ArchiveUnsafe(String, String),
    ApplyFailed(PathBuf, io::Error),
    StateUnwritable(PathBuf, io::Error),
    StartFailed(io::Error),
    Options(crate::options::Error),
    Environment(crate::system::env::MissingVariable),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ManifestInvalid(path) => write!(
                formatter,
                "{} is not a plugin manifest with a name, a version, and a repository",
                path.display()
            ),
            Self::ToolMissing(tool) => {
                write!(formatter, "{tool} is not on PATH, and the update needs it")
            }
            Self::DownloadFailed(url, message) => {
                write!(formatter, "cannot download {url}: {message}")
            }
            Self::ReleaseInvalid(url) => write!(
                formatter,
                "{url} is not a release description tightship can read"
            ),
            Self::NoArchive { tag, harness } => {
                write!(formatter, "the release {tag} has no archive for {harness}")
            }
            Self::ChecksumFailed(archive, message) => {
                write!(
                    formatter,
                    "cannot compute the sha256 of {archive}: {message}"
                )
            }
            Self::Integrity {
                archive,
                actual,
                tag,
                expected,
            } => write!(
                formatter,
                "{archive} has sha256 {actual}, and the release {tag} published {expected}; nothing changed"
            ),
            Self::ExtractFailed(archive, message) => {
                write!(formatter, "cannot extract {archive}: {message}")
            }
            Self::ArchiveUnsafe(archive, entry) => write!(
                formatter,
                "{archive} holds {entry}, which is not a plain file; nothing changed"
            ),
            Self::ApplyFailed(path, error) => write!(
                formatter,
                "cannot replace {}: {error}; every file was put back",
                path.display()
            ),
            Self::StateUnwritable(path, error) => {
                write!(formatter, "cannot write {}: {error}", path.display())
            }
            Self::StartFailed(error) => {
                write!(formatter, "cannot start the update: {error}")
            }
            Self::Options(error) => error.fmt(formatter),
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

impl From<crate::system::env::MissingVariable> for Error {
    fn from(error: crate::system::env::MissingVariable) -> Self {
        Self::Environment(error)
    }
}
