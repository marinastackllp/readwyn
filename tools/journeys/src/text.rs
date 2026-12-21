//! The names of the controls: a message of `locales/<language>/` becomes a pattern of
//! literal text and holes, so a change of the English words breaks no journey.
//!
//! - A `#` argument is a hole for a number. The pattern has the text of each plural form
//!   of the message: the guest formats the message with sample numbers of each plural
//!   category ([`SAMPLES`]), and with text, as the app does for a number that
//!   `ryn_text::group_digits` formatted. The hole takes grouped digits ("1,204", "1.204",
//!   "12,34,567").
//! - A `*` argument is a hole for any text.
//! - An argument can be a name: a message that the app puts into this one.
//! - Each hole keeps the name of its argument, so a step can keep the text of a hole
//!   (`keep`).

use std::collections::BTreeMap;

use ryn_text::{Arg, Texts};

use crate::journey::{ArgValue, MessageName, Name, Result};

/// One piece of a pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    Literal(String),
    /// One or more ASCII digits, in groups: the name of its argument, if it has one.
    Number(Option<String>),
    /// Any text, also none: the name of its argument, if it has one.
    Any(Option<String>),
}

/// The pattern of a name: a name matches if it matches one of the choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub choices: Vec<Vec<Piece>>,
}

/// The numbers that the guest gives a `#` argument to get each plural form of the
/// languages of `locales/`: 1 (one), 0 and 5 (zero, many in Polish), 2 and 22 (two, few),
/// and 1000000 (many in French, Spanish, Italian, and Portuguese).
pub const SAMPLES: [u32; 6] = [0, 1, 2, 5, 22, 1_000_000];

/// The numbers of the plural category of each sample in each language of `locales/`, in
/// the order of [`SAMPLES`]: a sample whose digits the message already shows takes the
/// first of them that it does not show. In "p. 2 of #", the sample 2 of `#` gives "p. 2 of
/// 2", and the fixed 2 would become a hole: the sample 3 gives "p. 2 of 3". 0 and 1 have
/// no other number of their category, so such a message has no form for them.
const ALTERNATES: [&[u32]; 6] = [
    &[],
    &[],
    &[3, 4],
    &[6, 7],
    &[23, 24],
    &[2_000_000, 3_000_000],
];

/// The characters between the groups of digits of a number, in each language of
/// `ryn_text::group_digits_in`, and a decimal point or comma.
const GROUP_SEPARATORS: [char; 4] = [',', '.', '\u{00A0}', '\u{202F}'];

/// The start of a hole in a formatted message: a character of the private use area that no
/// message holds.
const HOLE_START: char = '\u{F8F0}';
/// The end of a hole.
const HOLE_END: char = '\u{F8F1}';

/// A hole of a message, before the format: the text of the hole, or a name to put there.
#[derive(Clone)]
enum Hole {
    Piece(Piece),
    Name(Vec<Vec<Piece>>),
}

impl Pattern {
    /// The pattern of a literal text; with `part`, the name holds the text and more.
    pub fn literal(text: &str, part: bool) -> Pattern {
        let mut pieces = vec![Piece::Literal(text.to_owned())];
        if part {
            pieces.insert(0, Piece::Any(None));
            pieces.push(Piece::Any(None));
        }
        Pattern {
            choices: vec![pieces],
        }
    }

    /// True if `name` matches the whole pattern.
    pub fn matches(&self, name: &str) -> bool {
        self.captures(name).is_some()
    }

    /// The text of each named hole, if `name` matches the pattern.
    pub fn captures(&self, name: &str) -> Option<BTreeMap<String, String>> {
        self.choices.iter().find_map(|pieces| {
            let mut kept = Vec::new();
            matches_from(pieces, name, &mut kept).then(|| kept.into_iter().collect())
        })
    }
}

/// A name of a step, ready to match: its pattern, or the saved value that it names.
pub fn resolve(texts: &Texts, name: &Name, saved: &BTreeMap<String, String>) -> Result<Pattern> {
    match name {
        Name::Message(message) => message_pattern(texts, message, saved),
        Name::Text(text) => Ok(Pattern::literal(&text.text, text.part)),
        Name::Keys(keys) => Ok(Pattern::literal(
            &ryn_text::keys::key_label(texts, &keys.keys),
            false,
        )),
        Name::Any(any) => {
            let mut choices = Vec::new();
            for name in &any.any {
                choices.extend(resolve(texts, name, saved)?.choices);
            }
            Ok(Pattern { choices })
        }
        Name::Saved(key) => saved
            .get(&key.saved)
            .map(|value| Pattern::literal(value, key.part))
            .ok_or_else(|| format!("no saved value {:?}", key.saved)),
    }
}

