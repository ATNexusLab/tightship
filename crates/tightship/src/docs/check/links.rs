//! Checks Markdown link destinations and caches anchors in linked documents.

use std::collections::{HashMap, HashSet, hash_map::Entry};

use super::super::{
    Error,
    folders::inside,
    markdown::{self, Parsed},
    repository::{Doc, Repository},
};

/// Reuses anchors from checked docs and loads linked Markdown files on demand.
pub(super) struct LinkCheck<'a> {
    repository: &'a Repository,
    docs: &'a HashMap<&'a str, Parsed>,
    presentation: &'a str,
    linked_anchors: HashMap<String, HashSet<String>>,
}

impl<'a> LinkCheck<'a> {
    /// Keeps the links of the docs under `presentation` inside that folder.
    pub(super) fn new(
        repository: &'a Repository,
        docs: &'a HashMap<&'a str, Parsed>,
        presentation: &'a str,
    ) -> Self {
        Self {
            repository,
            docs,
            presentation,
            linked_anchors: HashMap::new(),
        }
    }

    /// The problem with a link, if its file or its anchor does not exist or it leaves the presentation docs.
    ///
    /// # Errors
    ///
    /// When a linked Markdown file cannot be read.
    pub(super) fn check(&mut self, doc: &Doc, target: &str) -> Result<Option<String>, Error> {
        if target.contains("://") || target.starts_with("mailto:") {
            return Ok(None);
        }
        let (path, anchor) = target.split_once('#').unwrap_or((target, ""));
        let path = path.replace("%20", " ");
        let resolved = if path.is_empty() {
            Some(doc.path.clone())
        } else {
            resolve(&doc.path, &path)
        };
        let stays = |path: &str| inside(path, self.presentation).is_some();
        if stays(&doc.path) && !resolved.as_deref().is_some_and(stays) {
            return Ok(Some(format!(
                "link to {target}: leaves the presentation docs, which are sent on their own"
            )));
        }
        let Some(resolved) = resolved else {
            return Ok(Some(format!("link to {target} leaves the repository")));
        };
        if !exists(self.repository, &resolved) {
            return Ok(Some(format!("link to {target}: no such file")));
        }
        if anchor.is_empty() || !resolved.ends_with(".md") {
            return Ok(None);
        }
        let anchors = match self.docs.get(resolved.as_str()) {
            Some(parsed) => &parsed.anchors,
            None => match self.linked_anchors.entry(resolved) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    let text = self.repository.read(entry.key())?;
                    entry.insert(markdown::parse(&text, 1).anchors)
                }
            },
        };
        Ok((!anchors.contains(anchor)).then(|| format!("link to {target}: no anchor #{anchor}")))
    }
}

/// The path from the root that a link written in `doc` points at, or `None` when it leaves the root.
pub(super) fn resolve(doc: &str, link: &str) -> Option<String> {
    let mut parts: Vec<&str> = if link.starts_with('/') {
        Vec::new()
    } else {
        doc.rsplit_once('/')
            .map_or_else(Vec::new, |(folder, _)| folder.split('/').collect())
    };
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
pub(super) fn exists(repository: &Repository, path: &str) -> bool {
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
