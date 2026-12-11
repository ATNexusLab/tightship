//! Applies plugin options to the harness's native configuration.

mod marketplace_auto_update;
pub(crate) mod settings;
mod status_line;

pub(crate) use marketplace_auto_update::run as marketplace_auto_update;
pub(crate) use status_line::run as status_line;
