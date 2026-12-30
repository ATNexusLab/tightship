//! Prepares verified releases and records which candidate can activate next.

use super::super::{
    at,
    configuration::read_json,
    metadata::required_text,
    store::{active_release, platform_binary, release_root},
};
use super::{Lifecycle, installation, lock};
use crate::{
    install::Error,
    system::files::remove_folder_if_present,
    update::{self, Manifest, Version, state},
};
use std::{fs, path::Path};

/// Downloads a release and makes it available for activation by a later session.
///
/// # Errors
///
/// When the release, installation, or state cannot be verified or written.
pub(crate) fn prepare_update(data: &Path) -> Result<(), Error> {
    let Some(_update) = state::lock_existing(data)? else {
        return Ok(());
    };
    let (current, install, manifest) = {
        let _lifecycle = lock(data)?;
        let (current, release) = active_release(data)?;
        let install = installation(data, &release)?;
        let manifest = Manifest::read(&release.join(&install.manifest))?;
        let mut checked = state::read(data);
        checked.checked_at = Some(jiff::Timestamp::now());
        checked.error = None;
        state::write(data, &checked)?;
        (current, install, manifest)
    };
    let release = release_root(data, &current)?;
    let metadata = read_json(&release.join("local-install.json"))?;
    let harness = required_text(&metadata, "harness")?;
    let scratch = data.join("update");
    fs::create_dir_all(&scratch).map_err(|error| at(&scratch, error))?;
    let work = tempfile::tempdir_in(&scratch).map_err(|error| at(&scratch, error))?;
    let candidate = update::stage_local(work.path(), &manifest, harness);
    let _lifecycle = lock(data)?;
    let outcome = candidate.map_err(Error::from).and_then(|candidate| {
        let Some((version, candidate)) = candidate else {
            return Ok(None);
        };
        let staged = Manifest::read(&candidate.join(&install.manifest))?;
        if staged.version != version
            || staged.name != manifest.name
            || staged.repository != manifest.repository
        {
            return Err(at(
                &candidate,
                "release manifest differs from the verified release description",
            ));
        }
        let binary = candidate.join(platform_binary()?);
        if !binary.is_file() {
            return Err(at(
                &binary,
                "the verified release has no session handler for this platform",
            ));
        }
        let options = crate::options::load()?;
        if !options.auto_update {
            return Ok(None);
        }
        let mut record = Lifecycle::read(data)?;
        let (active, _) = active_release(data)?;
        if Version::parse(&active).is_some_and(|active| version <= active) {
            return Ok(None);
        }
        let version_text = version.to_string();
        let destination = release_root(data, &version_text)?;
        if record.pending.as_deref() != Some(&version_text) || !destination.is_dir() {
            if let Some(vault) = options.vault_folder
                && let Ok(vault) = fs::canonicalize(vault)
                && fs::canonicalize(&destination)
                    .is_ok_and(|destination| vault.starts_with(destination))
            {
                return Err(at(
                    &destination,
                    "move the vault outside the release directory before updating",
                ));
            }
            remove_folder_if_present(&destination).map_err(|error| at(&destination, error))?;
            fs::rename(&candidate, &destination).map_err(|error| at(&destination, error))?;
        }
        record.pending = Some(version_text);
        record.write(data)?;
        Ok(Some(version))
    });
    let mut checked = state::read(data);
    checked.error = outcome.as_ref().err().map(ToString::to_string);
    if let Err(Error::Update(error)) = &outcome
        && let Some(notice) = state::Notice::refusal(error, &manifest)
    {
        checked.notice = Some(notice);
    }
    state::write(data, &checked)?;
    if let Some(version) = outcome? {
        println!(
            "Prepared tightship {version}. It will activate when the previous release is free."
        );
    }
    Ok(())
}
