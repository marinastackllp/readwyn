pub use ryn_land::journey::{JourneyLine, Verdict, journey_lines};

/// `cargo run -q` still prints messages of the compiler (`warning: ...`) before the list: they have
/// no step after them.
pub fn journey_ids(list: &str) -> Vec<String> {
    let lines: Vec<&str> = list.lines().collect();
    lines
        .windows(2)
        .filter(|pair| !pair[0].starts_with(char::is_whitespace))
        .filter(|pair| pair[1].starts_with("  1. "))
        .filter_map(|pair| pair[0].split_once(": ").map(|(id, _)| id.trim().to_owned()))
        .filter(|id| !id.is_empty() && !id.contains(char::is_whitespace))
        .collect()
}

pub fn vm_not_answering(output: &str) -> Vec<String> {
    let reason = |commit: &str| {
        output
            .lines()
            .find(|l| {
                l.strip_prefix("macOS not checked: ")
                    .is_some_and(|rest| rest.starts_with(commit))
            })
            .map(str::to_owned)
    };
    let mut row = Vec::new();
    for line in output.lines() {
        let Some((commit, rest)) = line.split_once(' ') else {
            continue;
        };
        if commit.is_empty()
            || !commit.chars().all(|c| c.is_ascii_hexdigit())
            || !rest.starts_with("landed")
            || rest.starts_with("landed (documents only)")
        {
            continue;
        }
        match reason(commit) {
            Some(why)
                if rest.starts_with("landed (macOS not checked)")
                    && why.contains("the macOS VM did not answer") =>
            {
                row.push(why);
            }
            _ => break,
        }
    }
    row
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateCommit {
    pub hash: String,
    pub time: i64,
    pub subject: String,
    pub crates: std::collections::BTreeSet<String>,
}

pub fn crate_commits(log: &str) -> Vec<CrateCommit> {
    let mut commits: Vec<CrateCommit> = Vec::new();
    for line in log.lines() {
        if let Some(head) = line.strip_prefix("@@") {
            let mut words = head.splitn(3, ' ');
            let hash = words.next().unwrap_or_default().to_owned();
            let time = words.next().and_then(|t| t.parse().ok()).unwrap_or(0);
            let subject = words.next().unwrap_or_default().to_owned();
            commits.push(CrateCommit {
                hash,
                time,
                subject,
                crates: Default::default(),
            });
            continue;
        }
        // git quotes a path with an unusual character: `"crates/…"`.
        let path = line.trim_start_matches('"');
        let Some(commit) = commits.last_mut() else {
            continue;
        };
        if let Some((name, _)) = path
            .strip_prefix("crates/")
            .and_then(|rest| rest.split_once('/'))
            .filter(|(name, _)| !name.is_empty())
        {
            commit.crates.insert(name.to_owned());
        }
    }
    commits
}

pub fn land_check_faults(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .filter_map(|line| {
            let (commit, rest) = line.split_once(' ')?;
            let wrong = rest.starts_with("no record") || rest.starts_with("wrong record");
            let hex = !commit.is_empty() && commit.chars().all(|c| c.is_ascii_hexdigit());
            (wrong && hex).then(|| (commit.to_owned(), line.trim().to_owned()))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landing {
    pub time: String,
    pub branch: String,
    pub tip: String,
    pub result: String,
    pub failed_checks: Vec<String>,
    pub failed_tests: Vec<String>,
    pub macos: String,
    pub journey: String,
}

pub fn landing_line(line: &str) -> Option<Landing> {
    let fields: Vec<&str> = line.split('\t').collect();
    let (time, branch, tip, result, checks, tests, macos, journey) = match fields.as_slice() {
        [time, branch, tip, result, checks, tests, macos] => {
            (time, branch, tip, result, checks, tests, macos, &"-")
        }
        [time, branch, tip, result, checks, tests, macos, journey] => {
            (time, branch, tip, result, checks, tests, macos, journey)
        }
        _ => return None,
    };
    let list = |text: &str, separator: char| -> Vec<String> {
        text.split(separator)
            .map(str::trim)
            .filter(|t| !t.is_empty() && *t != "-")
            .map(str::to_owned)
            .collect()
    };
    Some(Landing {
        time: (*time).to_owned(),
        branch: (*branch).to_owned(),
        tip: (*tip).to_owned(),
        result: (*result).to_owned(),
        failed_checks: list(checks, ','),
        failed_tests: list(tests, ';'),
        macos: (*macos).to_owned(),
        journey: (*journey).to_owned(),
    })
}

pub fn test_output(log: &str, test: &str) -> Vec<String> {
    let name = test.rsplit(' ').next().unwrap_or(test);
    let lines: Vec<&str> = log.lines().collect();
    let mut out: Vec<String> = Vec::new();
    if let Some(start) = lines
        .iter()
        .position(|l| is_result_line(l) && l.trim_end().ends_with(test))
    {
        out.push(lines[start].trim().to_owned());
        for line in &lines[start + 1..] {
            if is_result_line(line) || line.trim_start().starts_with('─') || out.len() >= 60 {
                break;
            }
            out.push((*line).to_owned());
        }
    } else if let Some(start) = lines
        .iter()
        .position(|l| l.starts_with("---- ") && l.contains(name))
    {
        out.push(lines[start].to_owned());
        for line in &lines[start + 1..] {
            if line.starts_with("---- ") || line.starts_with("failures:") || out.len() >= 60 {
                break;
            }
            out.push((*line).to_owned());
        }
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    out
}

/// A run that stopped early has `3/9 tests run`.
pub fn nextest_ran_all(log: &str) -> bool {
    log.lines()
        .rev()
        .find_map(|l| l.trim_start().strip_prefix("Summary ["))
        .and_then(|rest| rest.split_once(']'))
        .and_then(|(_, rest)| rest.split_whitespace().next())
        .is_some_and(|count| count.parse::<u64>().is_ok())
}

fn is_result_line(line: &str) -> bool {
    line.trim_start().split_once(" [").is_some_and(|(word, _)| {
        word == "Summary"
            || (!word.is_empty() && word.chars().all(|c| c.is_ascii_uppercase() || c == '-'))
    })
}

pub fn not_compiled(log: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in log.lines() {
        let name = line
            .trim()
            .strip_prefix("error: could not compile `")
            .and_then(|rest| rest.split_once('`'))
            .map(|(name, _)| name.to_owned());
        if let Some(name) = name
            && !out.contains(&name)
        {
            out.push(name);
        }
    }
    out
}

pub const MACHINE_FAULTS: [&str; 5] = [
    "No space left on device",
    "os error 28",
    "failed to download",
    "Could not resolve host",
    "the setup of the Windows builds",
];

/// Cargo retries after a `warning: spurious network error`: a warning is no fault of the machine.
pub fn machine_fault(log: &str) -> Option<&str> {
    log.lines().map(str::trim).find(|line| {
        !line.starts_with("warning") && MACHINE_FAULTS.iter().any(|text| line.contains(text))
    })
}

/// The names in `targets` are the ones of the test binaries in the output of `cargo test`:
/// `ryn_api`, not `ryn-api`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    pub folder: String,
    pub targets: Vec<String>,
}

pub fn members(metadata: &str) -> Result<Vec<Member>, String> {
    let value: serde_json::Value =
        serde_json::from_str(metadata).map_err(|e| format!("cargo metadata: {e}"))?;
    let root = value
        .get("workspace_root")
        .and_then(|r| r.as_str())
        .ok_or("cargo metadata: no workspace_root")?;
    let packages = value
        .get("packages")
        .and_then(|p| p.as_array())
        .ok_or("cargo metadata: no packages")?;
    Ok(packages
        .iter()
        .filter_map(|p| {
            let name = p.get("name")?.as_str()?;
            let manifest = p.get("manifest_path")?.as_str()?;
            let folder = manifest
                .strip_prefix(root)?
                .trim_start_matches('/')
                .strip_suffix("Cargo.toml")?
                .trim_end_matches('/');
            let targets = p
                .get("targets")
                .and_then(|t| t.as_array())
                .into_iter()
                .flatten()
                .filter_map(|t| Some(t.get("name")?.as_str()?.replace('-', "_")))
                .collect();
            Some(Member {
                name: name.to_owned(),
                folder: folder.to_owned(),
                targets,
            })
        })
        .collect())
}

const MOST_DIAGNOSTICS: usize = 60;

fn messages(log: &str) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut take_place = false;
    for line in log.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("error") || trimmed.starts_with("warning") {
            out.push(vec![line.to_owned()]);
            take_place = true;
        } else if take_place && trimmed.starts_with("-->") {
            if let Some(message) = out.last_mut() {
                message.push(line.to_owned());
            }
            take_place = false;
        }
    }
    out
}

pub fn diagnostics(log: &str) -> Vec<String> {
    messages(log)
        .into_iter()
        .flatten()
        .take(MOST_DIAGNOSTICS)
        .collect()
}

pub fn diagnostics_of(log: &str, member: &Member) -> Vec<String> {
    let folder = format!("{}/", member.folder);
    let failed = format!("could not compile `{}`", member.name);
    let (own, rest): (Vec<_>, Vec<_>) = messages(log).into_iter().partition(|message| {
        message.iter().any(|line| {
            let line = line.trim_start();
            line.contains(&failed)
                || line
                    .strip_prefix("-->")
                    .is_some_and(|place| place.trim_start().starts_with(&folder))
        })
    });
    own.into_iter()
        .chain(rest)
        .flatten()
        .take(MOST_DIAGNOSTICS)
        .collect()
}

/// `orchard ssh` does not give the status of its command, so the script prints it.
pub const STATUS_LINE: &str = "ryn-repair: status ";

pub fn status(output: &str) -> Option<i32> {
    output
        .lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix(STATUS_LINE))
        .and_then(|s| s.trim().parse().ok())
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
