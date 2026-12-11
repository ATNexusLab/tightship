//! Coordinates one independent verification and emits its structured verdict.

mod provider;
mod shell;
mod verdict;
mod workspace;

use self::{provider::Provider, workspace::Workspace};
use crate::system::env as plugin_env;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, Read},
    path::Path,
};

pub(crate) use shell::{probe, serve};

/// Verifies the claim read from stdin and emits one JSON verdict.
pub(crate) fn run() {
    let verdict = verify().unwrap_or_else(|error| {
        json!({
            "verdict": "unverifiable",
            "attacks_run": [],
            "confidence": "low",
            "reason": error.to_string(),
            "to_pass": null,
        })
    });
    println!("{verdict}");
}

fn verify() -> io::Result<Value> {
    let mut claim = String::new();
    io::stdin().read_to_string(&mut claim)?;
    if claim.trim().is_empty() {
        return Err(io::Error::other("provide one claim on standard input"));
    }
    let plugin = plugin_env::variable("TIGHTSHIP_ROOT")
        .map_err(|error| io::Error::other(error.to_string()))?;
    let instructions = fs::read_to_string(
        Path::new(&plugin)
            .join("agents")
            .join("adversarial-verifier.md"),
    )?;
    let (_, instructions) = instructions
        .strip_prefix("---\n")
        .and_then(|document| document.split_once("\n---\n"))
        .ok_or_else(|| io::Error::other("invalid packaged verifier instructions"))?;
    let provider = Provider::load(&plugin)?;
    let binary = env::current_exe()?;
    let workspace = Workspace::prepare(&env::current_dir()?, &provider.permissions)?;
    shell::preflight(&provider, &binary, &workspace.copy, &workspace.shell_home)?;
    let verdict = provider::dispatch(&provider, &binary, &workspace, instructions, &claim)?;
    workspace.close()?;
    Ok(verdict)
}
