//! Scores screenshots of the 3D library for realism with a vision model.
//!
//! `docs/information/3d-library.md`, "Realism scores", names the baseline of the app and
//! tells when to record it again. `main.rs` gives the commands. The data files are next to
//! this crate: `references.json` (the reference photographs of Wikimedia Commons) and
//! `rubric.md` (the eight parts of a score).

use serde_json::{Map, Value};
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The parts of a score, in the order of the rubric.
pub const PARTS: [&str; 8] = [
    "light",
    "shadows",
    "materials",
    "books",
    "objects",
    "architecture",
    "windows",
    "photo",
];
pub const TARGET: f64 = 8.0;
/// One screenshot moves by up to about 0.75 between two scores of the same picture.
pub const TOLERANCE: f64 = 1.0;
/// The judge: the exact model that scores the screenshots, not a family name. A family name
/// such as `opus` changes its model with each release, and scores of two judges do not
/// compare. A change of this constant records the baseline again in the same commit.
pub const MODEL: &str = "claude-opus-5-6";
const USER_AGENT: &str = "Readwyn-dev/0.1 (realism references)";
const ASK_TIMEOUT: Duration = Duration::from_secs(600);

pub type Result<T> = std::result::Result<T, String>;

/// The folder of this tool in the repository of the run.
pub fn here() -> PathBuf {
    root().join("tools/realism")
}

/// The root of the repository of the run, not of the build (`ryn_test_rules::tree`).
pub fn root() -> PathBuf {
    ryn_test_rules::tree::tool_root()
}

/// The folder of the reference photographs: `.design-cache/realism/refs/` of the checkout.
pub fn refs() -> PathBuf {
    root().join(".design-cache/realism/refs")
}

/// The query of the Commons API for the thumbnail of a file, 1,600 px wide.
pub fn query_url(title: &str) -> String {
    format!(
        "https://commons.wikimedia.org/w/api.php?action=query&titles={}\
         &prop=imageinfo&iiprop=url&iiurlwidth=1600&format=json",
        ryn_parse::percent::encode_form(title)
    )
}

/// The address of the thumbnail in a reply of the Commons API: the first image of the first page.
pub fn thumb_url(reply: &Value) -> Result<String> {
    reply["query"]["pages"]
        .as_object()
        .and_then(|pages| pages.values().next())
        .and_then(|page| page["imageinfo"][0]["thumburl"].as_str())
        .map(str::to_string)
        .ok_or_else(|| format!("no thumbnail in the reply: {reply}"))
}

/// Downloads the reference photographs of `references.json` that are not in `refs()` yet.
pub fn fetch() -> Result<()> {
    let refs = refs();
    std::fs::create_dir_all(&refs).map_err(|e| format!("{}: {e}", refs.display()))?;
    let list: Value = read_json(&here().join("references.json"))?;
    let agent = ureq::Agent::new_with_defaults();
    let list = list.as_array().ok_or("references.json is not a list")?;
    for reference in list {
        let file = reference["file"]
            .as_str()
            .ok_or("a reference has no file")?;
        let dest = refs.join(file);
        if dest.exists() {
            continue;
        }
        let title = reference["commons_title"]
            .as_str()
            .ok_or("a reference has no commons_title")?;
        let reply = agent
            .get(&query_url(title))
            .header("User-Agent", USER_AGENT)
            .call()
            .map_err(|e| format!("{title}: {e}"))?
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("{title}: {e}"))?;
        let reply: Value = serde_json::from_str(&reply).map_err(|e| format!("{title}: {e}"))?;
        let url = thumb_url(&reply)?;
        // Commons answers 429 when it gets too many requests: wait longer each time. After 6
        // answers 429 the file stays missing; the next `fetch` tries it again.
        for attempt in 0..6u64 {
            match agent.get(&url).header("User-Agent", USER_AGENT).call() {
                Ok(mut response) => {
                    let mut bytes = Vec::new();
                    response
                        .body_mut()
                        .as_reader()
                        .read_to_end(&mut bytes)
                        .map_err(|e| format!("{url}: {e}"))?;
                    std::fs::write(&dest, bytes).map_err(|e| format!("{}: {e}", dest.display()))?;
                    break;
                }
                Err(ureq::Error::StatusCode(429)) => {
                    std::thread::sleep(Duration::from_secs(10 * (attempt + 1)));
                    if attempt == 5 {
                        eprintln!(
                            "{url}: 6 answers 429 (too many requests); run fetch again later"
                        );
                    }
                }
                Err(e) => return Err(format!("{url}: {e}")),
            }
        }
        println!("{}", dest.display());
        std::thread::sleep(Duration::from_secs(3));
    }
    Ok(())
}

