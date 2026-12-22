//! The vault note format, its fields, and its identifier.

use std::path::PathBuf;

use jiff::civil::Date;

use crate::vault::Error;

/// The types a note written with `tightship vault new` may have.
pub(in crate::vault) const TYPES: [&str; 4] = ["preference", "decision", "gotcha", "project"];
/// The type of a handoff note.
pub(in crate::vault) const HANDOFF_TYPE: &str = "handoff";
/// Where a note's fact came from.
pub(in crate::vault) const SOURCES: [&str; 3] = ["user", "session", "repo"];
/// The fewest words a note's `why` may have.
pub(in crate::vault) const WHY_MIN_WORDS: usize = 5;
pub(in crate::vault) const ID_PREFIX: &str = "mem-";

/// A note read from the vault: its path under the vault, its front matter fields, and its body.
pub(in crate::vault) struct Note {
    pub path: PathBuf,
    pub fields: Vec<(String, String)>,
    pub body: String,
}

impl Note {
    /// The value of the front matter field, empty when it is absent.
    pub(in crate::vault) fn field(&self, name: &str) -> &str {
        self.fields
            .iter()
            .find(|(key, _)| key == name)
            .map_or("", |(_, value)| value.as_str())
    }

    /// Whether the note belongs to the scope or to `all`.
    pub(in crate::vault) fn is_in_reach(&self, scope: &str) -> bool {
        [scope, "all"].contains(&self.field("project"))
    }

    /// Whether the note is pinned.
    pub(in crate::vault) fn is_pinned(&self) -> bool {
        self.field("pinned") == "true"
    }

    /// Whether the note is tagged `to-repo`, a debt to move into a repository.
    pub(in crate::vault) fn is_debt(&self) -> bool {
        self.field("tags")
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .any(|tag| tag.trim() == "to-repo")
    }

    /// Where a debt moves to, from its last `**Moves to:**` line.
    pub(in crate::vault) fn destination(&self) -> Option<&str> {
        self.body
            .lines()
            .rev()
            .find_map(|line| line.strip_prefix("**Moves to:**"))
            .map(str::trim)
    }

    /// The `updated` date, when it is a valid `YYYY-MM-DD`.
    pub(in crate::vault) fn updated(&self) -> Option<Date> {
        let text = self.field("updated");
        text.parse::<Date>()
            .ok()
            .filter(|date| date.to_string() == text)
    }

    /// The note's `# ` heading, or its file name when it has none.
    pub(in crate::vault) fn title(&self) -> String {
        self.body
            .lines()
            .find_map(|line| line.strip_prefix("# "))
            .map_or_else(|| self.stem(), |title| title.trim().to_owned())
    }

    /// The note's file name without `.md`.
    pub(in crate::vault) fn stem(&self) -> String {
        self.path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }

    /// The created date, followed by the updated one when it differs.
    pub(in crate::vault) fn age(&self) -> String {
        let created = self.field("created");
        let updated = self.field("updated");
        if updated.is_empty() || updated == created {
            created.to_owned()
        } else {
            format!("{created} → {updated}")
        }
    }

    /// The key that orders notes by id number, with an invalid id last.
    pub(in crate::vault) fn id_order(&self) -> (u64, &str) {
        let id = self.field("id");
        let number = id
            .strip_prefix(ID_PREFIX)
            .and_then(|digits| digits.parse().ok())
            .unwrap_or(u64::MAX);
        (number, id)
    }

    pub(in crate::vault) fn parse(path: PathBuf, text: &str) -> Option<Self> {
        let mut lines = text.split_inclusive('\n');
        if lines.next()?.trim_end() != "---" {
            return None;
        }
        let mut fields = Vec::new();
        let mut consumed = text.find('\n')? + 1;
        for line in lines {
            consumed += line.len();
            let line = line.trim_end();
            if line == "---" {
                let body = text[consumed..].trim().to_owned();
                return Some(Self { path, fields, body });
            }
            if let Some((key, value)) = line.split_once(':') {
                fields.push((key.trim().to_owned(), value.trim().to_owned()));
            }
        }
        None
    }
}

/// A note about to be written.
pub(in crate::vault) struct NewNote<'arguments> {
    pub scope: &'arguments str,
    pub kind: &'arguments str,
    pub title: &'arguments str,
    pub why: &'arguments str,
    pub tags: Vec<&'arguments str>,
    pub pinned: bool,
    pub source: &'arguments str,
    pub created: String,
    pub updated: String,
    pub body: &'arguments str,
}

impl NewNote<'_> {
    /// The note's file text, with the id given.
    pub(in crate::vault) fn text(&self, id: &str) -> String {
        let tags = if self.tags.is_empty() {
            String::new()
        } else {
            format!("[{}]", self.tags.join(", "))
        };
        let pinned = if self.pinned { "true" } else { "" };
        let fields = [
            ("id", id),
            ("type", self.kind),
            ("project", self.scope),
            ("why", self.why),
            ("tags", &tags),
            ("pinned", pinned),
            ("source", self.source),
            ("created", &self.created),
            ("updated", &self.updated),
        ];
        let mut text = String::from("---\n");
        for (key, value) in fields.iter().filter(|(_, value)| !value.is_empty()) {
            text += &format!("{key}: {value}\n");
        }
        text + &format!("---\n\n# {}\n\n{}\n", self.title, self.body)
    }
}

/// The id with the number, padded to four digits.
pub(in crate::vault) fn id(number: u64) -> String {
    format!("{ID_PREFIX}{number:04}")
}

/// Whether the text is an id: the prefix and at least four digits.
pub(in crate::vault) fn is_valid_id(id: &str) -> bool {
    id.strip_prefix(ID_PREFIX)
        .is_some_and(|digits| digits.len() >= 4 && digits.bytes().all(|byte| byte.is_ascii_digit()))
}

/// The text with every run of whitespace turned into one space.
pub(in crate::vault) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The title on one line.
///
/// # Errors
///
/// When it is empty or longer than 120 characters.
pub(in crate::vault) fn title(raw: &str) -> Result<String, Error> {
    let title = one_line(raw);
    if !(1..=120).contains(&title.chars().count()) {
        return Err(Error::NoteTitleInvalid);
    }
    Ok(title)
}
