//! Defines the arguments and help text for the Tightship commands.

use crate::{install, vault};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// The usage text printed for `--help` and named by a usage failure.
pub(crate) const USAGE: &str = "\
Usage: tightship vault path
       tightship vault init <folder>
       tightship vault search [--everywhere] <term>...
       tightship vault new [--scope <scope|all>] --type <preference|decision|gotcha|project>
                           --title <title> --why <line> --source <user|session|repo>
                           [--tags <a,b>] [--pin] [--created <YYYY-MM-DD>] < body
       tightship vault lint
       tightship vault sync
       tightship vault handoff release --title <title> < body
       tightship vault handoff claim
       tightship status-line render
       tightship options set <name> <value>
       tightship options list
       tightship options reset
       tightship options disabled <name>
       tightship docs check
       tightship docs affected [--base <revision>]
       tightship hook contract-part <file>
       tightship hook map
       tightship hook clean
       tightship verifier < claim
       tightship update";

#[derive(Parser)]
#[command(name = "tightship")]
pub(super) struct Arguments {
    #[command(subcommand)]
    pub(super) area: Area,
}

#[derive(Subcommand)]
pub(super) enum Area {
    #[command(subcommand)]
    Vault(VaultCommand),
    #[command(subcommand)]
    Hook(HookCommand),
    #[command(subcommand)]
    StatusLine(StatusLineCommand),
    #[command(subcommand)]
    Options(OptionsCommand),
    #[command(subcommand)]
    Docs(DocsCommand),
    Update,
    Verifier,
    #[command(hide = true)]
    VerifierShell {
        provider: PathBuf,
        copy: PathBuf,
        home: PathBuf,
    },
    #[command(hide = true)]
    VerifierProbe {
        inside: PathBuf,
        outside: PathBuf,
    },
    #[command(hide = true)]
    InstallLocal(install::Arguments),
    UninstallLocal {
        home: PathBuf,
    },
}

#[derive(Subcommand)]
pub(super) enum DocsCommand {
    Check,
    Affected {
        #[arg(long, value_name = "revision")]
        base: Option<String>,
    },
}

#[derive(Subcommand)]
pub(super) enum HookCommand {
    Start,
    Export,
    Checkpoint,
    StatusLine,
    ContractPart {
        file: String,
    },
    Map,
    Clean,
    Update,
    MarketplaceAutoUpdate,
    DispatchInstalled,
    InstalledSession,
    #[command(hide = true)]
    InstalledContext {
        #[arg(long)]
        notice: Option<String>,
    },
}

#[derive(Subcommand)]
pub(super) enum StatusLineCommand {
    Render,
}

#[derive(Subcommand)]
pub(super) enum OptionsCommand {
    Set { name: String, value: String },
    List,
    Reset,
    Disabled { name: String },
}

#[derive(Subcommand)]
pub(super) enum VaultCommand {
    Path,
    Init {
        #[arg(value_name = "folder")]
        folder: PathBuf,
    },
    Search {
        #[arg(long)]
        everywhere: bool,
        #[arg(value_name = "term", required = true)]
        terms: Vec<String>,
    },
    New(vault::NewNoteArguments),
    Lint,
    Sync,
    #[command(subcommand)]
    Handoff(vault::HandoffCommand),
}
