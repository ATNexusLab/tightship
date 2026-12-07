//! Serves the verifier's MCP shell behind the native model CLI sandbox.

use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

mod preflight;

pub(super) use preflight::preflight;
pub(crate) use preflight::probe;

/// Reads and responds to newline-delimited MCP requests over stdio.
///
/// # Errors
///
/// When stdin or stdout fails.
pub(crate) fn serve(provider: &Path, copy: &Path, home: &Path) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let request: Value = match serde_json::from_str(&line?) {
            Ok(request) => request,
            Err(_) => {
                writeln!(stdout, "{}", rpc_error(&Value::Null, -32700, "Parse error"))?;
                stdout.flush()?;
                continue;
            }
        };
        let Some(id) = request.get("id") else {
            continue;
        };
        let response = match request["method"].as_str() {
            Some("initialize") => json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "tightship-shell", "version": env!("CARGO_PKG_VERSION")},
            }),
            Some("ping") => json!({}),
            Some("tools/list") => json!({"tools": [{
                "name": "run",
                "description": "Run a shell command from the private repository copy.",
                "inputSchema": {
                    "type": "object",
                    "properties": {"command": {"type": "string"}},
                    "required": ["command"],
                    "additionalProperties": false,
                }
            }]}),
            Some("tools/call") if request["params"]["name"] == "run" => {
                match request["params"]["arguments"]["command"].as_str() {
                    Some(command) => run(provider, copy, home, command),
                    None => rpc_error(id, -32602, "Expected a shell command"),
                }
            }
            _ => rpc_error(id, -32601, "Unknown method or tool"),
        };
        let response = if response.get("error").is_some() {
            response
        } else {
            json!({"jsonrpc": "2.0", "id": id, "result": response})
        };
        writeln!(stdout, "{response}")?;
        stdout.flush()?;
    }
    Ok(())
}

fn rpc_error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn sandbox(provider: &Path, copy: &Path, home: &Path) -> Command {
    let mut command = Command::new(provider);
    command
        .current_dir(home)
        .args(["sandbox", "-P", "tightship-copy", "-C"])
        .arg(copy)
        .arg("--")
        .stdin(Stdio::null());
    command
}

fn run(provider: &Path, copy: &Path, home: &Path, source: &str) -> Value {
    let mut command = sandbox(provider, copy, home);
    #[cfg(unix)]
    command.args(["/bin/sh", "-c", source]);
    #[cfg(windows)]
    {
        let system = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        command
            .arg(Path::new(&system).join("System32/WindowsPowerShell/v1.0/powershell.exe"))
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                source,
            ]);
    }
    let (text, failed) = match command.output() {
        Ok(output) => (
            format!(
                "{}\n{}{}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ),
            !output.status.success(),
        ),
        Err(error) => (
            format!("Cannot start native verifier sandbox: {error}"),
            true,
        ),
    };
    json!({"content": [{"type": "text", "text": text}], "isError": failed})
}
