//! The start hook: gives the session the vault's context for the project, or says why there is none.

use std::env;
use std::io;
use std::path::{Path, PathBuf};

use crate::failure::Failure;
use crate::options::Options;
use crate::project;
use crate::vault::{self, context, note};

/// Prints the vault context of the project's scope, or a note on a vault that is not set up.
///
/// # Errors
///
/// When the options, the notes, or the hook input cannot be read, or the context cannot be emitted.
pub fn run() -> Result<(), Failure> {
    let options = crate::options::load()?;
    let (text, folder) = text(&options, None)?;
    if let Some(folder) = folder {
        super::export_vault(&folder)?;
    }
    super::emit(&text)
}

/// Returns startup context and the vault to export when it was available.
///
/// # Errors
///
/// When the vault, notes, or project scope cannot be read.
pub(super) fn text(
    options: &Options,
    project: Option<&Path>,
) -> Result<(String, Option<PathBuf>), Failure> {
    if !options.memory {
        return Ok((String::new(), None));
    }
    let folder = match vault::folder_from(options) {
        Ok(folder) => folder,
        Err(Failure::VaultNotSet) => {
            return Ok(("# Vault\n\nMemory is on and no vault folder is set, so this session has no vault. When the user asks\nabout memory, tell them to create one with `tightship vault init <folder>`, set that folder as the\nplugin's vault folder, and start a new session, or to turn the memory option off.\n".to_owned(), None));
        }
        Err(Failure::VaultNotAbsolute(value)) => {
            return Ok((
                format!(
                    "# Vault\n\nMemory is on and the vault folder `{}` is not an absolute path, so this session has no\nvault. When the user asks about memory, tell them to set the plugin's vault folder to an absolute path.\n",
                    value.display()
                ),
                None,
            ));
        }
        Err(Failure::VaultMissing(folder)) => {
            return Ok((
                format!(
                    "# Vault\n\nMemory is on and the vault folder `{folder}` does not exist, so this session has no vault.\nWhen the user asks about memory, tell them to create it with `tightship vault init {folder}`, or to set\nanother folder as the plugin's vault folder.\n",
                    folder = folder.display()
                ),
                None,
            ));
        }
        Err(failure) => return Err(failure),
    };
    let notes = note::read_all(&folder)?;
    let scope = match (project, env::var("TIGHTSHIP_PROJECT_POINTER")) {
        (Some(project), _) => project::scope_of(&folder, project)?,
        (None, Ok(pointer)) => project::scope_of(&folder, &named_in_input(&pointer)?)?,
        (None, Err(_)) => project::scope(&folder)?,
    };
    let (memory_context, _) = context::render(&folder, &scope, &notes);
    Ok((memory_context, Some(folder)))
}

fn named_in_input(pointer: &str) -> Result<PathBuf, Failure> {
    let unnamed = || Failure::HookInputNoProject(pointer.to_owned());
    let input = io::read_to_string(io::stdin()).map_err(|_| unnamed())?;
    let input: serde_json::Value = serde_json::from_str(&input).map_err(|_| unnamed())?;
    let folder = input
        .pointer(pointer)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(unnamed)?;
    Ok(PathBuf::from(folder))
}
