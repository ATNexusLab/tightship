//! Provides the shared memory vault and its commands.

mod init;
mod maintenance;
mod notes;
mod path;
mod scope;
mod session;

pub(crate) use init::run as init;
pub(crate) use maintenance::rules::{END as RULES_END, START as RULES_START};
pub(crate) use maintenance::{lint, sync};
pub(crate) use notes::{Arguments as NewNoteArguments, new_note, search};
pub(crate) use path::{folder_from, run as print_path};
pub(crate) use scope::{scope as current_scope, scope_of};
pub(crate) use session::{HandoffCommand, handoff, load_context};

use path::folder;

use std::io;
use std::path::PathBuf;

/// A failure reported by the vault module.
#[derive(Debug)]
pub(crate) enum Error {
    NotSet,
    NotAbsolute(PathBuf),
    Missing(PathBuf),
    Unreadable(PathBuf, io::Error),
    InitNoGit,
    InitNotEmpty(PathBuf),
    InitUnwritable(PathBuf, io::Error),
    InitGitFailed(PathBuf, String),
    SearchNoTerm,
    NoteScopeInvalid,
    NoteTypeInvalid,
    NoteTitleInvalid,
    NoteWhyShort(usize),
    NoteSourceInvalid,
    NoteCreatedInvalid,
    NoteBodyMissing,
    NoteExists(PathBuf),
    NoteAlike(Vec<(PathBuf, String)>),
    NoteUnreadable(PathBuf, io::Error),
    NoteUnwritable(PathBuf, io::Error),
    NoteUnremovable(PathBuf, io::Error),
    HandoffBodyIncomplete(Vec<&'static str>),
    LintFailed,
    SyncUnfinished(PathBuf),
    SyncNoUpstream {
        vault: PathBuf,
        branch: String,
        remote: String,
    },
    SyncConflict(PathBuf, Vec<String>),
    SyncGitFailed(PathBuf, &'static str, String),
    RulesBlockBroken,
    Options(crate::options::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotSet => write!(
                formatter,
                "no vault is set for this session; turn memory on, set the plugin's vault folder, and start a new session"
            ),
            Self::NotAbsolute(value) => write!(
                formatter,
                "the vault folder {} is not an absolute path",
                value.display()
            ),
            Self::Missing(folder) => write!(
                formatter,
                "the vault folder {folder} does not exist; create it with `tightship vault init {folder}`",
                folder = folder.display()
            ),
            Self::Unreadable(folder, error) => write!(
                formatter,
                "cannot read the vault folder {}: {error}",
                folder.display()
            ),
            Self::InitNoGit => write!(
                formatter,
                "git is not installed; a vault is a git repository, so nothing was created"
            ),
            Self::InitNotEmpty(folder) => write!(
                formatter,
                "{} already exists and is not an empty folder; nothing changed",
                folder.display()
            ),
            Self::InitUnwritable(folder, error) => write!(
                formatter,
                "cannot write the vault at {}: {error}",
                folder.display()
            ),
            Self::InitGitFailed(folder, message) => write!(
                formatter,
                "git init failed in {}: {message}",
                folder.display()
            ),
            Self::SearchNoTerm => write!(formatter, "search needs at least one term"),
            Self::NoteScopeInvalid => write!(
                formatter,
                "--scope must be 1 to 100 characters, with no / or \\ and no leading dot"
            ),
            Self::NoteTypeInvalid => write!(
                formatter,
                "--type must be one of preference, decision, gotcha, project"
            ),
            Self::NoteTitleInvalid => write!(formatter, "--title must be 1 to 120 characters"),
            Self::NoteWhyShort(words) => write!(
                formatter,
                "--why must state in a full line what not knowing this would cost later, not name a topic (got {words} words)"
            ),
            Self::NoteSourceInvalid => {
                write!(formatter, "--source must be one of user, session, repo")
            }
            Self::NoteCreatedInvalid => write!(formatter, "--created must be a date as YYYY-MM-DD"),
            Self::NoteBodyMissing => write!(formatter, "the note's body must arrive on stdin"),
            Self::NoteExists(path) => write!(formatter, "{} already exists", path.display()),
            Self::NoteAlike(notes) => {
                writeln!(
                    formatter,
                    "nothing written; these notes have a title alike:"
                )?;
                for (path, why) in notes {
                    writeln!(formatter, "- {} — {why}", path.display())?;
                }
                write!(
                    formatter,
                    "update one of them in place, or, when this is another fact, run the same command with --distinct"
                )
            }
            Self::NoteUnreadable(path, error) => {
                write!(formatter, "cannot read {}: {error}", path.display())
            }
            Self::NoteUnwritable(path, error) => {
                write!(formatter, "cannot write {}: {error}", path.display())
            }
            Self::NoteUnremovable(path, error) => {
                write!(formatter, "cannot remove {}: {error}", path.display())
            }
            Self::HandoffBodyIncomplete(missing) => write!(
                formatter,
                "the handoff's body has no {}; each of **Goal:**, **Done:**, **Next step:**, **Open decisions:**, and **Repo state:** starts a line of it",
                missing.join(", ")
            ),
            Self::LintFailed => write!(formatter, "the lint found problems in the vault"),
            Self::SyncUnfinished(vault) => write!(
                formatter,
                "a rebase or merge is under way in {vault}; finish it with `git -C {vault} rebase --continue` or `git -C {vault} merge --continue`, then run `tightship vault sync` again",
                vault = vault.display()
            ),
            Self::SyncNoUpstream {
                vault,
                branch,
                remote,
            } => write!(
                formatter,
                "the vault's branch {branch} tracks no remote branch; run `git -C {vault} push -u {remote} {branch}` once, then run `tightship vault sync` again",
                vault = vault.display()
            ),
            Self::SyncConflict(vault, paths) => write!(
                formatter,
                "these notes conflict with the remote: {paths}; resolve each, run `git -C {vault} add` on it and `git -C {vault} rebase --continue`, then run `tightship vault sync` again",
                paths = paths.join(", "),
                vault = vault.display()
            ),
            Self::SyncGitFailed(vault, step, message) => write!(
                formatter,
                "git {step} failed in {}: {message}",
                vault.display()
            ),
            Self::RulesBlockBroken => write!(
                formatter,
                "the vault's AGENTS.md must hold one {} line followed by one {} line; fix it by hand, then run `tightship vault sync` again",
                crate::vault::RULES_START,
                crate::vault::RULES_END
            ),
            Self::Options(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for Error {}

impl From<crate::options::Error> for Error {
    fn from(error: crate::options::Error) -> Self {
        Self::Options(error)
    }
}
