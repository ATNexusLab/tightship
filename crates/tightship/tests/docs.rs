//! What `tightship docs check` and `docs affected` report about a repository's docs.

#[allow(dead_code)]
mod common;

use std::path::PathBuf;
use std::process::Output;

use common::{Sandbox, assert_succeeds, commit, git, run, stderr_of, stdout_of};

// Git quotes tabs in its line-based output. Windows does not allow tabs in filenames.
const SOURCE_NAME: &str = if cfg!(windows) {
    "new notes.rs"
} else {
    "new\tnotes.rs"
};

fn repository(sandbox: &Sandbox) -> PathBuf {
    let root = sandbox.path("project");
    sandbox.write(
        "project/tool/src/vault/search.rs",
        "pub fn search_notes() {}\n",
    );
    sandbox.write(
        "project/tool/src/main.rs",
        "enum Command { Search, MarketplaceAutoUpdate }\nconst FILE: &str = \"options.toml\";\n",
    );
    git(sandbox, &root, &["init", "--quiet"]);
    root
}

fn docs(sandbox: &Sandbox, arguments: &[&str]) -> Output {
    let mut command = sandbox.tightship(arguments);
    command.current_dir(sandbox.path("project"));
    run(&mut command)
}

fn assert_findings(output: &Output, expected: &[&str]) {
    let stdout = stdout_of(output);
    assert_eq!(output.status.code(), Some(1), "stdout: {stdout}");
    assert_eq!(stderr_of(output), "", "the findings go to stdout only");
    let found: Vec<&str> = stdout.lines().filter(|line| line.contains(" — ")).collect();
    assert_eq!(found, expected, "stdout: {stdout}");
}

#[test]
fn passes_docs_that_match_the_code() {
    let sandbox = Sandbox::new();
    repository(&sandbox);
    sandbox.write(&format!("project/tool/src/vault/{SOURCE_NAME}"), "");
    sandbox.write("project/.gitignore", "*.cache\n");
    sandbox.write(
        "project/docs/system/vault.md",
        &format!("---\ncovers: [\"tool/src/vault/{SOURCE_NAME}\", tool/src/vault/**, tool/src/main.rs]\n---\n\n# Vault\n\n`tool search` and `tool marketplace-auto-update` run `search_notes()` from \
         `tool/src/vault/search.rs`, which reads `options.toml`. It writes `generated.cache`. See [the index](README.md#docs) and \
         [the site](https://example.test).\n\n```sh\ntool gone TODO\n```\n"),
    );
    sandbox.write("project/docs/system/README.md", "# Docs\n\nThe index.\n");
    let output = docs(&sandbox, &["docs", "check"]);
    assert_succeeds(&output);
    assert_eq!(stdout_of(&output), "2 docs, 0 findings\n");
}

#[test]
fn reports_links_to_missing_files_and_anchors() {
    let sandbox = Sandbox::new();
    repository(&sandbox);
    sandbox.write("project/README.md", "# Project\n");
    sandbox.write(
        "project/docs/guide.md",
        "# Guide\n\n[a](gone.md) and [b](other.md#nowhere) and [c](#guide).\n\n\
         [d](../README.md#project) and [e](../README.md#nowhere).\n",
    );
    sandbox.write("project/docs/other.md", "# Other\n");
    assert_findings(
        &docs(&sandbox, &["docs", "check"]),
        &[
            "docs/guide.md:3 — link to gone.md: no such file",
            "docs/guide.md:3 — link to other.md#nowhere: no anchor #nowhere",
            "docs/guide.md:5 — link to ../README.md#nowhere: no anchor #nowhere",
        ],
    );
}

#[test]
fn reports_references_the_covered_code_dropped() {
    let sandbox = Sandbox::new();
    repository(&sandbox);
    sandbox.write(
        "project/docs/system/vault.md",
        "---\ncovers:\n  - tool/src/vault/**\n  - tool/src/gone/**\n---\n\n# Vault\n\n`tool/src/vault/lint.rs` holds `lint_notes`.\n\n`tool vault prune` runs it.\n",
    );
    sandbox.write(
        "project/crates/ship/src/main.rs",
        "enum Command { Launch }\n",
    );
    sandbox.write(
        "project/docs/system/ship.md",
        "---\ncovers: [crates/ship/src/**]\n---\n\n# Ship\n\n`ship launch` replaced `ship moor`.\n",
    );
    assert_findings(
        &docs(&sandbox, &["docs", "check"]),
        &[
            "docs/system/ship.md:7 — `ship moor`: `moor` is in none of the code under `crates/ship/`",
            "docs/system/vault.md:4 — covers `tool/src/gone/**`, which matches no file",
            "docs/system/vault.md:9 — `lint_notes` is in none of the code the doc covers",
            "docs/system/vault.md:9 — `tool/src/vault/lint.rs` names no file in the repository",
            "docs/system/vault.md:11 — `tool vault prune`: `prune` is in none of the code under `tool/`",
        ],
    );
}

