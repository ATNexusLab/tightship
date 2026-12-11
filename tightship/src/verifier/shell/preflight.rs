//! Confirms the native sandbox enforces the verifier's write boundary.

use super::sandbox;
use crate::verifier::provider::Provider;
use std::{fs, io, path::Path};

const PROBE_OK: &str = "tightship verifier sandbox ready";

/// Checks that the native profile allows writes only inside the private copy.
///
/// # Errors
///
/// When the sandbox cannot start or grants the wrong permissions.
pub(in crate::verifier) fn preflight(
    provider: &Provider,
    binary: &Path,
    copy: &Path,
    home: &Path,
) -> io::Result<()> {
    let probe = tempfile::tempdir_in(copy)?;
    let inside = probe.path().join("tightship-write-probe");
    let outside = home.join("tightship-write-probe");
    let output = sandbox(&provider.executable, copy, home)
        .envs(provider.shell_environment(home))
        .env_remove(&provider.execution_environment)
        .arg(binary)
        .arg("verifier-probe")
        .arg(&inside)
        .arg(&outside)
        .output()?;
    if output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == PROBE_OK {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "native verifier sandbox failed its write boundary check: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    )))
}

/// Exercises the write boundary using two disposable paths.
///
/// # Errors
///
/// When a write inside fails or a write outside is not denied.
pub(crate) fn probe(inside: &Path, outside: &Path) -> io::Result<()> {
    fs::File::create_new(inside)?;
    fs::remove_file(inside)?;
    match fs::File::create_new(outside) {
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            println!("{PROBE_OK}");
            Ok(())
        }
        outcome => Err(io::Error::other(format!(
            "expected the sandbox to deny the outside write, got {outcome:?}"
        ))),
    }
}
