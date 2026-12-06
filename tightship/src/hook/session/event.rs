//! Validates native lifecycle events from the session hook.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::failure::Failure;

/// The session identity and lifecycle operation supplied by the native hook.
pub(crate) struct Event {
    pub id: String,
    pub(super) cwd: Option<PathBuf>,
    pub kind: Kind,
}

/// The context operation for a recognized native lifecycle event.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Startup,
    Compact,
    Inherited,
    End,
}

impl Event {
    /// Reads the event and validates the fields used by Tightship.
    ///
    /// # Errors
    ///
    /// When the JSON, session identity, event, or project path is invalid.
    pub(crate) fn read(input: impl Read) -> Result<Self, Failure> {
        let input: Value = serde_json::from_reader(input)
            .map_err(|error| Failure::HookSessionInputInvalid(error.to_string()))?;
        let invalid = |reason: &str| Failure::HookSessionInputInvalid(reason.to_owned());
        let id = input["session_id"]
            .as_str()
            .filter(|id| !id.trim().is_empty())
            .ok_or_else(|| invalid("expected a session_id"))?
            .to_owned();
        if input["hook_event_name"] == "SessionEnd" {
            return Ok(Self {
                id,
                cwd: None,
                kind: Kind::End,
            });
        }
        if input["hook_event_name"] != "SessionStart" {
            return Err(invalid("expected SessionStart or SessionEnd"));
        }
        let cwd = input["cwd"]
            .as_str()
            .map(Path::new)
            .filter(|path| path.is_absolute())
            .ok_or_else(|| invalid("expected an absolute cwd"))?;
        let kind = match input["source"].as_str() {
            Some("startup" | "clear") => Kind::Startup,
            Some("compact") => Kind::Compact,
            Some("resume" | "fork") => Kind::Inherited,
            _ => return Err(invalid("expected a known SessionStart source")),
        };
        Ok(Self {
            id,
            cwd: Some(cwd.to_path_buf()),
            kind,
        })
    }
}
