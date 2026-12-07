//! Files and Git queries for documentation commands.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;

use super::{
    Error,
    coverage::{self, Cover},
};
use crate::system::git;

/// The folders, from the repository's root, that hold docs.
pub(super) const FOLDERS: [&str; 2] = ["docs/", "client-docs/"];

/// The repository a docs command runs in: its root and every file git does not ignore.
pub(super) struct Repository {
    pub root: PathBuf,
    pub files: Vec<String>,
}

/// A doc: its path from the root, its text, and the patterns of the code it covers.
pub(super) struct Doc {
    pub path: String,
    pub text: String,
    pub covers: Vec<Cover>,
    pub body_start: usize,
}

impl Repository {
    /// The repository around the working folder, with every file it tracks or holds untracked.
    ///
    /// # Errors
    ///
    /// When the working folder is in no git repository, or git cannot list its files.
    pub(super) fn open() -> Result<Self, Error> {
        let folder = env::current_dir().expect("the command's working directory");
        let root = git::repository_root(&folder)
            .ok_or(Error::NoRepository)?
            .to_path_buf();
        let listed = git::run(
            &root,
            &["ls-files", "--cached", "--others", "--exclude-standard"],
        )
        .map_err(Error::GitFailed)?;
        let mut files: Vec<String> = listed
            .lines()
            .filter(|file| root.join(file).is_file())
            .map(str::to_owned)
            .collect();
        files.sort();
        files.dedup();
        Ok(Self { root, files })
    }

    /// Every doc under `docs/` and `client-docs/`, with its `covers`.
    ///
    /// # Errors
    ///
    /// When a doc cannot be read.
    pub(super) fn docs(&self) -> Result<Vec<Doc>, Error> {
        self.files
            .iter()
            .filter(|file| {
                file.ends_with(".md") && FOLDERS.iter().any(|folder| file.starts_with(folder))
            })
            .map(|file| {
                let text = self.read(file)?;
                let (covers, body_start) = coverage::parse(&text);
                Ok(Doc {
                    path: file.clone(),
                    text,
                    covers,
                    body_start,
                })
            })
            .collect()
    }

    /// The text of a file, from its path under the root.
    ///
    /// # Errors
    ///
    /// When the file cannot be read.
    pub(super) fn read(&self, file: &str) -> Result<String, Error> {
        let path = self.root.join(file);
        fs::read(&path)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .map_err(|error| Error::Unreadable(path, error))
    }

    /// The files of the repository the patterns match.
    pub(super) fn covered<'a>(&'a self, covers: &[Cover]) -> Vec<&'a str> {
        self.files
            .iter()
            .map(String::as_str)
            .filter(|file| coverage::covers_path(covers, file))
            .collect()
    }

    /// Lists the changes against the revision, including files Git has yet to track.
    ///
    /// # Errors
    ///
    /// When Git cannot diff against the revision or list the untracked files.
    pub(super) fn changed(&self, base: Option<&str>) -> Result<BTreeSet<String>, Error> {
        let diff = git::run(
            &self.root,
            &["diff", "--name-only", base.unwrap_or("HEAD"), "--"],
        )
        .map_err(Error::GitFailed)?;
        let untracked = git::run(&self.root, &["ls-files", "--others", "--exclude-standard"])
            .map_err(Error::GitFailed)?;
        Ok(diff
            .lines()
            .chain(untracked.lines())
            .map(str::to_owned)
            .collect())
    }

    /// The paths among `paths` that the repository's ignore rules exclude.
    ///
    /// # Errors
    ///
    /// When git cannot run.
    pub(super) fn ignored(&self, paths: &[String]) -> Result<Vec<String>, Error> {
        if paths.is_empty() {
            return Ok(Vec::new());
        }
        let mut child = git::command(&self.root)
            .args(["check-ignore", "--no-index", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| Error::GitFailed(error.to_string()))?;
        let input = paths.join("\n") + "\n";
        child
            .stdin
            .take()
            .expect("a piped stdin")
            .write_all(input.as_bytes())
            .map_err(|error| Error::GitFailed(error.to_string()))?;
        let output = child
            .wait_with_output()
            .map_err(|error| Error::GitFailed(error.to_string()))?;
        // check-ignore exits 1 when no path is ignored, which is no failure.
        if !matches!(output.status.code(), Some(0 | 1)) {
            return Err(Error::GitFailed(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_owned)
            .collect())
    }
}
