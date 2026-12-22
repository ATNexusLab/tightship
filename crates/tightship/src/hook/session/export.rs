//! The export hook: hands the vault folder to the harness's shell when memory is on.

use std::{fs::OpenOptions, io::Write, path::Path};

use crate::hook::Error;
use crate::system::env::optional_variable;
use crate::vault;

/// Writes `TIGHTSHIP_VAULT` to the harness's environment file; a vault not set up yet is skipped.
///
/// # Errors
///
/// When the options are invalid, the vault folder cannot be read, or the file cannot be written.
pub(crate) fn run() -> Result<(), Error> {
    let options = crate::options::load()?;
    if !options.memory {
        return Ok(());
    }
    match vault::folder_from(&options) {
        Ok(folder) => export_vault(&folder),
        Err(
            crate::vault::Error::NotSet
            | crate::vault::Error::NotAbsolute(_)
            | crate::vault::Error::Missing(_),
        ) => Ok(()),
        Err(failure) => Err(failure.into()),
    }
}

pub(super) fn export_vault(folder: &Path) -> Result<(), Error> {
    let Some(file) = optional_variable("TIGHTSHIP_ENV_FILE") else {
        return Ok(());
    };
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut opened| writeln!(opened, "export TIGHTSHIP_VAULT={}", quoted(folder)))
        .map_err(|error| Error::EnvUnwritable(file, error))
}

fn quoted(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}