/// The number of runs of each screenshot: `REALISM_RUNS`, default 3.
pub fn runs(value: Option<&str>) -> Result<usize> {
    match value {
        None => Ok(3),
        Some(v) => v
            .trim()
            .parse()
            .map_err(|_| format!("REALISM_RUNS is not a number: {v}")),
    }
}

/// The name of the copy of a screenshot in the work folder: `shot` with its extension.
pub fn shot_name(shot: &Path) -> String {
    match shot.extension() {
        Some(ext) => format!("shot.{}", ext.to_string_lossy()),
        None => "shot".to_string(),
    }
}

/// Makes one image of all reference photographs, so that one call sees them all.
pub fn reference_sheet(folder: &Path) -> Result<PathBuf> {
    let sheet = folder.join("references.jpg");
    let mut refs: Vec<PathBuf> = std::fs::read_dir(refs())
        .map(|dir| {
            dir.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    let name = p
                        .file_name()
                        .map(|n| n.to_string_lossy())
                        .unwrap_or_default();
                    name.starts_with("ref-") && name.ends_with(".jpg")
                })
                .collect()
        })
        .unwrap_or_default();
    refs.sort();
    if refs.is_empty() {
        return Err("No reference photographs: run `ryn-realism fetch` first.".into());
    }
    Command::new("magick")
        .arg("montage")
        .args(&refs)
        .args([
            "-thumbnail",
            "600x400^",
            "-gravity",
            "center",
            "-extent",
            "600x400",
        ])
        .args(["-tile", "4x", "-geometry", "+4+4"])
        .arg(&sheet)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("magick: {e}"))?;
    // montage warns about its label font and exits with 1, but it writes the sheet.
    if !sheet.exists() {
        return Err("magick montage did not write the reference sheet.".into());
    }
    Ok(sheet)
}

/// The prompt of one call: the rubric, then the two images to read.
pub fn prompt(rubric: &str, shot_name: &str) -> String {
    format!(
        "{rubric}\n\n\
         Read the image references.jpg in this folder: it holds the reference photographs. \
         Then read the image {shot_name} in this folder: it is the screenshot to score. \
         Answer with the JSON object only."
    )
}

/// The JSON object in the answer of `claude -p --output-format json`: from the first `{` to
/// the last `}` of its `result`.
pub fn parse_answer(stdout: &str) -> Result<Value> {
    let reply: Value = serde_json::from_str(stdout)
        .map_err(|e| format!("the answer is not JSON: {e}: {stdout}"))?;
    let result = reply["result"]
        .as_str()
        .ok_or_else(|| format!("the answer has no result: {stdout}"))?;
    let (Some(start), Some(end)) = (result.find('{'), result.rfind('}')) else {
        return Err(format!("the result has no JSON object: {result}"));
    };
    if end < start {
        return Err(format!("the result has no JSON object: {result}"));
    }
    serde_json::from_str(&result[start..=end]).map_err(|e| format!("{e}: {result}"))
}

/// Asks the vision model (the `claude` CLI, only with the Read tool) to score `shot_name` of
/// `folder`.
pub fn ask(folder: &Path, shot_name: &str) -> Result<Value> {
    let model = std::env::var("REALISM_MODEL").unwrap_or_else(|_| MODEL.into());
    ask_with(OsStr::new("claude"), folder, shot_name, &model)
}

