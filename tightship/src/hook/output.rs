//! Emits the text or JSON payload expected by each harness.

use std::fs;
use std::ops::BitOr;
use std::path::PathBuf;

use crate::hook::Error;
use crate::system::env::optional_variable;

/// Prints the text for the harness, inside the JSON shape `TIGHTSHIP_HOOK_OUTPUT` names when it is set.
///
/// # Errors
///
/// When the shape file cannot be read or has no `{text}` slot.
pub(crate) fn emit(text: &str) -> Result<(), Error> {
    emit_shaped(text, optional_variable("TIGHTSHIP_HOOK_OUTPUT"))
}

/// Prints the memory checkpoint, in the shape `TIGHTSHIP_CHECKPOINT_OUTPUT` names, or else as `emit` does.
///
/// # Errors
///
/// When the shape file cannot be read or has no `{text}` slot.
pub(super) fn emit_checkpoint(text: &str) -> Result<(), Error> {
    let shape = optional_variable("TIGHTSHIP_CHECKPOINT_OUTPUT")
        .or_else(|| optional_variable("TIGHTSHIP_HOOK_OUTPUT"));
    emit_shaped(text, shape)
}

fn emit_shaped(text: &str, template: Option<PathBuf>) -> Result<(), Error> {
    if text.is_empty() {
        return Ok(());
    }
    let Some(template) = template else {
        if text.ends_with('\n') {
            print!("{text}");
        } else {
            println!("{text}");
        }
        return Ok(());
    };
    let shape = fs::read_to_string(&template)
        .map_err(|error| Error::OutputUnreadable(template.clone(), error))?;
    let mut payload: serde_json::Value =
        serde_json::from_str(&shape).map_err(|_| Error::OutputInvalid(template.clone()))?;
    if !fill(&mut payload, text) {
        return Err(Error::OutputInvalid(template));
    }
    println!("{payload}");
    Ok(())
}

fn fill(value: &mut serde_json::Value, text: &str) -> bool {
    match value {
        serde_json::Value::String(slot) if slot == "{text}" => {
            *slot = text.to_owned();
            true
        }
        serde_json::Value::Array(items) => items
            .iter_mut()
            .map(|item| fill(item, text))
            .fold(false, BitOr::bitor),
        serde_json::Value::Object(fields) => fields
            .values_mut()
            .map(|field| fill(field, text))
            .fold(false, BitOr::bitor),
        _ => false,
    }
}

/// Emits a native response after the context contributions have been collected.
pub(super) fn emit_context(context: &[String]) {
    println!(
        "{}",
        serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": "SessionStart",
                "additionalContext": context.join("\n\n"),
            },
        })
    );
}
