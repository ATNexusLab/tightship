//! Provides memory context and transfers work between sessions.

pub(super) mod context;
mod handoff;

pub(crate) use context::load as load_context;
pub(crate) use handoff::{Command as HandoffCommand, run as handoff};
