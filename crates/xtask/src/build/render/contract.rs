//! Packs the working contract into parts that fit each harness's limit per session-start hook.

use crate::build::check::content::{after_front_matter_opening, split_front_matter};
use crate::build::check::headings::Fence;
use crate::build::check::options::OptionsFile;
use crate::build::harness::{ContractLimits, Harness};
use crate::build::render::tokens;
use crate::diagnostics::Diagnostic;

/// Where the canonical contract lives.
pub const PATH: &str = "plugin/content/contract.md";

/// The contract file, with its outline when it parsed with no problem.
#[derive(Clone)]
pub struct Contract {
    pub path: String,
    pub text: String,
    is_overridden: bool,
    outline: Option<Outline>,
}

#[derive(Clone)]
struct Outline {
    title: String,
    title_line: usize,
    preamble: String,
    sections: Vec<Section>,
    gated: Vec<(String, String)>,
}

#[derive(Clone)]
struct Section {
    heading: String,
    line: usize,
    text: String,
}

/// One file of the packed contract and the option that gates it, if any.
pub struct Part {
    pub file: String,
    pub text: String,
    pub gate: Option<String>,
}

/// Reads the contract's front matter and sections, reporting each problem as a diagnostic.
pub fn read(
    path: &str,
    text: &str,
    options: Option<&OptionsFile>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Contract {
    let text = text.replace("\r\n", "\n");
    let found_before = diagnostics.len();
    let outline = outline(path, &text, options, diagnostics);
    Contract {
        path: path.to_owned(),
        is_overridden: false,
        outline: outline.filter(|_| diagnostics.len() == found_before),
        text,
    }
}

/// Reads a contract merged with the override at `path`, whose problems have no line of their own.
pub fn read_overridden(
    path: &str,
    text: &str,
    options: Option<&OptionsFile>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Contract {
    Contract {
        is_overridden: true,
        ..read(path, text, options, diagnostics)
    }
}

impl Contract {
    /// Whether the file parsed with no problem.
    pub fn is_valid(&self) -> bool {
        self.outline.is_some()
    }

    /// Each section an option turns off, with that option.
    pub fn gated(&self) -> &[(String, String)] {
        self.outline
            .as_ref()
            .map_or(&[], |outline| outline.gated.as_slice())
    }

    fn problem_at(&self, line: usize, message: String) -> Diagnostic {
        if self.is_overridden {
            Diagnostic::in_file(&self.path, message)
        } else {
            Diagnostic::at_line(&self.path, line, message)
        }
    }
}

fn outline(
    path: &str,
    text: &str,
    options: Option<&OptionsFile>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<Outline> {
    let (gated, body, body_line) = match split_front_matter(text) {
        Some((front_matter, body, body_line)) => {
            (gates(path, front_matter, diagnostics)?, body, body_line)
        }
        None if after_front_matter_opening(text).is_some() => {
            diagnostics.push(Diagnostic::in_file(
                path,
                "front matter: no closing +++".to_owned(),
            ));
            return None;
        }
        None => (Vec::new(), text, 1),
    };
    let Some(mut outline) = scan_body(body, body_line) else {
        diagnostics.push(Diagnostic::in_file(
            path,
            "the contract opens with no # title".to_owned(),
        ));
        return None;
    };
    check_gated(path, &gated, &outline.sections, options, diagnostics);
    outline.gated = gated;
    Some(outline)
}

fn scan_body(body: &str, body_line: usize) -> Option<Outline> {
    let mut title = None;
    let mut preamble = Vec::new();
    let mut sections: Vec<Section> = Vec::new();
    let mut fence = Fence::default();
    for (index, line) in body.split('\n').enumerate() {
        let is_text = fence.is_text(line);
        if title.is_none() {
            if line.trim().is_empty() {
                continue;
            }
            let heading = line.strip_prefix("# ").filter(|_| is_text)?;
            title = Some((heading.trim().to_owned(), body_line + index));
            continue;
        }
        let heading = line.strip_prefix("## ").filter(|_| is_text);
        match (heading, sections.last_mut()) {
            (Some(heading), _) => sections.push(Section {
                heading: heading.trim().to_owned(),
                line: body_line + index,
                text: format!("{line}\n"),
            }),
            (None, Some(section)) => section.text.push_str(&format!("{line}\n")),
            (None, None) => preamble.push(line),
        }
    }
    let (title, title_line) = title?;
    for section in &mut sections {
        section.text = section.text.trim_end().to_owned();
    }
    Some(Outline {
        title,
        title_line,
        preamble: preamble.join("\n").trim().to_owned(),
        sections,
        gated: Vec::new(),
    })
}

fn check_gated(
    path: &str,
    gated: &[(String, String)],
    sections: &[Section],
    options: Option<&OptionsFile>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for (heading, option) in gated {
        if !sections.iter().any(|section| section.heading == *heading) {
            diagnostics.push(Diagnostic::in_file(
                path,
                format!(
                    "front matter: [gated] names the section \"{heading}\", which the file does not have"
                ),
            ));
        }
        if !crate::build::check::options::declared(options, option) {
            diagnostics.push(Diagnostic::in_file(
                path,
                format!(
                    "front matter: the section \"{heading}\" is gated by \"{option}\", which plugin/content/options.toml does not declare"
                ),
            ));
        }
    }
}

fn gates(
    path: &str,
    front_matter: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<Vec<(String, String)>> {
    let mut reject = |reason: String| {
        diagnostics.push(Diagnostic::in_file(path, format!("front matter: {reason}")));
    };
    let table: toml::Table = match front_matter.parse() {
        Ok(table) => table,
        Err(error) => {
            reject(error.message().to_owned());
            return None;
        }
    };
    let mut gated = Vec::new();
    let mut is_valid = true;
    for (key, value) in table {
        let entries = match (key.as_str(), value) {
            ("gated", toml::Value::Table(entries)) => entries,
            ("gated", _) => {
                reject("[gated] is not a table".to_owned());
                is_valid = false;
                continue;
            }
            _ => {
                reject(format!("unknown key \"{key}\""));
                is_valid = false;
                continue;
            }
        };
        for (heading, option) in entries {
            match option {
                toml::Value::String(option) => gated.push((heading, option)),
                _ => {
                    reject(format!(
                        "[gated] maps \"{heading}\" to something other than an option name"
                    ));
                    is_valid = false;
                }
            }
        }
    }
    is_valid.then_some(gated)
}

struct Block<'contract> {
    subject: String,
    line: usize,
    text: String,
    gate: Option<&'contract str>,
    heading: &'contract str,
}

const MOST_CHARACTERS: usize = 8000;

/// Packs the contract for one harness: numbered parts first, then one part per gating option.
pub fn pack(
    contract: &Contract,
    harness: &Harness,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<Part> {
    let Some(outline) = &contract.outline else {
        return Vec::new();
    };
    let Some(table) = &harness.contract else {
        diagnostics.push(Diagnostic::in_file(
            &format!("plugin/harnesses/{}/harness.toml", harness.name),
            format!("{} exists, so [contract] limit is required", contract.path),
        ));
        return Vec::new();
    };
    let blocks = blocks(outline, harness);
    let mut parts = ungated_parts(
        contract,
        harness,
        table,
        &outline.title,
        &blocks,
        diagnostics,
    );
    parts.extend(gated_parts(
        contract,
        harness,
        table.limit,
        outline,
        &blocks,
        diagnostics,
    ));
    let count: usize = parts.iter().map(|part| length(&part.text)).sum();
    if count > MOST_CHARACTERS {
        diagnostics.push(Diagnostic::in_file(
            &contract.path,
            format!(
                "the contract renders to {count} characters with every option on; NFR-PERF-03 allows {MOST_CHARACTERS}"
            ),
        ));
    }
    parts
}

fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

fn compose(title_line: &str, blocks: &[&Block]) -> String {
    let texts: Vec<&str> = blocks.iter().map(|block| block.text.as_str()).collect();
    format!("{title_line}\n\n{}\n", texts.join("\n\n"))
}

fn blocks<'contract>(outline: &'contract Outline, harness: &Harness) -> Vec<Block<'contract>> {
    let preamble = Block {
        subject: "the preamble".to_owned(),
        line: outline.title_line,
        text: tokens::substitute(&outline.preamble, harness).0,
        gate: None,
        heading: "",
    };
    let sections = outline.sections.iter().map(|section| Block {
        subject: format!("the section \"{}\"", section.heading),
        line: section.line,
        text: tokens::substitute(&section.text, harness).0,
        gate: outline
            .gated
            .iter()
            .find(|(heading, _)| *heading == section.heading)
            .map(|(_, option)| option.as_str()),
        heading: &section.heading,
    });
    std::iter::once(preamble)
        .filter(|block| !block.text.is_empty())
        .chain(sections)
        .collect()
}

fn ungated_parts(
    contract: &Contract,
    harness: &Harness,
    table: &ContractLimits,
    title: &str,
    blocks: &[Block],
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<Part> {
    let title = tokens::substitute(title, harness).0;
    let title_line = |number: usize, total: usize| {
        let heading = format!("# {title} ({number}/{total})");
        match &table.compaction_notice {
            Some(notice) if number == 1 => format!("{heading}\n\n{notice}"),
            _ => heading,
        }
    };
    let ungated: Vec<&Block> = blocks.iter().filter(|block| block.gate.is_none()).collect();
    let pack_with = |total: usize| {
        let mut groups: Vec<Vec<&Block>> = Vec::new();
        for block in &ungated {
            let title_line = title_line(groups.len().max(1), total);
            let joins = groups.last().is_some_and(|group| {
                let candidate: Vec<&Block> = group.iter().copied().chain([*block]).collect();
                length(&compose(&title_line, &candidate)) <= table.limit
            });
            match groups.last_mut() {
                Some(group) if joins => group.push(block),
                _ => groups.push(vec![block]),
            }
        }
        groups
    };
    // The title carries the number of parts, so packing repeats until that number holds.
    let mut total = 1;
    let mut groups = pack_with(total);
    while groups.len() != total {
        total = groups.len();
        groups = pack_with(total);
    }
    let mut parts = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        let number = index + 1;
        let text = compose(&title_line(number, total), group);
        let count = length(&text);
        if count > table.limit {
            let block = group[0];
            diagnostics.push(contract.problem_at(
                block.line,
                format!(
                    "{} renders to {count} characters with its title; {} takes at most {} per hook",
                    block.subject, harness.name, table.limit
                ),
            ));
        }
        parts.push(Part {
            file: format!("part-{number}.md"),
            text,
            gate: None,
        });
    }
    parts
}

fn gated_parts(
    contract: &Contract,
    harness: &Harness,
    limit: usize,
    outline: &Outline,
    blocks: &[Block],
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<Part> {
    let title = tokens::substitute(&outline.title, harness).0;
    let mut options: Vec<&str> = Vec::new();
    for (_, option) in &outline.gated {
        if !options.contains(&option.as_str()) {
            options.push(option);
        }
    }
    let mut parts = Vec::new();
    for option in options {
        let group: Vec<&Block> = blocks
            .iter()
            .filter(|block| block.gate == Some(option))
            .collect();
        let headings: Vec<String> = group
            .iter()
            .map(|block| tokens::substitute(block.heading, harness).0)
            .collect();
        let text = compose(&format!("# {title} ({})", headings.join(", ")), &group);
        let count = length(&text);
        if count > limit {
            diagnostics.push(Diagnostic::in_file(
                &contract.path,
                format!(
                    "the sections gated by \"{option}\" render to {count} characters with their title; {} takes at most {limit} per hook",
                    harness.name
                ),
            ));
        }
        parts.push(Part {
            file: format!("{option}.md"),
            text,
            gate: Some(option.to_owned()),
        });
    }
    parts
}
