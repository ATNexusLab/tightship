//! Checks Markdown link destinations and caches anchors in linked documents.

use std::collections::HashMap;

use crate::failure::Failure;

use super::super::{
    Doc, Repository,
    markdown::{self, Parsed},
};

/// The problem with a link, if its file or its anchor does not exist.
pub(super) fn check_link(
    repository: &Repository,
    doc: &Doc,
    target: &str,
    parsed: &HashMap<&str, Parsed>,
    outside: &mut HashMap<String, Parsed>,
) -> Result<Option<String>, Failure> {
    if target.contains("://") || target.starts_with("mailto:") {
        return Ok(None);
    }
    let (path, anchor) = target.split_once('#').unwrap_or((target, ""));
    let path = path.replace("%20", " ");
    let resolved = if path.is_empty() {
        doc.path.clone()
    } else {
        let Some(resolved) = resolve(&doc.path, &path) else {
            return Ok(Some(format!("link to {target} leaves the repository")));
        };
        resolved
    };
    if !exists(repository, &resolved) {
        return Ok(Some(format!("link to {target}: no such file")));
    }
    if anchor.is_empty() || !resolved.ends_with(".md") {
        return Ok(None);
    }
    let anchors = match parsed.get(resolved.as_str()) {
        Some(parsed) => &parsed.anchors,
        None => {
            if !outside.contains_key(&resolved) {
                let text = repository.read(&resolved)?;
                outside.insert(resolved.clone(), markdown::parse(&text, 1));
            }
            &outside[&resolved].anchors
        }
    };
    Ok((!anchors.contains(anchor)).then(|| format!("link to {target}: no anchor #{anchor}")))
}

/// The path from the root that a link written in `doc` points at, or `None` when it leaves the root.
pub(super) fn resolve(doc: &str, link: &str) -> Option<String> {
    let mut parts: Vec<&str> = match link.strip_prefix('/') {
        Some(_) => Vec::new(),
        None => doc.split('/').collect(),
    };
    if !link.starts_with('/') {
        parts.pop();
    }
    for part in link.trim_start_matches('/').split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// Whether the repository holds the path as a file or as a folder of files.
fn exists(repository: &Repository, path: &str) -> bool {
    let folder = format!("{}/", path.trim_end_matches('/'));
    repository
        .files
        .iter()
        .any(|file| file == path || file.starts_with(&folder) || path.is_empty())
}

#[cfg(test)]
mod tests {
    use super::resolve;

    #[test]
    fn resolves_links_from_the_doc() {
        assert_eq!(
            resolve("docs/a/b.md", "../c.md").as_deref(),
            Some("docs/c.md")
        );
        assert_eq!(
            resolve("docs/a/b.md", "/README.md").as_deref(),
            Some("README.md")
        );
        assert_eq!(resolve("docs/b.md", "../../x.md"), None);
    }
}
