//! Every way a command fails, each with the message the user reads.

use std::fmt;
use std::io;
use std::path::PathBuf;

/// The usage text printed for `--help` and named by a usage failure.
pub(crate) const USAGE: &str = "\
Usage: tightship vault path
       tightship vault init <folder>
       tightship vault search [--everywhere] <term>...
       tightship vault new [--scope <scope|all>] --type <preference|decision|gotcha|project>
                           --title <title> --why <line> --source <user|session|repo>
                           [--tags <a,b>] [--pin] [--created <YYYY-MM-DD>] < body
       tightship vault lint
       tightship vault sync
       tightship vault handoff release --title <title> < body
       tightship vault handoff claim
       tightship status-line render
       tightship options set <name> <value>
       tightship options list
       tightship options reset
       tightship options disabled <name>
       tightship docs check
       tightship docs affected [--base <revision>]
       tightship hook contract-part <file>
       tightship hook map
       tightship hook clean
       tightship verifier < claim
       tightship update";

/// A failure of a command, grouped by the area it comes from.
pub(crate) enum Failure {
    Usage(String),
    VariableNotSet(&'static str),
    EnvUnwritable(PathBuf, io::Error),
    VaultNotSet,
    VaultNotAbsolute(PathBuf),
    VaultMissing(PathBuf),
    VaultUnreadable(PathBuf, io::Error),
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
    HookInputNoProject(String),
    HookSessionInputInvalid(String),
    HookOutputUnreadable(PathBuf, io::Error),
    HookOutputInvalid(PathBuf),
    ContractPartNameInvalid(String),
    ContractPartMissing(PathBuf),
    ContractPartUnreadable(PathBuf, io::Error),
    ContractIndexInvalid(PathBuf, serde_json::Error),
    StatusInputInvalid(String),
    SettingsUnreadable(PathBuf, io::Error),
    SettingsInvalid(PathBuf),
    SettingsUnwritable(PathBuf, io::Error),
    StatusRecordInvalid(PathBuf),
    StatusRecordUnwritable(PathBuf, io::Error),
    #[cfg(windows)]
    StatusLinePathUnreadable(PathBuf),
    OptionsUnknown(String),
    OptionsUnreadable(PathBuf, io::Error),
    OptionsTomlInvalid(PathBuf),
    OptionsJsonInvalid(PathBuf),
    OptionsFileValueInvalid(PathBuf, String),
    OptionsNotBoolean(String),
    OptionsIo(String),
    Verifier(io::Error),
    ManifestInvalid(PathBuf),
    LocalInstall(String),
    UpdateToolMissing(&'static str),
    UpdateDownloadFailed(String, String),
    UpdateReleaseInvalid(String),
    UpdateNoArchive {
        tag: String,
        harness: String,
    },
    UpdateChecksumFailed(String, String),
    UpdateIntegrity {
        archive: String,
        actual: String,
        tag: String,
        expected: String,
    },
    UpdateExtractFailed(String, String),
    UpdateArchiveUnsafe(String, String),
    UpdateApplyFailed(PathBuf, io::Error),
    UpdateStateUnwritable(PathBuf, io::Error),
    UpdateStartFailed(io::Error),
    DocsNoRepository,
    DocsGitFailed(String),
    DocsUnreadable(PathBuf, io::Error),
    DocsCheckFailed,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LocalInstall(problem) => {
                write!(formatter, "local plugin installation: {problem}")
            }
            Self::Usage(problem) => write!(formatter, "{problem}\n\n{}", USAGE),
            Self::VariableNotSet(variable) => write!(
                formatter,
                "{variable} is not set; run tightship through the plugin's bin/tightship"
            ),
            Self::EnvUnwritable(file, error) => write!(
                formatter,
                "cannot write the session's environment file {}: {error}",
                file.display()
            ),
            Self::VaultNotSet => write!(
                formatter,
                "no vault is set for this session; turn memory on, set the plugin's vault folder, and start a new session"
            ),
            Self::VaultNotAbsolute(value) => write!(
                formatter,
                "the vault folder {} is not an absolute path",
                value.display()
            ),
            Self::VaultMissing(folder) => write!(
                formatter,
                "the vault folder {folder} does not exist; create it with `tightship vault init {folder}`",
                folder = folder.display()
            ),
            Self::VaultUnreadable(folder, error) => write!(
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
            Self::HookInputNoProject(pointer) => write!(
                formatter,
                "the hook's input on stdin names no project folder at {pointer}"
            ),
            Self::HookSessionInputInvalid(detail) => {
                write!(formatter, "invalid session hook input: {detail}")
            }
            Self::HookOutputUnreadable(path, error) => {
                write!(formatter, "cannot read {}: {error}", path.display())
            }
            Self::HookOutputInvalid(path) => write!(
                formatter,
                "{} is not JSON with a \"{{text}}\" slot for the hook's output",
                path.display()
            ),
            Self::ContractPartNameInvalid(name) => {
                write!(formatter, "contract part name {:?} is invalid", name)
            }
            Self::ContractPartMissing(path) => {
                write!(formatter, "contract part {} is missing", path.display())
            }
            Self::ContractPartUnreadable(path, error) => write!(
                formatter,
                "cannot read contract part {}: {error}",
                path.display()
            ),
            Self::ContractIndexInvalid(path, error) => {
                write!(
                    formatter,
                    "cannot read the contract index in {}: {error}",
                    path.display()
                )
            }
            Self::StatusInputInvalid(message) => write!(
                formatter,
                "the status line input is not a JSON object: {message}"
            ),
            Self::SettingsUnreadable(path, error) => write!(
                formatter,
                "cannot read the settings file {}: {error}",
                path.display()
            ),
            Self::SettingsInvalid(path) => write!(
                formatter,
                "the settings file {} is not a JSON object; nothing changed",
                path.display()
            ),
            Self::SettingsUnwritable(path, error) => write!(
                formatter,
                "cannot write the settings file {}: {error}; nothing changed",
                path.display()
            ),
            Self::StatusRecordInvalid(path) => write!(
                formatter,
                "the status line record {} is damaged; delete it and start a new session",
                path.display()
            ),
            Self::StatusRecordUnwritable(path, error) => write!(
                formatter,
                "cannot write the status line record {}: {error}",
                path.display()
            ),
            #[cfg(windows)]
            Self::StatusLinePathUnreadable(path) => write!(
                formatter,
                "the status line cannot run {}: cmd reads a space or one of & ^ ( ) % ! ; = , in its path, and no 8.3 short name avoids it; move the plugin to a folder without them",
                path.display()
            ),
            Self::OptionsUnknown(name) => {
                write!(formatter, "unknown option \"{name}\"")
            }
            Self::OptionsUnreadable(path, error) => {
                write!(formatter, "cannot read {}: {error}", path.display())
            }
            Self::OptionsTomlInvalid(path) => {
                write!(formatter, "{} is not valid TOML", path.display())
            }
            Self::OptionsJsonInvalid(path) => {
                write!(formatter, "{} is not valid JSON", path.display())
            }
            Self::OptionsFileValueInvalid(path, name) => write!(
                formatter,
                "{} has an invalid value for {name}",
                path.display()
            ),
            Self::OptionsNotBoolean(name) => {
                write!(formatter, "{name} must be true or false")
            }
            Self::OptionsIo(message) => write!(formatter, "{message}"),
            Self::Verifier(error) => write!(formatter, "verifier: {error}"),
            Self::ManifestInvalid(path) => write!(
                formatter,
                "{} is not a plugin manifest with a name, a version, and a repository",
                path.display()
            ),
            Self::UpdateToolMissing(tool) => {
                write!(formatter, "{tool} is not on PATH, and the update needs it")
            }
            Self::UpdateDownloadFailed(url, message) => {
                write!(formatter, "cannot download {url}: {message}")
            }
            Self::UpdateReleaseInvalid(url) => write!(
                formatter,
                "{url} is not a release description tightship can read"
            ),
            Self::UpdateNoArchive { tag, harness } => {
                write!(formatter, "the release {tag} has no archive for {harness}")
            }
            Self::UpdateChecksumFailed(archive, message) => {
                write!(
                    formatter,
                    "cannot compute the sha256 of {archive}: {message}"
                )
            }
            Self::UpdateIntegrity {
                archive,
                actual,
                tag,
                expected,
            } => write!(
                formatter,
                "{archive} has sha256 {actual}, and the release {tag} published {expected}; nothing changed"
            ),
            Self::UpdateExtractFailed(archive, message) => {
                write!(formatter, "cannot extract {archive}: {message}")
            }
            Self::UpdateArchiveUnsafe(archive, entry) => write!(
                formatter,
                "{archive} holds {entry}, which is not a plain file; nothing changed"
            ),
            Self::UpdateApplyFailed(path, error) => write!(
                formatter,
                "cannot replace {}: {error}; every file was put back",
                path.display()
            ),
            Self::UpdateStateUnwritable(path, error) => {
                write!(formatter, "cannot write {}: {error}", path.display())
            }
            Self::UpdateStartFailed(error) => {
                write!(formatter, "cannot start the update: {error}")
            }
            Self::DocsNoRepository => write!(
                formatter,
                "the working folder is in no git repository; run the command inside the project"
            ),
            Self::DocsGitFailed(message) => write!(formatter, "git failed: {message}"),
            Self::DocsUnreadable(path, error) => {
                write!(formatter, "cannot read {}: {error}", path.display())
            }
            Self::DocsCheckFailed => write!(formatter, "the check found drift in the docs"),
        }
    }
}
