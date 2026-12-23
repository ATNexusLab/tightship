//! What a harness's own `content/` changes in its plugin, and when an override fails the build.

use sha2::{Digest, Sha256};

use super::*;

const PROSE: &str = "\n# Prose\n\n## The pass\n\nRead it.\n\n## The tells\n\nIntro.\n\n### Rhythm\n\nVary it.\n\n### Staging\n\nState it.\n\n## Left alone\n\nQuotes.\n";
const PROSE_FILE: &str = "plugin/content/skills/prose/SKILL.md";
const PROSE_OVERRIDE: &str = "plugin/harnesses/claude-code/content/skills/prose/SKILL.md";
const RHYTHM: &str = "### Rhythm\n\nVary it.";
const TELLS: &str = "## The tells\n\nIntro.\n\n### Rhythm\n\nVary it.\n\n### Staging\n\nState it.";

fn reviewed(canonical: &str) -> String {
    let digest = Sha256::digest(canonical.as_bytes());
    digest[..4]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn change(action: &str, section: &str, canonical: &str) -> String {
    format!(
        "[[{action}]]\nsection = [{section}]\nreason = \"It differs here\"\nreviewed = \"{}\"\n",
        reviewed(canonical)
    )
}

fn repository(override_file: &str, front_matter: &str, body: &str) -> Repository {
    let built = cursor_fixture_files(vec![(
        override_file.to_owned(),
        format!("+++\n{front_matter}+++\n{body}"),
    )]);
    let mut files: Vec<(&str, String)> = built
        .iter()
        .map(|(path, text)| (path.as_str(), text.clone()))
        .collect();
    files.push(piece(PROSE_FILE, PROSE));
    files.push(piece("plugin/content/commands/spec.md", "Write it.\n"));
    files.push((
        "plugin/content/skills/prose/more.md",
        "# More\n\n## One\n\nFirst.\n".to_owned(),
    ));
    files.push(("plugin/content/skills/prose/theme.css", "a {}\n".to_owned()));
    files.push((
        "plugin/content/contract.md",
        "+++\n[gated]\nMemory = \"memory\"\n+++\n\n# Contract\n\n## Replies\n\nShort.\n\n## Memory\n\nNotes.\n"
            .to_owned(),
    ));
    files.push(options(&[("memory", "Notes")]));
    Repository::with(&files)
}

fn prose(front_matter: &str, body: &str) -> Repository {
    repository(PROSE_OVERRIDE, front_matter, body)
}

fn built(repository: &Repository, path: &str) -> String {
    fs::read_to_string(repository.path(&format!("dist/{path}"))).expect("a built file")
}

fn body_of(repository: &Repository, path: &str) -> String {
    let text = built(repository, path);
    let (_, body) = text.split_once("\n---\n").expect("front matter");
    body.to_owned()
}

fn assert_prose_fails(front_matter: &str, body: &str, message: &str) {
    assert_fails_with(
        &prose(front_matter, body).run("build"),
        &format!("error: {PROSE_OVERRIDE}{message}"),
    );
}

#[test]
fn sections_are_replaced_removed_and_added_in_one_harness_only() {
    let front_matter = [
        change("replace", "\"The tells\", \"Rhythm\"", RHYTHM),
        change("remove", "\"Left alone\"", "## Left alone\n\nQuotes."),
        "[[add]]\nsection = [\"Handoff\"]\nafter = [\"Left alone\"]\nreason = \"It is new\"\n"
            .to_owned(),
        "[[add]]\nsection = [\"The tells\", \"Nested\"]\nafter = [\"The tells\", \"Staging\"]\nreason = \"It is new\"\n"
            .to_owned(),
    ]
    .concat();
    let repository = prose(
        &front_matter,
        "\n### Rhythm\n\nIn Claude Code, use {{skill:prose}}.\n\n#### Detail\n\nMore.\n\n### Nested\n\nInside.\n\n## Handoff\n\nPass it on.\n",
    );
    let output = repository.run("build");

    assert_succeeds(&output);
    assert_eq!(
        body_of(&repository, "claude-code/skills/prose/SKILL.md"),
        "\n# Prose\n\n## The pass\n\nRead it.\n\n## The tells\n\nIntro.\n\n### Rhythm\n\nIn Claude Code, use tightship:prose.\n\n#### Detail\n\nMore.\n\n### Staging\n\nState it.\n\n### Nested\n\nInside.\n\n## Handoff\n\nPass it on.\n"
    );
    assert_eq!(body_of(&repository, "cursor/skills/prose/SKILL.md"), PROSE);
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let reported: Vec<&str> = stdout
        .lines()
        .skip_while(|line| *line != "> Rendering claude-code into dist/claude-code/")
        .skip(1)
        .take_while(|line| line.starts_with("  "))
        .collect();
    assert_eq!(
        reported,
        [
            "  skills/prose/SKILL.md: replaced \"The tells > Rhythm\" (It differs here)",
            "  skills/prose/SKILL.md: removed \"Left alone\" (It differs here)",
            "  skills/prose/SKILL.md: added \"Handoff\" (It is new)",
            "  skills/prose/SKILL.md: added \"The tells > Nested\" (It is new)",
        ]
    );
}

#[test]
fn a_replaced_section_takes_its_subsections_with_it() {
    let repository = prose(
        &change("replace", "\"The tells\"", TELLS),
        "\n## The tells\n\nNone.\n",
    );

    assert_succeeds(&repository.run("build"));
    assert_eq!(
        body_of(&repository, "claude-code/skills/prose/SKILL.md"),
        "\n# Prose\n\n## The pass\n\nRead it.\n\n## The tells\n\nNone.\n\n## Left alone\n\nQuotes.\n"
    );
}

#[test]
fn a_whole_piece_and_its_description_are_replaced_under_the_canonical_name() {
    let front_matter = format!(
        "[whole]\nreason = \"Native\"\nreviewed = \"{}\"\n[description]\ntext = \"Use the native one\"\nreason = \"It fires early\"\nreviewed = \"{}\"\n",
        reviewed("Write it."),
        reviewed("A piece"),
    );
    let repository = repository(
        "plugin/harnesses/claude-code/content/commands/spec.md",
        &front_matter,
        "Use plan mode.\n",
    );

    assert_succeeds(&repository.run("build"));
    assert_eq!(
        built(&repository, "claude-code/skills/spec/SKILL.md"),
        "---\nname: \"spec\"\ndescription: \"Use the native one\"\n---\nUse plan mode.\n"
    );
    assert_eq!(
        built(&repository, "cursor/commands/spec.md"),
        "---\nname: \"spec\"\ndescription: \"A piece\"\n---\nWrite it.\n"
    );
}

#[test]
fn a_supporting_file_is_overridden() {
    let repository = repository(
        "plugin/harnesses/claude-code/content/skills/prose/more.md",
        &change("replace", "\"One\"", "## One\n\nFirst."),
        "\n## One\n\nSecond.\n",
    );

    assert_succeeds(&repository.run("build"));
    assert_eq!(
        built(&repository, "claude-code/skills/prose/more.md"),
        "# More\n\n## One\n\nSecond.\n"
    );
}

#[test]
fn a_contract_section_is_replaced_and_keeps_its_gate() {
    let repository = repository(
        "plugin/harnesses/claude-code/content/contract.md",
        &change("replace", "\"Memory\"", "## Memory\n\nNotes."),
        "\n## Memory\n\nOther notes.\n",
    );

    assert_succeeds(&repository.run("build"));
    assert_eq!(
        built(&repository, "claude-code/contract/memory.md"),
        "# Contract (Memory)\n\n## Memory\n\nOther notes.\n"
    );
    assert_eq!(
        built(&repository, "cursor/contract/memory.md"),
        "# Contract (Memory)\n\n## Memory\n\nNotes.\n"
    );
}

#[test]
fn a_gated_contract_section_cannot_be_removed() {
    let file = "plugin/harnesses/claude-code/content/contract.md";
    let repository = repository(
        file,
        &change("remove", "\"Memory\"", "## Memory\n\nNotes."),
        "",
    );

    assert_fails_with(
        &repository.run("build"),
        &format!(
            "error: {file}: the section \"Memory\" is gated by \"memory\", so an override may replace it and not remove it"
        ),
    );
}

#[test]
fn an_override_of_a_missing_piece_fails() {
    let file = "plugin/harnesses/claude-code/content/skills/prosa/SKILL.md";
    assert_fails_with(
        &repository(file, "", "").run("build"),
        &format!(
            "error: {file}: overrides plugin/content/skills/prosa/SKILL.md, which does not exist"
        ),
    );
}

#[test]
fn an_override_of_a_file_that_is_not_instruction_text_fails() {
    let file = "plugin/harnesses/claude-code/content/skills/prose/theme.css";
    assert_fails_with(
        &repository(file, "", "").run("build"),
        &format!(
            "error: {file}: an override reaches only the Markdown of a skill, a command, an agent, or the contract"
        ),
    );
}

#[test]
fn an_override_of_a_missing_section_fails() {
    assert_prose_fails(
        &change("remove", "\"The tells\", \"Rythm\"", RHYTHM),
        "",
        &format!(": the section \"The tells > Rythm\" does not exist in {PROSE_FILE}"),
    );
}

#[test]
fn an_added_section_that_exists_fails() {
    assert_prose_fails(
        "[[add]]\nsection = [\"Left alone\"]\nafter = [\"The pass\"]\nreason = \"It is new\"\n",
        "\n## Left alone\n\nNew.\n",
        &format!(": the section \"Left alone\" already exists in {PROSE_FILE}; use [[replace]]"),
    );
}

#[test]
fn a_change_without_a_reason_fails() {
    assert_prose_fails(
        &change("remove", "\"The tells\"", TELLS).replace("It differs here", " "),
        "",
        ": the section \"The tells\" needs a reason, in one line",
    );
}

#[test]
fn a_canonical_section_that_changed_since_the_review_fails() {
    assert_prose_fails(
        &change("replace", "\"The tells\", \"Rhythm\"", "### Rhythm\n\nOld."),
        "\n### Rhythm\n\nMine.\n",
        &format!(
            ": the section \"The tells > Rhythm\" of {PROSE_FILE} is not the one this override was reviewed against; read it, adjust the override, and set reviewed = \"{}\"",
            reviewed(RHYTHM)
        ),
    );
}

#[test]
fn a_declared_section_without_its_text_fails() {
    assert_prose_fails(
        &change("replace", "\"The tells\"", TELLS),
        "",
        ": the body has no heading \"The tells\"",
    );
}

#[test]
fn a_heading_the_front_matter_does_not_declare_fails() {
    assert_prose_fails(
        &change("replace", "\"The tells\", \"Rhythm\"", RHYTHM),
        "\n### Rhythm\n\nMine.\n\n### Staging\n\nMine.\n",
        ":12: the heading \"Staging\" is under no [[replace]] or [[add]]",
    );
}

#[test]
fn two_changes_of_the_same_text_fail() {
    assert_prose_fails(
        &(change("replace", "\"The tells\"", TELLS)
            + &change("remove", "\"The tells\", \"Rhythm\"", RHYTHM)),
        "\n## The tells\n\nMine.\n",
        ": \"The tells\" and \"The tells > Rhythm\" change the same text",
    );
}

#[test]
fn an_override_that_names_another_harness_fails() {
    assert_prose_fails(
        &change("replace", "\"The tells\", \"Rhythm\"", RHYTHM),
        "\n### Rhythm\n\nTodoWrite is shared.\nComposer is not.\n",
        ":11: \"Composer\" belongs to cursor; an override names only its own harness",
    );
}

#[test]
fn an_override_that_names_a_piece_without_a_token_fails() {
    assert_prose_fails(
        &change("replace", "\"The tells\", \"Rhythm\"", RHYTHM),
        "\n### Rhythm\n\nRun /spec.\n",
        ":10: \"/spec\" refers to the command \"spec\"; write {{command:spec}}",
    );
}
