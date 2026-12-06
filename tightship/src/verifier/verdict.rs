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
    let refuted = verdict["verdict"] == "refuted";
    let text = |value: &Value| value.as_str().is_some_and(|text| !text.trim().is_empty());
    if verdict.as_object().is_some_and(|fields| fields.len() == 5)
        && matches!(
            verdict["verdict"].as_str(),
            Some("refuted" | "holds" | "unverifiable")
        )
        && matches!(
            verdict["confidence"].as_str(),
            Some("high" | "medium" | "low")
        )
        && verdict["attacks_run"]
            .as_array()
            .is_some_and(|attacks| attacks.iter().all(text))
        && text(&verdict["reason"])
        && verdict.get("to_pass").is_some_and(|value| {
            if refuted {
                text(value)
            } else {
                value.is_null() || value.is_string()
            }
        })
    {
        if !refuted {
            verdict["to_pass"] = Value::Null;
        }
        return Ok(verdict);
    }
    Err(io::Error::other(
        "verifier session returned an invalid verdict",
    ))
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
