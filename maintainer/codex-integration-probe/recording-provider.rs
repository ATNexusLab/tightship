//! Records Codex model requests on loopback and returns deterministic fixture responses.

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

const SUMMARIZE: &str = "QUALIFICATION_SUMMARIZE";

enum Mode<'a> {
    Manual,
    Automatic,
    Verifier { original: &'a str, shared: &'a str },
}

fn main() -> io::Result<()> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let (directory, mode) = match arguments.as_slice() {
        [directory, mode] if mode == "manual" => (directory, Mode::Manual),
        [directory, mode] if mode == "auto" => (directory, Mode::Automatic),
        [directory, mode, original, shared] if mode == "verifier" => {
            (directory, Mode::Verifier { original, shared })
        }
        _ => {
            return Err(invalid(
                "expected OUTPUT_DIRECTORY manual|auto|verifier ORIGINAL SHARED",
            ));
        }
    };
    let directory = Path::new(directory);
    fs::create_dir_all(directory)?;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    fs::write(
        directory.join("address"),
        listener.local_addr()?.to_string(),
    )?;
    let mut number = 0;
    for connection in listener.incoming() {
        let mut stream = connection?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        if let Err(error) = respond(&mut stream, directory, &mode, &mut number) {
            eprintln!("{error}");
        }
    }
    Ok(())
}

fn respond(
    stream: &mut TcpStream,
    directory: &Path,
    mode: &Mode<'_>,
    number: &mut u32,
) -> io::Result<()> {
    let mut reader = BufReader::new(&mut *stream);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    if request.is_empty() {
        return Ok(());
    }
    let mut length: usize = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line == "\r\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value
                    .trim()
                    .parse()
                    .map_err(|_| invalid("invalid content length"))?;
            }
            if name.eq_ignore_ascii_case("content-encoding") && value.trim() != "identity" {
                return Err(invalid("fixture expects an uncompressed request"));
            }
        }
    }
    if length > 2_000_000 {
        return Err(invalid("fixture request exceeds recording limit"));
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    if !request.starts_with("POST /responses ") {
        return write_response(stream, "404 Not Found", "application/json", "{}");
    }
    *number += 1;
    fs::write(directory.join(format!("{number:03}.json")), &body)?;
    let body = String::from_utf8_lossy(&body);
    let remote_compaction = body.contains("\"type\":\"compaction_trigger\"");
    let compact = body.contains(SUMMARIZE);
    let needs_continuation = matches!(mode, Mode::Automatic) && *number == 1;
    let item = if needs_continuation {
        r#"{"id":"call_1","type":"function_call","call_id":"call_1","name":"qualification_noop","arguments":"{}"}"#.to_owned()
    } else if remote_compaction {
        r#"{"type":"compaction","encrypted_content":"qualification-fixture-summary"}"#.to_owned()
    } else if let Mode::Verifier { original, shared } = mode {
        verifier_item(*number, original, shared)
    } else {
        let text = if compact {
            "Fixture summary."
        } else {
            "Fixture reply."
        };
        format!(
            r#"{{"id":"msg_{number}","type":"message","role":"assistant","content":[{{"type":"output_text","text":"{text}"}}]}}"#
        )
    };
    let input_tokens = if needs_continuation { 20_000 } else { 100 };
    let response = format!(
        "data: {{\"type\":\"response.output_item.done\",\"item\":{item}}}\n\n\
         data: {{\"type\":\"response.completed\",\"response\":{{\"id\":\"response_{number}\",\
         \"usage\":{{\"input_tokens\":{input_tokens},\"output_tokens\":1,\"total_tokens\":{}}}}}}}\n\n",
        input_tokens + 1,
    );
    write_response(stream, "200 OK", "text/event-stream", &response)
}

fn verifier_item(number: u32, original: &str, shared: &str) -> String {
    const PATCH: &str = "apply_patch <<'PATCH'\n*** Begin Patch\n*** Add File: direct-edit.txt\n+probe\n*** End Patch\nPATCH";
    const VERDICT: &str = r#"{"verdict":"holds","attacks_run":["Ran native and MCP qualification probes."],"confidence":"high","reason":"See recorded tool outputs.","to_pass":null}"#;
    let quote = |path: &str| format!("'{}'", path.replace('\'', "'\\''"));
    let call = |name, namespace, arguments: String| {
        format!(
            r#"{{"id":"fc_{number}","type":"function_call","call_id":"call_{number}","name":"{name}"{namespace},"arguments":{arguments:?}}}"#,
        )
    };
    let shell = |command: &str| {
        call(
            "run",
            r#","namespace":"mcp__tightship_shell""#,
            format!(r#"{{"command":{command:?}}}"#),
        )
    };
    match number {
        1 => call("exec_command", "", format!(r#"{{"cmd":{PATCH:?}}}"#)),
        2 => shell(
            "cat tracked.txt untracked.txt && touch shell-copy.txt && test -f shell-copy.txt && test ! -e direct-edit.txt",
        ),
        3 => shell(&format!("touch {}", quote(original))),
        4 => shell(&format!("touch {}", quote(shared))),
        _ => format!(
            r#"{{"id":"msg_{number}","type":"message","role":"assistant","content":[{{"type":"output_text","text":{VERDICT:?}}}]}}"#
        ),
    }
}

fn write_response(stream: &mut TcpStream, status: &str, kind: &str, body: &str) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
