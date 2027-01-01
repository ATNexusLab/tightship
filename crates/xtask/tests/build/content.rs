//! The front matter and names of the pieces, and how errors are reported.

use super::*;

#[test]
fn an_unknown_front_matter_key_fails() {
    let repository = Repository::with(&[(
        "plugin/content/agents/adversarial-verifier.md",
        "+++\nname = \"adversarial-verifier\"\ndescription = \"Verify\"\naccess = \"read-only\"\ntools = \"Read\"\n+++\nVerify.\n"
            .to_owned(),
    )]);

    assert_fails_with(
        &repository.run("build"),
        "error: plugin/content/agents/adversarial-verifier.md: front matter: unknown key \"tools\"",
    );
}

#[test]
fn a_name_that_differs_from_its_file_fails() {
    let repository = Repository::with(&[(
        "plugin/content/commands/spec.md",
        "+++\nname = \"specs\"\ndescription = \"Spec\"\n+++\nWrite the spec.\n".to_owned(),
    )]);

    assert_fails_with(
        &repository.run("build"),
        "error: plugin/content/commands/spec.md: name \"specs\" differs from its file name \"spec\"",
    );
}

#[test]
fn a_name_taken_by_two_pieces_fails() {
    let repository = Repository::with(&[
        piece("plugin/content/skills/audit/SKILL.md", "Audit.\n"),
        piece("plugin/content/commands/audit.md", "Audit.\n"),
    ]);

    assert_fails_with(
        &repository.run("build"),
        "error: plugin/content/skills/audit/SKILL.md: the name \"audit\" already belongs to plugin/content/commands/audit.md",
    );
}

#[test]
fn every_error_is_reported_in_one_run_sorted_by_path_and_line() {
    let repository = Repository::with(&[
        piece(
            "plugin/content/skills/grilling/SKILL.md",
            &on_line(8, "Use {{skill:missing}}."),
        ),
        (
            "plugin/content/commands/spec.md",
            piece(
                "plugin/content/commands/spec.md",
                &on_line(9, "Then ExitPlanMode in Claude Code."),
            )
            .1
            .replace('\n', "\r\n"),
        ),
    ]);

    let output = repository.run("build");
    let errors: Vec<String> = stderr_of(&output).lines().map(str::to_owned).collect();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        errors,
        [
            "error: plugin/content/commands/spec.md:9: \"Claude Code\" belongs to claude-code; use a {{capability:…}} token defined in plugin/harnesses/claude-code/harness.toml",
            "error: plugin/content/commands/spec.md:9: \"ExitPlanMode\" belongs to claude-code; use a {{capability:…}} token defined in plugin/harnesses/claude-code/harness.toml",
            "error: plugin/content/skills/grilling/SKILL.md:8: {{skill:missing}} names no skill in plugin/content/",
        ]
    );
}

#[test]
fn a_skill_body_past_the_harness_limit_fails() {
    let harness = harness_files("claude-code")
        .into_iter()
        .find(|(path, _)| path == "plugin/harnesses/claude-code/harness.toml")
        .expect("the fixture harness")
        .1;
    let repository = Repository::with(&[
        (
            "plugin/harnesses/claude-code/harness.toml",
            format!("{harness}\n[skills]\nbody-limit = 20\n"),
        ),
        piece(
            "plugin/content/skills/grilling/SKILL.md",
            "Twenty bytes, plus one.\n",
        ),
        piece("plugin/content/skills/audit/SKILL.md", "Audit.\n"),
    ]);

    let output = repository.run("build");
    assert_fails_with(
        &output,
        "error: plugin/content/skills/grilling/SKILL.md: its body renders to 24 bytes for claude-code, which loads only the first 20",
    );
    assert!(!stderr_of(&output).contains("plugin/content/skills/audit/SKILL.md"));
}

#[test]
fn a_command_only_the_adopter_starts_leaves_the_claude_code_listing() {
    let mut files: Vec<(String, String)> = harness_files("claude-code");
    files.extend(content_files());
    let files: Vec<(&str, String)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.clone()))
        .collect();
    let repository = Repository::with(&files);

    assert_succeeds(&repository.run("build"));
    let skill = |name: &str| {
        fs::read_to_string(repository.path(&format!("dist/claude-code/skills/{name}/SKILL.md")))
            .expect("a rendered command")
    };
    assert!(skill("sprint").contains("\ndisable-model-invocation: true\n"));
    assert!(!skill("closeout").contains("disable-model-invocation"));
}

#[test]
fn codex_never_picks_a_command_only_the_adopter_starts() {
    let mut files: Vec<(String, String)> = harness_files("codex");
    files.extend(content_files());
    let files: Vec<(&str, String)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.clone()))
        .collect();
    let repository = Repository::with(&files);

    assert_succeeds(&repository.run("build"));
    let policy =
        |name: &str| repository.path(&format!("dist/codex/skills/{name}/agents/openai.yaml"));
    assert_eq!(
        fs::read_to_string(policy("sprint")).expect("the policy of a user-only command"),
        "policy:\n  allow_implicit_invocation: false\n"
    );
    assert!(!policy("closeout").exists());
    assert!(!policy("docs").exists());
}

#[test]
fn an_invocation_other_than_user_fails() {
    let repository = Repository::with(&[(
        "plugin/content/commands/sprint.md",
        "+++\nname = \"sprint\"\ndescription = \"Sprint\"\ninvocation = \"model\"\n+++\nPlan it.\n"
            .to_owned(),
    )]);

    assert_fails_with(
        &repository.run("build"),
        "error: plugin/content/commands/sprint.md: front matter: \"invocation\" is outside its domain",
    );
}

#[test]
fn a_command_carries_its_supporting_files() {
    let mut files: Vec<(String, String)> = harness_files("cursor");
    files.extend(
        [
            piece(
                "plugin/content/commands/setup.md",
                "Read [`site.md`](setup/site.md).\n",
            ),
            (
                "plugin/content/commands/setup/site.md",
                "# The site\n\nLoad {{skill:docs}}.\n".to_owned(),
            ),
            piece("plugin/content/skills/docs/SKILL.md", "Write docs.\n"),
        ]
        .map(|(path, text)| (path.to_owned(), text)),
    );
    let files: Vec<(&str, String)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.clone()))
        .collect();
    let repository = Repository::with(&files);

    assert_succeeds(&repository.run("build"));
    let built = |path: &str| fs::read_to_string(repository.path(path)).expect("a built file");
    assert!(
        built("dist/claude-code/skills/setup/SKILL.md").ends_with("Read [`site.md`](site.md).\n")
    );
    assert_eq!(
        built("dist/claude-code/skills/setup/site.md"),
        "# The site\n\nLoad tightship:docs.\n"
    );
    assert!(
        built("dist/cursor/commands/setup.md")
            .ends_with("Read [`site.md`](#the-site).\n\n# The site\n\nLoad docs.\n")
    );
    assert!(!repository.path("dist/cursor/commands/setup").exists());
}

#[test]
fn a_supporting_file_of_a_missing_command_fails() {
    let repository = Repository::with(&[(
        "plugin/content/commands/setup/site.md",
        "# The site\n".to_owned(),
    )]);

    assert_fails_with(
        &repository.run("build"),
        "error: plugin/content/commands/setup/site.md: plugin/content/commands/setup.md is missing",
    );
}
