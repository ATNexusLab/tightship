//! The keys the docs commands read from a doc's YAML front matter, read without a YAML parser.

/// One pattern of `covers`, with the line it sits on.
pub(super) struct Cover {
    pub pattern: String,
    pub line: usize,
}

/// One entry of `folders`, with the line it sits on.
pub(super) struct FolderName {
    pub path: String,
    pub name: String,
    pub line: usize,
}

/// The `covers` patterns of a doc, and the first line of its body, 1-based.
///
/// A doc with no front matter, or one that never closes, covers nothing and its body starts at line 1.
pub(super) fn covers(text: &str) -> (Vec<Cover>, usize) {
    let Some(lines) = block(text) else {
        return (Vec::new(), 1);
    };
    let body_start = lines.len() + 3;
    let found = items(&lines, "covers:", ['[', ']'])
        .into_iter()
        .filter_map(|(line, item)| {
            let pattern = unquote(item.strip_prefix("- ").unwrap_or(item));
            (!pattern.is_empty()).then_some(Cover { pattern, line })
        })
        .collect();
    (found, body_start)
}

/// The entries of `folders`, in the order they are written.
///
/// An item that is no `path: name` pair keeps its text as the path, so that the check reports it.
pub(super) fn folders(text: &str) -> Vec<FolderName> {
    items(&block(text).unwrap_or_default(), "folders:", ['{', '}'])
        .into_iter()
        .map(|(line, item)| {
            let (path, name) = item.split_once(':').unwrap_or((item, ""));
            FolderName {
                path: unquote(path),
                name: unquote(name).trim_end_matches('/').to_owned(),
                line,
            }
        })
        .collect()
}

/// The numbered lines between the marks of the front matter, or `None` when it is absent or never closes.
fn block(text: &str) -> Option<Vec<(usize, &str)>> {
    let mut lines = text.lines().enumerate();
    if lines.next()?.1.trim_end() != "---" {
        return None;
    }
    let mut found = Vec::new();
    for (index, line) in lines {
        if line.trim_end() == "---" {
            return Some(found);
        }
        found.push((index + 1, line));
    }
    None
}

/// The items of a key, written on its own line between `marks` or as a block under it.
fn items<'a>(lines: &[(usize, &'a str)], key: &str, marks: [char; 2]) -> Vec<(usize, &'a str)> {
    let mut found = Vec::new();
    let mut in_block = false;
    for &(number, line) in lines {
        let item = line.trim();
        if let Some(value) = line.strip_prefix(key) {
            let value = value.trim();
            in_block = value.is_empty();
            match value
                .strip_prefix(marks[0])
                .and_then(|value| value.strip_suffix(marks[1]))
            {
                Some(inline) => found.extend(inline.split(',').map(|item| (number, item.trim()))),
                None => found.push((number, value)),
            }
        } else if in_block && (line.starts_with(' ') || item.starts_with("- ")) {
            if !item.starts_with('#') {
                found.push((number, item));
            }
        } else {
            in_block = false;
        }
    }
    found.retain(|(_, item)| !item.is_empty());
    found
}

fn unquote(value: &str) -> String {
    value.trim().trim_matches(['"', '\'']).to_owned()
}

#[cfg(test)]
mod tests {
    use super::{covers, folders};

    fn patterns(text: &str) -> Vec<String> {
        covers(text)
            .0
            .into_iter()
            .map(|cover| cover.pattern)
            .collect()
    }

    #[test]
    fn reads_an_inline_and_a_block_list() {
        assert_eq!(
            patterns("---\ncovers: [src/a/**, \"src/b.rs\"]\n---\n# A\n"),
            ["src/a/**", "src/b.rs"]
        );
        assert_eq!(
            patterns("---\ntitle: x\ncovers:\n  - src/a/**\n  - src/b.rs\nother: y\n---\n"),
            ["src/a/**", "src/b.rs"]
        );
    }

    #[test]
    fn covers_nothing_without_a_closed_front_matter() {
        assert!(patterns("# A\ncovers: [src/**]\n").is_empty());
        assert!(patterns("---\ncovers: [src/**]\n").is_empty());
        assert_eq!(covers("---\ncovers: [a]\n---\n# A\n").1, 4);
    }

    #[test]
    fn reads_the_folder_names_inline_and_as_a_block() {
        let names = |text: &str| -> Vec<(String, String, usize)> {
            folders(text)
                .into_iter()
                .map(|entry| (entry.path, entry.name, entry.line))
                .collect()
        };
        let pair = |path: &str, name: &str, line| (path.to_owned(), name.to_owned(), line);
        assert_eq!(
            names(
                "---\nfolders:\n  # the docs are in Portuguese\n  system: sistema/\n  \"specs\": 'specs'\ntitle: x\n---\n"
            ),
            [pair("system", "sistema", 4), pair("specs", "specs", 5)]
        );
        assert_eq!(
            names("---\nfolders: {system: sistema, product: produto}\n---\n"),
            [pair("system", "sistema", 2), pair("product", "produto", 2)]
        );
        assert_eq!(
            names("---\nfolders: sistema\n---\n"),
            [pair("sistema", "", 2)]
        );
    }
}
