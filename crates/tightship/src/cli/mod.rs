//! Dispatches the command and presents its result.

mod arguments;
mod error;

use crate::{docs, hook, install, options, status, update, vault, verifier};
use arguments::{
    Arguments, Command, DocsCommand, HookCommand, OptionsCommand, StatusLineCommand, VaultCommand,
};
use clap::Parser;
use error::{finish, report};
use std::{
    fs, panic,
    process::{self, ExitCode},
};

/// Parses the command line, runs one operation, and reports its exit status.
pub(crate) fn run() -> ExitCode {
    panic::set_hook(Box::new(|info| {
        let message = info.payload_as_str().unwrap_or("no message");
        eprintln!("error: tightship stopped on an internal fault: {message}");
        process::exit(1);
    }));
    match Arguments::try_parse() {
        Ok(arguments) => dispatch(arguments.command),
        Err(error) => error::report_parse_error(&error),
    }
}

fn dispatch(command: Command) -> ExitCode {
    match command {
        Command::Vault(command) => run_vault(command),
        Command::Hook(command) => run_hook(command),
        Command::Docs(command) => run_docs(command),
        Command::StatusLine(StatusLineCommand::Render) => finish(status::render()),
        Command::Options(command) => run_options(command),
        Command::Update => finish(run_update()),
        Command::Verifier => {
            verifier::run();
            ExitCode::SUCCESS
        }
        Command::VerifierShell {
            provider,
            copy,
            home,
        } => finish(
            verifier::serve(&provider, &copy, &home).map_err(|error| format!("verifier: {error}")),
        ),
        Command::VerifierProbe { inside, outside } => {
            finish(verifier::probe(&inside, &outside).map_err(|error| format!("verifier: {error}")))
        }
        Command::InstallLocal(arguments) => finish(install::run(&arguments)),
        Command::UninstallLocal { home } => finish(install::uninstall(&home)),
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
        VaultCommand::Lint { scope } => vault::lint(scope.as_deref()),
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
    if let Some(guide) = crate::system::env::optional_variable("TIGHTSHIP_UPDATE_GUIDE") {
        let text = fs::read_to_string(&guide)
            .map_err(|error| format!("cannot read {}: {error}", guide.display()))?;
        print!("{text}");
        return Ok(());
    }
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
        DocsCommand::Check => {
            let results = match docs::check() {
                Ok(results) => results,
                Err(error) => return report(&error),
            };
            for finding in &results.findings {
                println!("{}:{} — {}", finding.path, finding.line, finding.problem);
            }
            println!(
                "{} docs, {} findings",
                results.document_count,
                results.findings.len()
            );
            if results.findings.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        DocsCommand::Affected { base } => {
            let pages = match docs::affected(base.as_deref()) {
                Ok(pages) => pages,
                Err(error) => return report(&error),
            };
            if pages.is_empty() {
                println!("no doc covers the changed files");
            }
            for page in pages {
                println!("{} ← {}", page.path, page.changed.join(", "));
            }
            ExitCode::SUCCESS
        }
        DocsCommand::Export(arguments) => match docs::export(&arguments) {
            Ok(summary) => {
                println!("Exported {}", summary.output.display());
                if summary.preview_pages > 0
                    && let Some(dir) = &arguments.preview_dir
                {
                    println!(
                        "Previewed {} page(s) in {}",
                        summary.preview_pages,
                        dir.display()
                    );
                }
                ExitCode::SUCCESS
            }
            Err(error) => report(&error),
        },
    }
}