pub fn ask_with(program: &OsStr, folder: &Path, shot_name: &str, model: &str) -> Result<Value> {
    let rubric_path = here().join("rubric.md");
    let rubric = std::fs::read_to_string(&rubric_path)
        .map_err(|e| format!("{}: {e}", rubric_path.display()))?;
    let mcp = folder.join("mcp.json");
    std::fs::write(&mcp, r#"{"mcpServers":{}}"#).map_err(|e| format!("{}: {e}", mcp.display()))?;
    let mut child = Command::new(program)
        .arg("-p")
        .arg(prompt(&rubric, shot_name))
        .args([
            "--system-prompt",
            "You judge the realism of rendered images. Use the Read tool to view image files.",
            "--tools",
            "Read",
            "--allowedTools",
            "Read",
            "--strict-mcp-config",
            "--mcp-config",
        ])
        .arg(&mcp)
        .args([
            "--setting-sources",
            "",
            "--no-session-persistence",
            "--output-format",
            "json",
        ])
        .args(["--model", model])
        .current_dir(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}: {e}", program.to_string_lossy()))?;
    let mut stdout = child.stdout.take().expect("piped");
    let mut stderr = child.stderr.take().expect("piped");
    let out = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stdout.read_to_string(&mut s);
        s
    });
    let err = std::thread::spawn(move || std::io::copy(&mut stderr, &mut std::io::sink()));
    let deadline = Instant::now() + ASK_TIMEOUT;
    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(_) => break,
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "claude timed out after {} seconds",
                    ASK_TIMEOUT.as_secs()
                ));
            }
            None => std::thread::sleep(Duration::from_millis(100)),
        }
    }
    let _ = err.join();
    parse_answer(&out.join().unwrap_or_default())
}

/// The median of the scores of the runs, rounded towards zero.
pub fn median(scores: &[f64]) -> Result<i64> {
    if scores.is_empty() {
        return Err("no runs: REALISM_RUNS is 0".into());
    }
    let mut sorted = scores.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    let m = if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    };
    Ok(m.trunc() as i64)
}

fn part(answer: &Value, part: &str) -> Result<f64> {
    answer[part]
        .as_f64()
        .ok_or_else(|| format!("the answer has no number for {part}: {answer}"))
}

/// The entry of one screenshot: the median of each part over the runs, and the notes of the
/// run with the lowest sum (the first of them).
pub fn entry(answers: &[Value]) -> Result<Map<String, Value>> {
    let mut entry = Map::new();
    for p in PARTS {
        let scores = answers
            .iter()
            .map(|a| part(a, p))
            .collect::<Result<Vec<_>>>()?;
        entry.insert(p.to_string(), Value::from(median(&scores)?));
    }
    let mut lowest: Option<(f64, &Value)> = None;
    for a in answers {
        let sum = PARTS.iter().map(|p| part(a, p)).sum::<Result<f64>>()?;
        if lowest.is_none_or(|(low, _)| sum < low) {
            lowest = Some((sum, a));
        }
    }
    let notes = lowest
        .and_then(|(_, a)| a.get("notes").cloned())
        .unwrap_or_else(|| Value::from(""));
    entry.insert("notes".into(), notes);
    Ok(entry)
}

/// Scores each screenshot `runs` times and writes `out` after each screenshot. An entry of
/// `out` that is not scored again stays.
pub fn score(out: &Path, shots: &[PathBuf], runs: usize) -> Result<()> {
    let mut results = if out.exists() {
        match read_json(out)? {
            Value::Object(map) => map,
            _ => return Err(format!("{} is not an object", out.display())),
        }
    } else {
        Map::new()
    };
    let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
    reference_sheet(folder.path())?;
    for shot in shots {
        let name = shot_name(shot);
        std::fs::copy(shot, folder.path().join(&name))
            .map_err(|e| format!("{}: {e}", shot.display()))?;
        let answers = (0..runs)
            .map(|_| ask(folder.path(), &name))
            .collect::<Result<Vec<_>>>()?;
        let entry = entry(&answers)?;
        let stem = shot
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let parts: Vec<String> = PARTS
            .iter()
            .map(|p| format!("{p}={}", py_str(&entry[*p])))
            .collect();
        println!("{stem} {} | {}", parts.join(" "), py_str(&entry["notes"]));
        results.insert(stem, Value::Object(entry));
        std::fs::write(out, dumps(&Value::Object(results.clone())) + "\n")
            .map_err(|e| format!("{}: {e}", out.display()))?;
    }
    Ok(())
}

pub struct Report {
    /// One line for each part more than `TOLERANCE` below its baseline.
    pub failures: Vec<String>,
    /// The number of parts at `TARGET` or above.
    pub at_target: usize,
}

