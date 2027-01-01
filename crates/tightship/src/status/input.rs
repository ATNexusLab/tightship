//! Reads the harness payload and produces the typed fields used by the status line.

use super::{
    InputError,
    rate_limits::{self, Windows},
};
use crate::system::git::read_branch;
use serde_json::Value;
use std::{env, io, path::Path};

pub(super) struct Session {
    pub(super) identity: Identity,
    pub(super) usage: Usage,
    pub(super) width: Option<usize>,
}

pub(super) struct Identity {
    pub(super) folder: Option<String>,
    pub(super) repository: Option<(String, String)>,
    pub(super) branch: Option<String>,
    pub(super) pull_request: Option<(u64, String)>,
    pub(super) worktree: Option<String>,
    pub(super) agent: Option<String>,
    pub(super) model: Option<String>,
    pub(super) effort: Option<String>,
}

pub(super) struct Usage {
    pub(super) context: Option<Context>,
    pub(super) limits: Windows,
}

pub(super) struct Context {
    pub(super) percentage: f64,
    pub(super) tokens: Option<(u64, u64)>,
}

pub(super) fn read() -> Result<Session, InputError> {
    let input = io::read_to_string(io::stdin()).map_err(|error| InputError(error.to_string()))?;
    let payload = parse_payload(&input)?;
    Ok(session_from(&payload))
}

fn parse_payload(input: &str) -> Result<Value, InputError> {
    let payload: Value =
        serde_json::from_str(input).map_err(|error| InputError(error.to_string()))?;
    if !payload.is_object() {
        return Err(InputError("expected an object".to_owned()));
    }
    Ok(payload)
}

fn session_from(session: &Value) -> Session {
    let field = |pointer| session.pointer(pointer).and_then(Value::as_str);
    let count = |pointer| session.pointer(pointer).and_then(Value::as_u64);
    let folder = field("/workspace/current_dir");
    let prefix = env::var("TIGHTSHIP_MODEL_PREFIX").unwrap_or_default();
    let identity = Identity {
        folder: folder.map(str::to_owned),
        repository: field("/workspace/repo/owner")
            .zip(field("/workspace/repo/name"))
            .map(|(owner, name)| (owner.to_owned(), name.to_owned())),
        branch: folder.and_then(|value| read_branch(Path::new(value))),
        pull_request: count("/pr/number").map(|number| {
            (
                number,
                field("/pr/review_state").unwrap_or("open").to_owned(),
            )
        }),
        worktree: field("/worktree/name").map(str::to_owned),
        agent: field("/agent/name").map(str::to_owned),
        model: field("/model/display_name").map(|model| {
            model
                .strip_prefix(prefix.as_str())
                .unwrap_or(model)
                .to_owned()
        }),
        effort: field("/effort/level").map(str::to_owned),
    };
    let usage = Usage {
        context: session
            .pointer("/context_window/used_percentage")
            .and_then(Value::as_f64)
            .map(|percentage| Context {
                percentage,
                tokens: count("/context_window/total_input_tokens")
                    .zip(count("/context_window/context_window_size")),
            }),
        limits: rate_limits::readings(session.get("rate_limits")),
    };
    let width = env::var("COLUMNS")
        .ok()
        .and_then(|columns| columns.parse::<usize>().ok())
        .filter(|columns| *columns > 0)
        .map(|columns| columns.saturating_sub(4));
    Session {
        identity,
        usage,
        width,
    }
}
