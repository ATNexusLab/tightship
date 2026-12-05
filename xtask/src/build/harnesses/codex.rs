//! What the Codex plugin adds to the shared layout: native skills and local installation metadata.

use std::io;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::build::check::content::{Content, Kind, Piece};
use crate::build::harness::Harness;
use crate::build::render;
use crate::build::render::binary::Binary;
use crate::build::render::contract::Part;

const LAUNCHER: &str = "Use the absolute path to `../../bin/tightship` on macOS or Linux, or \
     `../../bin/tightship.cmd` on Windows, relative to this skill file. Quote the launcher path and \
     keep the command's working directory.";

/// Renders a Codex plugin into staging and returns its path and file count.
///
/// # Errors
///
/// When a piece cannot be rendered or a file cannot be written.
pub fn render(
    root: &Path,
    harness: &Harness,
    content: &Content,
    parts: &[Part],
    binaries: &[Binary],
) -> io::Result<(PathBuf, usize)> {
    let plugin = &harness.plugin;
    let manifest = render::pretty_json(&json!({
        "name": plugin.name,
        "version": crate::workspace::version(root)?,
        "description": plugin.description,
        "author": { "name": plugin.author },
        "repository": plugin.repository,
        "license": plugin.license,
        "skills": "./skills/",
    }))?;
    let contract_parts: Vec<&str> = parts.iter().map(|part| part.file.as_str()).collect();
    let installation = render::pretty_json(&json!({
        "command": harness.install.command,
        "home_environment": "CODEX_HOME",
        "manifest": harness.dist.manifest,
        "marketplace_file": ".agents/plugins/marketplace.json",
        "marketplace": {
            "name": plugin.name,
            "plugins": [{
                "name": plugin.name,
                "source": { "source": "local", "path": "" },
            }],
        },
        "hooks_file": "hooks.json",
        "session_start": {
            "hooks": [{ "type": "command", "command": "", "additionalContextLimit": 0 }],
        },
        "contract_parts": contract_parts,
    }))?;
    let mut extra = vec![("local-install.json".to_owned(), installation)];
    if !parts.is_empty() {
        extra.push(("skills/contract/SKILL.md".to_owned(), contract_skill(parts)));
    }
    let layout = render::Layout {
        manifest,
        commands_as_files: false,
        document,
        extra,
    };
    render::assemble(root, harness, content, parts, binaries, layout)
}

fn document(piece: &Piece, harness: &Harness) -> io::Result<String> {
    let mut document = render::document(piece, harness, &[])?;
    if piece.kind != Kind::Agent && piece.body.contains("`tightship ") {
        document.push_str(&format!(
            "\nWhen running a `tightship` command from these instructions, resolve the installed launcher.\n{LAUNCHER}\n"
        ));
    }
    if piece.kind == Kind::Command && piece.name == "handoff" {
        document.push_str(
            "\nBefore running any handoff or sync step, run `tightship options disabled memory` through \
             the installed launcher. If it writes a diagnostic to stderr, show it and stop. Exit 0 means \
             memory is off. Follow the memory-off instruction above. Exit 1 means memory is on. \
             For any other exit code, report the failure and stop.\n",
        );
    }
    Ok(document)
}

fn contract_skill(parts: &[Part]) -> String {
    let commands = parts
        .iter()
        .map(|part| format!("- `tightship hook contract-part {}`\n", part.file))
        .collect::<String>();
    format!(
        "---\nname: contract\ndescription: Reload the enabled Tightship working contract on request.\n---\n\n\
         Run these commands in order and follow the contract text they return. Empty output means the \
         corresponding text is disabled.\n{LAUNCHER}\n\n{commands}"
    )
}
