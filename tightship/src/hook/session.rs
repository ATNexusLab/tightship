//! Assembles the installed plugin context for a native session event.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use crate::failure::Failure;
use crate::options;

use super::{checkpoint, contract_part, map, start};

/// Emits one native response for the enabled context contributions.
///
/// # Errors
///
/// When the session input or options cannot be read.
pub fn run(release: &Path) -> Result<(), Failure> {
    let input: Value = serde_json::from_reader(io::stdin().lock())
        .map_err(|error| Failure::HookSessionInputInvalid(error.to_string()))?;
    if input["hook_event_name"] != "SessionStart"
        || input["session_id"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .is_empty()
    {
        return Err(Failure::HookSessionInputInvalid(
            "expected SessionStart with a session_id".to_owned(),
        ));
    }
    let cwd = input["cwd"]
        .as_str()
        .map(Path::new)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| Failure::HookSessionInputInvalid("expected an absolute cwd".to_owned()))?;
    let startup = match input["source"].as_str() {
        Some("startup" | "clear") => true,
        Some("compact") => false,
        Some("resume" | "fork") => return Ok(()),
        _ => {
            return Err(Failure::HookSessionInputInvalid(
                "expected a known SessionStart source".to_owned(),
            ));
        }
    };

    let options = options::load()?;
    let mut context = Vec::new();
    if options.contract {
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
    } else {
        push(&mut context, Ok(checkpoint::text(&options).to_owned()));
    }

    if !context.is_empty() {
        if options.memory {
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
