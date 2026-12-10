//! `tightship vault sync`: commits, rebases on the remote, renumbers colliding ids, expires notes, and pushes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use jiff::Zoned;

use super::{expire, linted, rules};

mod renumber;
use crate::system::git;
use crate::vault::Error;

/// Syncs the vault with its remote, or keeps it local when it has none.
///
/// # Errors
///
/// When a rebase is under way, there is no upstream, or a git step fails.
pub(crate) fn run() -> Result<(), Error> {
    let vault = crate::vault::folder()?;
    if is_under_way(&vault)? {
        return Err(Error::SyncUnfinished(vault));
    }
    println!("> Recording local changes");
    if !step(&vault, "commit", &["status", "--porcelain"])?
        .trim()
        .is_empty()
    {
        commit(&vault, &["-A"], "vault: sync")?;
    }
    let remotes = step(&vault, "fetch", &["remote"])?;
    let Some(remote) = remotes.lines().next() else {
        let expired = expire(&vault)?;
        update_rules(&vault)?;
        println!("kept local — the vault has no git remote; {expired} expired");
        return Ok(());
    };
    if git::run(&vault, &["rev-parse", "--abbrev-ref", "@{upstream}"]).is_err() {
        let branch = step(&vault, "fetch", &["branch", "--show-current"])?;
        return Err(Error::SyncNoUpstream {
            branch: branch.trim().to_owned(),
            remote: remote.to_owned(),
            vault,
        });
    }
    println!("> Fetching the remote");
    step(&vault, "fetch", &["fetch", "--quiet"])?;
    println!("> Rebasing local commits on the remote");
    let (pulled, local) = rebase(&vault)?;
    renumber::apply(&vault, &local)?;
    let expired = expire(&vault)?;
    update_rules(&vault)?;
    println!("> Pushing");
    let pushed = step(
        &vault,
        "push",
        &["rev-list", "--count", "@{upstream}..HEAD"],
    )?;
    step(&vault, "push", &["push", "--quiet"])?;
    println!(
        "synced: {} pushed, {} pulled, {expired} expired",
        pushed.trim(),
        pulled.trim()
    );
    Ok(())
}

fn rebase(vault: &Path) -> Result<(String, HashSet<PathBuf>), Error> {
    let pulled = step(
        vault,
        "rebase",
        &["rev-list", "--count", "HEAD..@{upstream}"],
    )?;
    // The notes this clone added are the ones renumbered when their id collides.
    let added = step(
        vault,
        "rebase",
        &[
            "log",
            "--diff-filter=A",
            "--name-only",
            "--format=",
            "@{upstream}..HEAD",
            "--",
            "notes",
        ],
    )?;
    let local: HashSet<PathBuf> = added
        .lines()
        .filter(|line| !line.is_empty())
        .map(PathBuf::from)
        .collect();
    let mut outcome = git::run(vault, &["rebase", "--quiet", "@{upstream}"]);
    while let Err(message) = outcome {
        let unmerged = step(vault, "rebase", &["diff", "--name-only", "--diff-filter=U"])?;
        let mut paths: Vec<String> = unmerged.lines().map(str::to_owned).collect();
        if paths.is_empty() {
            return Err(Error::SyncGitFailed(vault.to_path_buf(), "rebase", message));
        }
        if paths.iter().any(|path| path == linted::FILE) {
            keep_later_lint(vault)?;
            paths.retain(|path| path != linted::FILE);
        }
        if !paths.is_empty() {
            return Err(Error::SyncConflict(vault.to_path_buf(), paths));
        }
        outcome = git::run(vault, &["-c", "core.editor=true", "rebase", "--continue"]);
    }
    Ok((pulled, local))
}

/// Resolves a conflict on the last lint's date, which two machines that both linted always raise, with
/// the later of the two dates.
fn keep_later_lint(vault: &Path) -> Result<(), Error> {
    let side = |stage: &str| {
        git::run(vault, &["show", &format!(":{stage}:{}", linted::FILE)])
            .ok()
            .and_then(|text| linted::parse(&text))
    };
    if let Some(later) = side("2").max(side("3")) {
        linted::record(vault, later)?;
    }
    step(vault, "rebase", &["add", linted::FILE])?;
    Ok(())
}

fn expire(vault: &Path) -> Result<usize, Error> {
    let expired = expire::run(vault, Zoned::now().date())?;
    if expired > 0 {
        commit(vault, &["-A", "notes"], "vault: expire notes")?;
    }
    Ok(expired)
}

fn update_rules(vault: &Path) -> Result<(), Error> {
    if rules::run(vault)? {
        commit(vault, &["AGENTS.md"], "vault: update the rules")?;
    }
    Ok(())
}

fn commit(vault: &Path, paths: &[&str], message: &str) -> Result<(), Error> {
    let mut add = vec!["add"];
    add.extend_from_slice(paths);
    step(vault, "commit", &add)?;
    step(vault, "commit", &["commit", "--quiet", "-m", message])?;
    Ok(())
}

fn step(vault: &Path, name: &'static str, arguments: &[&str]) -> Result<String, Error> {
    git::run(vault, arguments)
        .map_err(|message| Error::SyncGitFailed(vault.to_path_buf(), name, message))
}

fn is_under_way(vault: &Path) -> Result<bool, Error> {
    for marker in ["rebase-merge", "rebase-apply", "MERGE_HEAD"] {
        let path = step(vault, "commit", &["rev-parse", "--git-path", marker])?;
        if vault.join(path.trim()).exists() {
            return Ok(true);
        }
    }
    Ok(false)
}
