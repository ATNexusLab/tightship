//! The start hook: gives the session the vault's context for the project, or says why there is none.

use std::env;
use std::io;
use std::path::{Path, PathBuf};

use crate::hook::Error;
use crate::options::Options;
use crate::vault;

/// Prints the vault context of the project's scope, or a note on a vault that is not set up.
///
/// # Errors
///
/// When the options, the notes, or the hook input cannot be read, or the context cannot be emitted.
pub(crate) fn run() -> Result<(), Error> {
    let options = crate::options::load()?;
    let (text, folder) = text(&options, None)?;
    if let Some(folder) = folder {
        super::export::export_vault(&folder)?;
    }
    crate::hook::emit(&text)
}

/// Returns startup context and the vault to export when it was available.
///
/// # Errors
///
/// When the vault, notes, or project scope cannot be read.
pub(super) fn text(
    options: &Options,
    project: Option<&Path>,
) -> Result<(String, Option<PathBuf>), Error> {
    if !options.memory {
        return Ok((String::new(), None));
    }
    let folder = match vault::folder_from(options) {
        Ok(folder) => folder,
        Err(crate::vault::Error::NotSet) => {
            return Ok(("# Vault\n\nMemory is on and no vault folder is set, so this session has no vault. When the user asks\nabout memory, tell them to create one with `tightship vault init <folder>`, set that folder as the\nplugin's vault folder, and start a new session, or to turn the memory option off.\n".to_owned(), None));
        }
        Err(crate::vault::Error::NotAbsolute(value)) => {
            return Ok((
                format!(
                    "# Vault\n\nMemory is on and the vault folder `{}` is not an absolute path, so this session has no\nvault. When the user asks about memory, tell them to set the plugin's vault folder to an absolute path.\n",
                    value.display()
                ),
                None,
            ));
        }
        Err(crate::vault::Error::Missing(folder)) => {
            return Ok((
                format!(
                    "# Vault\n\nMemory is on and the vault folder `{folder}` does not exist, so this session has no vault.\nWhen the user asks about memory, tell them to create it with `tightship vault init {folder}`, or to set\nanother folder as the plugin's vault folder.\n",
                    folder = folder.display()
                ),
                None,
            ));
        }
        Err(failure) => return Err(failure.into()),
    };
    let memory_context = vault::load_context(&folder, || -> Result<String, Error> {
        let scope = match (project, env::var("TIGHTSHIP_PROJECT_POINTER")) {
            (Some(project), _) => vault::scope_of(&folder, project),
            (None, Ok(pointer)) => vault::scope_of(&folder, &named_in_input(&pointer)?),
            (None, Err(_)) => vault::current_scope(&folder),
        }?;
        Ok(scope)
    })?;
    Ok((memory_context, Some(folder)))
}

fn named_in_input(pointer: &str) -> Result<PathBuf, Error> {
    let unnamed = || Error::InputNoProject(pointer.to_owned());
    let input = io::read_to_string(io::stdin()).map_err(|_| unnamed())?;
    let input: serde_json::Value = serde_json::from_str(&input).map_err(|_| unnamed())?;
    let folder = input
        .pointer(pointer)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(unnamed)?;
    Ok(PathBuf::from(folder))
}
