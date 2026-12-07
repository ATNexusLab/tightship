//! Presents command errors and maps outcomes to CLI exit statuses.

use super::arguments::USAGE;
use clap::error::{ContextKind, ContextValue, ErrorKind};
use std::{fmt::Display, process::ExitCode};

/// Prints an invocation error with the help text.
pub(super) fn usage(problem: impl Display) -> ExitCode {
    eprintln!("error: {problem}\n\n{USAGE}");
    ExitCode::FAILURE
}

pub(super) fn usage_problem(error: &clap::Error) -> String {
    let context = |kind| {
        let texts = match error.get(kind) {
            Some(ContextValue::String(text)) => vec![text.as_str()],
            Some(ContextValue::Strings(texts)) => texts.iter().map(String::as_str).collect(),
            _ => Vec::new(),
        };
        let names: Vec<&str> = texts
            .iter()
            .filter_map(|text| text.split_whitespace().next())
            .collect();
        names.join(", ")
    };
    match error.kind() {
        ErrorKind::InvalidSubcommand => {
            format!(
                "unknown subcommand {}",
                context(ContextKind::InvalidSubcommand)
            )
        }
        ErrorKind::UnknownArgument => {
            format!("unknown argument {}", context(ContextKind::InvalidArg))
        }
        ErrorKind::InvalidValue => {
            format!("{} needs a value", context(ContextKind::InvalidArg))
        }
        ErrorKind::MissingRequiredArgument => {
            format!("missing {}", context(ContextKind::InvalidArg))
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
