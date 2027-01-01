//! The installed session hook routes native events and combines enabled context.

use serde_json::{Value, json};

use super::*;

const RELEASE: &str = "data/releases/1.2.3";

struct Session {
    sandbox: Sandbox,
    cwd: PathBuf,
}

impl Session {
    fn new() -> Self {
        let sandbox = Sandbox::new();
        let cwd = project(&sandbox, "nested-project");
        sandbox.write(
            "nested-project/src/example.rs",
            "pub fn relevant_function() {}\n",
        );
        note(
            &sandbox,
            "nested-project",
            "mem-0001",
            "pinned: true\n",
            "Relevant note.",
        );
        note(
            &sandbox,
            "other",
            "mem-0002",
            "pinned: true\n",
            "Foreign note.",
        );
        for (file, body) in [
            (
                "local-install.json",
                r#"{"contract_parts":["part-1.md","part-2.md","memory.md"]}"#,
            ),
            ("contract/part-1.md", "Main contract"),
            ("contract/part-2.md", "Second contract part"),
            ("contract/memory.md", "Memory contract"),
        ] {
            sandbox.write(&format!("{RELEASE}/{file}"), body);
        }
        Self { sandbox, cwd }
    }

    fn options(&self, contract: bool, memory: bool, vault: &Path) {
        let options = format!(
            "contract = {contract}\nmemory = {memory}\nvault_folder = {}\n",
            toml::Value::String(vault.display().to_string())
        );
        self.sandbox.write("data/options.toml", &options);
    }

    fn run(&self, source: &str) -> Output {
        self.input(
            &json!({
                "hook_event_name": "SessionStart",
                "session_id": "fixture-id",
                "source": source,
                "cwd": self.cwd.join("src"),
            })
            .to_string(),
        )
    }

    fn input(&self, input: &str) -> Output {
        with_stdin(
            self.sandbox
                .tightship(&["hook", "installed-session"])
                .current_dir(self.sandbox.path(""))
                .env("TIGHTSHIP_ROOT", self.sandbox.path(RELEASE))
                .env("TIGHTSHIP_DATA", self.sandbox.path("data")),
            input,
        )
    }
}

fn context(output: &Output) -> String {
    assert_succeeds(output);
    if output.stdout.is_empty() {
        return String::new();
    }
    let response: Value = serde_json::from_slice(&output.stdout).expect("one JSON response");
    let hook = &response["hookSpecificOutput"];
    assert_eq!(hook["hookEventName"], "SessionStart");
    hook["additionalContext"]
        .as_str()
        .expect("context")
        .to_owned()
}

#[test]
fn session_routes_context_by_source_and_options() {
    let session = Session::new();
    for (contract, memory) in [(true, true), (true, false), (false, true), (false, false)] {
        session.options(contract, memory, &session.sandbox.path("vault"));
        let startup = context(&session.run("startup"));
        assert_eq!(context(&session.run("clear")), startup);
        assert_eq!(
            startup.starts_with("Main contract\n\nSecond contract part"),
            contract
        );
        assert_eq!(startup.contains("Memory contract"), contract && memory);
        assert!(!startup.contains("# Codebase map"));
        assert_eq!(startup.contains("mem-0001-a-note"), memory);
        assert!(!startup.contains("mem-0002-a-note"));
        assert!(!startup.contains("MEMORY CHECKPOINT"));

        let compact = context(&session.run("compact"));
        assert_eq!(compact.contains("Second contract part"), contract);
        assert_eq!(compact.contains("Memory contract"), contract && memory);
        assert_eq!(
            compact.matches("MEMORY CHECKPOINT").count(),
            usize::from(memory)
        );
        assert!(!compact.contains("# Codebase map"));
        assert!(!compact.contains("mem-0001-a-note"));
        assert_eq!(startup.is_empty(), !contract && !memory);
        assert_eq!(compact.is_empty(), !contract && !memory);
        assert!(context(&session.run("resume")).is_empty());
        assert!(context(&session.run("fork")).is_empty());
    }
}

#[test]
fn a_vault_failure_preserves_contract() {
    let session = Session::new();
    session
        .sandbox
        .write("broken-vault/notes", "not a directory");
    session.options(true, true, &session.sandbox.path("broken-vault"));
    let output = session.run("startup");
    let text = context(&output);
    assert!(text.contains("Main contract"));
    assert!(!text.contains("mem-0001-a-note"));
    assert!(stderr_of(&output).contains("broken-vault"));

    session.options(true, true, &session.sandbox.path("missing-vault"));
    let text = context(&session.run("startup"));
    assert!(text.contains("Main contract"));
    assert!(text.contains("does not exist"));
}

#[test]
fn a_bad_contract_index_preserves_memory() {
    let session = Session::new();
    session.options(true, true, &session.sandbox.path("vault"));
    session.sandbox.write(
        &format!("{RELEASE}/local-install.json"),
        r#"[["part-1.md"]]"#,
    );
    let output = session.run("startup");
    let text = context(&output);
    assert!(text.contains("mem-0001-a-note"));
    assert!(!text.contains("Main contract"));
    assert!(stderr_of(&output).contains("local-install.json"));
}

#[test]
fn invalid_input_emits_no_context_and_an_unconfigured_vault_gets_no_checkpoint() {
    let session = Session::new();
    for output in [session.input("{"), session.run("unknown")] {
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(stderr_of(&output).contains("invalid session hook input"));
    }
    let text = context(&session.run("compact"));
    assert!(text.contains("Main contract"));
    assert!(!text.contains("MEMORY CHECKPOINT"));
}
