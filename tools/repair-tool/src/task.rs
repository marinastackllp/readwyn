//! The task text of a repair subagent and of a review subagent: a template of the skill
//! (`.claude/skills/repair/repair-task.md` and `review-task.md`) with the fields of one
//! finding in its holes.

use std::path::{Path, PathBuf};

use crate::finding::Finding;
use crate::store::FAULT_NOTES;

/// The folder of the skill `repair` in the tree of the run (`ryn_test_rules::tree`).
pub fn skill_folder() -> PathBuf {
    ryn_test_rules::tree::tool_root().join(".claude/skills/repair")
}

/// The roles of a subagent of a repair, and their templates.
pub const ROLES: [(&str, &str); 2] = [("repair", "repair-task.md"), ("review", "review-task.md")];

/// The first paragraph of each task text while the owner closed the pool `readwyn-macos`
/// (`crate::macos::pool_closed`).
pub const MACOS_CLOSED_RULE: &str = "The owner closed the macOS VM: use no `dc-lease` of \
`readwyn-macos`, no `orchard`, no `tart`, no `tools/readwyn-vm`, no `ryn-journeys run macos`, \
no `tools/land check --macos`; write 'macOS not run: the owner closed the macOS VM'.\n\n";

/// The rule of a fault that a person finds (`docs/process.md`), for the task text of `role`
/// of a finding of `owner`: the hole `{person_found}`. Empty for each other detector.
pub fn person_found_rule(role: &str, finding: &Finding) -> String {
    if finding.detector != "owner" {
        return String::new();
    }
    let id = &finding.id;
    let what = format!(
        "a changed test file (a file `*_tests.rs`, a file of a folder `tests/`, or a journey \
         file) and one new line in `{FAULT_NOTES}`, \"Faults that a person found\", that contains \
         the id `{id}`: the date, the fault, the test, and why no test found it before"
    );
    let rule = if role == "review" {
        format!(
            "Check the rule in the diff: {what}. If one is missing, the review fails: \
             `tools/repair landed` refuses the landing without them."
        )
    } else {
        format!(
            "Your landing commit needs {what}. `tools/repair landed` refuses the landing \
             without them, also after it is on `origin/main`."
        )
    };
    format!(
        "## A fault that a person found\n\nThe owner found this fault: `docs/process.md`, \
         \"A fault that a person finds\", holds. {rule}\n\n"
    )
}

/// The end of the name of the branch of the review of a repair: the review worktree of the
/// branch `repair/<id>` has the branch `repair/<id>-review` (`ryn_land::host_disk::Made`
/// finds it so).
pub use ryn_land::host_disk::REVIEW_SUFFIX;

/// The branch of the review of the repair on `branch`.
pub fn review_branch(branch: &str) -> String {
    format!("{branch}{REVIEW_SUFFIX}")
}

/// The task text of `role` for `finding`, whose file is `path`. If `closed` (the owner
/// closed the macOS VM), the text starts with `MACOS_CLOSED_RULE`. The holes: `{id}`,
/// `{record}` (the path of the file), `{json}` (the record), `{command}`, `{branch}`
/// (`repair/<id>`), `{worktree}` (`~/.worktrees/readwyn/<id>`), `{review_branch}` and
/// `{review_worktree}` (the same with [`REVIEW_SUFFIX`]), `{attempt}` (the number of this
/// attempt), and `{person_found}` ([`person_found_rule`]).
pub fn task(role: &str, finding: &Finding, path: &Path, closed: bool) -> Result<String, String> {
    let file = ROLES
        .iter()
        .find(|(r, _)| *r == role)
        .map(|(_, f)| *f)
        .ok_or_else(|| format!("no role {role}: repair or review"))?;
    let template_path = skill_folder().join(file);
    let template = std::fs::read_to_string(&template_path)
        .map_err(|e| format!("{}: {e}", template_path.display()))?;
    let json = serde_json::to_string_pretty(finding).map_err(|e| e.to_string())?;
    // The rule goes in first, so that no text of the record can take its place.
    let template = template.replace("{person_found}", &person_found_rule(role, finding));
    let text = fill(&template, finding, path, &json);
    Ok(if closed {
        format!("{MACOS_CLOSED_RULE}{text}")
    } else {
        text
    })
}

/// `template` with the holes filled.
pub fn fill(template: &str, finding: &Finding, path: &Path, json: &str) -> String {
    let attempt = finding.attempts.len().max(1).to_string();
    let branch = format!("{}{}", ryn_land::host_disk::REPAIR_PREFIX, finding.id);
    let worktree = format!("~/.worktrees/readwyn/{}", finding.id);
    template
        .replace("{id}", &finding.id)
        .replace("{record}", &path.display().to_string())
        .replace("{command}", &finding.command)
        .replace("{review_branch}", &review_branch(&branch))
        .replace("{review_worktree}", &format!("{worktree}{REVIEW_SUFFIX}"))
        .replace("{branch}", &branch)
        .replace("{worktree}", &worktree)
        .replace("{attempt}", &attempt)
        .replace("{json}", json)
}

#[cfg(test)]
#[path = "task_tests.rs"]
mod tests;
