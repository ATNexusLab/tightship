//! Entry point for the Tightship binary.

mod cli;
mod docs;
mod hook;
mod install;
mod options;
mod status;
mod system;
mod update;
mod vault;
mod verifier;

fn main() -> std::process::ExitCode {
    cli::run()
}