impl Report {
    pub fn summary(&self, screenshots: usize) -> String {
        format!(
            "{screenshots} screenshots, {} failures; {} of {} parts at the target of {}",
            self.failures.len(),
            self.at_target,
            screenshots * PARTS.len(),
            TARGET as i64
        )
    }
}

/// Compares scores with the baseline. A screenshot without a baseline entry only counts.
pub fn check(scores: &Map<String, Value>, baseline: &Map<String, Value>) -> Result<Report> {
    let mut shots: Vec<_> = scores.iter().collect();
    shots.sort_by(|a, b| a.0.cmp(b.0));
    let mut report = Report {
        failures: Vec::new(),
        at_target: 0,
    };
    for (shot, entry) in shots {
        for p in PARTS {
            let score = part(entry, p).map_err(|e| format!("{shot}: {e}"))?;
            if score >= TARGET {
                report.at_target += 1;
            }
            if let Some(base) = baseline.get(shot) {
                let base_score = part(base, p).map_err(|e| format!("baseline {shot}: {e}"))?;
                if score < base_score - TOLERANCE {
                    report.failures.push(format!(
                        "{shot}: {p} {}, baseline {}",
                        py_str(&entry[p]),
                        py_str(&base[p])
                    ));
                }
            }
        }
    }
    Ok(report)
}

pub fn read_json(path: &Path) -> Result<Value> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// A value as Python prints it: a string without quotes, a number as Python writes it.
pub fn py_str(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => dumps(other),
    }
}

/// A float as Python's `repr` writes it: the shortest digits, a fixed point from 1e-4 to
/// below 1e16, otherwise an exponent with a sign and at least two digits.
pub fn py_float(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    // `{:e}` gives the shortest digits that read back as `x`: "-1.234e5".
    let sci = format!("{x:e}");
    let (mantissa, exp) = sci.split_once('e').expect("an exponent");
    let exp: i32 = exp.parse().expect("an exponent");
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(m) => ("-", m),
        None => ("", mantissa),
    };
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    if (-4..16).contains(&exp) {
        let point = exp + 1; // The digits before the decimal point.
        let body = if point <= 0 {
            format!("0.{}{digits}", "0".repeat((-point) as usize))
        } else if point as usize >= digits.len() {
            format!("{digits}{}.0", "0".repeat(point as usize - digits.len()))
        } else {
            format!(
                "{}.{}",
                &digits[..point as usize],
                &digits[point as usize..]
            )
        };
        format!("{sign}{body}")
    } else {
        let rest = if digits.len() > 1 {
            format!(".{}", &digits[1..])
        } else {
            String::new()
        };
        let esign = if exp < 0 { '-' } else { '+' };
        format!("{sign}{}{rest}e{esign}{:02}", &digits[..1], exp.abs())
    }
}

fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            ' '..='~' => out.push(c),
            _ => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    let _ = write!(out, "\\u{unit:04x}");
                }
            }
        }
    }
    out.push('"');
}

fn write_value(out: &mut String, value: &Value, depth: usize) {
    let indent = |out: &mut String, depth: usize| {
        out.push('\n');
        out.push_str(&" ".repeat(depth));
    };
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => match (n.as_i64(), n.as_u64(), n.as_f64()) {
            (Some(i), _, _) => {
                let _ = write!(out, "{i}");
            }
            (_, Some(u), _) => {
                let _ = write!(out, "{u}");
            }
            (_, _, Some(f)) => out.push_str(&py_float(f)),
            _ => out.push_str(&n.to_string()),
        },
        Value::String(s) => write_string(out, s),
        Value::Array(items) if items.is_empty() => out.push_str("[]"),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, depth + 1);
                write_value(out, item, depth + 1);
            }
            indent(out, depth);
            out.push(']');
        }
        Value::Object(map) if map.is_empty() => out.push_str("{}"),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, key) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, depth + 1);
                write_string(out, key);
                out.push_str(": ");
                write_value(out, &map[key], depth + 1);
            }
            indent(out, depth);
            out.push('}');
        }
    }
}

/// JSON as Python's `json.dumps(value, indent=1, sort_keys=True)` writes it: one space of
/// indent for each level, sorted keys, and only ASCII characters.
pub fn dumps(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value, 0);
    out
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
