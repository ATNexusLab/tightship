//! Release verification, native selection, and stable hook registration for Codex.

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
        printf '[marketplaces.tightship]\nsource_type = "local"\nsource = "%s"\n' "$root" > ../config.toml
        ;;
    "plugin add --json tightship@tightship")
        version=$(sed -nE 's|.*"path": "\./releases/([^"]+)".*|\1|p' .agents/plugins/marketplace.json)
        [ -n "$version" ]
        printf '%s\n' "$version" > ../selected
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
        rm -f ../config.toml
        ;;
    *) exit 1 ;;
esac
"#;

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
        assert_exit(installer, &env.run_script(installer, &released, &first), 0);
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
        let mut alternate_manifest = manifest.clone();
        alternate_manifest["version"] = "9.9.9".into();
        fs::write(
            alternate.join(".codex-plugin/plugin.json"),
            alternate_manifest.to_string(),
        )
        .expect("alternate manifest");
        fs::write(codex_home.join("reject-version"), "9.9.9").expect("failed selection fixture");
        let attempt = env.run(
            installer,
            &[
                "--harness",
                "codex",
                "--yes",
                "--from-dir",
                alternate.to_str().expect("path"),
            ],
        );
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

        let released = env.released(installer, &["", "", &"0".repeat(64)]);
        let output = env.run_script(installer, &released, &flags);
        assert_installer_fails_with(installer, &output, "tightship-codex.zip has sha256");
        assert_eq!(fs::read_to_string(&active).expect("active").trim(), version);
    }
}
