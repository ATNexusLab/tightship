//! Builds the identity row from project and session details.

use super::Segment;
use crate::status::input::Identity;
use std::path::Path;

pub(super) fn row(identity: &Identity, branch: Option<&str>) -> Vec<Segment> {
    let mut row = Vec::new();
    if let Some(folder) = identity.folder.as_deref() {
        let name = Path::new(folder)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        row.push(Segment::painted("36", name.unwrap_or_default(), 1));
    }
    if let Some((owner, name)) = &identity.repository {
        row.push(Segment::painted("2;37", format!("{owner}/{name}"), 9));
    }
    if let Some(branch) = branch {
        row.push(Segment::painted("33", branch.to_owned(), 2));
    }
    if let Some((number, state)) = &identity.pull_request {
        let state = state.as_str();
        let code = match state {
            "approved" => "32",
            "changes_requested" => "31",
            _ => "33",
        };
        row.push(Segment::painted(code, format!("PR #{number} ({state})"), 7));
    }
    if let Some(worktree) = identity.worktree.as_deref() {
        row.push(Segment::painted("2;36", format!("wt:{worktree}"), 10));
    }
    if let Some(agent) = identity.agent.as_deref() {
        row.push(Segment::painted("35", format!("agent:{agent}"), 11));
    }
    if let Some(model) = identity.model.as_deref() {
        let short_name = model.find(" (").map_or(model, |end| &model[..end]);
        row.push(Segment::painted("1;37", short_name.to_owned(), 4));
    }
    if let Some(effort) = identity.effort.as_deref() {
        let code = match effort {
            "low" => "2",
            "medium" => "33",
            "high" => "36",
            "xhigh" | "max" => "31",
            _ => "37",
        };
        row.push(Segment::painted(code, effort.to_owned(), 8));
    }
    row
}
