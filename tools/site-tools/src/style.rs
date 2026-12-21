//! The voice and the front matter of the blog posts: `ryn-site style [FILE...]`.
//!
//! `tools/site seo` runs it on every post (`docs/website/site.md`, "A post"). Without
//! FILE it checks each post of `site/content/blog/`.
//!
//! The check covers the title, the description, `extra.share_alt`, the body, and the alt
//! text and the captions of the plates. It skips code spans and code blocks (they hold
//! commands and file names verbatim), link targets, the attributes of a plate, and quoted
//! app strings in curly quotes (they are verbatim too: "pp. 12–13 of 24").
//!
//! It reports:
//!
//! - a dash used as punctuation: the em dash, the en dash, the horizontal bar, and a hyphen
//!   or a double hyphen with a space on each side,
//! - a word or a phrase of `BANNED`,
//! - an exclamation mark (outside an HTML comment) or an emoji,
//! - a heading of `HEADINGS` (a heading that only sums up the post),
//! - a description outside 50 to 200 characters,
//! - tags that are not 2 to 4 slugs of `extra.tags` of `site/content/blog/_index.md`,
//! - an `extra.go_live_at` that is not a time in UTC of the form "2026-11-17T13:00:00Z" on a
//!   line that `tools/site build` can read, and a `date` that is not the day of it
//!   (`docs/website/site.md`, "When a post goes live").
//!
//! It prints one line for each problem and fails if there is one.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use crate::text::{head, lines, quoted};

/// Words and phrases that make a text read as machine-written or as an advertisement. Each
/// entry is a regular expression, matched without regard to case, at word boundaries (a
/// letter, a digit, an underscore, or a hyphen next to it is no boundary).
const BANNED: &[&str] = &[
    r"delv(e|es|ed|ing)",
    r"seamless(ly)?",
    r"leverag(e|es|ed|ing)",
    r"robust(ly)?",
    r"tapestry",
    r"elevat(e|es|ed|ing)",
    r"unlock(s|ed|ing)?",
    r"empower(s|ed|ing)?",
    r"streamlin(e|es|ed|ing)",
    r"effortless(ly)?",
    r"game[- ]chang(er|ing)",
    r"landscape",
    r"realm",
    r"crucial(ly)?",
    r"vital",
    r"furthermore",
    r"moreover",
    r"additionally",
    r"comprehensive",
    r"cutting[- ]edge",
    r"harness(es|ed|ing)?",
    r"foster(s|ed|ing)?",
    r"boast(s|ed|ing)?",
    r"testament",
    r"embark(s|ed|ing)?",
    r"journey",
    r"plethora",
    r"myriad",
    r"supercharg(e|es|ed|ing)",
    r"intuitive(ly)?",
    r"enhanc(e|es|ed|ing|ement)",
    r"utili[sz](e|es|ed|ing)",
    r"meticulous(ly)?",
    r"pivotal",
    r"paramount",
    r"nuanced?",
    r"holistic",
    r"synergy",
    r"bespoke",
    r"curated",
    r"revolutioni[sz](e|es|ed|ing)",
    r"transformative",
    r"unparalleled",
    r"unleash(es|ed|ing)?",
    r"navigat(e|es|ed|ing)",
    r"dive",
    r"diving",
    r"ever[- ]evolving",
    r"worth noting",
    r"rest assured",
    r"look no further",
    r"whether you're",
    r"whether you are",
    r"in conclusion",
    r"in summary",
    r"to sum up",
    r"at the end of the day",
    r"first and foremost",
    r"when it comes to",
    r"a wide range of",
    r"a variety of",
    r"key takeaways?",
    r"hassle(-free)?",
    r"peace of mind",
    r"simply",
    r"just works",
    r"out of the box",
    r"say goodbye",
    r"gone are the days",
    r"the beauty of",
    r"treasure trove",
    r"embrac(e|es|ed|ing)",
    r"thrilled",
    r"excited",
    r"imagine",
    r"picture this",
    r"ensur(e|es|ed|ing)",
    r"notably",
    r"importantly",
    r"ultimately",
    r"essentially",
    r"in essence",
    r"overall",
    r"powerful",
    r"tailored",
    r"let's",
    r"let us",
    r"in this (post|article|guide)",
    r"this (post|article|guide) (shows|explains|covers)",
    r"not (just|only) [^.]{1,60}?but",
    r"here's (how|what|why)",
    r"that's it",
    r"boost(s|ed|ing)?",
    r"elevat(e|es)",
    r"standout",
    r"ins and outs",
    r"the best part",
    r"bells and whistles",
    r"under the hood",
    r"buckle up",
    r"in today's",
    r"digital age",
    r"modern readers?",
    r"avid readers?",
    r"bookworms?",
    r"book lovers?",
    r"crafted",
    r"designed with .{1,30} in mind",
    r"a breeze",
    r"at your fingertips",
    r"with ease",
    r"smooth(ly)?",
    r"robustness",
    r"invaluable",
    r"indispensable",
    r"vibrant",
    r"dynamic",
    r"insightful",
];

