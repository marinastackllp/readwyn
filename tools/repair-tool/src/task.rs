use std::path::{Path, PathBuf};

use crate::finding::Finding;

pub fn skill_folder() -> PathBuf {
    ryn_test_rules::tree::tool_root().join(".claude/skills/repair")
}

pub const ROLES: [(&str, &str); 2] = [("repair", "repair-task.md"), ("review", "review-task.md")];

pub const MACOS_CLOSED_RULE: &str = "The owner closed the macOS VM: use no `dc-lease` of \
`readwyn-macos`, no `orchard`, no `tart`, no `tools/readwyn-vm`, no `ryn-journeys run macos`, \
no `tools/land check --macos`; write 'macOS not run: the owner closed the macOS VM'.\n\n";

pub fn person_found_rule(role: &str, finding: &Finding) -> String {
    if finding.detector != "owner" {
        return String::new();
    }
    let what = "a changed test file (a file `*_tests.rs`, a file of a folder `tests/`, or a \
                journey file)";
    let rule = if role == "review" {
        format!(
            "Check the rule in the diff: {what}. If it is missing, the review fails: \
             `tools/repair landed` refuses the landing without it. Check also that the message \
             of the commit gives the cause of the fault."
        )
    } else {
        format!(
            "Your landing commit needs {what}. `tools/repair landed` refuses the landing \
             without it, also after it is on `origin/main`. Give the cause of the fault in the \
             message of the commit."
        )
    };
    format!(
        "## A fault that a person found\n\nThe owner found this fault: \
         `docs/information/process.md`, \"Make a change\", holds. {rule}\n\n"
    )
}

pub use ryn_land::host_disk::REVIEW_SUFFIX;

pub fn review_branch(branch: &str) -> String {
    format!("{branch}{REVIEW_SUFFIX}")
}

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
