//! Selects the newer release and downloads its checksum-verified archive.

use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::failure::Failure;

use super::commands;
use super::release::{Manifest, Release};

pub(super) fn newer_release(
    work: &Path,
    manifest: &Manifest,
    harness: &str,
) -> Result<Option<Release>, Failure> {
    let latest_url = format!(
        "{}/releases/latest/download/latest.json",
        manifest.repository
    );
    let latest = work.join("latest.json");
    commands::download(&latest_url, &latest)?;
    let text = fs::read_to_string(&latest)
        .map_err(|_| Failure::UpdateReleaseInvalid(latest_url.clone()))?;
    let release = Release::parse(&text, &latest_url, harness)?;
    Ok((release.version > manifest.version).then_some(release))
}

pub(super) fn download_verified(
    work: &Path,
    manifest: &Manifest,
    release: &Release,
) -> Result<PathBuf, Failure> {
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
        return Err(Failure::UpdateIntegrity {
            archive: release.archive.clone(),
            actual,
            tag: release.tag.clone(),
            expected: release.sha256.clone(),
        });
    }
    Ok(archive)
}
