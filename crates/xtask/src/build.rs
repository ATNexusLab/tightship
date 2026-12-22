//! `cargo xtask build`: checks `plugin/content/` and `plugin/harnesses/`, then renders one plugin per harness into `dist/`.

mod check;
pub mod harness;
mod harnesses;
pub mod render;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::diagnostics::{Diagnostic, with_path};
use crate::diagnostics::{Failure, stop_on_errors};
use check::content::{Content, Kind};
use check::{content, identity, neutrality, references, skill_body};
use harnesses::{antigravity_cli, claude_code, codex, cursor};
use render::{binary, contract, installer, staging};

/// Builds every plugin and both installers, removing what a failed build left in `dist/`.
///
/// # Errors
///
/// When a check fails, or when a file cannot be read, compiled, or written.
pub fn run(root: &Path, prebuilt: Option<&Path>) -> Result<String, Failure> {
    let _lock = crate::files::lock_dist(root)?;
    let built = build_plugin(root, prebuilt);
    if built.is_err()
        && let Ok(folders) = harness::folders(root)
    {
        for folder in folders {
            let name = folder.file_name().unwrap_or_default().to_string_lossy();
            if let Err(error) = staging::discard(root, &name) {
                eprintln!("error: {error}");
            }
        }
    }
    built
}

fn build_plugin(root: &Path, prebuilt: Option<&Path>) -> Result<String, Failure> {
    let mut diagnostics = Vec::new();
    if let Some(folder) = prebuilt {
        println!("> Checking the binaries in {}", folder.display());
        binary::check_prebuilt(folder, &mut diagnostics);
        stop_on_errors(&mut diagnostics)?;
    }
    let (content, harnesses, contract_parts) = read_inputs(root, &mut diagnostics)?;
    stop_on_errors(&mut diagnostics)?;

    let binaries = match prebuilt {
        Some(folder) => {
            println!("> Copying the four binaries from {}", folder.display());
            binary::prebuilt(folder)
        }
        None => {
            let platform = binary::platform()?;
            println!("> Compiling tightship for {platform}");
            vec![binary::compile(platform)?]
        }
    };

    let terms = identity::terms(root, &mut diagnostics)?;
    let mut rendered = Vec::new();
    for (harness, parts) in harnesses.iter().zip(&contract_parts) {
        println!("> Rendering {} into dist/{}/", harness.name, harness.name);
        let (staging, files) = render_harness(root, harness, &content, parts, &binaries)?;
        skill_body::check_folder(&staging, harness, &content, &mut diagnostics)?;
        if let Some(terms) = &terms {
            println!("> Scanning dist/{}/ for identity terms", harness.name);
            identity::check_folder(
                &staging,
                &format!("dist/{}", harness.name),
                terms,
                &mut diagnostics,
            )?;
        }
        rendered.push((harness, staging, files));
    }
    println!("> Assembling the installers");
    let installers = installer::assemble(root, &harnesses)?;
    if let Some(terms) = &terms {
        println!("> Scanning the installers for identity terms");
        for (file, text) in &installers {
            identity::check_text(text, &format!("dist/{file}"), terms, &mut diagnostics);
        }
    }
    stop_on_errors(&mut diagnostics)?;

    let mut summaries = Vec::new();
    for (harness, staging, files) in &rendered {
        staging::publish(root, staging, &harness.name)?;
        summaries.push(format!(
            "{}\nTry it: {}",
            summary(&content, &harness.name, *files),
            harness.dist.try_it
        ));
    }
    let mut names = Vec::new();
    for (file, text) in installers {
        let target = root.join("dist").join(file);
        fs::write(&target, text).map_err(with_path(&target))?;
        names.push(format!("dist/{file}"));
    }
    summaries.push(format!("Built {}.", names.join(" and ")));
    Ok(summaries.join("\n"))
}

type Inputs = (Content, Vec<harness::Harness>, Vec<Vec<contract::Part>>);

fn read_inputs(root: &Path, diagnostics: &mut Vec<Diagnostic>) -> io::Result<Inputs> {
    println!("> Reading plugin/content/");
    let content = content::read(root, diagnostics)?;
    let harnesses = harness::read_all(root, diagnostics)?;
    if harnesses.is_empty() {
        diagnostics.push(Diagnostic::general(
            "no harnesses found in plugin/harnesses/".to_owned(),
        ));
    }

    println!("> Checking references and harness neutrality");
    references::check(&content, &harnesses, diagnostics);
    neutrality::check(&content, &harnesses, diagnostics);
    neutrality::check_binary_sources(root, &harnesses, diagnostics)?;

    let contract_parts = harnesses
        .iter()
        .map(|harness| {
            content.contract.as_ref().map_or_else(Vec::new, |contract| {
                println!("> Packing the contract for {}", harness.name);
                contract::pack(contract, harness, diagnostics)
            })
        })
        .collect();
    Ok((content, harnesses, contract_parts))
}

fn render_harness(
    root: &Path,
    harness: &harness::Harness,
    content: &Content,
    parts: &[contract::Part],
    binaries: &[binary::Binary],
) -> io::Result<(PathBuf, usize)> {
    match harness.name.as_str() {
        "claude-code" => claude_code::render(root, harness, content, parts, binaries),
        "antigravity-cli" => antigravity_cli::render(root, harness, content, parts, binaries),
        "codex" => codex::render(root, harness, content, parts, binaries),
        "cursor" => cursor::render(root, harness, content, parts, binaries),
        unknown => Err(io::Error::other(format!("unknown harness \"{unknown}\""))),
    }
}

fn summary(content: &Content, harness_name: &str, files: usize) -> String {
    let plural = |count: usize, noun: &str| {
        if count == 1 {
            format!("{count} {noun}")
        } else {
            format!("{count} {noun}s")
        }
    };
    let count = |kind: Kind| {
        let pieces = content.pieces.iter().filter(|piece| piece.kind == kind);
        plural(pieces.count(), kind.noun())
    };
    format!(
        "Built dist/{harness_name}/: {} ({}, {}, {}), {}.",
        plural(content.pieces.len(), "piece"),
        count(Kind::Skill),
        count(Kind::Command),
        count(Kind::Agent),
        plural(files, "file"),
    )
}
