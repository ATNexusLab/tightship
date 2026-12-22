//! The update hook: shows the notice of the last update and starts the next check in the background.

use crate::hook::Error;
use crate::update::state;

/// Prints a pending update notice once, and starts a detached `tightship update` when a check is due.
///
/// # Errors
///
/// When the options are invalid, the state cannot be written, or the update cannot start.
pub(crate) fn run() -> Result<(), Error> {
    let data = crate::system::env::variable("TIGHTSHIP_DATA")?;
    let mut pending = state::read(&data);
    if let Some(notice) = pending.notice.take() {
        super::emit(&notice.text())?;
        state::write(&data, &pending)?;
    }
    crate::update::check_when_due(&pending, &data).map_err(Error::from)
}