/// The headings that only sum up a post.
const HEADINGS: &str = r"conclusion|final thoughts|wrapping up|wrap-up|summary|tl;?dr|the bottom line|key takeaways?|why (it|this) matters|in a nutshell|recap";

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

/// `BANNED` needs a look-behind for its boundaries, which `regex` does not have.
static BANNED_RE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
    let pattern = format!(r"(?i)(?<![\w-])({})(?![\w-])", BANNED.join("|"));
    fancy_regex::Regex::new(&pattern).expect("a valid pattern")
});
static HEADINGS_RE: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"(?im)^#+\s*({HEADINGS})\s*$")));
static DASHES: LazyLock<Regex> = LazyLock::new(|| re(r"[\u{2014}\u{2013}\u{2015}]| -{1,2} "));
static EMOJI: LazyLock<Regex> = LazyLock::new(|| re(r"[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}]"));
static COMMENT: LazyLock<Regex> = LazyLock::new(|| re(r"<!--.*?-->"));
/// The line of `extra.go_live_at` as `tools/site` reads it (its function `not_live`).
static GO_LIVE_LINE: LazyLock<Regex> = LazyLock::new(|| re(r#"(?m)^go_live_at = "([^"]*)"$"#));
static GO_LIVE_FORM: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})Z$"));
/// The form of `extra.go_live_at`, as the reports show it.
const GO_LIVE_EXAMPLE: &str = "\"2026-11-17T13:00:00Z\"";

/// The `go_live_at` of a post as `tools/site build` reads it: the value of the first line
/// `go_live_at = "..."` of the front matter.
fn go_live_at(raw: &str) -> Option<&str> {
    let front = raw.split("+++").nth(1)?;
    let line = GO_LIVE_LINE.captures(front)?;
    line.get(1).map(|value| value.as_str())
}

/// True if `value` is a time in UTC of the form "2026-11-17T13:00:00Z".
fn is_utc_time(value: &str) -> bool {
    let Some(parts) = GO_LIVE_FORM.captures(value) else {
        return false;
    };
    let part = |i: usize| -> u32 {
        parts
            .get(i)
            .and_then(|part| part.as_str().parse().ok())
            .unwrap_or(u32::MAX)
    };
    let (year, month, day) = (part(1), part(2), part(3));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day) && part(4) < 24 && part(5) < 60 && part(6) < 60
}

/// The text without code blocks, code spans, link targets, the attributes of a plate, and
/// quoted app strings (an app string in curly quotes is verbatim: "pp. 12–13 of 24").
fn prose(text: &str) -> String {
    static STEPS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        vec![
            (re(r"(?ms)^```.*?^```"), ""),
            (re(r"`[^`\n]*`"), ""),
            (re(r"\]\([^)]*\)"), "]"),
            (re("\u{201c}[^\u{201d}\n]*\u{201d}"), "\u{201c}\u{201d}"),
            (re(r#"(screen|class|style|w)=("[^"]*"|\{[^}]*\})"#), ""),
        ]
    });
    let mut text = text.to_string();
    for (pattern, with) in STEPS.iter() {
        text = pattern.replace_all(&text, *with).into_owned();
    }
    text
}

fn string<'a>(table: &'a toml::Table, key: &str) -> &'a str {
    table.get(key).and_then(toml::Value::as_str).unwrap_or("")
}

