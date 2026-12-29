use std::collections::{BTreeMap, BTreeSet};

use ryn_text::{Arg, Texts};

use crate::journey::{ArgValue, Journey, MessageName, Name, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    Literal(String),
    Number(Option<String>),
    Any(Option<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub choices: Vec<Vec<Piece>>,
}

/// One number for each plural category of the languages of `locales/`: 1 (one), 0 and 5 (zero, many
/// in Polish), 2 and 22 (two, few), 1000000 (many in French, Spanish, Italian, and Portuguese).
pub const SAMPLES: [u32; 6] = [0, 1, 2, 5, 22, 1_000_000];

/// In the order of [`SAMPLES`]: other numbers of the same plural category, for a message that
/// already shows the digits of the sample ("p. 2 of #"). 0 and 1 have no other.
const ALTERNATES: [&[u32]; 6] = [
    &[],
    &[],
    &[3, 4],
    &[6, 7],
    &[23, 24],
    &[2_000_000, 3_000_000],
];

/// Each separator of `ryn_text::group_digits_in`, and a decimal point or comma.
const GROUP_SEPARATORS: [char; 4] = [',', '.', '\u{00A0}', '\u{202F}'];

const HOLE_START: char = '\u{F8F0}';
const HOLE_END: char = '\u{F8F1}';

#[derive(Clone)]
enum Hole {
    Piece(Piece),
    Name(Vec<Vec<Piece>>),
}

impl Pattern {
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

    pub fn matches(&self, name: &str) -> bool {
        self.captures(name).is_some()
    }

    pub fn captures(&self, name: &str) -> Option<BTreeMap<String, String>> {
        self.choices.iter().find_map(|pieces| {
            let mut kept = Vec::new();
            matches_from(pieces, name, &mut kept).then(|| kept.into_iter().collect())
        })
    }
}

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

pub fn shown(texts: &Texts, name: &Name, saved: &BTreeMap<String, String>) -> String {
    match name {
        Name::Message(message) => {
            let mut numbers: Vec<(String, String)> = Vec::new();
            let args: Vec<(String, Arg<'static>)> = message
                .args
                .iter()
                .map(|(key, value)| {
                    let arg = match value {
                        ArgValue::Text(v) if v == "*" => Arg::from("…"),
                        ArgValue::Text(v) => fixed_arg(v),
                        ArgValue::Name(inner) => {
                            let text = shown(texts, inner, saved).replace('"', "");
                            if let Some((n, _)) = saved_number(texts, inner, saved) {
                                numbers.push((n.to_string(), text));
                                return (key.clone(), Arg::from(n));
                            }
                            Arg::from(text)
                        }
                    };
                    (key.clone(), arg)
                })
                .collect();
            let refs: Vec<(&str, Arg<'_>)> =
                args.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
            let formatted = texts.message_with(&message.id, &refs);
            let mut text = String::new();
            let mut rest = formatted.as_str();
            while let Some((at, digits, number)) = first_digits(rest, &numbers) {
                text.push_str(&rest[..at]);
                text.push_str(number);
                rest = &rest[at + digits.len()..];
            }
            text.push_str(rest);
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

/// A number selects the plural form.
fn fixed_arg(text: &str) -> Arg<'static> {
    match text.parse::<f64>() {
        Ok(n) => Arg::from(n),
        Err(_) => Arg::from(text.to_owned()),
    }
}

fn saved_number<'a>(
    texts: &Texts,
    name: &Name,
    saved: &'a BTreeMap<String, String>,
) -> Option<(f64, &'a str)> {
    let Name::Saved(key) = name else {
        return None;
    };
    let value = saved.get(&key.saved).filter(|_| !key.part)?;
    let n = number_of(value, texts.language()).filter(|n| n.is_finite())?;
    Some((n, value))
}

pub fn check_names(journeys: &[Journey], language: &str) -> Result<()> {
    let texts = ryn_text::texts_of(language);
    let mut checked = BTreeSet::new();
    for journey in journeys {
        let saved = saved_in(journey);
        for name in journey.names() {
            let mut keys = Vec::new();
            name.saved_keys(&mut keys);
            // A saved value belongs to one journey.
            if checked.insert(format!("{name:?}")) || !keys.is_empty() {
                resolve(texts, name, &saved)
                    .map_err(|e| format!("{}: {language}: {e}", journey.id))?;
            }
        }
    }
    Ok(())
}

fn saved_in(journey: &Journey) -> BTreeMap<String, String> {
    journey
        .steps
        .iter()
        .chain(journey.faults.values().flat_map(|f| &f.recover))
        .flat_map(|s| s.saves())
        .chain(
            journey
                .home
                .iter()
                .flat_map(|h| h.values.iter().map(String::as_str)),
        )
        .map(|key| (key.to_owned(), "saved".to_owned()))
        .collect()
}

fn message_pattern(
    texts: &Texts,
    name: &MessageName,
    saved: &BTreeMap<String, String>,
) -> Result<Pattern> {
    if !texts.has(&name.id) {
        return Err(format!("no message {:?}", name.id));
    }
    let mut holes: Vec<Hole> = Vec::new();
    let mut fixed: Vec<(String, Arg<'static>)> = Vec::new();
    let mut numbers: Vec<(String, usize)> = Vec::new();
    let mut saved_numbers: Vec<(String, Piece)> = Vec::new();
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
            ArgValue::Text(v) => fixed.push((key.clone(), fixed_arg(v))),
            ArgValue::Name(inner) => match saved_number(texts, inner, saved) {
                Some((n, value)) => {
                    fixed.push((key.clone(), Arg::from(n)));
                    saved_numbers.push((n.to_string(), Piece::Literal(value.to_owned())));
                }
                None => {
                    fixed.push((key.clone(), marker()));
                    holes.push(Hole::Name(resolve(texts, inner, saved)?.choices));
                }
            },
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
    // The marker stands for a number that the app passes as text (`ryn_text::group_digits`), each
    // sample for a plural form.
    let options = numbers_of_holes.len() + 1;
    let combinations = options.pow(u32::try_from(numbers.len()).unwrap_or(u32::MAX));
    for mut index in 0..combinations {
        let mut args = fixed.clone();
        let mut samples: Vec<(String, Piece)> = Vec::new();
        for (key, _) in &numbers {
            let choice = index % options;
            index /= options;
            if choice > 0 {
                let sample = numbers_of_holes[choice - 1];
                if let Some(arg) = args.iter_mut().find(|(k, _)| k == key) {
                    arg.1 = Arg::from(f64::from(sample));
                }
                samples.push((sample.to_string(), Piece::Number(Some(key.clone()))));
            }
        }
        samples.extend(saved_numbers.iter().cloned());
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

fn pieces_of(
    text: &str,
    holes: &[Hole],
    samples: &[(String, Piece)],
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
        let digits = first_digits(rest, samples);
        match (marker, digits) {
            (Some(m), Some((d, _, _))) if m < d => {
                rest = take_marker(rest, m, holes, &mut lists, id, push)?;
            }
            (Some(m), None) => {
                rest = take_marker(rest, m, holes, &mut lists, id, push)?;
            }
            (_, Some((d, sample, piece))) => {
                if d > 0 {
                    push(&mut lists, Piece::Literal(rest[..d].to_owned()));
                }
                // Two holes of one sample: the text cannot tell which is which.
                let same = |(s, p): &&(String, Piece)| s == sample && matches!(p, Piece::Number(_));
                let named = samples.iter().filter(same).count() == 1;
                push(
                    &mut lists,
                    match piece {
                        Piece::Number(_) if !named => Piece::Number(None),
                        piece => piece.clone(),
                    },
                );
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

fn first_digits<'a, T>(text: &str, numbers: &'a [(String, T)]) -> Option<(usize, &'a str, &'a T)> {
    numbers
        .iter()
        .filter_map(|(digits, shown)| {
            digit_run(text, digits).map(|at| (at, digits.as_str(), shown))
        })
        .min_by_key(|(at, _, _)| *at)
}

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