/// The text that a reader of a record expects: the message with `#` for a number and `…`
/// for any text, for example `"p. # of #"`, or the saved value, for example
/// `"p. 11 of 84" (saved "page")`.
pub fn shown(texts: &Texts, name: &Name, saved: &BTreeMap<String, String>) -> String {
    match name {
        Name::Message(message) => {
            let args: Vec<(String, Arg<'static>)> = message
                .args
                .iter()
                .map(|(key, value)| {
                    let text = match value {
                        ArgValue::Text(v) if v == "*" => "…".to_owned(),
                        ArgValue::Text(v) => v.clone(),
                        ArgValue::Name(inner) => shown(texts, inner, saved).replace('"', ""),
                    };
                    (key.clone(), Arg::from(text))
                })
                .collect();
            let refs: Vec<(&str, Arg<'_>)> =
                args.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
            let text = texts.message_with(&message.id, &refs);
            if message.part {
                format!("\"…{text}…\"")
            } else {
                format!("\"{text}\"")
            }
        }
        Name::Text(text) if text.part => format!("\"…{}…\"", text.text),
        Name::Text(text) => format!("\"{}\"", text.text),
        Name::Keys(keys) => format!("\"{}\"", ryn_text::keys::key_label(texts, &keys.keys)),
        Name::Saved(key) => match saved.get(&key.saved) {
            Some(value) if key.part => format!("\"…{value}…\" (saved {:?})", key.saved),
            Some(value) => format!("\"{value}\" (saved {:?})", key.saved),
            None => format!("the saved {:?}, which no step saved", key.saved),
        },
        Name::Any(any) => any
            .any
            .iter()
            .map(|n| shown(texts, n, saved))
            .collect::<Vec<_>>()
            .join(" or "),
    }
}

/// Resolves each name of `journey` in `language`, with a stand-in for each saved value: a
/// wrong message ID or a missing argument is an error here, before a VM runs.
pub fn check_names(journey: &crate::journey::Journey, language: &str) -> Result<()> {
    let saved: BTreeMap<String, String> = journey
        .steps
        .iter()
        .chain(journey.faults.values().flat_map(|f| &f.recover))
        .flat_map(|s| s.saves())
        // The steps of a journey on saved homes read the values of the record of the home.
        .chain(
            journey
                .home
                .iter()
                .flat_map(|h| h.values.iter().map(String::as_str)),
        )
        .map(|key| (key.to_owned(), "saved".to_owned()))
        .collect();
    let texts = ryn_text::texts_of(language);
    for name in journey.names() {
        resolve(texts, name, &saved).map_err(|e| format!("{}: {language}: {e}", journey.id))?;
    }
    Ok(())
}

/// The pattern of a message in `texts` (see the module).
fn message_pattern(
    texts: &Texts,
    name: &MessageName,
    saved: &BTreeMap<String, String>,
) -> Result<Pattern> {
    if !texts.has(&name.id) {
        return Err(format!("no message {:?}", name.id));
    }
    // The holes, and for each `#` hole its values: a marker, or a sample number.
    let mut holes: Vec<Hole> = Vec::new();
    let mut fixed: Vec<(String, Arg<'static>)> = Vec::new();
    let mut numbers: Vec<(String, usize)> = Vec::new();
    for (key, value) in &name.args {
        let marker = || Arg::from(format!("{HOLE_START}{}{HOLE_END}", holes.len()));
        match value {
            ArgValue::Text(v) if v == "#" => {
                numbers.push((key.clone(), holes.len()));
                fixed.push((key.clone(), marker()));
                holes.push(Hole::Piece(Piece::Number(Some(key.clone()))));
            }
            ArgValue::Text(v) if v == "*" => {
                fixed.push((key.clone(), marker()));
                holes.push(Hole::Piece(Piece::Any(Some(key.clone()))));
            }
            // A number selects the plural form, as the app passes it.
            ArgValue::Text(v) => match v.parse::<f64>() {
                Ok(n) => fixed.push((key.clone(), Arg::from(n))),
                Err(_) => fixed.push((key.clone(), Arg::from(v.clone()))),
            },
            ArgValue::Name(inner) => {
                fixed.push((key.clone(), marker()));
                holes.push(Hole::Name(resolve(texts, inner, saved)?.choices));
            }
        }
    }
    let numbers_of_holes = samples_beside(
        &texts.message_with(
            &name.id,
            &fixed
                .iter()
                .map(|(k, v)| (k.as_str(), v.clone()))
                .collect::<Vec<_>>(),
        ),
    );
    let mut choices: Vec<Vec<Piece>> = Vec::new();
    // Each `#` hole takes the marker or one of the samples: the product of the values.
    let options = numbers_of_holes.len() + 1;
    let combinations = options.pow(u32::try_from(numbers.len()).unwrap_or(u32::MAX));
    for mut index in 0..combinations {
        let mut args = fixed.clone();
        let mut samples: Vec<(String, String)> = Vec::new();
        for (key, _) in &numbers {
            let choice = index % options;
            index /= options;
            if choice > 0 {
                let sample = numbers_of_holes[choice - 1];
                if let Some(arg) = args.iter_mut().find(|(k, _)| k == key) {
                    arg.1 = Arg::from(f64::from(sample));
                }
                samples.push((sample.to_string(), key.clone()));
            }
        }
        let refs: Vec<(&str, Arg<'_>)> =
            args.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
        let text = texts.message_with(&name.id, &refs);
        if text == name.id {
            return Err(format!(
                "message {:?} needs an argument that the step does not give",
                name.id
            ));
        }
        for pieces in pieces_of(&text, &holes, &samples, &name.id)? {
            let mut pieces = pieces;
            if name.part {
                pieces.insert(0, Piece::Any(None));
                pieces.push(Piece::Any(None));
            }
            if !choices.contains(&pieces) {
                choices.push(pieces);
            }
        }
    }
    Ok(Pattern { choices })
}

/// The pieces of a formatted message: its markers become their holes, and each digit run
/// that is a sample becomes a number hole. A hole of a name gives one list of pieces for
/// each choice of the name.
fn pieces_of(
    text: &str,
    holes: &[Hole],
    samples: &[(String, String)],
    id: &str,
) -> Result<Vec<Vec<Piece>>> {
    let mut lists: Vec<Vec<Piece>> = vec![Vec::new()];
    let push = |lists: &mut Vec<Vec<Piece>>, piece: Piece| {
        for list in lists.iter_mut() {
            list.push(piece.clone());
        }
    };
    let mut rest = text;
    while !rest.is_empty() {
        let marker = rest.find(HOLE_START);
        let digits = samples
            .iter()
            .filter_map(|(sample, key)| digit_run(rest, sample).map(|at| (at, sample, key)))
            .min_by_key(|(at, _, _)| *at);
        match (marker, digits) {
            (Some(m), Some((d, _, _))) if m < d => {
                rest = take_marker(rest, m, holes, &mut lists, id, push)?;
            }
            (Some(m), None) => {
                rest = take_marker(rest, m, holes, &mut lists, id, push)?;
            }
            (_, Some((d, sample, key))) => {
                if d > 0 {
                    push(&mut lists, Piece::Literal(rest[..d].to_owned()));
                }
                // Two holes of one sample: the text cannot tell which is which.
                let named = samples.iter().filter(|(s, _)| s == sample).count() == 1;
                push(&mut lists, Piece::Number(named.then(|| key.clone())));
                rest = &rest[d + sample.len()..];
            }
            (None, None) => {
                push(&mut lists, Piece::Literal(rest.to_owned()));
                rest = "";
            }
        }
    }
    Ok(lists)
}

/// Takes the marker at `at` of `rest` into `lists` and gives the text after it.
fn take_marker<'a>(
    rest: &'a str,
    at: usize,
    holes: &[Hole],
    lists: &mut Vec<Vec<Piece>>,
    id: &str,
    push: impl Fn(&mut Vec<Vec<Piece>>, Piece),
) -> Result<&'a str> {
    if at > 0 {
        push(lists, Piece::Literal(rest[..at].to_owned()));
    }
    let after = &rest[at + HOLE_START.len_utf8()..];
    let end = after
        .find(HOLE_END)
        .ok_or_else(|| format!("message {id:?}: a broken hole"))?;
    let index: usize = after[..end]
        .parse()
        .map_err(|_| format!("message {id:?}: a broken hole"))?;
    match holes.get(index) {
        Some(Hole::Piece(piece)) => push(lists, piece.clone()),
        Some(Hole::Name(choices)) => {
            let mut grown = Vec::new();
            for list in lists.iter() {
                for choice in choices {
                    let mut joined = list.clone();
                    joined.extend(choice.iter().cloned());
                    grown.push(joined);
                }
            }
            *lists = grown;
        }
        None => return Err(format!("message {id:?}: a broken hole")),
    }
    Ok(&after[end + HOLE_END.len_utf8()..])
}

/// The samples of the `#` holes of a message whose text without the samples is `text`:
/// each of [`SAMPLES`], or its first alternate ([`ALTERNATES`]) if `text` shows its digits
/// as a number of its own. The digits of a marker of a hole do not count. A sample with no
/// free number is left out.
fn samples_beside(text: &str) -> Vec<u32> {
    let mut plain = String::new();
    let mut in_marker = false;
    for c in text.chars() {
        match c {
            HOLE_START => in_marker = true,
            HOLE_END => {
                in_marker = false;
                plain.push(' ');
            }
            _ if !in_marker => plain.push(c),
            _ => {}
        }
    }
    let shown = |n: u32| digit_run(&plain, &n.to_string()).is_some();
    SAMPLES
        .iter()
        .zip(ALTERNATES)
        .filter_map(|(&sample, alternates)| {
            std::iter::once(sample)
                .chain(alternates.iter().copied())
                .find(|&n| !shown(n))
        })
        .collect()
}

/// The place of the first run of digits of `text` that is exactly `sample`.
fn digit_run(text: &str, sample: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut from = 0;
    while let Some(found) = text[from..].find(sample) {
        let at = from + found;
        let end = at + sample.len();
        let before = at > 0 && bytes[at - 1].is_ascii_digit();
        let after = end < bytes.len() && bytes[end].is_ascii_digit();
        if !before && !after {
            return Some(at);
        }
        from = at + 1;
    }
    None
}

fn matches_from(pieces: &[Piece], text: &str, kept: &mut Vec<(String, String)>) -> bool {
    let Some((first, rest)) = pieces.split_first() else {
        return text.is_empty();
    };
    let try_end = |end: usize, key: &Option<String>, kept: &mut Vec<(String, String)>| {
        let mark = kept.len();
        if let Some(key) = key {
            kept.push((key.clone(), text[..end].to_owned()));
        }
        if matches_from(rest, &text[end..], kept) {
            return true;
        }
        kept.truncate(mark);
        false
    };
    match first {
        Piece::Literal(literal) => text
            .strip_prefix(literal.as_str())
            .is_some_and(|after| matches_from(rest, after, kept)),
        Piece::Number(key) => number_ends(text)
            .into_iter()
            .any(|end| try_end(end, key, kept)),
        Piece::Any(key) => text
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(text.len()))
            .any(|end| try_end(end, key, kept)),
    }
}

/// The ends of each number at the start of `text`: runs of digits, joined by one group
/// separator each.
fn number_ends(text: &str) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut chars = text.char_indices().peekable();
    let mut in_digits = false;
    while let Some((i, c)) = chars.next() {
        if c.is_ascii_digit() {
            in_digits = true;
            let next_is_digit = chars.peek().is_some_and(|(_, n)| n.is_ascii_digit());
            if !next_is_digit {
                ends.push(i + 1);
            }
        } else if in_digits
            && GROUP_SEPARATORS.contains(&c)
            && chars.peek().is_some_and(|(_, n)| n.is_ascii_digit())
        {
            in_digits = false;
        } else {
            break;
        }
    }
    ends
}

/// The number of a text that a hole of a number took ("1,204", "1.204", "12.5"), as the
/// language writes it: the separator of the groups of `language` goes, and the other mark
/// is the decimal point.
pub fn number_of(text: &str, language: &str) -> Option<f64> {
    let grouped = ryn_text::group_digits_in(language, 1000);
    let group = grouped.chars().find(|c| !c.is_ascii_digit());
    let plain: String = text
        .trim()
        .chars()
        .filter(|c| Some(*c) != group)
        .map(|c| if c == ',' || c == '.' { '.' } else { c })
        .collect();
    plain.parse().ok()
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
