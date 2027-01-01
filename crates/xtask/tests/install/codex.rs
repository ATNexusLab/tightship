//! Release verification, native selection, and stable hook registration for Codex.

use std::collections::BTreeMap;

use super::*;

const CODEX: &str = r#"#!/bin/sh
set -eu
if [ "$1" = "--version" ]; then
    echo "codex-cli 0.174.0"
    exit 0
fi
cd "$CODEX_HOME/tightship"
root=$(pwd -W 2>/dev/null || pwd -P)
case "$*" in
    "plugin marketplace add "*)
        printf '[marketplaces.tightship]\nsource_type = "local"\nsource = "%s"\n' "$root" >> ../config.toml
        ;;
    "plugin add --json tightship@tightship")
        version=$(sed -nE 's|.*"path": "\./releases/([^"]+)".*|\1|p' .agents/plugins/marketplace.json)
        [ -n "$version" ]
        printf '%s\n' "$version" > ../selected
        printf '%s\n' "$version" >> ../selection-log
        reported=$version
        if [ -f ../reject-version ] && [ "$(cat ../reject-version)" = "$version" ]; then
            reported=0.0.0
        fi
        printf '{"pluginId":"tightship@tightship","version":"%s","installedPath":"%s/releases/%s"}\n' "$reported" "$root" "$version"
        ;;
    "plugin remove tightship@tightship")
        rm -f ../selected
        ;;
    "plugin marketplace remove tightship")
        [ ! -f ../reject-removal ] || exit 1
        awk '/^\[marketplaces\.tightship\]$/ { skip=1; next } /^\[/ { skip=0 } !skip' ../config.toml > ../config-next.toml
        mv ../config-next.toml ../config.toml
        ;;
    *) exit 1 ;;
esac
"#;

fn tree(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            files.extend(tree(&path));
        } else {
            let bytes = fs::read(&path).expect("a file");
            files.insert(path, bytes);
        }
    }
    files
}

