//! Finds the headings and sections of a Markdown text, skipping fenced code.

use std::ops::Range;

/// Tells the text of a Markdown file from its fenced code, one line at a time.
#[derive(Default)]
pub struct Fence(Option<&'static str>);

impl Fence {
    /// Takes the next line and returns whether it is outside every fence.
    pub fn is_text(&mut self, line: &str) -> bool {
        let marker = ["```", "~~~"]
            .into_iter()
            .find(|marker| line.trim_start().starts_with(marker));
        if let Some(marker) = marker {
            self.0 = match self.0 {
                Some(open) if open == marker => None,
                None => Some(marker),
                open => open,
            };
        }
        self.0.is_none() && marker.is_none()
    }
}

/// A heading, with the byte its line starts at.
pub struct Heading<'text> {
    pub level: usize,
    pub text: &'text str,
    pub start: usize,
}

/// A section under the headings that lead to it, from its own heading to the next one that is not inside it.
pub struct Section<'text> {
    pub path: Vec<&'text str>,
    pub level: usize,
    pub range: Range<usize>,
}

/// Every heading of a text, in order.
pub fn headings(text: &str) -> Vec<Heading<'_>> {
    let mut fence = Fence::default();
    let mut start = 0;
    let mut found = Vec::new();
    for line in text.split_inclusive('\n') {
        let level = line.bytes().take_while(|byte| *byte == b'#').count();
        if fence.is_text(line) && (1..=6).contains(&level) && line[level..].starts_with(' ') {
            found.push(Heading {
                level,
                text: line[level..].trim(),
                start,
            });
        }
        start += line.len();
    }
    found
}

/// Every section below the title, in order; the title is no part of a section's path.
pub fn sections(text: &str) -> Vec<Section<'_>> {
    let headings = headings(text);
    let mut parents: Vec<(usize, &str)> = Vec::new();
    let mut found = Vec::new();
    for (index, heading) in headings.iter().enumerate() {
        parents.retain(|(level, _)| *level < heading.level);
        if heading.level == 1 {
            continue;
        }
        parents.push((heading.level, heading.text));
        let end = headings[index + 1..]
            .iter()
            .find(|next| next.level <= heading.level)
            .map_or(text.len(), |next| next.start);
        found.push(Section {
            path: parents.iter().map(|(_, text)| *text).collect(),
            level: heading.level,
            range: heading.start..end,
        });
    }
    found
}
