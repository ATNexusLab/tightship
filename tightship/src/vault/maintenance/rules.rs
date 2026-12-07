//! The vault's rules, kept between two markers in its `AGENTS.md`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::system::files::read_if_present;
use crate::vault::Error;

/// The line that opens the rules block.
pub(crate) const START: &str = "<!-- tightship:rules:start -->";
/// The line that closes the rules block.
pub(crate) const END: &str = "<!-- tightship:rules:end -->";
const TEMPLATE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../content/vault-template/AGENTS.md"
));

/// The rules block, markers included.
pub(in crate::vault) fn block() -> String {
    format!("{START}\n{TEMPLATE}{END}\n")
}

/// Writes the current rules into the vault's `AGENTS.md`, and returns whether it changed.
///
/// # Errors
///
/// When the markers are broken, or the file cannot be read or written.
pub(in crate::vault) fn run(vault: &Path) -> Result<bool, Error> {
    let path = vault.join("AGENTS.md");
    let file = PathBuf::from("AGENTS.md");
    let text = read_if_present(&path)
        .map_err(|error| Error::NoteUnreadable(file.clone(), error))?
        .unwrap_or_default();
    let Some(updated) = with_block(&text)? else {
        return Ok(false);
    };
    println!("> Updating the vault's rules");
    fs::write(&path, updated).map_err(|error| Error::NoteUnwritable(file, error))?;
    Ok(true)
}

fn with_block(text: &str) -> Result<Option<String>, Error> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let marked = |marker: &str| -> Vec<usize> {
        lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.trim() == marker)
            .map(|(index, _)| index)
            .collect()
    };
    match (marked(START).as_slice(), marked(END).as_slice()) {
        ([], []) if text.is_empty() => Ok(Some(block())),
        ([], []) => Ok(Some(format!("{}\n{text}", block()))),
        ([start], [end]) if start < end => {
            if lines[start + 1..*end].concat().replace('\r', "") == TEMPLATE {
                return Ok(None);
            }
            Ok(Some(format!(
                "{}{}{}",
                lines[..*start].concat(),
                block(),
                lines[end + 1..].concat()
            )))
        }
        _ => Err(Error::RulesBlockBroken),
    }
}
