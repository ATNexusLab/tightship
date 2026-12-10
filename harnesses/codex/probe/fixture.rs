//! Creates the disposable Codex marketplace and emits deterministic SessionStart context.

use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

fn main() -> io::Result<()> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    match arguments.as_slice() {
        [action, root, version]
            if action == "seed" && matches!(version.as_str(), "1.0.0" | "1.0.1") =>
        {
            seed(Path::new(root), version)
        }
        [action, root] if action == "hook" => hook(Path::new(root)),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected seed ROOT 1.0.0|1.0.1 or hook ROOT",
        )),
    }
}

fn seed(root: &Path, version: &str) -> io::Result<()> {
    fs::create_dir_all(root)?;
    let root = root.canonicalize()?;
    let plugin = root.join("market/plugins/probe");
    let marketplace = root.join("market/.agents/plugins");
    let home = root.join("codex");
    fs::create_dir_all(&marketplace)?;
    fs::create_dir_all(plugin.join(".codex-plugin"))?;
    fs::create_dir_all(plugin.join("skills/probe"))?;
    fs::create_dir_all(&home)?;
    fs::create_dir_all(root.join("workspace"))?;
    fs::create_dir_all(root.join("vault"))?;
    fs::write(
        marketplace.join("marketplace.json"),
        r#"{"name":"tightship-qualification","plugins":[{"name":"probe","source":{"source":"local","path":"./plugins/probe"}}]}"#,
    )?;
    fs::write(
        plugin.join(".codex-plugin/plugin.json"),
        format!(
            r#"{{"name":"probe","version":"{version}","description":"Tightship native qualification fixture","skills":"./skills/"}}"#
        ),
    )?;
    fs::write(
        plugin.join("skills/probe/SKILL.md"),
        "---\nname: probe\ndescription: Run a Tightship qualification fixture.\n---\n\nRead [reference.md](reference.md) in this skill directory. Reply with the marker in that file, followed by the exact argument text supplied with this invocation.\n",
    )?;
    fs::write(
        plugin.join("skills/probe/reference.md"),
        format!("The marker is QUALIFICATION_REFERENCE_{version}.\n"),
    )?;
    fs::write(root.join("vault/memory.txt"), "QUALIFICATION_SCOPED_MEMORY")?;
    let command = format!(
        "{} hook {}",
        shell_path(&env::current_exe()?),
        shell_path(&root)
    );
    fs::write(
        home.join("hooks.json"),
        format!(
            r#"{{"hooks":{{"SessionStart":[{{"hooks":[{{"type":"command","command":"{}"}}]}}]}}}}"#,
            json_text(&command)
        ),
    )?;
    fs::write(root.join("active"), version)
}

fn hook(root: &Path) -> io::Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let compact = input
        .split_once("\"source\"")
        .and_then(|(_, value)| value.split_once(':'))
        .is_some_and(|(_, value)| value.trim_start().starts_with("\"compact\""));
    let version = fs::read_to_string(root.join("active"))?;
    let mut context = format!("QUALIFICATION_RELEASE_{version}");
    if !root.join("contract-off").exists() {
        let start = "QUALIFICATION_CONTRACT_BEGIN";
        let end = "QUALIFICATION_CONTRACT_END";
        let length = 8_000 - start.len() - end.len() - 2;
        let body: String = "Check the fixture policy before continuing.\n"
            .chars()
            .cycle()
            .take(length)
            .collect();
        context.push_str(&format!("\n{start}\n{body}\n{end}"));
        if !compact {
            context.push_str("\nQUALIFICATION_CODEBASE_MAP");
        }
    }
    if !root.join("memory-off").exists() {
        let memory = if compact {
            "QUALIFICATION_CHECKPOINT".to_owned()
        } else {
            fs::read_to_string(root.join("vault/memory.txt"))?
        };
        context.push('\n');
        context.push_str(&memory);
    }
    println!(
        r#"{{"hookSpecificOutput":{{"hookEventName":"SessionStart","additionalContext":"{}"}}}}"#,
        json_text(&context)
    );
    Ok(())
}

fn shell_path(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}

fn json_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
