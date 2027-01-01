//! The paths of the docs structure, and the repository's own names for them.

use super::front_matter::{self, FolderName};
use super::repository::DOCS;

/// The doc whose front matter names the folders.
pub(super) const INDEX: &str = "docs/README.md";

/// Every path `folders` can name, as the docs skill lists them, besides the `diagrams` of each folder.
const STRUCTURE: [&str; 43] = [
    "presentation",
    "presentation/scope.md",
    "presentation/features.md",
    "presentation/how-it-works.md",
    "presentation/technical-sheet.md",
    "presentation/manual",
    "presentation/manual/getting-started.md",
    "presentation/manual/environments.md",
    "presentation/assets",
    "product",
    "product/processes",
    "product/requirements",
    "product/requirements/functional",
    "product/requirements/non-functional",
    "product/requirements/overview.md",
    "product/requirements/business-rules.md",
    "product/requirements/glossary.md",
    "product/requirements/permissions.md",
    "product/requirements/open-questions.md",
    "product/design",
    "product/design/brand",
    "product/design/pages",
    "product/design/tokens.md",
    "product/roadmap",
    "product/roadmap/sprints",
    "product/roadmap/estimation.md",
    "system",
    "system/architecture",
    "system/architecture/building-blocks",
    "system/architecture/runtime",
    "system/architecture/concepts",
    "system/architecture/deployment.md",
    "system/architecture/risks.md",
    "system/data-model",
    "system/data-model/access-patterns.md",
    "system/data-model/storage.md",
    "specs",
    "decisions",
    "guides",
    "assets",
    "assets/templates",
    "assets/stylesheets",
    "assets/javascripts",
];

/// The names the repository gives to the paths of the structure; a path with no name keeps its own.
pub(super) struct Folders {
    pub entries: Vec<FolderName>,
}

impl Folders {
    /// Reads the names from the text of the docs index.
    pub(super) fn read(index: &str) -> Self {
        Self {
            entries: front_matter::folders(index),
        }
    }

    /// Where the repository keeps a path of the structure, from its root.
    ///
    /// The closest entry applies: a path with none of its own takes the name of the folder it sits in.
    pub(super) fn locate(&self, path: &str) -> String {
        let closest = self
            .entries
            .iter()
            .filter_map(|entry| Some((entry, inside(path, &entry.path)?)))
            .min_by_key(|(_, rest)| rest.len());
        match closest {
            Some((entry, rest)) => format!("{DOCS}{}{rest}", entry.name),
            None => format!("{DOCS}{path}"),
        }
    }
}

/// Whether the structure has the path.
pub(super) fn is_known(path: &str) -> bool {
    let folder = path.strip_suffix("/diagrams").unwrap_or(path);
    STRUCTURE.contains(&folder)
}

/// What follows `folder` in a path that is the folder or sits in it.
pub(super) fn inside<'a>(path: &'a str, folder: &str) -> Option<&'a str> {
    path.strip_prefix(folder)
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::Folders;

    #[test]
    fn locates_a_path_by_its_closest_entry() {
        let folders = Folders::read(
            "---\nfolders:\n  product: produto\n  product/roadmap: plano\n---\n\n# Docs\n",
        );
        assert_eq!(folders.locate("product/design"), "docs/produto/design");
        assert_eq!(
            folders.locate("product/roadmap/sprints"),
            "docs/plano/sprints"
        );
        assert_eq!(folders.locate("system"), "docs/system");
    }
}
