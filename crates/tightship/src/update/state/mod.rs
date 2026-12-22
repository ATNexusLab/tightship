//! What the last update check left in `update.json`, and the lock that keeps two checks apart.

mod lock;
mod notice;

pub(crate) use lock::{lock, lock_existing};
pub(crate) use notice::Notice;

use std::fs;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use crate::system::files::pretty_json;
use crate::update::Error;

const STATE: &str = "update.json";
const CHECK_INTERVAL_SECONDS: i64 = 86_400;

/// When the last check ran, the notice it left for the next session, and the error it hit.
#[derive(Default)]
pub(crate) struct State {
    pub checked_at: Option<Timestamp>,
    pub notice: Option<Notice>,
    pub error: Option<String>,
}

impl State {
    /// Whether a day has passed since the last check, or none ran.
    pub(crate) fn is_check_due(&self) -> bool {
        self.checked_at.is_none_or(|checked_at| {
            Timestamp::now().duration_since(checked_at).as_secs() > CHECK_INTERVAL_SECONDS
        })
    }
}

/// The state in the data folder, empty when there is none or it is invalid.
pub(crate) fn read(data: &Path) -> State {
    // A missing or broken state only makes the next check run sooner; it never stops a session.
    fs::read_to_string(data.join(STATE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .and_then(|value| parse(&value))
        .unwrap_or_default()
}

fn parse(value: &Value) -> Option<State> {
    let fields = value.as_object()?;
    let mut state = State::default();
    for (name, field) in fields {
        match name.as_str() {
            "checked_at" => state.checked_at = Some(field.as_str()?.parse().ok()?),
            "error" => state.error = Some(field.as_str()?.to_owned()),
            "notice" => {
                let refused = match field.get("kind")?.as_str()? {
                    "updated" => false,
                    "refused" => true,
                    _ => return None,
                };
                let version = |name| field.get(name)?.as_str().map(str::to_owned);
                state.notice = Some(Notice {
                    refused,
                    from: version("from")?,
                    to: version("to")?,
                });
            }
            _ => return None,
        }
    }
    Some(state)
}

/// Writes the state to the data folder.
///
/// # Errors
///
/// When the file or its folder cannot be written.
pub(crate) fn write(data: &Path, state: &State) -> Result<(), Error> {
    let mut fields = Map::new();
    if let Some(checked_at) = state.checked_at {
        fields.insert("checked_at".to_owned(), checked_at.to_string().into());
    }
    if let Some(notice) = &state.notice {
        let kind = if notice.refused { "refused" } else { "updated" };
        fields.insert(
            "notice".to_owned(),
            json!({ "kind": kind, "from": notice.from, "to": notice.to }),
        );
    }
    if let Some(error) = &state.error {
        fields.insert("error".to_owned(), error.as_str().into());
    }
    let path = data.join(STATE);
    let text = pretty_json(&fields).map_err(|error| Error::StateUnwritable(path.clone(), error))?;
    use std::io::Write as _;
    fs::create_dir_all(data)
        .and_then(|()| {
            let mut temporary = tempfile::NamedTempFile::new_in(data)?;
            temporary.write_all(text.as_bytes())?;
            temporary.persist(&path).map_err(|error| error.error)?;
            Ok(())
        })
        .map_err(|error| Error::StateUnwritable(path, error))
}
