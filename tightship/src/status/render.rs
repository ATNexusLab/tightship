//! Prints the status line rows for the current session.

use crate::failure::Failure;

use super::{input, layout::rows};

/// Prints the status line rows for the session the harness sends on stdin.
///
/// # Errors
///
/// When stdin cannot be read or is not a JSON object.
pub(crate) fn run() -> Result<(), Failure> {
    let input = input::read()?;
    for row in rows(&input.session, input.branch.as_deref(), input.width) {
        println!("{row}");
    }
    Ok(())
}
