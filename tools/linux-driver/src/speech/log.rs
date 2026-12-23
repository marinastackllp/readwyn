//! Orca 46 does not escape an apostrophe in a text that it logs, so the text ends at the last quote
//! before the voice.

pub fn text_of_line(line: &str) -> Option<String> {
    if let Some(start) = line.find("DEFAULT: SAY ALL: ") {
        let rest = &line[start..];
        let body = &rest[rest.find("> '")? + "> '".len()..];
        let end = body.rfind("' (")?;
        return Some(body[..end].to_owned());
    }
    let start = line.find("SPEECH OUTPUT: ")? + "SPEECH OUTPUT: ".len();
    let rest = &line[start..];
    let quote = rest.chars().next().filter(|q| *q == '\'' || *q == '"')?;
    let body = &rest[quote.len_utf8()..];
    let end = body
        .rfind(&format!("{quote} {{"))
        .or_else(|| body.strip_suffix(quote).map(str::len))?;
    Some(body[..end].to_owned())
}

pub fn texts(log: &str) -> Vec<String> {
    log.lines()
        .filter_map(text_of_line)
        .filter(|t| !t.trim().is_empty())
        .collect()
}

#[cfg(test)]
#[path = "log_tests.rs"]
mod tests;
