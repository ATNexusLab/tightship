//! Dispatches the command and presents its result.

mod arguments;
mod error;

use crate::{docs, hook, install, options, status, update, vault, verifier};
use arguments::{
    Area, Arguments, DocsCommand, HookCommand, OptionsCommand, StatusLineCommand, USAGE,
    VaultCommand,
};
use clap::{Parser, error::ErrorKind};
use error::{finish, report};
use std::{
    panic,
    process::{self, ExitCode},
};

/// Parses the command line, runs one operation, and reports its exit status.
pub(crate) fn run() -> ExitCode {
    panic::set_hook(Box::new(|info| {
        let message = info.payload_as_str().unwrap_or("no message");
        eprintln!("error: tightship stopped on an internal fault: {message}");
        process::exit(1);
    }));
    let arguments = match Arguments::try_parse() {
        Ok(arguments) => arguments,
        Err(error) if error.kind() == ErrorKind::DisplayHelp => {
            println!("{}", USAGE);
            return ExitCode::SUCCESS;
        }
        Err(error) => return error::usage(error::usage_problem(&error)),
    };
    dispatch(arguments.area)
}

fn dispatch(area: Area) -> ExitCode {
    match area {
        Area::Vault(command) => run_vault(command),
        Area::Hook(command) => run_hook(command),
        Area::Docs(command) => run_docs(command),
        Area::Update => finish(run_update()),
        Area::Verifier => {
            verifier::run();
            ExitCode::SUCCESS
        }
        Area::VerifierShell {
            provider,
            copy,
            home,
        } => finish(
            verifier::serve(&provider, &copy, &home).map_err(|error| format!("verifier: {error}")),
        ),
        Area::VerifierProbe { inside, outside } => {
            finish(verifier::probe(&inside, &outside).map_err(|error| format!("verifier: {error}")))
        }
        Area::InstallLocal(arguments) => finish(install::run(&arguments)),
        Area::UninstallLocal { home } => finish(install::uninstall(&home)),
        Area::StatusLine(StatusLineCommand::Render) => finish(status::render()),
        Area::Options(command) => run_options(command),
    }
}

fn run_hook(command: HookCommand) -> ExitCode {
    match command {
        HookCommand::Start => finish(hook::start()),
        HookCommand::Export => finish(hook::export()),
        HookCommand::Checkpoint => finish(hook::checkpoint()),
        HookCommand::StatusLine => finish(hook::status_line()),
        HookCommand::ContractPart { file } => finish(hook::contract_part(&file)),
        HookCommand::Map => finish(hook::map()),
        HookCommand::Clean => finish(hook::emit(&install::clean())),
        HookCommand::Update => finish(hook::update()),
        HookCommand::DispatchInstalled => finish(install::dispatch()),
        HookCommand::InstalledSession => finish(install::session()),
        HookCommand::InstalledContext { notice } => finish(install::context(notice.as_deref())),
        HookCommand::MarketplaceAutoUpdate => finish(hook::marketplace_auto_update()),
    }
}

fn run_vault(command: VaultCommand) -> ExitCode {
    let result = match command {
        VaultCommand::Path => vault::print_path(),
        VaultCommand::Init { folder } => vault::init(&folder),
        VaultCommand::Search { everywhere, terms } => vault::search(&terms, everywhere),
        VaultCommand::New(arguments) => vault::new_note(&arguments),
        VaultCommand::Lint => vault::lint(),
        VaultCommand::Sync => vault::sync(),
        VaultCommand::Handoff(command) => vault::handoff(&command),
    };
    match result {
        Err(vault::Error::LintFailed) => ExitCode::FAILURE,
        result => finish(result),
    }
}

fn run_options(command: OptionsCommand) -> ExitCode {
    match command {
        OptionsCommand::Set { name, value } => {
            finish(options::set(&name, &value).map(|display| println!("Set {name} to {display}.")))
        }
        OptionsCommand::List => finish(options::list().map(|text| print!("{text}"))),
        OptionsCommand::Reset => {
            finish(options::reset().map(|path| println!("Removed {}.", path.display())))
        }
        OptionsCommand::Disabled { name } => match options::disabled(&name) {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::FAILURE,
            Err(error @ options::Error::FolderIsNotBoolean) => error::usage(error),
            Err(error) => report(&error),
        },
    }
}

fn run_update() -> Result<(), Box<dyn std::error::Error>> {
    if !options::load()?.auto_update {
        return Ok(());
    }
    let data = crate::system::env::variable("TIGHTSHIP_DATA")?;
    let root = crate::system::env::variable("TIGHTSHIP_ROOT")?;
    if root.join("local-install.json").is_file() {
        install::prepare_update(&data)?;
    } else {
        update::run(&data, &root)?;
    }
    Ok(())
}

fn run_docs(command: DocsCommand) -> ExitCode {
    match command {
        DocsCommand::Check => match docs::check() {
            Ok(report) => {
                for finding in &report.findings {
                    println!("{}:{} — {}", finding.path, finding.line, finding.problem);
                }
                println!(
                    "{} docs, {} findings",
                    report.document_count,
                    report.findings.len()
                );
                if report.findings.is_empty() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(error) => report(&error),
        },
        DocsCommand::Affected { base } => match docs::affected(base.as_deref()) {
            Ok(pages) => {
                if pages.is_empty() {
                    println!("no doc covers the changed files");
                }
                for page in pages {
                    println!("{} ← {}", page.path, page.changed.join(", "));
                }
                ExitCode::SUCCESS
            }
            Err(error) => report(&error),
        },
    }
}
