//! `tightship docs check`: reports where the docs drifted from the repository.

mod links;
mod references;

use std::collections::{BTreeSet, HashMap};

use self::links::{LinkCheck, exists};
use self::references::ReferenceCheck;

use super::markdown::{self, Parsed};
use super::{
    Error,
    folders::{self, Folders, inside},
    repository::{DOCS, Doc, Repository},
};

const MARKERS: [&str; 3] = ["TODO", "FIXME", "TBD"];

/// One problem a doc has, on one line.
pub(crate) struct Finding {
    pub(crate) path: String,
    pub(crate) line: usize,
    pub(crate) problem: String,
}

/// The total documents checked and their findings in presentation order.
pub(crate) struct Report {
    pub(crate) document_count: usize,
    pub(crate) findings: Vec<Finding>,
}

/// Where the repository keeps the docs that have rules of their own.
struct Places {
    presentation: String,
    manual_index: String,
    system: String,
    history: [String; 2],
}

/// Checks the repository and returns its sorted diagnostics.
///
/// # Errors
///
/// When Git fails or a document cannot be read.
pub(crate) fn run() -> Result<Report, Error> {
    let repository = Repository::open()?;
    let docs = repository.docs()?;
    let parsed: HashMap<&str, Parsed> = docs
        .iter()
        .map(|doc| {
            (
                doc.path.as_str(),
                markdown::parse(&doc.text, doc.body_start),
            )
        })
        .collect();
    let index = docs.iter().find(|doc| doc.path == folders::INDEX);
    let names = Folders::read(index.map_or("", |doc| &doc.text));
    let places = Places {
        presentation: names.locate("presentation"),
        manual_index: names.locate("presentation/manual") + "/README.md",
        system: names.locate("system"),
        history: ["specs", "product/roadmap/sprints"].map(|path| names.locate(path)),
    };
    let mut links = LinkCheck::new(&repository, &parsed, &places.presentation);
    let mut references = ReferenceCheck::new(&repository, &docs)?;
    let mut findings = check_names(&repository, &names);
    let mut paths = Vec::new();
    for doc in &docs {
        let own = &parsed[doc.path.as_str()];
        for link in &own.links {
            if let Some(problem) = links.check(doc, &link.text)? {
                findings.push(found(doc, link.line, problem));
            }
        }
        if places
            .history
            .iter()
            .any(|folder| inside(&doc.path, folder).is_some())
        {
            continue;
        }
        markers(doc, own, &mut findings);
        let covered = check_coverage(&repository, doc, &places, &mut findings);
        if !doc.covers.is_empty() {
            let result = references.check(doc, own, &covered)?;
            findings.extend(result.findings);
            paths.extend(result.paths);
        }
    }
    let candidates: Vec<&str> = paths
        .iter()
        .map(|reference| reference.path.as_str())
        .collect();
    let ignored = repository.ignored(&candidates)?;
    findings.extend(
        paths
            .into_iter()
            .filter(|reference| !ignored.contains(&reference.path))
            .map(|reference| reference.finding),
    );
    findings.sort_by(|left, right| (&left.path, left.line).cmp(&(&right.path, right.line)));
    Ok(Report {
        document_count: docs.len(),
        findings,
    })
}

/// The entries of `folders` that name no path of the structure, or nothing the repository has.
fn check_names(repository: &Repository, names: &Folders) -> Vec<Finding> {
    names
        .entries
        .iter()
        .filter_map(|entry| {
            let problem = if !folders::is_known(&entry.path) {
                format!(
                    "`folders` has the key `{}`, which is not a path of the docs structure",
                    entry.path
                )
            } else if entry.name.is_empty() || !exists(repository, &format!("{DOCS}{}", entry.name))
            {
                format!(
                    "`folders` names `{}`, which does not exist under `docs/`",
                    entry.name
                )
            } else {
                return None;
            };
            Some(Finding {
                path: folders::INDEX.to_owned(),
                line: entry.line,
                problem,
            })
        })
        .collect()
}

fn found(doc: &Doc, line: usize, problem: String) -> Finding {
    Finding {
        path: doc.path.clone(),
        line,
        problem,
    }
}

fn markers(doc: &Doc, parsed: &Parsed, findings: &mut Vec<Finding>) {
    for item in &parsed.prose {
        for word in item.text.split(|c: char| !c.is_ascii_alphanumeric()) {
            if MARKERS.contains(&word) {
                findings.push(found(
                    doc,
                    item.line,
                    format!("{word} marker left in the doc"),
                ));
            }
        }
    }
}

fn check_coverage<'a>(
    repository: &'a Repository,
    doc: &Doc,
    places: &Places,
    findings: &mut Vec<Finding>,
) -> Vec<&'a str> {
    let mut covered = BTreeSet::new();
    for cover in &doc.covers {
        let mut matching = repository
            .files
            .iter()
            .map(String::as_str)
            .filter(|path| cover.matches(path))
            .peekable();
        if matching.peek().is_none() {
            findings.push(found(
                doc,
                cover.line,
                format!("covers `{}`, which matches no file", cover.pattern),
            ));
        }
        covered.extend(matching);
    }
    if doc.covers.is_empty() {
        let is_index = doc.path.ends_with("/README.md");
        if inside(&doc.path, &places.system).is_some() && !is_index {
            findings.push(found(
                doc,
                1,
                "covers no code; list the paths it describes under `covers` in its front matter"
                    .to_owned(),
            ));
        }
        if inside(&doc.path, &places.presentation).is_some() && doc.path != places.manual_index {
            findings.push(found(
                doc,
                1,
                "covers no source; list the docs or code it was written from under `covers` in its front matter"
                    .to_owned(),
            ));
        }
    }
    covered.into_iter().collect()
}
