//! The codebase map hook.

use super::*;

fn map_in(sandbox: &Sandbox, folder: &Path) -> std::process::Output {
    let mut command = sandbox.tightship(&["hook", "map"]);
    command.current_dir(folder);
    run(&mut command)
}

fn git_repository(sandbox: &Sandbox, name: &str, files: &[(&str, &str)]) -> PathBuf {
    for (path, text) in files {
        sandbox.write(&format!("{name}/{path}"), text);
    }
    let folder = sandbox.path(name);
    for arguments in [&["init", "-q"][..], &["add", "-A"][..]] {
        let mut git = Command::new("git");
        git.args(arguments)
            .current_dir(&folder)
            .env("GIT_CONFIG_GLOBAL", sandbox.path(".gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1");
        assert_succeeds(&run(&mut git));
    }
    folder
}

#[test]
fn map_lists_tracked_paths_relative_to_the_working_folder_with_contract_off() {
    let sandbox = Sandbox::new();
    let folder = git_repository(
        &sandbox,
        "project",
        &[
            ("Makefile", "all:"),
            ("src/árvore com espaço.ex", "defmodule Example do end"),
            ("src/migrations/schema.sql", "CREATE TABLE sample (id INT);"),
            #[cfg(unix)]
            ("src/notes\nfrom-git.txt", "notes"),
            ("src/tests/sample.rs", "pub fn hidden_from_output() {}"),
        ],
    );
    sandbox.write("project/src/untracked.ex", "untracked");
    let options = sandbox.write("data/options.json", r#"{"contract": false}"#);
    let mut command = sandbox.tightship(&["hook", "map"]);
    command
        .current_dir(folder.join("src"))
        .env("TIGHTSHIP_DATA", options.parent().expect("the data folder"));

    let output = run(&mut command);

    assert_succeeds(&output);
    let expected = [
        "# Codebase map",
        "",
        "migrations/schema.sql",
        #[cfg(unix)]
        r"notes\nfrom-git.txt",
        "tests/sample.rs",
        "árvore com espaço.ex",
        "",
    ]
    .join("\n");
    assert_eq!(stdout_of(&output), expected);
    let root = map_in(&sandbox, &folder);
    assert_succeeds(&root);
    assert!(stdout_of(&root).contains("\nMakefile\n"));
}

#[test]
fn map_past_its_budget_folds_into_folders_and_keeps_every_one() {
    let sandbox = Sandbox::new();
    let files: Vec<String> = (0..40)
        .flat_map(|number| {
            (0..2)
                .map(move |copy| format!("folder{number:02}/{copy}-{}.ex", "long-name".repeat(10)))
        })
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|path| (path.as_str(), "")).collect();
    let folder = git_repository(&sandbox, "project", &files);

    let output = map_in(&sandbox, &folder);

    assert_succeeds(&output);
    let map = stdout_of(&output);
    assert!(map.chars().count() <= 2_000);
    assert!(map.contains("\nfolder00/ (2 files)\n"), "{map}");
    assert!(map.contains("\nfolder39/ (2 files)\n"), "{map}");
    assert!(!map.contains("(More paths not listed)"), "{map}");
}

#[test]
fn map_past_its_budget_even_by_top_folder_reports_truncation() {
    let sandbox = Sandbox::new();
    let files: Vec<String> = (0..400)
        .map(|number| format!("folder{number:03}/{}.ex", "long-name".repeat(4)))
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|path| (path.as_str(), "")).collect();
    let folder = git_repository(&sandbox, "project", &files);

    let output = map_in(&sandbox, &folder);

    assert_succeeds(&output);
    let map = stdout_of(&output);
    assert!(map.chars().count() <= 2_000);
    assert!(map.contains("\nfolder000/long-name"), "{map}");
    assert!(map.ends_with("(More paths not listed)\n"), "{map}");
}

#[test]
fn map_walks_a_folder_without_git_and_prints_nothing_for_an_empty_folder() {
    let sandbox = Sandbox::new();
    let empty = sandbox.path("empty");
    std::fs::create_dir(&empty).expect("an empty folder");
    let no_paths = map_in(&sandbox, &empty);
    assert_succeeds(&no_paths);
    assert_eq!(stdout_of(&no_paths), "");

    sandbox.write("project/.config/settings", "settings");
    sandbox.write("project/tests/sample", "test");
    let output = map_in(&sandbox, &sandbox.path("project"));
    assert_succeeds(&output);
    assert_eq!(
        stdout_of(&output),
        "# Codebase map\n\n.config/settings\ntests/sample\n"
    );
}
