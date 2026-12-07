//! Locates the installed binary and versioned releases.

use super::{at, problem};
use crate::install::Error;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

pub(super) const ACTIVE: &str = "active-version";
pub(super) const RELEASES: &str = "releases";
#[cfg(windows)]
pub(super) const LAUNCHER: &str = "session-launcher.exe";
#[cfg(not(windows))]
pub(super) const LAUNCHER: &str = "session-launcher";

pub(super) fn installed_root(data: &Path) -> Result<PathBuf, Error> {
    let release = crate::system::env::variable("TIGHTSHIP_ROOT")?;
    let version = release
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| at(&release, "missing release version"))?;
    if release != release_root(data, version)? {
        return Err(at(&release, "session handler is outside the release store"));
    }
    Ok(release)
}

pub(super) fn release_root(data: &Path, version: &str) -> Result<PathBuf, Error> {
    let version = version.trim();
    if !crate::update::Version::parse(version).is_some_and(|parsed| parsed.to_string() == version) {
        return Err(at(&data.join(ACTIVE), "invalid release version"));
    }
    Ok(data.join(RELEASES).join(version))
}

pub(super) fn platform_binary() -> Result<PathBuf, Error> {
    let platform = match (env::consts::OS, env::consts::ARCH) {
        ("macos", _) => "macos",
        ("windows", _) => "windows-x64",
        ("linux", "x86_64") => "linux-x64",
        ("linux", "aarch64") => "linux-arm64",
        (system, machine) => {
            return Err(problem(format!("unsupported platform {system} {machine}")));
        }
    };
    Ok(Path::new("bin")
        .join(platform)
        .join(format!("tightship{}", env::consts::EXE_SUFFIX)))
}

/// Reads the selected version and the path of its installed release.
pub(super) fn active_release(data: &Path) -> Result<(String, PathBuf), Error> {
    let file = data.join(ACTIVE);
    let version = fs::read_to_string(&file).map_err(|error| at(&file, error))?;
    let release = release_root(data, &version)?;
    Ok((version.trim().to_owned(), release))
}
