//! The memory vault: its folder and the `tightship vault` commands.

mod context;
mod expire;
mod handoff;
mod init;
mod lint;
mod new;
mod note;
mod note_store;
mod path;
mod rules;
mod search;
mod sync;

pub(crate) use context::load as load_context;
pub(crate) use handoff::{Command as HandoffCommand, run as handoff};
pub(crate) use init::run as init;
pub(crate) use lint::run as lint;
pub(crate) use new::{Arguments as NewNoteArguments, run as new_note};
pub(crate) use path::run as print_path;
pub(crate) use rules::{END as RULES_END, START as RULES_START};
pub(crate) use search::run as search;
pub(crate) use sync::run as sync;

use std::fs;
use std::io;
use std::path::PathBuf;

use crate::failure::Failure;
use crate::options::Options;

/// The vault folder the options set.
///
/// # Errors
///
/// When the options are invalid or `folder_from` fails.
pub(crate) fn folder() -> Result<PathBuf, Failure> {
    folder_from(&crate::options::load()?)
}

/// The vault folder of the options, checked to be an absolute path to an existing folder.
///
/// # Errors
///
/// When no folder is set, it is relative, it is missing or not a folder, or it cannot be read.
pub(crate) fn folder_from(options: &Options) -> Result<PathBuf, Failure> {
    let folder = options.vault_folder.clone().ok_or(Failure::VaultNotSet)?;
    if !folder.is_absolute() {
        return Err(Failure::VaultNotAbsolute(folder));
    }
    match fs::metadata(&folder) {
        Ok(metadata) if metadata.is_dir() => Ok(folder),
        Ok(_) => Err(Failure::VaultMissing(folder)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(Failure::VaultMissing(folder)),
        Err(error) => Err(Failure::VaultUnreadable(folder, error)),
    }
}
