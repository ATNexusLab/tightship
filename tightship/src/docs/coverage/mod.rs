//! Reads coverage declarations and matches them against paths.

mod front_matter;
pub(super) mod glob;

pub(super) use front_matter::{Cover, covers as parse};

/// Tests whether any declared pattern covers the path.
pub(super) fn covers_path(covers: &[Cover], path: &str) -> bool {
    covers.iter().any(|cover| matches(cover, path))
}

/// Tests whether the declared pattern covers the path.
pub(super) fn matches(cover: &Cover, path: &str) -> bool {
    glob::matches(&cover.pattern, path)
}
