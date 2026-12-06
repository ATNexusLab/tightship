//! Entry point for the Tightship binary.

mod cli;
mod docs;
mod failure;
mod hook;
mod install;
mod options;
mod project;
mod status;
mod system;
mod update;
mod vault;
mod verifier;

fn main() -> std::process::ExitCode {
    cli::run()
}
