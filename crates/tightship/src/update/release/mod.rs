//! Reads release descriptions and prepares a verified release for installation.

mod candidate;
mod commands;
mod manifest;

pub(super) use candidate::{Candidate, acquire};
pub(crate) use manifest::{Manifest, Version};
