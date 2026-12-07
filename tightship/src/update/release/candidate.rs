//! Selects the newer release and downloads its checksum-verified archive.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::update::Error;

use super::commands;
use super::manifest::{Manifest, Release, Version};

fn newer_release(
    work: &Path,
    manifest: &Manifest,
    harness: &str,
) -> Result<Option<Release>, Error> {
    let latest_url = format!(
        "{}/releases/latest/download/latest.json",
        manifest.repository
    );
    let latest = work.join("latest.json");
    commands::download(&latest_url, &latest)?;
    let text =
        fs::read_to_string(&latest).map_err(|_| Error::ReleaseInvalid(latest_url.clone()))?;
    let release = Release::parse(&text, &latest_url, harness)?;
    Ok((release.version > manifest.version).then_some(release))
}

fn download_verified(
    work: &Path,
    manifest: &Manifest,
    release: &Release,
) -> Result<PathBuf, Error> {
    let archive = work.join(&release.archive);
    commands::download(
        &format!(
            "{}/releases/download/{}/{}",
            manifest.repository, release.tag, release.archive
        ),
        &archive,
    )?;
    let actual = commands::sha256(&archive, &release.archive)?;
    if actual != release.sha256 {
        // The integrity failure is what matters; the work folder is emptied at the next check.
        let _ = fs::remove_dir_all(work);
        return Err(Error::Integrity {
            archive: release.archive.clone(),
            actual,
            tag: release.tag.clone(),
            expected: release.sha256.clone(),
        });
    }
    Ok(archive)
}

/// A release whose archive matches the published checksum.
pub(in crate::update) struct Candidate {
    version: Version,
    archive: PathBuf,
    archive_name: String,
}

impl Candidate {
    pub(in crate::update) fn version(&self) -> Version {
        self.version
    }

    /// Extracts the verified archive and validates the resulting file types.
    pub(in crate::update) fn extract(&self, staging: &Path) -> Result<(), Error> {
        commands::extract(&self.archive, staging, &self.archive_name)?;
        check_plain(staging, &self.archive_name)
    }
}

/// Downloads the newer candidate and verifies its checksum before returning it.
pub(in crate::update) fn acquire(
    work: &Path,
    manifest: &Manifest,
    harness: &str,
) -> Result<Option<Candidate>, Error> {
    let Some(release) = newer_release(work, manifest, harness)? else {
        return Ok(None);
    };
    let archive = download_verified(work, manifest, &release)?;
    Ok(Some(Candidate {
        version: release.version,
        archive,
        archive_name: release.archive,
    }))
}

/// Checks that the extracted release holds only plain files and folders.
///
/// # Errors
///
/// When it holds a symlink or another special file, or cannot be read.
fn check_plain(staging: &Path, archive: &str) -> Result<(), Error> {
    let mut folders = vec![staging.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let unreadable =
            |error: io::Error| Error::ExtractFailed(archive.to_owned(), error.to_string());
        for entry in fs::read_dir(&folder).map_err(unreadable)? {
            let path = entry.map_err(unreadable)?.path();
            let kind = fs::symlink_metadata(&path).map_err(unreadable)?.file_type();
            if kind.is_dir() {
                folders.push(path);
            } else if !kind.is_file() {
                let entry = path.strip_prefix(staging).unwrap_or(&path);
                return Err(Error::ArchiveUnsafe(
                    archive.to_owned(),
                    entry.display().to_string(),
                ));
            }
        }
    }
    Ok(())
}
