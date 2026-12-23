//! `tools/land docs-review`: the review of the text that a branch adds to `docs/`, and of the
//! comments of a branch that adds more comment lines than it removes.
//!
//! An approval holds for an id, which a merge of `main` or a change of the code alone keeps.

use std::path::PathBuf;

use crate::Options;
use crate::git::Git;

/// The number of review passes of one addition.
pub const PASSES: usize = 3;

/// The paths of the review: `docs/` without the plans, which are deleted at the end of their
/// work, the clean-room specifications, which have their own check, and the generated files.
pub const PATHS: [&str; 6] = [
    "docs",
    ":(exclude)docs/plan",
    ":(exclude)docs/clean-room",
    ":(exclude)docs/map.md",
    ":(exclude)docs/engine/performance.md",
    ":(exclude)docs/conversion/pdf-report.md",
];

/// What `tools/land docs-review` does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Prints the task text of the reviewer.
    Task,
    /// Records a verdict on the changes with this id.
    Record {
        verdict: Verdict,
        id: String,
        text: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Approved,
    Rejected,
    /// The owner approved the text.
    Owner,
}

impl Verdict {
    /// The word of the verdict in the command and in the file.
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Approved => "approve",
            Verdict::Rejected => "reject",
            Verdict::Owner => "owner",
        }
    }

    pub fn from_word(word: &str) -> Option<Verdict> {
        [Verdict::Approved, Verdict::Rejected, Verdict::Owner]
            .into_iter()
            .find(|v| v.word() == word)
    }
}

/// One recorded verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub branch: String,
    pub verdict: Verdict,
    pub id: String,
    pub text: String,
}

impl Entry {
    pub fn line(&self) -> String {
        let text = self.text.split_whitespace().collect::<Vec<_>>().join(" ");
        format!(
            "{}\t{}\t{}\t{text}",
            self.branch,
            self.verdict.word(),
            self.id
        )
    }

    pub fn parse(line: &str) -> Option<Entry> {
        let mut parts = line.splitn(4, '\t');
        Some(Entry {
            branch: parts.next()?.to_owned(),
            verdict: Verdict::from_word(parts.next()?)?,
            id: parts.next()?.to_owned(),
            text: parts.next()?.to_owned(),
        })
    }
}

/// The reasons of the rejections of `branch` since its last approval: one for each pass used.
pub fn rejections<'a>(entries: &'a [Entry], branch: &str) -> Vec<&'a str> {
    let mut reasons = Vec::new();
    for entry in entries.iter().filter(|e| e.branch == branch) {
        match entry.verdict {
            Verdict::Rejected => reasons.push(entry.text.as_str()),
            Verdict::Approved | Verdict::Owner => reasons.clear(),
        }
    }
    reasons
}

/// The approval of the changes `id` of `branch`: `None` if the newest verdict on them is no
/// approval.
pub fn approval<'a>(entries: &'a [Entry], branch: &str, id: &str) -> Option<&'a Entry> {
    entries
        .iter()
        .rev()
        .find(|e| e.branch == branch && e.id == id)
        .filter(|e| e.verdict != Verdict::Rejected)
}

/// The changes of a branch that need the review.
struct Changes {
    base: String,
    id: String,
    /// The documents, if the branch adds a line to one.
    files: Vec<String>,
    /// The added comment lines with their files, if the branch adds more than it removes.
    comments: Vec<(String, String)>,
}

impl Changes {
    fn list(&self) -> String {
        let mut files = self.files.clone();
        files.extend(self.comments.iter().map(|(path, _)| path.clone()));
        files.dedup();
        files.join(", ")
    }
}

/// The comment lines that a diff adds and removes.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CommentChanges {
    pub added: Vec<(String, String)>,
    pub removed: usize,
}

/// True if `line` of the file `path` is only a comment, and the file is source code of our own.
pub fn is_comment(path: &str, line: &str) -> bool {
    let line = line.trim_start();
    let outside = [
        "vendor/",
        "locales/",
        "docs/",
        "design/",
        "site/static/voices/",
    ]
    .iter()
    .any(|folder| path.starts_with(folder))
        || ["/fixtures/", "/testdata/", "/seeds/"]
            .iter()
            .any(|folder| path.contains(folder));
    if outside {
        return false;
    }
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rsplit_once('.').map(|(_, extension)| extension) {
        Some("rs" | "metal" | "wgsl" | "js" | "mjs" | "ts" | "css" | "h") => {
            line.starts_with("//") || line.starts_with("/*")
        }
        Some("sh" | "toml" | "ps1") => line.starts_with('#') && !line.starts_with("#!"),
        None if path.starts_with("tools/") => line.starts_with('#') && !line.starts_with("#!"),
        _ => false,
    }
}

