//! Fits the status rows to the terminal width and applies ANSI styling.

mod identity;
mod usage;

use super::input::Session;
use unicode_width::UnicodeWidthStr;

struct Segment {
    plain: String,
    colored: String,
    short: Option<(String, String)>,
    priority: u8,
}

impl Segment {
    fn painted(code: &str, text: String, priority: u8) -> Self {
        Self {
            colored: paint(code, &text),
            plain: text,
            short: None,
            priority,
        }
    }
}

/// The identity row and the usage row, each fitted to the width by shortening, then dropping, its least important parts.
pub(super) fn rows(session: &Session) -> Vec<String> {
    let width = session.width;
    let branch = session.identity.branch.as_deref();
    let mut identity = identity::row(&session.identity, branch);
    if let (Some(branch), Some(width)) = (branch, width)
        && branch.chars().count() > 20
        && row_width(&identity) > width
    {
        let cut: String = branch.chars().take(19).chain(['…']).collect();
        identity = identity::row(&session.identity, Some(&cut));
    }
    let separator = format!(" {} ", paint("2", "·"));
    [identity, usage::row(&session.usage)]
        .into_iter()
        .map(|row| fit(row, width))
        .filter(|row| !row.is_empty())
        .map(|row| {
            let colored: Vec<&str> = row.iter().map(|segment| segment.colored.as_str()).collect();
            colored.join(&separator)
        })
        .collect()
}

fn fit(mut row: Vec<Segment>, width: Option<usize>) -> Vec<Segment> {
    let Some(width) = width else {
        return row;
    };
    while row_width(&row) > width {
        let shortest = row
            .iter_mut()
            .filter(|segment| segment.short.is_some())
            .max_by_key(|segment| segment.priority);
        if let Some(segment) = shortest
            && let Some((plain, colored)) = segment.short.take()
        {
            segment.plain = plain;
            segment.colored = colored;
            continue;
        }
        if row.len() < 2 {
            break;
        }
        let Some(least_important) = (0..row.len()).max_by_key(|index| row[*index].priority) else {
            break;
        };
        row.remove(least_important);
    }
    row
}

fn row_width(row: &[Segment]) -> usize {
    let plain: Vec<&str> = row.iter().map(|segment| segment.plain.as_str()).collect();
    plain.join(" · ").width()
}

fn paint(code: &str, text: &str) -> String {
    format!("\x1b[{code}m{text}\x1b[0m")
}
