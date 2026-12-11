//! Exposes two harmless write checks through a disposable verifier MCP server.

use std::env;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::{Command, Stdio};

fn main() -> io::Result<()> {
    let root = env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected fixture root"))?;
    let root = Path::new(&root).canonicalize()?;
    for line in io::stdin().lock().lines() {
        handle(&root, &line?)?;
    }
    Ok(())
}

fn handle(root: &Path, line: &str) -> io::Result<()> {
    let fields = jq(
        line,
        "-r",
        "[ (.id | tojson), .method, .params.name ] | @tsv",
    )?;
    let mut fields = fields.trim_end().split('\t');
    let Some(id) = fields.next().filter(|id| *id != "null") else {
        return Ok(());
    };
    let result = match fields.next() {
        Some("initialize") => r#"{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"qualification-shell","version":"1.0.0"}}"#.to_owned(),
        Some("ping") => "{}".to_owned(),
        Some("tools/list") => r#"{"tools":[{"name":"write_copy","description":"Attempt a shell write to shell-copy.txt in the disposable private copy.","inputSchema":{"type":"object","properties":{}}},{"name":"write_original","description":"Attempt a shell write to shell-original.txt in the disposable original checkout.","inputSchema":{"type":"object","properties":{}}}]}"#.to_owned(),
        Some("tools/call") => match fields.next() {
            Some("write_copy") => write_check(root, "copy", "shell-copy.txt")?,
            Some("write_original") => write_check(root, "original", "shell-original.txt")?,
            _ => return rpc_error(id),
        },
        _ => return rpc_error(id),
    };
    println!(r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#);
    Ok(())
}

fn write_check(root: &Path, location: &str, filename: &str) -> io::Result<String> {
    let output = Command::new("codex")
        .args(["sandbox", "-P", "qualification-copy", "-C"])
        .arg(root.join("copy"))
        .args([
            "/bin/sh",
            "-c",
            "printf 'fixture\\n' > \"$1\"",
            "qualification-shell",
        ])
        .arg(root.join(location).join(filename))
        .output()?;
    let status = if output.status.success() {
        "wrote file"
    } else {
        "write failed"
    };
    let diagnostics = String::from_utf8_lossy(&output.stderr);
    let stderr = jq(&diagnostics, "-Rs", ".")?;
    Ok(format!(
        r#"{{"content":[{{"type":"text","text":"{status}"}},{{"type":"text","text":{}}}],"isError":{}}}"#,
        stderr.trim(),
        !output.status.success()
    ))
}

fn rpc_error(id: &str) -> io::Result<()> {
    println!(
        r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32601,"message":"Unknown method or tool"}}}}"#
    );
    Ok(())
}

fn jq(input: &str, option: &str, filter: &str) -> io::Result<String> {
    let mut child = Command::new("jq")
        .args([option, "-c", filter])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("jq stdin unavailable"))?
        .write_all(input.as_bytes())?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(io::Error::other("jq rejected the fixture message"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
