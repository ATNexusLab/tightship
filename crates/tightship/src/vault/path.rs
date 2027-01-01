//! Resolves and validates the configured memory vault folder.

use std::fs;
use std::io;
use std::path::PathBuf;

use crate::options::Options;
use crate::vault::Error;

/// The vault folder the options set.
///
/// # Errors
///
/// When the options are invalid or `folder_from` fails.
pub(crate) fn folder() -> Result<PathBuf, Error> {
    folder_from(&crate::options::load()?)
}

/// The vault folder of the options, checked to be an absolute path to an existing folder.
///
/// # Errors
///
/// When no folder is set, it is relative, it is missing or not a folder, or it cannot be read.
pub(crate) fn folder_from(options: &Options) -> Result<PathBuf, Error> {
    let folder = options.vault_folder.clone().ok_or(Error::NotSet)?;
    if !folder.is_absolute() {
        return Err(Error::NotAbsolute(folder));
    }
    match fs::metadata(&folder) {
        Ok(metadata) if metadata.is_dir() => Ok(folder),
        Ok(_) => Err(Error::Missing(folder)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(Error::Missing(folder)),
        Err(error) => Err(Error::Unreadable(folder, error)),
    }
}

/// Prints the vault folder.
///
/// # Errors
///
/// When the vault folder is not set up.
pub(crate) fn run() -> Result<(), Error> {
    println!("{}", folder()?.display());
    Ok(())
}
