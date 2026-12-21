//! The speech of Orca from its debug file, with the pieces that Say All speaks. Orca 46 logs each text that it sends to the
//! speech service as a line `HH:MM:SS.micro - SPEECH OUTPUT: '<text>' {<voice>}`. The text
//! is between single quotes as it is, without escapes: an apostrophe in the text is not
//! escaped, so the text ends at the last quote before the voice.

/// The text of one line of the debug file, or `None` if the line is no speech. Say All logs
/// each piece that it speaks as `DEFAULT: SAY ALL: <object> '<text>' (<offsets>)`.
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

/// The texts of the lines, in order, without the empty ones.
pub fn texts(log: &str) -> Vec<String> {
    log.lines()
        .filter_map(text_of_line)
        .filter(|t| !t.trim().is_empty())
        .collect()
}

#[cfg(test)]
#[path = "log_tests.rs"]
mod tests;
