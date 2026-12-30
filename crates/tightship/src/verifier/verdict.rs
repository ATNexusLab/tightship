//! Defines and validates the verifier's structured verdict.

use std::io;

use serde_json::{Value, json};

pub(super) fn verdict_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "verdict": {"type": "string", "enum": ["refuted", "holds", "unverifiable"]},
            "attacks_run": {"type": "array", "items": {"type": "string"}},
            "confidence": {"type": "string", "enum": ["high", "medium", "low"]},
            "reason": {"type": "string"},
            "to_pass": {"type": ["string", "null"]},
        },
        "required": ["verdict", "attacks_run", "confidence", "reason", "to_pass"],
        "additionalProperties": false,
    })
}

pub(super) fn validate_verdict(mut verdict: Value) -> io::Result<Value> {
    let fields = verdict
        .as_object_mut()
        .filter(|fields| fields.len() == 5)
        .ok_or_else(invalid_verdict)?;
    let refuted = match fields.get("verdict").and_then(Value::as_str) {
        Some("refuted") => true,
        Some("holds" | "unverifiable") => false,
        _ => return Err(invalid_verdict()),
    };
    let confidence = fields.get("confidence").and_then(Value::as_str);
    let attacks = fields.get("attacks_run").and_then(Value::as_array);
    if !matches!(confidence, Some("high" | "medium" | "low"))
        || !attacks.is_some_and(|attacks| attacks.iter().all(nonblank_text))
        || !fields.get("reason").is_some_and(nonblank_text)
    {
        return Err(invalid_verdict());
    }
    match fields.get_mut("to_pass") {
        Some(value) if refuted && nonblank_text(value) => (),
        Some(value) if !refuted && (value.is_null() || value.is_string()) => {
            *value = Value::Null;
        }
        _ => return Err(invalid_verdict()),
    }
    Ok(verdict)
}

fn nonblank_text(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !text.trim().is_empty())
}

fn invalid_verdict() -> io::Error {
    io::Error::other("verifier session returned an invalid verdict")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omits_remediation_for_a_claim_that_holds() {
        let verdict = validate_verdict(json!({
            "verdict": "holds",
            "attacks_run": ["checked the working copy"],
            "confidence": "high",
            "reason": "the claimed result was reproduced",
            "to_pass": "",
        }))
        .unwrap();
        assert_eq!(verdict["verdict"], "holds");
        assert!(verdict["to_pass"].is_null());
    }

    #[test]
    fn rejects_a_refutation_without_a_concrete_change() {
        let verdict = validate_verdict(json!({
            "verdict": "refuted",
            "attacks_run": ["checked the working copy"],
            "confidence": "high",
            "reason": "the check failed",
            "to_pass": null,
        }));
        assert!(verdict.is_err());
    }
}
