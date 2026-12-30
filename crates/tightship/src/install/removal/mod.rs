//! Removes the installation and cleans up the files left by earlier plugins.

mod leftovers;
mod uninstall;

pub(crate) use leftovers::clean;
pub(crate) use uninstall::uninstall;
