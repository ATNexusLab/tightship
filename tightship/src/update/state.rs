//! What the last update check left in `update.json`, and the lock that keeps two checks apart.

use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use crate::failure::Failure;
use crate::system::files::{pretty_json, remove_file_if_present};

const STATE: &str = "update.json";
const LOCK: &str = "update.lock";
const CHECK_INTERVAL_SECONDS: i64 = 86_400;
const ABANDONED_LOCK: Duration = Duration::from_secs(3_600);

/// When the last check ran, the notice it left for the next session, and the error it hit.
#[derive(Default)]
pub(crate) struct State {
    pub checked_at: Option<Timestamp>,
    pub notice: Option<Notice>,
    pub error: Option<String>,
}

/// An update installed, or one refused for its checksum, to tell the user once.
pub(crate) struct Notice {
    pub refused: bool,
    pub from: String,
    pub to: String,
}

impl Notice {
    /// The notice the session start shows the agent.
    pub(crate) fn text(&self) -> String {
        let Self { from, to, .. } = self;
        if self.refused {
            format!(
                "# tightship update\n\nThe tightship {to} release did not match the sha256 it published, so it was not installed, and {from} stays. Tell the user, word for word: \"tightship refused the {to} update: its download did not match the sha256 the release published.\"\n"
            )
        } else {
            format!(
                "# tightship update\n\ntightship was updated from {from} to {to} since the last session. Tell the user, word for word: \"tightship was updated from {from} to {to}.\"\n"
            )
        }
    }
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
pub(crate) fn write(data: &Path, state: &State) -> Result<(), Failure> {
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
    let text = pretty_json(&fields)
        .map_err(|error| Failure::UpdateStateUnwritable(path.clone(), error))?;
    use std::io::Write as _;
    fs::create_dir_all(data)
        .and_then(|()| {
            let mut temporary = tempfile::NamedTempFile::new_in(data)?;
            temporary.write_all(text.as_bytes())?;
            temporary.persist(&path).map_err(|error| error.error)?;
            Ok(())
        })
        .map_err(|error| Failure::UpdateStateUnwritable(path, error))
}

/// The lock of a running check, removed when dropped.
pub(crate) struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        // A lock left behind is taken over once it is an hour old.
        let _ = fs::remove_file(&self.0);
    }
}

/// Takes the lock, or returns `None` when another check holds it; a lock an hour old is taken over.
///
/// # Errors
///
/// When the lock file cannot be created or removed.
pub(crate) fn lock(data: &Path) -> Result<Option<Lock>, Failure> {
    fs::create_dir_all(data)
        .map_err(|error| Failure::UpdateStateUnwritable(data.join(LOCK), error))?;
    lock_existing(data)
}

/// Takes the update lock without creating a data directory that has been removed.
///
/// # Errors
///
/// When the lock cannot be created or recovered.
pub(crate) fn lock_existing(data: &Path) -> Result<Option<Lock>, Failure> {
    let path = data.join(LOCK);
    let unwritable = |error| Failure::UpdateStateUnwritable(path.clone(), error);
    for _ in 0..2 {
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(Some(Lock(path))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                let abandoned = fs::metadata(&path)
                    .and_then(|metadata| metadata.modified())
                    .ok()
                    .and_then(|modified| SystemTime::now().duration_since(modified).ok())
                    .is_some_and(|age| age > ABANDONED_LOCK);
                if !abandoned {
                    return Ok(None);
                }
                remove_file_if_present(&path).map_err(unwritable)?;
            }
            Err(error) => return Err(unwritable(error)),
        }
    }
    Ok(None)
}