pub fn comment_changes(diff: &str) -> CommentChanges {
    let mut found = CommentChanges::default();
    let (mut path, mut in_hunk) = (String::new(), false);
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            in_hunk = false;
        } else if line.starts_with("@@ ") {
            in_hunk = true;
        } else if !in_hunk {
            // The new name of a deleted file is /dev/null, so the old one stays.
            if let Some(name) = line
                .strip_prefix("--- a/")
                .or_else(|| line.strip_prefix("+++ b/"))
            {
                path = name.to_owned();
            }
        } else if let Some(text) = line.strip_prefix('+') {
            if is_comment(&path, text) {
                found.added.push((path.clone(), text.trim().to_owned()));
            }
        } else if let Some(text) = line.strip_prefix('-')
            && is_comment(&path, text)
        {
            found.removed += 1;
        }
    }
    found
}

/// The changes of `head` since it left `target` that need the review, or `None`.
fn changes(git: &Git, target: &str, head: &str) -> Result<Option<Changes>, String> {
    let base = git.run(&["merge-base", target, head])?;
    let documents = diff(git, &base, head, &PATHS)?;
    let (mut files, mut parts) = (Vec::new(), Vec::new());
    if adds_a_line(&String::from_utf8_lossy(&documents)) {
        let mut names = vec![
            "diff",
            "-z",
            "--name-only",
            "--no-renames",
            &base,
            head,
            "--",
        ];
        names.extend(PATHS);
        files = git.nul_lines(&names)?;
        parts.push(git.patch_id(&documents)?);
    }
    let code = diff(git, &base, head, &[":(exclude)vendor", ":(exclude)docs"])?;
    let found = comment_changes(&String::from_utf8_lossy(&code));
    let mut comments = Vec::new();
    if found.added.len() > found.removed {
        comments = found.added;
        let lines: Vec<String> = comments.iter().map(|(p, t)| format!("{p}\t{t}")).collect();
        parts.push(git.hash(lines.join("\n").as_bytes())?);
    }
    let id = match parts.as_slice() {
        [] => return Ok(None),
        [one] => one.clone(),
        all => git.hash(all.join(" ").as_bytes())?,
    };
    Ok(Some(Changes {
        base,
        id,
        files,
        comments,
    }))
}

fn diff(git: &Git, base: &str, head: &str, paths: &[&str]) -> Result<Vec<u8>, String> {
    let mut args = vec![
        "-c",
        "core.quotePath=false",
        "diff",
        "-U0",
        "--no-color",
        "--no-ext-diff",
        "--no-renames",
        "--diff-algorithm=histogram",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        base,
        head,
        "--",
    ];
    args.extend(paths);
    let diff = git.output(&args)?;
    if diff.status.success() {
        Ok(diff.stdout)
    } else {
        Err(format!(
            "git diff failed: {}",
            String::from_utf8_lossy(&diff.stderr).trim()
        ))
    }
}

/// True if `diff` adds a line with text.
pub fn adds_a_line(diff: &str) -> bool {
    // The header of a file (`+++ b/PATH`) comes before its first hunk.
    let mut in_hunk = false;
    diff.lines().any(|line| {
        if line.starts_with("diff --git ") {
            in_hunk = false;
        } else if line.starts_with("@@ ") {
            in_hunk = true;
        }
        in_hunk
            && line
                .strip_prefix('+')
                .is_some_and(|text| !text.trim().is_empty())
    })
}

fn file(git: &Git) -> Result<PathBuf, String> {
    Ok(git.folder("--git-dir")?.join("land").join("docs-review"))
}

