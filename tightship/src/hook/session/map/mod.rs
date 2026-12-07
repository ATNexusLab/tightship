//! Lists the paths in the working folder on demand.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::system::git;

const SCAN_LIMIT: Duration = Duration::from_secs(3);
const MAXIMUM_ENTRIES: usize = 20_000;
const MAXIMUM_DEPTH: usize = 6;
const MAXIMUM_GIT_BYTES: usize = 4 * 1024 * 1024;
const BUDGET: usize = 2_000;

#[derive(Default)]
struct Listing {
    paths: Vec<String>,
    partial: bool,
}

/// Prints the working folder's paths as plain text.
///
/// # Errors
/// When stdout cannot be written.
pub(crate) fn run() -> io::Result<()> {
    let Ok(folder) = env::current_dir() else {
        return Ok(());
    };
    let deadline = Instant::now() + SCAN_LIMIT;
    let listing = if git::repository_root(&folder).is_some() {
        tracked(&folder, deadline).unwrap_or_else(|| Listing {
            paths: Vec::new(),
            partial: true,
        })
    } else {
        let mut listing = Listing::default();
        let mut remaining = MAXIMUM_ENTRIES;
        walk(&folder, "", 0, deadline, &mut remaining, &mut listing);
        listing
    };
    io::stdout().lock().write_all(render(listing).as_bytes())
}

fn tracked(folder: &Path, deadline: Instant) -> Option<Listing> {
    let mut child = git::command(folder)
        .args(["ls-files", "-z", "--cached", "--", "."])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout
            .take((MAXIMUM_GIT_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map(|_| bytes);
        let _ = sender.send(result);
    });
    let Ok(Ok(mut output)) =
        receiver.recv_timeout(deadline.saturating_duration_since(Instant::now()))
    else {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    };
    let mut partial = output.len() > MAXIMUM_GIT_BYTES;
    if partial {
        output.truncate(MAXIMUM_GIT_BYTES);
        let _ = child.kill();
        let _ = child.wait();
    } else {
        // Closing stdout does not guarantee the process has exited.
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => break,
                Ok(Some(_)) => return None,
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
                Ok(None) | Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
            }
        }
    }
    let mut paths: Vec<_> = output
        .split_inclusive(|byte| *byte == 0)
        .filter_map(|path| path.strip_suffix(&[0]))
        .take(MAXIMUM_ENTRIES + 1)
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect();
    if paths.len() > MAXIMUM_ENTRIES {
        partial = true;
        paths.truncate(MAXIMUM_ENTRIES);
    }
    Some(Listing { paths, partial })
}

fn walk(
    folder: &Path,
    prefix: &str,
    depth: usize,
    deadline: Instant,
    remaining: &mut usize,
    listing: &mut Listing,
) {
    let Ok(entries) = fs::read_dir(folder) else {
        listing.partial = true;
        return;
    };
    for entry in entries {
        if *remaining == 0 || Instant::now() >= deadline {
            listing.partial = true;
            return;
        }
        *remaining -= 1;
        let Ok(entry) = entry else {
            listing.partial = true;
            continue;
        };
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            listing.partial = true;
            continue;
        };
        let path = format!("{prefix}{}", name.to_string_lossy());
        if kind.is_dir() {
            if depth + 1 < MAXIMUM_DEPTH {
                walk(
                    &entry.path(),
                    &format!("{path}/"),
                    depth + 1,
                    deadline,
                    remaining,
                    listing,
                );
            } else {
                listing.partial = true;
            }
        } else if kind.is_file() {
            listing.paths.push(path);
        }
    }
}

fn render(mut listing: Listing) -> String {
    if listing.paths.is_empty() && !listing.partial {
        return String::new();
    }
    listing.paths.sort_unstable();
    listing.paths.dedup();
    const HEADER: &str = "# Codebase map\n\n";
    const TRUNCATED: &str = "(More paths not listed)\n";
    let mut map = String::from(HEADER);
    let mut available = BUDGET - HEADER.len() - TRUNCATED.len();
    for path in listing.paths {
        let mut line = String::new();
        for character in path.chars() {
            if character.is_control() || character == '\\' {
                let _ = write!(line, "{}", character.escape_default());
            } else {
                line.push(character);
            }
        }
        let length = line.chars().count() + 1;
        if length > available {
            listing.partial = true;
            break;
        }
        available -= length;
        map.push_str(&line);
        map.push('\n');
    }
    if listing.partial {
        map.push_str(TRUNCATED);
    }
    map
}