/// The problems of one post. `name` is its file name, `raw` its text, and `tags` the slugs
/// of `extra.tags` of `site/content/blog/_index.md`.
pub fn check(name: &str, raw: &str, tags: &HashSet<String>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut bad = |msg: String| problems.push(format!("{name}: {msg}"));
    let mut parts = raw.splitn(3, "+++");
    let (Some(_), Some(front), Some(body)) = (parts.next(), parts.next(), parts.next()) else {
        bad("no front matter".into());
        return problems;
    };
    let front: toml::Table = match front.parse() {
        Ok(front) => front,
        Err(error) => {
            bad(format!("front matter does not parse: {}", error.message()));
            return problems;
        }
    };
    let empty = toml::Table::new();
    let extra = front
        .get("extra")
        .and_then(toml::Value::as_table)
        .unwrap_or(&empty);

    let desc = string(&front, "description");
    let length = desc.chars().count();
    if !(50..=200).contains(&length) {
        bad(format!("description of {length} characters (50 to 200)"));
    }
    let post_tags: Vec<&str> = extra
        .get("tags")
        .and_then(toml::Value::as_array)
        .map(|tags| tags.iter().filter_map(toml::Value::as_str).collect())
        .unwrap_or_default();
    if !(2..=4).contains(&post_tags.len()) {
        bad(format!("{} tags (2 to 4)", post_tags.len()));
    }
    for tag in &post_tags {
        if !tags.contains(*tag) {
            bad(format!(
                "tag {} is not in extra.tags of _index.md",
                quoted(tag)
            ));
        }
    }
    if let Some(value) = extra.get("go_live_at") {
        match value.as_str().filter(|time| is_utc_time(time)) {
            None => match value.as_str() {
                Some(time) => bad(format!(
                    "go_live_at {} is not of the form {GO_LIVE_EXAMPLE}",
                    quoted(time)
                )),
                None => bad(format!(
                    "go_live_at is not a string of the form {GO_LIVE_EXAMPLE}"
                )),
            },
            Some(time) if go_live_at(raw) != Some(time) => bad(format!(
                "go_live_at is not on a line of the form go_live_at = {GO_LIVE_EXAMPLE}"
            )),
            Some(time) => {
                let day = head(time, 10);
                let date = match front.get("date") {
                    Some(toml::Value::String(date)) => Some(date.clone()),
                    Some(toml::Value::Datetime(date)) => Some(date.to_string()),
                    _ => None,
                };
                match date.as_deref().map(|date| head(date, 10)) {
                    None => bad(format!("no date for go_live_at ({day})")),
                    Some(date) if date != day => {
                        bad(format!("date {date} is not the day of go_live_at ({day})"));
                    }
                    Some(_) => {}
                }
            }
        }
    }

    let mut texts: Vec<(String, String)> = [
        ("title", string(&front, "title")),
        ("description", desc),
        ("share_alt", string(extra, "share_alt")),
    ]
    .into_iter()
    .map(|(field, value)| (field.to_string(), prose(value)))
    .collect();
    let body = prose(body);
    texts.extend(
        lines(&body)
            .into_iter()
            .enumerate()
            .map(|(i, line)| (format!("line {}", i + 1), line.to_string())),
    );
    for (place, text) in &texts {
        let shown = head(text.trim(), 80);
        for m in DASHES.find_iter(text) {
            bad(format!(
                "{place}: a dash as punctuation ({}): {shown}",
                quoted(m.as_str().trim())
            ));
        }
        for m in BANNED_RE.find_iter(text).flatten() {
            bad(format!("{place}: {}: {shown}", quoted(m.as_str())));
        }
        if COMMENT.replace_all(text, "").contains('!') {
            bad(format!("{place}: an exclamation mark"));
        }
        if EMOJI.is_match(text) {
            bad(format!("{place}: an emoji"));
        }
    }
    for m in HEADINGS_RE.find_iter(&body) {
        bad(format!(
            "a heading that only sums up: {}",
            quoted(m.as_str().trim())
        ));
    }
    problems
}

fn index_tags(blog: &Path) -> Result<HashSet<String>, String> {
    let path = blog.join("_index.md");
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let front = raw.split("+++").nth(1).unwrap_or("");
    let index: toml::Table = front
        .parse()
        .map_err(|e: toml::de::Error| format!("{}: {}", path.display(), e.message()))?;
    let tags = index
        .get("extra")
        .and_then(|extra| extra.get("tags"))
        .and_then(toml::Value::as_array)
        .ok_or_else(|| format!("{}: no extra.tags", path.display()))?;
    Ok(tags
        .iter()
        .filter_map(|tag| tag.get("slug").and_then(toml::Value::as_str))
        .map(str::to_string)
        .collect())
}

pub fn run(repo: &Path, files: &[PathBuf]) -> Result<bool, String> {
    let blog = repo.join("site/content/blog");
    let tags = index_tags(&blog)?;
    let files: Vec<PathBuf> = if files.is_empty() {
        let mut posts: Vec<PathBuf> = std::fs::read_dir(&blog)
            .map_err(|e| format!("{}: {e}", blog.display()))?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension().is_some_and(|ext| ext == "md")
                    && path.file_name().is_some_and(|name| name != "_index.md")
            })
            .collect();
        posts.sort();
        posts
    } else {
        files.to_vec()
    };
    let mut problems = Vec::new();
    for file in &files {
        let raw = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let name = file
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        problems.extend(check(&name, &raw, &tags));
    }
    for problem in &problems {
        println!("{problem}");
    }
    println!("{} posts, {} problems", files.len(), problems.len());
    Ok(problems.is_empty())
}

#[cfg(test)]
#[path = "style_tests.rs"]
mod tests;
