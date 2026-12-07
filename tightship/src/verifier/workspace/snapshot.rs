//! Copies Git history and the working files into an independent repository.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use crate::system::git;

/// Copies the current repository's history and Git-visible working contents.
///
/// # Errors
///
/// When Git cannot read the repository or a working file cannot be copied.
pub(super) fn create(cwd: &Path, copy: &Path) -> io::Result<()> {
    let root = git_output(cwd, &["rev-parse", "--show-toplevel"], &[])?;
    let root = PathBuf::from(path_bytes(root.strip_suffix(b"\n").unwrap_or(&root))?);
    git_output(
        &root,
        &[
            "clone",
            "--no-local",
            "--no-checkout",
            "--no-recurse-submodules",
            "--",
        ],
        &[root.as_os_str(), copy.as_os_str()],
    )?;
    git_output(copy, &["read-tree", "HEAD"], &[])?;

    let committed = git_output(copy, &["ls-tree", "-rz", "--name-only", "HEAD"], &[])?;
    let working = git_output(
        &root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
        &[],
    )?;
    let files: BTreeSet<_> = committed
        .split(|byte| *byte == 0)
        .chain(working.split(|byte| *byte == 0))
        .filter(|file| !file.is_empty())
        .collect();
    for file in files {
        let path = PathBuf::from(path_bytes(file)?);
        copy_path(&root, copy, &path)?;
    }
    Ok(())
}

fn git_output(cwd: &Path, arguments: &[&str], paths: &[&OsStr]) -> io::Result<Vec<u8>> {
    let mut command: Command = git::command(cwd);
    let lists_working_files = arguments.starts_with(&["ls-files"]);
    for (key, _) in std::env::vars_os().filter(|(key, _)| key.to_string_lossy().starts_with("GIT_"))
    {
        if lists_working_files
            && matches!(
                key.to_str(),
                Some("GIT_CONFIG_GLOBAL" | "GIT_CONFIG_SYSTEM" | "GIT_CONFIG_NOSYSTEM")
            )
        {
            continue;
        }
        command.env_remove(key);
    }
    if !lists_working_files {
        command
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "");
    }
    let output = command
        .env("GIT_TERMINAL_PROMPT", "0")
        .args(["-c", "core.fsmonitor=false"])
        .args(arguments)
        .args(paths)
        .output()?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(io::Error::other(format!(
            "git {} failed: {}",
            arguments[0],
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

fn copy_path(root: &Path, copy: &Path, path: &Path) -> io::Result<()> {
    let mut source = root.to_path_buf();
    let mut destination = copy.to_path_buf();
    let mut components = path.components().peekable();
    while let Some(component) = components.next() {
        let Component::Normal(name) = component else {
            return Err(io::Error::other("invalid working file path"));
        };
        if name.eq_ignore_ascii_case(".git") {
            return Err(io::Error::other("working file overlaps Git metadata"));
        }
        source.push(name);
        destination.push(name);
        let metadata = match fs::symlink_metadata(&source) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        if linked(&metadata) {
            if components.peek().is_none() {
                copy_link(path, &source, &destination, &metadata)?;
            }
            return Ok(());
        }
        if metadata.is_dir() {
            if components.peek().is_some() {
                fs::create_dir_all(&destination)?;
            } else if source.join(".git").exists() {
                return Err(io::Error::other(format!(
                    "populated nested repository at {}",
                    path.display()
                )));
            }
        } else if components.peek().is_none() {
            if !metadata.is_file() {
                return Err(io::Error::other(format!(
                    "unsupported working file at {}",
                    path.display()
                )));
            }
            fs::copy(&source, &destination)?;
        } else {
            return Ok(());
        }
    }
    Ok(())
}

fn linked(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    metadata.is_symlink()
}

fn copy_link(
    path: &Path,
    source: &Path,
    destination: &Path,
    metadata: &fs::Metadata,
) -> io::Result<()> {
    if !metadata.is_symlink() {
        return Err(io::Error::other("unsupported filesystem reparse point"));
    }
    let target = fs::read_link(source)?;
    let mut depth = path.components().count() - 1;
    for component in target.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir if depth > 0 => depth -= 1,
            _ => {
                return Err(io::Error::other(format!(
                    "working file links outside the repository at {}",
                    path.display()
                )));
            }
        }
    }
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, destination);
    #[cfg(windows)]
    {
        use std::os::windows::fs::{FileTypeExt, symlink_dir, symlink_file};
        if metadata.file_type().is_symlink_dir() {
            symlink_dir(target, destination)
        } else {
            symlink_file(target, destination)
        }
    }
}