#[test]
fn reports_system_docs_without_covers_and_only_links_in_history() {
    let sandbox = Sandbox::new();
    repository(&sandbox);
    sandbox.write("project/docs/README.md", "# Docs\n");
    sandbox.write("project/docs/system/README.md", "# System\n");
    sandbox.write("project/docs/system/build.md", "# Build\n\nTBD.\n");
    sandbox.write(
        "project/docs/specs/export.md",
        "# Export\n\nTODO later, and [x](gone.md).\n",
    );
    sandbox.write(
        "project/docs/product/roadmap/sprints/sprint-01.md",
        "# Sprint\n\nTODO later, and [x](gone.md).\n",
    );
    sandbox.write(
        "project/docs/product/roadmap/README.md",
        "# Roadmap\n\nFIXME, see `TODO`.\n",
    );
    assert_findings(
        &docs(&sandbox, &["docs", "check"]),
        &[
            "docs/product/roadmap/README.md:3 — FIXME marker left in the doc",
            "docs/product/roadmap/sprints/sprint-01.md:3 — link to gone.md: no such file",
            "docs/specs/export.md:3 — link to gone.md: no such file",
            "docs/system/build.md:1 — covers no code; list the paths it describes under `covers` in its front matter",
            "docs/system/build.md:3 — TBD marker left in the doc",
        ],
    );
}

#[test]
fn applies_the_rules_to_the_folder_names_of_the_repository() {
    let sandbox = Sandbox::new();
    repository(&sandbox);
    sandbox.write(
        "project/docs/README.md",
        "---\nfolders:\n  product: produto\n  presentation: apresentacao\n  presentation/manual: apresentacao/manuel\n  system: sistema\n  specs: especificacoes\n  sytem/architecture: sistema\n---\n\n# Docs\n",
    );
    sandbox.write("project/docs/sistema/build.md", "# Build\n");
    sandbox.write(
        "project/docs/produto/roadmap/sprints/sprint-01.md",
        "# Sprint\n\nTODO later.\n",
    );
    sandbox.write("project/docs/apresentacao/manuel/README.md", "# Manual\n");
    assert_findings(
        &docs(&sandbox, &["docs", "check"]),
        &[
            "docs/README.md:7 — `folders` names `especificacoes`, which does not exist under `docs/`",
            "docs/README.md:8 — `folders` has the key `sytem/architecture`, which is not a path of the docs structure",
            "docs/sistema/build.md:1 — covers no code; list the paths it describes under `covers` in its front matter",
        ],
    );
}

#[test]
fn reports_presentation_docs_that_do_not_stand_alone() {
    let sandbox = Sandbox::new();
    repository(&sandbox);
    sandbox.write("project/docs/product/requirements/README.md", "# SRS\n");
    sandbox.write("project/docs/presentation/README.md", "# Overview\n");
    sandbox.write(
        "project/docs/presentation/manual/README.md",
        "# Manual\n\n[Overview](../README.md) and [the site](https://example.test).\n",
    );
    sandbox.write(
        "project/docs/presentation/scope.md",
        "---\ncovers: [docs/product/requirements/**]\n---\n\n# Scope\n\n\
         [a](../product/requirements/README.md) and ![b](../gone.png).\n",
    );
    assert_findings(
        &docs(&sandbox, &["docs", "check"]),
        &[
            "docs/presentation/README.md:1 — covers no source; list the docs or code it was written from under `covers` in its front matter",
            "docs/presentation/scope.md:7 — link to ../product/requirements/README.md: leaves the presentation docs, which are sent on their own",
            "docs/presentation/scope.md:7 — link to ../gone.png: leaves the presentation docs, which are sent on their own",
        ],
    );
}

#[test]
fn names_the_docs_a_diff_affects() {
    let sandbox = Sandbox::new();
    let root = repository(&sandbox);
    sandbox.write(
        "project/docs/system/vault.md",
        "---\ncovers: [tool/src/vault/**]\n---\n\n# Vault\n",
    );
    sandbox.write(
        "project/docs/system/main.md",
        "---\ncovers: [tool/src/main.rs]\n---\n\n# Main\n",
    );
    commit(&sandbox, &root, "start");

    let output = docs(&sandbox, &["docs", "affected"]);
    assert_succeeds(&output);
    assert_eq!(stdout_of(&output), "no doc covers the changed files\n");

    sandbox.write(
        "project/tool/src/vault/search.rs",
        "pub fn find_notes() {}\n",
    );
    sandbox.write(
        &format!("project/tool/src/vault/{SOURCE_NAME}"),
        "pub fn write() {}\n",
    );
    let expected =
        format!("docs/system/vault.md ← tool/src/vault/{SOURCE_NAME}, tool/src/vault/search.rs\n");
    let output = docs(&sandbox, &["docs", "affected"]);
    assert_succeeds(&output);
    assert_eq!(stdout_of(&output), expected);

    commit(&sandbox, &root, "change");
    let output = docs(&sandbox, &["docs", "affected", "--base", "HEAD~1"]);
    assert_succeeds(&output);
    assert_eq!(stdout_of(&output), expected);
}
