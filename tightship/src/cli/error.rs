//! Presents command errors and maps outcomes to CLI exit statuses.

use super::arguments::Arguments;
use clap::CommandFactory;
use clap::error::{ContextKind, ContextValue, ErrorKind};
use std::{fmt::Display, process::ExitCode};

/// Prints requested help or reports a parsing failure.
pub(super) fn report_parse_error(error: &clap::Error) -> ExitCode {
    if error.kind() == ErrorKind::DisplayHelp {
        return finish(error.print());
    }
    usage(usage_problem(error))
}

/// Prints an invocation error with the help text.
pub(super) fn usage(problem: impl Display) -> ExitCode {
    let help = Arguments::command().render_help();
    eprint!("error: {problem}\n\n{help}");
    ExitCode::FAILURE
}

fn usage_problem(error: &clap::Error) -> String {
    let names = |kind| match error.get(kind) {
        Some(ContextValue::String(text)) => text
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_owned(),
        Some(ContextValue::Strings(texts)) => texts
            .iter()
            .filter_map(|text| text.split_whitespace().next())
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    };
    match error.kind() {
        ErrorKind::InvalidSubcommand => {
            format!(
                "unknown subcommand {}",
                names(ContextKind::InvalidSubcommand)
            )
        }
        ErrorKind::UnknownArgument => {
            format!("unknown argument {}", names(ContextKind::InvalidArg))
        }
        ErrorKind::InvalidValue => {
            format!("{} needs a value", names(ContextKind::InvalidArg))
        }
        ErrorKind::MissingRequiredArgument => {
            format!("missing {}", names(ContextKind::InvalidArg))
        }
        ErrorKind::MissingSubcommand | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
            "missing subcommand".to_owned()
        }
        kind => kind.to_string(),
    }
}

/// Reports a command error on standard error.
pub(super) fn report(error: &impl Display) -> ExitCode {
    eprintln!("error: {error}");
    ExitCode::FAILURE
}

/// Returns success or reports the error from a command.
pub(super) fn finish(result: Result<(), impl Display>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => report(&error),
    }
}