#[cfg(unix)]
fn path_bytes(bytes: &[u8]) -> io::Result<OsString> {
    use std::os::unix::ffi::OsStringExt;
    Ok(OsString::from_vec(bytes.to_vec()))
}

#[cfg(windows)]
fn path_bytes(bytes: &[u8]) -> io::Result<OsString> {
    String::from_utf8(bytes.to_vec())
        .map(OsString::from)
        .map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_history_and_working_contents_into_distinct_repositories() {
        let fixture = tempfile::tempdir().unwrap();
        let root = fixture.path().join("original");
        fs::create_dir(&root).unwrap();
        git_output(&root, &["init"], &[]).unwrap();
        fs::write(root.join(".gitignore"), "ignored.txt\n").unwrap();
        fs::write(root.join("tracked.txt"), "committed\n").unwrap();
        fs::write(root.join("removed.txt"), "remove me\n").unwrap();
        git_output(&root, &["add", "."], &[]).unwrap();
        git_output(
            &root,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-m",
                "seed",
            ],
            &[],
        )
        .unwrap();
        fs::write(root.join("tracked.txt"), "staged\n").unwrap();
        git_output(&root, &["add", "tracked.txt"], &[]).unwrap();
        fs::write(root.join("tracked.txt"), "working\n").unwrap();
        fs::write(root.join("untracked space.txt"), "untracked\n").unwrap();
        fs::write(root.join("ignored.txt"), "ignored\n").unwrap();
        fs::write(root.join("separately-ignored.txt"), "ignored by config\n").unwrap();
        let excludes = fixture.path().join("excludes");
        fs::write(&excludes, "separately-ignored.txt\n").unwrap();
        git_output(
            &root,
            &["config", "core.excludesFile"],
            &[excludes.as_os_str()],
        )
        .unwrap();
        fs::remove_file(root.join("removed.txt")).unwrap();
        let status = git_output(&root, &["status", "--porcelain"], &[]).unwrap();
        let first = fixture.path().join("copy one");
        let second = fixture.path().join("copy two");
        std::thread::scope(|scope| {
            let first = scope.spawn(|| create(&root, &first));
            let second = scope.spawn(|| create(&root, &second));
            first.join().unwrap().unwrap();
            second.join().unwrap().unwrap();
        });
        for copy in [&first, &second] {
            assert_eq!(
                git_output(copy, &["show", "HEAD:tracked.txt"], &[]).unwrap(),
                b"committed\n"
            );
            assert_eq!(fs::read(copy.join("tracked.txt")).unwrap(), b"working\n");
            assert_eq!(
                fs::read(copy.join("untracked space.txt")).unwrap(),
                b"untracked\n"
            );
            assert!(!copy.join("removed.txt").exists());
            assert!(!copy.join("ignored.txt").exists());
            assert!(!copy.join("separately-ignored.txt").exists());
        }
        fs::write(first.join("tracked.txt"), "one verifier only\n").unwrap();
        assert_eq!(fs::read(second.join("tracked.txt")).unwrap(), b"working\n");
        assert_eq!(fs::read(root.join("tracked.txt")).unwrap(), b"working\n");
        assert_eq!(
            git_output(&root, &["status", "--porcelain"], &[]).unwrap(),
            status
        );
    }

    #[cfg(unix)]
    #[test]
    fn preserves_internal_symlinks_and_refuses_links_outside_the_repository() {
        let fixture = tempfile::tempdir().unwrap();
        let root = fixture.path().join("original");
        let copy = fixture.path().join("copy");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&copy).unwrap();
        fs::write(root.join("file.txt"), "original\n").unwrap();
        std::os::unix::fs::symlink("file.txt", root.join("internal")).unwrap();
        std::os::unix::fs::symlink("../outside", root.join("external")).unwrap();
        copy_path(&root, &copy, Path::new("internal")).unwrap();
        assert_eq!(
            fs::read_link(copy.join("internal")).unwrap(),
            Path::new("file.txt")
        );
        assert!(copy_path(&root, &copy, Path::new("external")).is_err());
        assert!(!copy.join("external").exists());
    }
}
