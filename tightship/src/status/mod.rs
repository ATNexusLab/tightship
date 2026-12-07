//! Renders the status line from the session data provided by the harness.

mod input;
mod layout;
mod rate_limits;

use std::fmt;

/// The harness input could not be read or was not a JSON object.
#[derive(Debug)]
pub(crate) struct InputError(String);

impl fmt::Display for InputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the status line input is not a JSON object: {}",
            self.0
        )
    }
}

impl std::error::Error for InputError {}

/// Prints the status line rows for the session sent on stdin.
///
/// # Errors
///
/// When stdin cannot be read or does not contain a JSON object.
pub(crate) fn render() -> Result<(), InputError> {
    let input = input::read()?;
    for row in layout::rows(&input) {
        println!("{row}");
    }
    Ok(())
}
