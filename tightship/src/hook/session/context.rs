//! Assembles the installed plugin context for a native session event.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::hook::Error;
use crate::options::{self, Options};

use super::{Event, Kind, checkpoint, contract_part, map, start};

/// Emits one native response for the enabled context contributions and update notice.
///
/// # Errors
///
/// When the session options cannot be read.
pub(crate) fn run(release: &Path, event: &Event, notice: Option<&str>) -> Result<(), Error> {
    if event.kind == Kind::Inherited && notice.is_none() {
        return Ok(());
    }
    let Some(cwd) = event.cwd.as_deref() else {
        return Ok(());
    };
    let options = options::load()?;
    let mut context: Vec<String> = notice.into_iter().map(str::to_owned).collect();

    match event.kind {
        Kind::Startup => {
            if options.contract {
                append_contract(&mut context, &options, release);
                push(&mut context, Ok(map::text(cwd)));
            }
            push(
                &mut context,
                start::text(&options, Some(cwd)).map(|(text, _)| text),
            );
        }
        Kind::Compact => {
            if options.contract {
                append_contract(&mut context, &options, release);
            }
            push(&mut context, Ok(checkpoint::text(&options).to_owned()));
        }
        Kind::Inherited | Kind::End => {}
    }

    if !context.is_empty() {
        if options.memory && event.kind != Kind::Inherited {
            context.push(launcher_instruction(release));
        }
        crate::hook::output::emit_context(&context);
    }
    Ok(())
}

fn append_contract(context: &mut Vec<String>, options: &Options, release: &Path) {
    match contract_index(release) {
        Ok(parts) => {
            for part in parts {
                push(
                    context,
                    contract_part::text(options, || Ok(release.to_path_buf()), &part),
                );
            }
        }
        Err(error) => eprintln!("error: {error}"),
    }
}

fn contract_index(release: &Path) -> Result<Vec<String>, Error> {
    let path = release.join("local-install.json");
    let text =
        fs::read(&path).map_err(|error| Error::ContractPartUnreadable(path.clone(), error))?;
    let parts = || {
        let mut metadata: Value = serde_json::from_slice(&text)?;
        serde_json::from_value(metadata["contract_parts"].take())
    };
    parts().map_err(|error| Error::ContractIndexInvalid(path, error))
}

fn push(context: &mut Vec<String>, result: Result<String, Error>) {
    match result {
        Ok(text) if !text.is_empty() => context.push(text),
        Ok(_) => {}
        Err(failure) => eprintln!("error: {failure}"),
    }
}

fn launcher_instruction(release: &Path) -> String {
    let launcher = if cfg!(windows) {
        "bin/tightship.cmd"
    } else {
        "bin/tightship"
    };
    format!(
        "Run Tightship commands through the installed launcher at `{}`. Quote its path and keep the project as the working directory.",
        release.join(launcher).display()
    )
}
