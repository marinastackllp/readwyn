//! A kept finding goes back to the owner only if its fault changed. The output of some detectors
//! changes on each run with the same fault: each of them has its own rule here.

use crate::finding::{Finding, Kind};
use crate::mark::{each_line_seen, mark, mark_line, shows_only};
use crate::{detectors, disk};

/// The build output of one worktree more is the usual change between two runs.
const CLEARLY_LESS_GIB: u64 = ryn_land::host_disk::WORKTREE_GIB;

#[derive(Debug, PartialEq, Eq)]
pub struct Change {
    pub before: Vec<String>,
    pub now: Vec<String>,
}

/// `None`: `finding` shows the fault that the owner saw.
pub fn change(finding: &Finding, saw: &[String]) -> Option<Change> {
    let output = &finding.output;
    match finding.detector.as_str() {
        disk::DETECTOR => {
            if let (Some((before, old)), Some((free, new))) =
                (disk::free_gib(saw), disk::free_gib(output))
            {
                return (free + CLEARLY_LESS_GIB <= before).then(|| Change {
                    before: vec![old.clone()],
                    now: vec![new.clone()],
                });
            }
        }
        "co-change" => {
            let seen = detectors::wide_commits(saw);
            let wide = detectors::wide_commits(output);
            if !seen.is_empty() && !wide.is_empty() {
                let now: Vec<String> = wide
                    .into_iter()
                    .filter(|(hash, _)| !seen.iter().any(|(old, _)| old == hash))
                    .map(|(_, line)| line.clone())
                    .collect();
                return (!now.is_empty()).then(|| Change {
                    before: saw.iter().take(1).cloned().collect(),
                    now,
                });
            }
        }
        "landings" if finding.kind == Kind::Unstable => {
            let (before, now) = (
                detectors::failure_text(saw),
                detectors::failure_text(output),
            );
            let same = now.is_empty()
                || if finding.name == detectors::journey_name() {
                    each_line_seen(&before, &now)
                } else {
                    shows_only(&before, &now)
                };
            return (!same).then(|| of_lines(&before, &now));
        }
        _ => {}
    }
    (!shows_only(saw, output)).then(|| of_lines(saw, output))
}

fn of_lines(saw: &[String], output: &[String]) -> Change {
    let only = |lines: &[String], other: &[String]| {
        let other = mark(other);
        lines
            .iter()
            .filter(|l| !mark_line(l).is_empty() && !other.contains(&mark_line(l)))
            .cloned()
            .collect()
    };
    Change {
        before: only(saw, output),
        now: only(output, saw),
    }
}

#[cfg(test)]
#[path = "kept_tests.rs"]
pub(crate) mod tests;
