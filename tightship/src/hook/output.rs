//! Emits the text or JSON payload expected by each harness.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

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
    let mut payload: Value =
        serde_json::from_str(&shape).map_err(|_| Error::OutputInvalid(template.clone()))?;
    if !fill(&mut payload, text) {
        return Err(Error::OutputInvalid(template));
    }
    println!("{payload}");
    Ok(())
}

fn fill(value: &mut Value, text: &str) -> bool {
    match value {
        Value::String(slot) if slot == "{text}" => {
            *slot = text.to_owned();
            true
        }
        Value::Array(items) => fill_children(items, text),
        Value::Object(fields) => fill_children(fields.values_mut(), text),
        _ => false,
    }
}

fn fill_children<'a>(children: impl IntoIterator<Item = &'a mut Value>, text: &str) -> bool {
    let mut filled = false;
    for child in children {
        if fill(child, text) {
            filled = true;
        }
    }
    filled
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
