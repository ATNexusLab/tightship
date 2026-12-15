//! Declares the command line and its help.

use crate::{docs, install, vault};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "tightship", bin_name = "tightship")]
pub(super) struct Arguments {
    #[command(subcommand)]
    pub(super) command: Command,
}

#[derive(Subcommand)]
pub(super) enum Command {
    #[command(subcommand, about = "Manage the memory vault")]
    Vault(VaultCommand),
    #[command(subcommand, about = "Run plugin hooks")]
    Hook(HookCommand),
    #[command(subcommand, about = "Check, trace, or export repository documentation")]
    Docs(DocsCommand),
    #[command(subcommand, about = "Render the session status line")]
    StatusLine(StatusLineCommand),
    #[command(subcommand, about = "View or change plugin options")]
    Options(OptionsCommand),
    #[command(about = "Check for and apply a plugin update")]
    Update,
    #[command(about = "Verify a claim read from stdin")]
    Verifier,
    #[command(hide = true)]
    VerifierShell {
        provider: PathBuf,
        copy: PathBuf,
        home: PathBuf,
    },
    #[command(hide = true)]
    VerifierProbe { inside: PathBuf, outside: PathBuf },
    #[command(hide = true)]
    InstallLocal(install::Arguments),
    #[command(about = "Remove a local installation")]
    UninstallLocal { home: PathBuf },
}

#[derive(Subcommand)]
pub(super) enum DocsCommand {
    #[command(about = "Check documentation links and coverage")]
    Check,
    #[command(about = "List the pages that cover changed files")]
    Affected {
        #[arg(long, value_name = "revision")]
        base: Option<String>,
    },
    #[command(about = "Export presentation Markdown to PDF, Word, or slides")]
    Export(docs::ExportArguments),
}

#[derive(Subcommand)]
pub(super) enum HookCommand {
    #[command(hide = true)]
    Start,
    #[command(hide = true)]
    Export,
    #[command(hide = true)]
    Checkpoint,
    #[command(hide = true)]
    StatusLine,
    #[command(about = "Print a section of the plugin contract")]
    ContractPart { file: String },
    #[command(about = "Print a map of the working directory")]
    Map,
    #[command(about = "Remove stale plugin files")]
    Clean,
    #[command(hide = true)]
    Update,
    #[command(hide = true)]
    MarketplaceAutoUpdate,
    #[command(hide = true)]
    DispatchInstalled,
    #[command(hide = true)]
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
    #[command(about = "Print the path to the vault")]
    Path,
    #[command(about = "Initialize a vault in a folder")]
    Init {
        #[arg(value_name = "folder")]
        folder: PathBuf,
    },
    #[command(about = "Search notes in the vault")]
    Search {
        #[arg(long)]
        everywhere: bool,
        #[arg(value_name = "term", required = true)]
        terms: Vec<String>,
    },
    #[command(
        about = "Write a note with its body from stdin",
        after_help = "Note types: preference, decision, gotcha, project\n\
                      Sources: user, session, repo\n\
                      Use comma-separated tags and YYYY-MM-DD for --created."
    )]
    New(vault::NewNoteArguments),
    #[command(about = "Report notes that break vault rules")]
    Lint {
        /// Report only this scope's notes; without it, the whole vault is linted and the date recorded
        #[arg(long)]
        scope: Option<String>,
    },
    #[command(about = "Synchronize the vault with its Git remote")]
    Sync,
    #[command(
        subcommand,
        about = "Claim a handoff or release one with its body from stdin"
    )]
    Handoff(vault::HandoffCommand),
}
