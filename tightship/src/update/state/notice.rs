//! Builds and renders the notice left for the next session.

use super::super::{Manifest, Version};
use crate::update::Error;

/// An update installed, or one refused for its checksum, to tell the user once.
pub(crate) struct Notice {
    pub refused: bool,
    pub from: String,
    pub to: String,
}

impl Notice {
    /// The notice the session start shows the agent.
    pub(crate) fn text(&self) -> String {
        let Self { from, to, .. } = self;
        if self.refused {
            format!(
                "# tightship update\n\nThe tightship {to} release did not match the sha256 it published, so it was not installed, and {from} stays. Tell the user, word for word: \"tightship refused the {to} update: its download did not match the sha256 the release published.\"\n"
            )
        } else {
            format!(
                "# tightship update\n\ntightship was updated from {from} to {to} since the last session. Tell the user, word for word: \"tightship was updated from {from} to {to}.\"\n"
            )
        }
    }
}

impl Notice {
    /// Keeps the previous starting version when the adopter has yet to see that notice.
    pub(crate) fn updated(version: Version, previous: Option<&Self>, manifest: &Manifest) -> Self {
        let from = match previous {
            Some(notice) if !notice.refused => notice.from.clone(),
            _ => manifest.version.to_string(),
        };
        Self {
            refused: false,
            from,
            to: version.to_string(),
        }
    }

    /// A checksum mismatch is reported to the adopter when the next session opens.
    pub(crate) fn refusal(error: &Error, manifest: &Manifest) -> Option<Self> {
        match error {
            Error::Integrity { tag, .. } => Some(Self {
                refused: true,
                from: manifest.version.to_string(),
                to: tag.trim_start_matches('v').to_owned(),
            }),
            _ => None,
        }
    }
}
