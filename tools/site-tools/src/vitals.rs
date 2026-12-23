use serde_json::Value;
use std::path::Path;
use std::process::Command;

const CHROME: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

#[derive(Clone, Debug, PartialEq)]
struct Run {
    score: i64,
    /// In seconds.
    lcp: f64,
    cls: f64,
    /// In milliseconds.
    tbt: f64,
    /// In seconds.
    fcp: f64,
    kb: f64,
    lcp_element: String,
}

fn read(report: &Value) -> Option<Run> {
    let audits = &report["audits"];
    let number = |audit: &str| audits[audit]["numericValue"].as_f64();
    let mut lcp_element = String::new();
    if let Some(items) = audits["largest-contentful-paint-element"]["details"]["items"].as_array() {
        for item in items {
            for sub in item["items"].as_array().into_iter().flatten() {
                if let Some(node) = sub.get("node").filter(|n| n.is_object()) {
                    lcp_element = node["snippet"]
                        .as_str()
                        .unwrap_or("")
                        .chars()
                        .take(90)
                        .collect();
                }
            }
        }
    }
    Some(Run {
        score: (report["categories"]["performance"]["score"].as_f64()? * 100.0).round_ties_even()
            as i64,
        lcp: number("largest-contentful-paint")? / 1000.0,
        cls: number("cumulative-layout-shift")?,
        tbt: number("total-blocking-time")?,
        fcp: number("first-contentful-paint")? / 1000.0,
        kb: number("total-byte-weight")? / 1024.0,
        lcp_element,
    })
}

fn median(mut runs: Vec<Run>) -> (Run, Vec<Run>) {
    runs.sort_by(|a, b| a.score.cmp(&b.score).then(b.lcp.total_cmp(&a.lcp)));
    (runs[runs.len() / 2].clone(), runs)
}

fn bad(run: &Run) -> bool {
    run.score < 95 || run.lcp > 2.5 || run.cls > 0.1
}

fn line(page: &str, form: &str, run: &Run, runs: &[Run]) -> String {
    let scores: Vec<String> = runs.iter().map(|r| r.score.to_string()).collect();
    format!(
        "{} {page:<12} {form:<7} score {:>3}  LCP {:.2} s  CLS {:.3}  TBT {:.0} ms  FCP {:.2} s  {:.0} KB  (scores {})  {}",
        if bad(run) { "FAIL" } else { "ok  " },
        run.score,
        run.lcp,
        run.cls,
        run.tbt,
        run.fcp,
        run.kb,
        scores.join("/"),
        run.lcp_element
    )
}

fn file_name(page: &str) -> String {
    let name = page.trim_matches('/').replace('/', "-");
    if name.is_empty() {
        "index".into()
    } else {
        name
    }
}

fn lighthouse(url: &str, out: &Path, form: &str) -> Result<Run, String> {
    let mut command = Command::new("npx");
    command
        .args(["-y", "lighthouse@12.8.2", url, "--quiet"])
        .arg("--only-categories=performance")
        .arg("--output=json")
        .arg(format!("--output-path={}", out.display()))
        .arg("--chrome-flags=--headless=new")
        .env("CHROME_PATH", CHROME);
    if form == "desktop" {
        command.arg("--preset=desktop");
    }
    let status = command
        .status()
        .map_err(|e| format!("npx lighthouse: {e}"))?;
    if !status.success() {
        return Err(format!("lighthouse {url} ({form}): {status}"));
    }
    let text = std::fs::read_to_string(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let report: Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", out.display()))?;
    read(&report).ok_or_else(|| format!("{}: a measurement is missing", out.display()))
}

pub fn run(base: &str, out: &Path, pages: &[String]) -> Result<bool, String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let count: usize = std::env::var("RUNS")
        .ok()
        .and_then(|r| r.parse().ok())
        .filter(|&r| r > 0)
        .unwrap_or(3);
    let mut passed = true;
    for page in pages {
        let name = file_name(page);
        for form in ["mobile", "desktop"] {
            let runs = (0..count)
                .map(|i| {
                    lighthouse(
                        &format!("{base}{page}"),
                        &out.join(format!("{name}-{form}-{i}.json")),
                        form,
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            let (kept, runs) = median(runs);
            passed &= !bad(&kept);
            println!("{}", line(page, form, &kept, &runs));
        }
    }
    Ok(passed)
}

#[cfg(test)]
#[path = "vitals_tests.rs"]
mod tests;
