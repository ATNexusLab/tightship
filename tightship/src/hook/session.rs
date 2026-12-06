//! Assembles the installed plugin context for a native session event.

mod event;

pub(crate) use event::{Event, Kind};

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::failure::Failure;
use crate::options;

use super::{checkpoint, contract_part, map, start};

/// Emits one native response for the enabled context contributions and update notice.
///
/// # Errors
///
/// When the session options cannot be read.
pub(crate) fn run(release: &Path, event: &Event, notice: Option<&str>) -> Result<(), Failure> {
    if event.kind == Kind::Inherited && notice.is_none() {
        return Ok(());
    }
    let Some(cwd) = event.cwd.as_deref() else {
        return Ok(());
    };
    let startup = event.kind == Kind::Startup;
    let options = options::load()?;
    let mut context = Vec::new();
    if let Some(notice) = notice {
        context.push(notice.to_owned());
    }
    if options.contract && event.kind != Kind::Inherited {
        match contract_index(release) {
            Ok(parts) => {
                for part in parts {
                    push(
                        &mut context,
                        contract_part::text(&options, || Ok(release.to_path_buf()), &part),
                    );
                }
            }
            Err(failure) => eprintln!("error: {failure}"),
        }
        if startup {
            push(&mut context, Ok(map::text(cwd)));
        }
    }
    if startup {
        push(
            &mut context,
            start::text(&options, Some(cwd)).map(|(text, _)| text),
        );
    } else if event.kind == Kind::Compact {
        push(&mut context, Ok(checkpoint::text(&options).to_owned()));
    }

    if !context.is_empty() {
        if options.memory && event.kind != Kind::Inherited {
            context.push(launcher_instruction(release));
        }
        println!(
            "{}",
            json!({
                "hookSpecificOutput": {
                    "hookEventName": "SessionStart",
                    "additionalContext": context.join("\n\n"),
                },
            })
        );
    }
    Ok(())
}

fn contract_index(release: &Path) -> Result<Vec<String>, Failure> {
    let path = release.join("local-install.json");
    let text =
        fs::read(&path).map_err(|error| Failure::ContractPartUnreadable(path.clone(), error))?;
    let parts = || {
        let mut metadata: Value = serde_json::from_slice(&text)?;
        serde_json::from_value(metadata["contract_parts"].take())
    };
    parts().map_err(|error| Failure::ContractIndexInvalid(path, error))
}

fn push(context: &mut Vec<String>, result: Result<String, Failure>) {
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