fn entries(git: &Git) -> Result<Vec<Entry>, String> {
    let path = file(git)?;
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(text.lines().filter_map(Entry::parse).collect()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// What a branch does after its last pass rejected the text.
fn no_pass_left() -> String {
    format!(
        "the review rejected the text {PASSES} times. Take each added line out of the \
         documents and the comments, land the rest, and name the rejected text in your report. Only the owner \
         can let the text in: `tools/land docs-review owner ID --text WORDS`, with the words \
         of the owner"
    )
}

/// Checks the review of the branch before its landing. Returns the trailer of the landing
/// commit, or `None` if the branch needs no review.
pub(crate) fn check(
    git: &Git,
    target: &str,
    branch: &str,
    head: &str,
) -> Result<Option<String>, String> {
    let Some(changes) = changes(git, target, head)? else {
        return Ok(None);
    };
    let entries = entries(git)?;
    if let Some(entry) = approval(&entries, branch, &changes.id) {
        return Ok(Some(format!(
            "Docs-review: {} {}",
            entry.verdict.word(),
            entry.id
        )));
    }
    let list = changes.list();
    Err(if rejections(&entries, branch).len() >= PASSES {
        format!("the branch adds text to {list}, and {}", no_pass_left())
    } else {
        format!(
            "the branch adds text to {list}, and no reviewer approved it. Start a new subagent \
             with the output of `tools/land docs-review` as its task \
             (docs/information/process.md, \"Change a document\")."
        )
    })
}

/// Removes the verdicts of a branch that landed: its next addition starts at pass 1.
pub(crate) fn forget(git: &Git, branch: &str) -> Result<(), String> {
    let kept: String = entries(git)?
        .iter()
        .filter(|e| e.branch != branch)
        .map(|e| e.line() + "\n")
        .collect();
    let path = file(git)?;
    if path.exists() {
        std::fs::write(&path, kept).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// Runs `tools/land docs-review`, and returns the text to print.
pub fn run(action: &Action, options: &Options) -> Result<String, String> {
    let git = Git::here()?;
    let branch = git
        .run(&["symbolic-ref", "--short", "-q", "HEAD"])
        .map_err(|_| "the checkout has no branch".to_owned())?;
    if !git.run(&["status", "--porcelain"])?.is_empty() {
        return Err(
            "the checkout has uncommitted changes: commit them before the review".to_owned(),
        );
    }
    let target = format!("refs/remotes/{}/{}", options.remote, options.branch);
    let Some(changes) = changes(&git, &target, "HEAD")? else {
        return Ok(
            "the branch adds no text to the documents, and no comment line in total: no review \
             is necessary"
                .to_owned(),
        );
    };
    let entries = entries(&git)?;
    let reasons = rejections(&entries, &branch);
    match action {
        Action::Task => {
            if approval(&entries, &branch, &changes.id).is_some() {
                return Ok(format!("the changes {} are approved", changes.id));
            }
            if reasons.len() >= PASSES {
                return Err(no_pass_left());
            }
            Ok(task(&git, &branch, &changes, &reasons))
        }
        Action::Record { verdict, id, text } => {
            if *id != changes.id {
                return Err(format!(
                    "the changes of the branch have the id {}, not {id}: the text changed after \
                     the review started. Run `tools/land docs-review` again",
                    changes.id
                ));
            }
            if *verdict != Verdict::Owner && reasons.len() >= PASSES {
                return Err(no_pass_left());
            }
            let entry = Entry {
                branch,
                verdict: *verdict,
                id: id.clone(),
                text: text.clone(),
            };
            let path = file(&git)?;
            append(&path, &entry.line()).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(match verdict {
                Verdict::Rejected if reasons.len() + 1 >= PASSES => no_pass_left(),
                Verdict::Rejected => format!(
                    "rejected at pass {} of {PASSES}: the writer corrects the text and commits, \
                     then a new pass starts",
                    reasons.len() + 1
                ),
                Verdict::Approved | Verdict::Owner => format!("approved: {id}"),
            })
        }
    }
}

fn append(path: &std::path::Path, line: &str) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{line}")
}

/// The task text of the reviewer.
fn task(git: &Git, branch: &str, changes: &Changes, reasons: &[&str]) -> String {
    let earlier = if reasons.is_empty() {
        String::new()
    } else {
        let list: String = reasons
            .iter()
            .enumerate()
            .map(|(i, r)| format!("{}. {r}\n", i + 1))
            .collect();
        format!(
            "\n## The earlier passes\n\nThey rejected the text for these reasons:\n\n{list}\n\
             Check that each fault of the last pass is gone. Do not ask for the opposite of an \
             earlier pass.\n"
        )
    };
    let mut parts = String::new();
    if !changes.files.is_empty() {
        let files = changes.files.join(" ");
        parts.push_str(&fill(
            DOCUMENTS,
            &[("base", &changes.base), ("files", &files)],
        ));
    }
    if !changes.comments.is_empty() {
        let mut list = String::new();
        let mut last = "";
        for (path, line) in &changes.comments {
            if path != last {
                list.push_str(&format!("{path}\n"));
                last = path;
            }
            list.push_str(&format!("    {line}\n"));
        }
        parts.push_str(&fill(COMMENTS, &[("base", &changes.base), ("list", &list)]));
    }
    fill(
        TASK,
        &[
            ("pass", &(reasons.len() + 1).to_string()),
            ("passes", &PASSES.to_string()),
            ("folder", &git.dir.display().to_string()),
            ("branch", branch),
            ("id", &changes.id),
            ("parts", &parts),
            ("earlier", &earlier),
        ],
    )
}

/// One pass, so that a `{name}` in a value stays as it is.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut text = String::new();
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        text.push_str(before);
        let value = after
            .split_once('}')
            .and_then(|(name, tail)| Some((values.iter().find(|(n, _)| *n == name)?.1, tail)));
        match value {
            Some((value, tail)) => {
                text.push_str(value);
                rest = tail;
            }
            None => {
                text.push('{');
                rest = after;
            }
        }
    }
    text + rest
}

const TASK: &str = "\
# Review the text that a branch adds: pass {pass} of {passes}

You review text that another agent wrote for the branch `{branch}`. If you wrote it, stop: the
writer never reviews. Edit no file, and start no subagent. Go to `{folder}`.
{parts}{earlier}
## The verdict

Approve only if you would change nothing. A different wording that is not shorter or clearer is no
fault. Run one of these commands in `{folder}`:

- `tools/land docs-review approve {id}`
- `tools/land docs-review reject {id} --text TEXT`: TEXT names each fault with its file, and
  gives the exact sentence to write, merge, or delete.

Then report the verdict and its reasons to the agent that started you.
";

const DOCUMENTS: &str = "
## The documents

The documents hold only what the code does not give and an agent needs. They grow bad when each
change adds its own sentence. Your job is to keep them short.

1. Read the changes: `git diff {base} HEAD -- {files}`.
2. Read each changed file in full, and the start of `docs/README.md`. Search the other files of
   `docs/information/` for the same subject.
3. Judge each added or changed sentence with these questions, in this order:
   - **Delete it?** The code, a comment, a test, or `--help` gives it. Or no agent would break a
     rule, repeat a decision of the owner, damage data, or lose much time without it. Or it tells
     the history of a change.
   - **Merge it?** Another sentence says the same or a part of it. One sentence must say both.
   - **Change or delete another sentence?** The addition makes an old sentence wrong, weaker, or
     unnecessary.
   - **Shorten it?** Fewer words give the same meaning.
   - **Move it?** The agent that needs it reads another file or another part.
   - **Correct it?** The code does not agree with it.
4. Look at what the change removes. A decision of the owner, a danger to the data of a user, or a
   security rule must not get lost.
5. If the branch raises `DOCS_WORD_BUDGET`, reject it, unless the owner asked for it.
";

const COMMENTS: &str = "
## The comments

The branch adds more comment lines to the code than it removes. Judge each added comment with its
code (`git diff {base} HEAD`). The test: a good engineer reads the code without the comment, then
changes it. If you cannot name what the engineer would break, the comment goes. If you are not
sure, it goes too.

A comment stays only if it is one of these, in one or two lines:

- **trap**: a surprising behaviour of a system, a device, a file format, a library, or a screen
  reader.
- **why**: the reason for a choice or a number that a reader would otherwise correct.
- **rule**: a condition that the code does not show and that a change can break: an order, a lock,
  a unit, a range, a meaning of `None`.
- **safety**: a `SAFETY` note, or a `# Safety` part.
- **tool**: a tool, a test, or the compiler reads it.

These go: a comment that repeats the name, the type, or the code; the steps of a function or a
test; the history of a change, a date, or who decided; a copy of a document or of another comment;
an explanation of a name that is not clear (ask for a better name).

The added comment lines (a moved line is in the list too):

{list}";

#[cfg(test)]
#[path = "docs_review_tests.rs"]
mod tests;
