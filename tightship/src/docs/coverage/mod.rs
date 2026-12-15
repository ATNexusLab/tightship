//! Matches coverage declarations against paths.

pub(super) mod glob;

use super::front_matter::Cover;

impl Cover {
    /// Whether this declaration covers the repository path.
    pub(in crate::docs) fn matches(&self, path: &str) -> bool {
        glob::matches(&self.pattern, path)
    }
}