#[test]
fn verified_release_installs_with_one_stable_hook_and_preserves_existing_choices() {
    let (zip, digest) = release_zip("codex");
    let manifest: serde_json::Value = serde_json::from_slice(
        &fs::read(repo_root().join("dist/codex/.codex-plugin/plugin.json")).expect("manifest"),
    )
    .expect("JSON");
    let version = manifest["version"].as_str().expect("release version");
    for installer in INSTALLERS {
        let mut env = MockEnvironment::new();
        env.home_dir = env.home_dir.join("home with spaces");
        let codex_home = env.home_dir.join(".codex");
        fs::create_dir_all(&codex_home).expect("the Codex home");
        env.add_mock_script("codex", CODEX);
        fs::write(env.downloads_dir.join("tightship-codex.zip"), &zip).expect("release");
        let hooks_file = codex_home.join("hooks.json");
        let third_party =
            serde_json::json!({ "hooks": [{ "type": "command", "command": "echo third-party" }] });
        fs::write(
            &hooks_file,
            serde_json::json!({ "hooks": { "SessionStart": [third_party] } }).to_string(),
        )
        .expect("existing hook");

        let released = env.released(installer, &["", "", &digest]);
        let flags = ["--harness", "codex", "--yes"];
        let mut first = flags.to_vec();
        first.extend(["--memory", "false"]);
        let existing_file = codex_home.join("tightship/session-launcher.tightship.tmp");
        fs::create_dir_all(existing_file.parent().expect("the data folder")).expect("plugin data");
        fs::write(&existing_file, "existing file").expect("the old temporary path");
        assert_exit(installer, &env.run_script(installer, &released, &first), 0);
        assert_eq!(
            fs::read_to_string(&existing_file).expect("the existing file"),
            "existing file"
        );
        let active = codex_home.join("tightship/active-version");
        let original_hooks = fs::read_to_string(&hooks_file).expect("hook file");
        let mut hooks: serde_json::Value = serde_json::from_str(&original_hooks).expect("JSON");
        let groups = hooks["hooks"]["SessionStart"]
            .as_array()
            .expect("hook groups");
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0], third_party);
        let command = groups[1]["hooks"][0]["command"]
            .as_str()
            .expect("hook command");
        assert!(
            command.contains("home with spaces") && command.ends_with(" hook dispatch-installed")
        );
        assert_eq!(groups[1]["hooks"][0]["additionalContextLimit"], 0);
        assert_eq!(fs::read_to_string(&active).expect("active").trim(), version);
        let config = fs::read_to_string(codex_home.join("config.toml")).expect("native config");
        assert!(config.contains("status_line = [\"five-hour-limit\", \"weekly-limit\""));
        assert!(config.contains("terminal_title = [\"spinner\", \"project\", \"task-progress\"]"));

        hooks["hooks"]["SessionStart"][1]["hooks"][0]
            .as_object_mut()
            .expect("handler")
            .remove("additionalContextLimit");
        fs::write(&hooks_file, hooks.to_string()).expect("pre-context handler");
        assert_exit(installer, &env.run_script(installer, &released, &flags), 0);
        assert_eq!(
            fs::read_to_string(&hooks_file).expect("migrated hook file"),
            original_hooks
        );
        assert_exit(installer, &env.run_script(installer, &released, &flags), 0);
        assert_eq!(
            fs::read_to_string(&hooks_file).expect("hook file"),
            original_hooks
        );
        let options = codex_home.join("tightship/options.toml");
        let original_options = fs::read_to_string(&options).expect("saved options");
        assert!(original_options.contains("memory = false"));

        let alternate = env.temp_dir.path().join("alternate release");
        zip::ZipArchive::new(Cursor::new(&zip))
            .expect("release zip")
            .extract(&alternate)
            .expect("extract alternate fixture");
        let alternate_path = alternate.to_str().expect("path");
        fs::write(alternate.join("added.md"), "another build\n").expect("different content");
        let before = tree(&codex_home);
        let attempt = env.run(
            installer,
            &[
                "--harness",
                "codex",
                "--yes",
                "--memory",
                "true",
                "--from-dir",
                alternate_path,
            ],
        );
        assert_installer_fails_with(
            installer,
            &attempt,
            &format!(
                "tightship {version} is already installed with different files; nothing changed. Uninstall it first, or install into a throwaway CODEX_HOME."
            ),
        );
        assert!(tree(&codex_home) == before, "{installer:?}: files changed");

        let mut alternate_manifest = manifest.clone();
        alternate_manifest["version"] = "9.9.9".into();
        fs::write(
            alternate.join(".codex-plugin/plugin.json"),
            alternate_manifest.to_string(),
        )
        .expect("alternate manifest");
        let install_alternate = ["--harness", "codex", "--yes", "--from-dir", alternate_path];
        #[cfg(unix)]
        {
            let invalid_entry = alternate.join("linked-release-entry");
            std::os::unix::fs::symlink("local-install.json", &invalid_entry)
                .expect("unsupported entry in the fixture");
            let releases = codex_home.join("tightship/releases");
            let existing_directory = releases.join(".installing");
            fs::create_dir(&existing_directory).expect("the old temporary path");
            let existing_file = existing_directory.join("keep");
            fs::write(&existing_file, "existing file").expect("an existing file");
            let before = fs::read_dir(&releases).expect("releases").count();
            let attempt = env.run(installer, &install_alternate);
            assert_installer_fails_with(installer, &attempt, "unsupported entry");
            assert!(!releases.join("9.9.9").exists());
            assert_eq!(fs::read_dir(&releases).expect("releases").count(), before);
            assert_eq!(
                fs::read_to_string(&existing_file).expect("the existing release file"),
                "existing file"
            );
            assert_eq!(fs::read_to_string(&active).expect("active").trim(), version);
            fs::remove_file(invalid_entry).expect("allow copying the release");
        }
        fs::write(codex_home.join("reject-version"), "9.9.9").expect("failed selection fixture");
        let attempt = env.run(installer, &install_alternate);
        assert_installer_fails_with(
            installer,
            &attempt,
            "expected tightship@tightship at version 9.9.9",
        );
        assert_eq!(fs::read_to_string(&active).expect("active").trim(), version);
        assert_eq!(
            fs::read_to_string(codex_home.join("selected"))
                .expect("selection")
                .trim(),
            version
        );
        assert_eq!(
            fs::read_to_string(&hooks_file).expect("hook file"),
            original_hooks
        );
        assert_eq!(
            fs::read_to_string(&options).expect("saved options"),
            original_options
        );
        assert!(!codex_home.join("tightship/releases/9.9.9").exists());

        fs::remove_file(codex_home.join("reject-version")).expect("allow selection");
        let hooks_before_failure = format!("\u{feff}{}\r\n", original_hooks.trim_end());
        fs::write(&hooks_file, &hooks_before_failure).expect("hooks with a BOM and CRLF");
        let record = codex_home.join("tightship/status-line.json");
        let original_record = fs::read(&record).expect("restoration record");
        fs::write(&record, "damaged").expect("invalid restoration record");
        let attempt = env.run(
            installer,
            &[
                "--harness",
                "codex",
                "--yes",
                "--memory",
                "true",
                "--from-dir",
                alternate_path,
            ],
        );
        assert_installer_fails_with(installer, &attempt, "status-line.json");
        assert_eq!(fs::read_to_string(&active).expect("active").trim(), version);
        assert_eq!(
            fs::read_to_string(codex_home.join("selected"))
                .expect("selection")
                .trim(),
            version
        );
        assert_eq!(
            fs::read(&hooks_file).expect("restored hooks"),
            hooks_before_failure.as_bytes()
        );
        assert_eq!(
            fs::read_to_string(&options).expect("options"),
            original_options
        );
        assert!(!codex_home.join("tightship/releases/9.9.9").exists());
        fs::write(&record, original_record).expect("restore fixture");

        let released = env.released(installer, &["", "", &"0".repeat(64)]);
        let output = env.run_script(installer, &released, &flags);
        assert_installer_fails_with(installer, &output, "tightship-codex.zip has sha256");
        assert_eq!(fs::read_to_string(&active).expect("active").trim(), version);

        let retry = env.run(installer, &install_alternate);
        assert_exit(installer, &retry, 0);
        assert_eq!(fs::read_to_string(&active).expect("active").trim(), "9.9.9");
    }
}

