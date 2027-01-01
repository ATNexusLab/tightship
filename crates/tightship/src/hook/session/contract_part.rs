//! The contract-part hook: prints one file of the working contract when its option is on.

use std::fs;
use std::path::{Path, PathBuf};

use crate::hook::Error;
use crate::options::Options;

/// Prints the contract file, unless the contract or the file's own option is off.
///
/// # Errors
///
/// When the name is not a plain file name, the file is missing or unreadable, or the options are invalid.
pub(crate) fn run(file: &str) -> Result<(), Error> {
    let options = crate::options::load()?;
    let root = || crate::system::env::variable("TIGHTSHIP_ROOT").map_err(Error::from);
    crate::hook::emit(&text(&options, root, file)?)
}

/// Reads one enabled contract part for an assembled hook response.
///
/// # Errors
///
/// When the options, release root, or contract file are invalid.
pub(super) fn text(
    options: &Options,
    root: impl FnOnce() -> Result<PathBuf, Error>,
    file: &str,
) -> Result<String, Error> {
    if !options.contract {
        return Ok(String::new());
    }
    if let Some(gate) = gate_for_file(file)
        && !options.is_enabled(&gate)?
    {
        return Ok(String::new());
    }
    let path = contract_file(&root()?, file)?;
    fs::read_to_string(&path).map_err(|error| Error::ContractPartUnreadable(path, error))
}

fn gate_for_file(file: &str) -> Option<String> {
    if file.starts_with("part-") || !file.ends_with(".md") {
        return None;
    }
    Some(file.trim_end_matches(".md").to_owned())
}

fn contract_file(root: &Path, file: &str) -> Result<PathBuf, Error> {
    if file.is_empty() || file.contains('/') || file.contains('\\') || file.contains("..") {
        return Err(Error::ContractPartNameInvalid(file.to_owned()));
    }
    let joined = root.join("contract").join(file);
    if !joined.is_file() {
        return Err(Error::ContractPartMissing(joined));
    }
    Ok(joined)
}
