//! Reads coverage declarations and matches them against paths.

mod front_matter;
pub(super) mod glob;

pub(super) use front_matter::{Cover, covers as parse};

impl Cover {
    /// Whether this declaration covers the repository path.
    pub(in crate::docs) fn matches(&self, path: &str) -> bool {
        glob::matches(&self.pattern, path)
    }
}