#[cfg(unix)]
#[test]
fn native_displays_follow_install_and_direct_option_edits_and_restore_owned_keys() {
    use serde_json::json;

    let source = repo_root().join("dist/codex");
    let footer = [
        "five-hour-limit",
        "weekly-limit",
        "context-remaining",
        "model-with-reasoning",
    ];
    let title = ["spinner", "project", "task-progress"];
    for (previous_footer, previous_title) in [
        (Some(vec!["current-dir"]), None),
        (None, Some(vec![])),
        (None, None),
        (Some(vec![]), Some(vec!["project"])),
    ] {
        let env = MockEnvironment::new();
        let home = fs::canonicalize(&env.home_dir)
            .expect("absolute home")
            .join(".codex");
        fs::create_dir_all(&home).expect("Codex home");
        env.add_mock_script("codex", CODEX);
        let config_file = home.join("config.toml");
        let data = home.join("tightship");
        let record = data.join("status-line.json");
        let options_file = data.join("options.toml");
        let mut user =
            String::from("# Keep this comment\nmodel = 'keep-this'\n[tui]\ntheme = 'keep-this'\n");
        if let Some(items) = &previous_footer {
            user.push_str(&format!("status_line = {items:?}\n"));
        }
        if let Some(items) = &previous_title {
            user.push_str(&format!("terminal_title = {items:?}\n"));
        }
        fs::write(&config_file, &user).expect("existing user config");

        let install = |enabled| {
            env.run(
                Installer::Sh,
                &[
                    "--harness",
                    "codex",
                    "--from-dir",
                    source.to_str().expect("source"),
                    "--yes",
                    "--memory",
                    "false",
                    "--auto-update",
                    "false",
                    "--status-line",
                    enabled,
                ],
            )
        };
        let displays = |expected_footer: Option<&[&str]>, expected_title: Option<&[&str]>| {
            let text = fs::read_to_string(&config_file).expect("config text");
            assert!(text.contains("# Keep this comment\nmodel = 'keep-this'"));
            assert!(text.contains("theme = 'keep-this'"));
            let config = toml::from_str::<toml::Table>(&text).expect("Codex config");
            let tui = config["tui"].as_table().expect("tui");
            for (key, expected) in [
                ("status_line", expected_footer),
                ("terminal_title", expected_title),
            ] {
                let expected = expected.map(|values| {
                    toml::Value::Array(
                        values
                            .iter()
                            .map(|value| toml::Value::String((*value).to_owned()))
                            .collect(),
                    )
                });
                assert_eq!(tui.get(key), expected.as_ref(), "{key}");
            }
        };
        let original = || displays(previous_footer.as_deref(), previous_title.as_deref());
        let event = |name: &str| {
            let mut child = env
                .command(
                    data.join("session-launcher").to_str().expect("launcher"),
                    &home,
                )
                .args(["hook", "dispatch-installed"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("session launcher");
            write!(
                child.stdin.take().expect("stdin"),
                "{}", json!({"hook_event_name": name, "cwd": home, "source": "startup", "session_id": "test"})
            ).expect("send event");
            assert_exit(
                Installer::Sh,
                &child.wait_with_output().expect("event result"),
                0,
            );
        };
        let edit = |before: &str, after: &str| {
            let options = fs::read_to_string(&options_file).expect("options");
            assert!(options.contains(before));
            fs::write(&options_file, options.replace(before, after)).expect("edit option");
            event("SessionStart");
            event("SessionEnd");
        };
        let uninstall = || {
            env.command(
                source.join("bin/tightship").to_str().expect("launcher"),
                &home,
            )
            .arg("uninstall-local")
            .arg(&home)
            .output()
            .expect("uninstall")
        };

        assert_exit(Installer::Sh, &install("false"), 0);
        original();
        assert!(!record.exists());
        assert_exit(Installer::Sh, &install("true"), 0);
        displays(Some(&footer), Some(&title));
        let saved = fs::read(&record).expect("restoration record");
        assert_exit(Installer::Sh, &install("true"), 0);
        assert_eq!(fs::read(&record).expect("reinstall record"), saved);

        edit("status_line = true", "status_line = false");
        original();
        assert!(!record.exists());
        edit("status_line = false", "status_line = true");
        displays(Some(&footer), Some(&title));
        assert_exit(Installer::Sh, &install("false"), 0);
        original();
        assert_exit(Installer::Sh, &install("true"), 0);

        let text = fs::read_to_string(&config_file).expect("enabled config");
        let manual = text
            .lines()
            .map(|line| {
                if line.starts_with("status_line =") {
                    "status_line = ['model']"
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        fs::write(&config_file, manual).expect("manual footer edit");
        event("SessionStart");
        event("SessionEnd");
        displays(Some(&["model"]), Some(&title));

        fs::write(home.join("reject-removal"), "").expect("fail after native removal");
        assert_exit(Installer::Sh, &uninstall(), 1);
        displays(Some(&["model"]), previous_title.as_deref());
        fs::remove_file(home.join("reject-removal")).expect("retry native removal");
        assert_exit(Installer::Sh, &uninstall(), 0);
        displays(Some(&["model"]), previous_title.as_deref());
        assert!(!record.exists());
    }
}

#[cfg(unix)]
#[test]
fn queued_update_waits_for_sessions_and_uninstall_resumes_without_losing_data() {
    use serde_json::{Value, json};
    let env = MockEnvironment::new();
    let home = fs::canonicalize(&env.home_dir)
        .expect("absolute home")
        .join(".codex");
    let data = home.join("tightship");
    fs::create_dir_all(&home).expect("Codex home");
    env.add_mock_script("codex", CODEX);
    fs::write(home.join("config.toml"), "model = \"keep-this\"\n").expect("user config");
    let hook_path = home.join("hooks.json");
    let other = json!({"hooks": [{"type": "command", "command": "echo third-party"}]});
    fs::write(
        &hook_path,
        json!({"hooks": {"SessionStart": [other]}}).to_string(),
    )
    .expect("user hook");

    let source = repo_root().join("dist/codex");
    let launcher = source.join("bin/tightship");
    let (archive, _) = release_zip("codex");
    let candidate = env.temp_dir.path().join("candidate");
    zip::ZipArchive::new(Cursor::new(archive))
        .expect("release zip")
        .extract(&candidate)
        .expect("extract");
    let manifest_file = candidate.join(".codex-plugin/plugin.json");
    let original: Value =
        serde_json::from_slice(&fs::read(&manifest_file).expect("manifest")).expect("JSON");
    let prior = original["version"].as_str().expect("version").to_owned();
    let next = "9.9.9";
    let mut manifest = original;
    manifest["version"] = next.into();
    fs::write(&manifest_file, manifest.to_string()).expect("candidate manifest");
    let metadata: Value =
        serde_json::from_slice(&fs::read(candidate.join("local-install.json")).expect("metadata"))
            .expect("JSON");
    let contract = metadata["contract_parts"][0]
        .as_str()
        .expect("contract file");
    fs::write(
        candidate.join("contract").join(contract),
        "New release contract marker",
    )
    .expect("candidate contract");
    let (archive, digest) = release_zip_at(&candidate);
    let archive_name = "tightship-codex.zip";
    fs::write(env.downloads_dir.join(archive_name), archive).expect("publish candidate");
    let catalog = |sha256: &str| {
        fs::write(
            env.downloads_dir.join("latest.json"),
            json!({
                "tag": format!("v{next}"), "version": next,
                "assets": {"codex": {"archive": archive_name, "sha256": sha256}}
            })
            .to_string(),
        )
        .expect("publish catalog");
    };
    catalog(&"0".repeat(64));

    let vault = data.join("my-vault");
    fs::create_dir_all(&vault).expect("vault folder");
    fs::write(vault.join("saved-note"), "preserved").expect("vault note");
    let install = env.run(
        Installer::Sh,
        &[
            "--harness",
            "codex",
            "--yes",
            "--from-dir",
            source.to_str().expect("source"),
            "--memory",
            "false",
            "--status-line",
            "true",
            "--vault-folder",
            vault.to_str().expect("vault"),
        ],
    );
    assert_exit(Installer::Sh, &install, 0);
    let options_file = data.join("options.toml");
    let options = fs::read_to_string(&options_file).expect("saved options");
    let displays = fs::read(data.join("status-line.json")).expect("saved display choices");
    let active = || {
        fs::read_to_string(data.join("active-version"))
            .expect("active release")
            .trim()
            .to_owned()
    };
    let hook = |name: &str, source: &str, id: &str| {
        let mut child = env
            .command(
                data.join("session-launcher").to_str().expect("launcher"),
                &home,
            )
            .arg("hook")
            .arg("dispatch-installed")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("session launcher");
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(
                json!({
                    "hook_event_name": name, "cwd": home, "source": source, "session_id": id,
                })
                .to_string()
                .as_bytes(),
            )
            .expect("send event");
        let output = child.wait_with_output().expect("event result");
        assert_exit(Installer::Sh, &output, 0);
        String::from_utf8(output.stdout).expect("hook output")
    };
    let start = |id| hook("SessionStart", "startup", id);
    let end = |id| hook("SessionEnd", "", id);
    let update = || {
        env.command(launcher.to_str().expect("launcher"), &home)
            .env("TIGHTSHIP_DATA", &data)
            .arg("update")
            .output()
            .expect("update")
    };
    assert_exit(Installer::Sh, &update(), 1);
    assert_eq!(active(), prior);
    assert!(start("old-a").contains("refused the 9.9.9 update"));
    assert!(!start("old-b").contains("refused the 9.9.9 update"));
    catalog(&digest);
    assert_exit(Installer::Sh, &update(), 0);
    assert!(data.join("releases").join(next).is_dir());
    end("old-a");
    assert!(!start("old-b").contains("New release contract marker"));
    assert_eq!(active(), prior);
    end("old-b");

    fs::write(
        &options_file,
        options.replace("auto_update = true", "auto_update = false"),
    )
    .expect("disable updates");
    assert!(!start("disabled").contains("New release contract marker"));
    assert_eq!(active(), prior);
    end("disabled");
    fs::write(&options_file, &options).expect("enable updates");
    fs::write(home.join("reject-version"), next).expect("reject candidate selection");
    assert!(!start("failed").contains("New release contract marker"));
    assert_eq!(active(), prior);
    assert_eq!(
        fs::read_to_string(home.join("selected"))
            .expect("rolled back selection")
            .trim(),
        prior
    );
    end("failed");
    fs::remove_file(home.join("reject-version")).expect("allow candidate selection");

    let ledger = data.join("lifecycle.json");
    let mut interrupted: Value =
        serde_json::from_slice(&fs::read(&ledger).expect("lifecycle ledger")).expect("JSON");
    interrupted["activating"] = json!({"from": prior, "to": next});
    fs::write(&ledger, interrupted.to_string()).expect("interrupted activation");
    fs::write(home.join("selected"), next).expect("interrupted native selection");

    let updated = start("new");
    assert!(updated.contains("New release contract marker"), "{updated}");
    assert!(
        updated.contains(&format!("tightship was updated from {prior} to {next}.")),
        "{updated}"
    );
    assert_eq!(active(), next);
    assert_eq!(
        fs::read_to_string(&options_file).expect("saved options"),
        options
    );
    let selection_log = fs::read_to_string(home.join("selection-log")).expect("selection log");
    assert!(selection_log.ends_with(&format!("{prior}\n{next}\n")));

    let mut committed: Value =
        serde_json::from_slice(&fs::read(&ledger).expect("lifecycle ledger")).expect("JSON");
    committed["pending"] = json!(next);
    committed["activating"] = interrupted["activating"].clone();
    fs::write(&ledger, committed.to_string()).expect("interruption after switching active version");

    let recovered = start("recovered");
    assert!(
        recovered.contains("New release contract marker"),
        "{recovered}"
    );
    assert!(
        recovered.contains(&format!("tightship was updated from {prior} to {next}.")),
        "{recovered}"
    );
    assert_eq!(active(), next);
    assert_eq!(
        fs::read_to_string(home.join("selection-log")).expect("selection log"),
        selection_log
    );

    fs::write(
        &options_file,
        options.replace("auto_update = true", "auto_update = false"),
    )
    .expect("disable updates before cleanup");
    std::thread::scope(|threads| {
        let first = threads.spawn(|| start("next-a"));
        let second = threads.spawn(|| start("next-b"));
        assert!(
            !first
                .join()
                .expect("first start")
                .contains("tightship was updated")
        );
        assert!(
            !second
                .join()
                .expect("second start")
                .contains("tightship was updated")
        );
    });
    assert!(!data.join("releases").join(&prior).exists());
    assert_eq!(
        fs::read(data.join("status-line.json")).expect("retained display choices"),
        displays
    );
    end("new");
    end("recovered");
    end("next-a");
    end("next-b");

    let uninstall = || {
        env.command(launcher.to_str().expect("launcher"), &home)
            .arg("uninstall-local")
            .arg(&home)
            .output()
            .expect("uninstall")
    };
    let receipt = data.join("uninstall.json");
    fs::write(home.join("reject-removal"), "").expect("fail after native removal");
    assert_exit(Installer::Sh, &uninstall(), 1);
    assert!(!home.join("selected").exists());
    let saved: Value =
        serde_json::from_slice(&fs::read(&receipt).expect("uninstall receipt")).expect("JSON");
    assert_eq!(saved["installation"], metadata);
    assert_eq!(saved["vault"], json!(vault));
    fs::remove_file(home.join("reject-removal")).expect("retry native removal");
    assert_exit(Installer::Sh, &uninstall(), 0);
    assert!(!receipt.exists());
    assert_exit(Installer::Sh, &uninstall(), 0);
    assert!(!data.join("releases").exists());
    assert_eq!(
        fs::read_to_string(vault.join("saved-note")).expect("vault note"),
        "preserved"
    );
    assert_eq!(
        fs::read_to_string(home.join("config.toml")).expect("user config"),
        "model = \"keep-this\"\n"
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(hook_path).expect("user hook")).expect("JSON"),
        json!({"hooks": {"SessionStart": [other]}})
    );
}
