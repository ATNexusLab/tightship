//! Stages the launcher and release before publishing them in the local store.

use std::{fs, io, path::Path};

use super::super::at;
use crate::install::Error;
use crate::system::files::remove_folder_if_present;

pub(super) fn stage_launcher(source: &Path, launcher: &Path) -> Result<(), Error> {
    let staging = launcher.with_extension("tightship.tmp");
    fs::copy(source, &staging).map_err(|error| at(&staging, error))?;
    fs::rename(staging, launcher).map_err(|error| at(launcher, error))
}

pub(super) fn stage_release(source: &Path, release: &Path) -> Result<(), Error> {
    let staging = release.with_file_name(".installing");
    remove_folder_if_present(&staging).map_err(|error| at(&staging, error))?;
    let result = copy_tree(source, &staging).and_then(|()| fs::rename(&staging, release));
    if let Err(error) = result {
        let _ = remove_folder_if_present(&staging);
        return Err(at(release, error));
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        } else {
            return Err(io::Error::other(format!(
                "unsupported entry {}",
                entry.path().display()
            )));
        }
    }
    Ok(())
}
