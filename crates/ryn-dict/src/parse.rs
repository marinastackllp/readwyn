//! `DCSCopyTextDefinition` gives an entry as flat text without markup: "forlorn | fəˈlɔːn |
//! adjective 1 pitifully sad …: forlorn figures at bus stops. 2 … PHRASES forlorn hope | fəˈlɔːn
//! həʊp | …".
//! Nothing marks where the term of a phrase ends and its definition starts ("give the game away
//! inadvertently reveal something secret"), so the parser asks the dictionary (`terms`).

use ryn_api::{Derivative, Entry, PartOfSpeech, Phrase, Sense, word_key};

/// The length in bytes of the longest dictionary term at the start of a text.
pub type Terms<'a> = &'a dyn Fn(&str) -> Option<usize>;

// Not UI text: the words of the text of an English dictionary, data that the parser reads.
const PARTS_OF_SPEECH: [&str; 27] = [
    "possessive determiner",
    "possessive pronoun",
    "cardinal number",
    "ordinal number",
    "combining form",
    "auxiliary verb",
    "phrasal verb",
    "proper noun",
    "plural noun",
    "predeterminer",
    "abbreviation",
    "interjection",
    "contraction",
    "preposition",
    "conjunction",
    "exclamation",
    "determiner",
    "modal verb",
    "adjective",
    "pronoun",
    "adverb",
    "prefix",
    "suffix",
    "symbol",
    "number",
    "noun",
    "verb",
];

// Not UI text: the words of the text of an English dictionary, data that the parser reads.
const REGISTERS: [&str; 22] = [
    "vulgar slang",
    "euphemistic",
    "derogatory",
    "historical",
    "figurative",
    "humorous",
    "offensive",
    "technical",
    "informal",
    "literary",
    "trademark",
    "archaic",
    "dialect",
    "chiefly",
    "ironic",
    "formal",
    "poetic",
    "mainly",
    "dated",
    "slang",
    "rare",
    "US",
];

// Not UI text: the words of the text of an English dictionary, data that the parser reads.
const SECTIONS: [(&str, Section); 5] = [
    ("PHRASAL VERBS", Section::PhrasalVerbs),
    ("DERIVATIVES", Section::Derivatives),
    ("PHRASES", Section::Phrases),
    ("ORIGIN", Section::Origin),
    ("USAGE", Section::Usage),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Phrases,
    PhrasalVerbs,
    Derivatives,
    Origin,
    Usage,
}

pub fn parse(text: &str, source: &str, terms: Terms) -> Option<Entry> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let sections = sections(text);
    let body = &text[..sections.first().map_or(text.len(), |s| s.0)];
    let (headword, pronunciation, rest) = header(body, terms);
    let mut entry = Entry {
        headword,
        pronunciation,
        parts: parts(rest),
        source: source.to_owned(),
        ..Entry::default()
    };
    for (index, &(_, section, content)) in sections.iter().enumerate() {
        let content = content.trim();
        match section {
            Section::Phrases => {
                entry
                    .phrases
                    .extend(phrases(content, "", text, &entry.headword, terms))
            }
            Section::PhrasalVerbs => {
                entry
                    .phrases
                    // Not UI text: the words of the text of an English dictionary, data that the parser reads.
                    .extend(phrases(
                        content,
                        "phrasal verb",
                        text,
                        &entry.headword,
                        terms,
                    ))
            }
            Section::Derivatives => entry.derivatives.extend(derivatives(content)),
            Section::Origin => {
                let in_phrases = index > 0
                    && matches!(
                        sections[index - 1].1,
                        Section::Phrases | Section::PhrasalVerbs
                    )
                    && index + 1 < sections.len();
                match entry.phrases.last_mut() {
                    Some(phrase) if in_phrases => phrase.origin = Some(content.to_owned()),
                    _ => entry.origin = Some(content.to_owned()),
                }
            }
            Section::Usage => {}
        }
    }
    Some(entry)
}

pub fn headword(text: &str, terms: Terms) -> Option<String> {
    let text = text.trim();
    let body = &text[..sections(text).first().map_or(text.len(), |s| s.0)];
    let (headword, _, _) = header(body, terms);
    (!headword.is_empty()).then_some(headword)
}

pub fn phrase_entry(entry: &Entry, term: &str) -> Option<Entry> {
    let wanted = word_key(term);
    let phrase = entry.phrases.iter().find(|p| word_key(&p.term) == wanted)?;
    Some(Entry {
        headword: phrase.term.clone(),
        pronunciation: phrase.pronunciation.clone(),
        parts: phrase.parts.clone(),
        parent: Some(Box::new(entry.clone())),
        phrases: Vec::new(),
        derivatives: Vec::new(),
        origin: phrase.origin.clone(),
        source: entry.source.clone(),
    })
}

fn sections(text: &str) -> Vec<(usize, Section, &str)> {
    let mut found: Vec<(usize, usize, Section)> = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < text.len() {
        let before_ok = i == 0 || matches!(bytes[i - 1], b' ' | b']' | b'.' | b')');
        if before_ok
            && let Some(&(name, section)) = SECTIONS.iter().find(|(name, _)| {
                text[i..].starts_with(name)
                    && text[i + name.len()..]
                        .chars()
                        .next()
                        .is_none_or(|c| c == ' ')
            })
        {
            found.push((i, i + name.len(), section));
            i += name.len();
            continue;
        }
        i += 1;
    }
    found
        .iter()
        .enumerate()
        .map(|(n, &(start, content, section))| {
            let end = found.get(n + 1).map_or(text.len(), |next| next.0);
            (start, section, &text[content..end])
        })
        .collect()
}

fn header<'a>(body: &'a str, terms: Terms) -> (String, Option<String>, &'a str) {
    if let Some(first) = body.find(" | ") {
        let head = &body[..first];
        let after = &body[first + 3..];
        let plausible = head.split_whitespace().count() <= 8 && !head.contains([':', '•']);
        if plausible && let Some(second) = after.find(" |") {
            let pronunciation = after[..second].trim();
            let rest = &after[second + 2..];
            return (
                clean_headword(head, terms),
                (!pronunciation.is_empty()).then(|| pronunciation.to_owned()),
                rest.trim_start(),
            );
        }
    }
    let length = term_length(body, terms).unwrap_or_else(|| first_word(body));
    (
        clean_headword(&body[..length], terms),
        None,
        body[length..].trim_start(),
    )
}

/// Drops a homograph number ("lead 1") and the headword in syllables ("for·lorn").
fn clean_headword(head: &str, terms: Terms) -> String {
    let words: Vec<&str> = head.split_whitespace().collect();
    let whole = without_syllables(&words);
    let unnumbered: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| !w.chars().all(|c| c.is_ascii_digit()))
        .collect();
    let numbered = unnumbered.len() < words.len();
    if unnumbered.is_empty() || numbered && term_length(&whole, terms) == Some(whole.len()) {
        return whole;
    }
    without_syllables(&unnumbered)
}

fn without_syllables(words: &[&str]) -> String {
    let (word, syllables) = words.split_at(words.len() / 2);
    let repeated = syllables.iter().any(|s| s.contains('·'))
        && syllables
            .iter()
            .map(|s| s.replace('·', ""))
            .eq(word.iter().copied());
    let words = if repeated { word } else { words };
    words.join(" ").trim_end_matches(',').replace('·', "")
}

fn first_word(text: &str) -> usize {
    text.find(' ').unwrap_or(text.len())
}

fn term_length(text: &str, terms: Terms) -> Option<usize> {
    let length = terms(text)?;
    let boundary = length > 0
        && text.is_char_boundary(length)
        && length <= text.len()
        && text[length..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
    boundary.then_some(length)
}

fn closing(text: &str, open: usize) -> Option<usize> {
    let (opening, closing) = match text.as_bytes()[open] {
        b'(' => (b'(', b')'),
        b'[' => (b'[', b']'),
        _ => return None,
    };
    let mut depth = 0usize;
    for (i, &b) in text.as_bytes().iter().enumerate().skip(open) {
        if b == opening {
            depth += 1;
        } else if b == closing {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

fn depths(text: &str) -> Vec<u32> {
    let mut depth = 0u32;
    text.bytes()
        .map(|b| {
            let here = depth;
            match b {
                b'(' | b'[' => depth += 1,
                b')' | b']' => depth = depth.saturating_sub(1),
                _ => {}
            }
            here
        })
        .collect()
}

fn sentence_ends(text: &str) -> Vec<usize> {
    let depth = depths(text);
    let bytes = text.as_bytes();
    (0..bytes.len().saturating_sub(1))
        .filter(|&i| bytes[i] == b'.' && bytes[i + 1] == b' ' && depth[i] == 0)
        .collect()
}

fn part_of_speech(text: &str) -> Option<usize> {
    PARTS_OF_SPEECH
        .iter()
        .find(|name| {
            text.starts_with(*name)
                && text[name.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| matches!(c, ' ' | '(' | '['))
        })
        .map(|name| name.len())
}

fn parts(rest: &str) -> Vec<PartOfSpeech> {
    let rest = rest.trim();
    if rest.is_empty() {
        return Vec::new();
    }
    let depth = depths(rest);
    let first = (0..rest.len().min(80)).find(|&i| {
        depth[i] == 0
            && (i == 0 || rest.as_bytes()[i - 1] == b' ')
            && rest.is_char_boundary(i)
            && part_of_speech(&rest[i..]).is_some()
    });
    let Some(first) = first else {
        return vec![group("", rest, true)];
    };
    let prefix = rest[..first].trim();
    let prefix = (!prefix.is_empty() && !prefix.starts_with("(also")).then_some(prefix);
    let mut starts = vec![first];
    for end in sentence_ends(rest) {
        let next = end + 2;
        if next > first && part_of_speech(&rest[next..]).is_some() {
            starts.push(next);
        }
    }
    let mut parts: Vec<PartOfSpeech> = starts
        .iter()
        .enumerate()
        .map(|(n, &start)| {
            let end = starts.get(n + 1).map_or(rest.len(), |&next| next - 1);
            let text = &rest[start..end];
            let name_length = part_of_speech(text).unwrap_or(0);
            group(&text[..name_length], &text[name_length..], true)
        })
        .collect();
    if let (Some(prefix), Some(first)) = (prefix, parts.first_mut()) {
        first.label = Some(match first.label.take() {
            Some(label) => format!("{prefix} {label}"),
            None => prefix.to_owned(),
        });
    }
    parts
}

fn is_forms(inside: &str) -> bool {
    inside.contains(['|', ',', ';'])
        || !inside.trim().contains(' ')
        || ["plural", "past", "comparative", "superlative", "also "]
            .iter()
            .any(|w| inside.trim_start().starts_with(w))
}

fn group(name: &str, text: &str, grammar: bool) -> PartOfSpeech {
    let mut s = text.trim();
    while grammar && s.starts_with('(') {
        match closing(s, 0) {
            Some(close) if is_forms(&s[1..close]) => s = s[close + 1..].trim_start(),
            _ => break,
        }
    }
    let mut label_end = 0;
    if grammar {
        loop {
            let open = s.len() - s[label_end..].trim_start().len();
            if !s[open..].starts_with('[') {
                break;
            }
            match closing(s, open) {
                Some(close) => label_end = close + 1,
                None => break,
            }
        }
    }
    let (_, after) = labels(&s[label_end..]);
    if starts_with_number(after, 1) {
        label_end = s.len() - after.len();
    }
    let label = s[..label_end].trim();
    let label = (!label.is_empty()).then(|| label.to_owned());
    let body = s[label_end..].trim_start();
    let senses = if starts_with_number(body, 1) {
        numbered_senses(body)
    } else {
        vec![sense_with_subsenses(body, None)]
    };
    PartOfSpeech {
        name: name.to_owned(),
        label,
        senses,
    }
}

fn starts_with_number(text: &str, number: u32) -> bool {
    text.strip_prefix(&number.to_string())
        .is_some_and(|rest| rest.starts_with(' '))
}

fn numbered_senses(text: &str) -> Vec<Sense> {
    let depth = depths(text);
    let mut starts = vec![0usize];
    let mut number = 2u32;
    let mut i = 1;
    while i < text.len() {
        let mark = number.to_string();
        if text.as_bytes()[i - 1] == b' '
            && depth[i] == 0
            && text[i..].starts_with(&mark)
            && text[i + mark.len()..].starts_with(' ')
            && text[..i - 1]
                .trim_end()
                .ends_with(['.', '!', '?', ')', ']', '’', '”'])
        {
            starts.push(i);
            number += 1;
            i += mark.len();
            continue;
        }
        i += 1;
    }
    starts
        .iter()
        .enumerate()
        .map(|(n, &start)| {
            let end = starts.get(n + 1).map_or(text.len(), |&next| next);
            let chunk = &text[start..end];
            let digits = chunk.find(' ').unwrap_or(chunk.len());
            sense_with_subsenses(&chunk[digits..], Some(n as u32 + 1))
        })
        .collect()
}

fn sense_with_subsenses(text: &str, number: Option<u32>) -> Sense {
    let depth = depths(text);
    let mut pieces = Vec::new();
    let mut start = 0;
    for (i, _) in text.match_indices(" • ") {
        if depth[i] == 0 {
            pieces.push(&text[start..i]);
            start = i + " • ".len();
        }
    }
    pieces.push(&text[start..]);
    let mut sense = one_sense(pieces[0], number);
    sense.subsenses = pieces[1..].iter().map(|p| one_sense(p, None)).collect();
    sense
}

fn one_sense(text: &str, number: Option<u32>) -> Sense {
    let text = text.trim();
    let (label, rest) = labels(text);
    let depth = depths(rest);
    let colon = rest
        .match_indices(": ")
        .map(|(i, _)| i)
        .find(|&i| depth[i] == 0);
    let (definition, example) = match colon {
        Some(colon) => {
            let examples = &rest[colon + 2..];
            let example_depth = depths(examples);
            let first_end = examples
                .match_indices(" | ")
                .map(|(i, _)| i)
                .find(|&i| example_depth[i] == 0)
                .unwrap_or(examples.len());
            (&rest[..colon], Some(clean_example(&examples[..first_end])))
        }
        None => (rest, None),
    };
    Sense {
        number,
        label,
        text: strip_stop(definition.trim()).to_owned(),
        example: example.filter(|e| !e.is_empty()),
        subsenses: Vec::new(),
    }
}

fn clean_example(example: &str) -> String {
    let mut example = example.trim();
    if example.starts_with('[')
        && let Some(close) = closing(example, 0)
        && let Some(rest) = example[close + 1..].trim_start().strip_prefix(':')
    {
        example = rest.trim_start();
    }
    strip_stop(example).to_owned()
}

fn strip_stop(text: &str) -> &str {
    text.strip_suffix('.').unwrap_or(text).trim_end()
}

fn labels(text: &str) -> (Option<String>, &str) {
    let mut end = 0;
    loop {
        let s = &text[end..];
        let skip = s.len() - s.trim_start_matches([' ', ',']).len();
        let s = &s[skip..];
        let taken = if s.starts_with(['[', '(']) {
            closing(s, 0).map(|close| close + 1)
        } else {
            register(s).or_else(|| variety(s)).or_else(|| subject(s))
        };
        match taken {
            Some(length) if length < s.len() => end += skip + length,
            _ => break,
        }
    }
    let label = text[..end].trim().trim_end_matches(',');
    let label = (!label.is_empty()).then(|| label.to_owned());
    (label, text[end..].trim_start_matches([' ', ',']))
}

fn word_ends(text: &str, length: usize) -> bool {
    text[length..]
        .chars()
        .next()
        .is_some_and(|c| c == ' ' || c == ',')
}

fn register(text: &str) -> Option<usize> {
    REGISTERS
        .iter()
        .find(|r| text.starts_with(*r) && word_ends(text, r.len()))
        .map(|r| r.len())
}

fn variety(text: &str) -> Option<usize> {
    let mut length = 0;
    for (n, word) in text.split(' ').enumerate().take(6) {
        length += word.len() + usize::from(n > 0);
        // Not UI text: the words of the text of an English dictionary, data that the parser reads.
        if word == "English" && n > 0 {
            return Some(length);
        }
        let capital = word.chars().next().is_some_and(char::is_uppercase);
        if !(capital || word == "and") {
            return None;
        }
    }
    None
}

fn subject(text: &str) -> Option<usize> {
    let word = text.split(' ').next()?;
    let mut chars = word.chars();
    let capital = chars.next().is_some_and(char::is_uppercase);
    let rest_lower = chars.all(char::is_lowercase);
    let next_lower = text[word.len()..]
        .trim_start()
        .chars()
        .next()
        .is_some_and(|c| c.is_lowercase() || c == '(');
    (capital && rest_lower && word.chars().count() >= 3 && next_lower).then_some(word.len())
}

fn is_name(word: &str, content: &str, entry: &str, headword: &str) -> bool {
    let starts = |text: &str| {
        text.strip_prefix(word)
            .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
    };
    headword.split_whitespace().any(starts)
        || starts(content)
        || entry.match_indices(word).any(|(i, _)| {
            starts(&entry[i..])
                && entry[..i]
                    .strip_suffix(' ')
                    .is_some_and(|before| before.ends_with(|c: char| c.is_lowercase() || c == ','))
        })
}

fn phrase_starts(text: &str, content: &str, entry: &str, headword: &str, terms: Terms) -> bool {
    let capital = text.chars().next().is_some_and(char::is_uppercase);
    if capital {
        let end = text.find(|c: char| !c.is_alphanumeric());
        if !is_name(&text[..end.unwrap_or(text.len())], content, entry, headword) {
            return false;
        }
    } else if !text.chars().next().is_some_and(char::is_lowercase) {
        return false;
    }
    let Some(length) = term_length(text, terms) else {
        return false;
    };
    if capital && !text[length..].starts_with(' ') {
        return false;
    }
    let term = &text[..length];
    let stems: Vec<String> = headword
        .split_whitespace()
        .map(|w| w.to_lowercase().chars().take(3).collect())
        .collect();
    term.split_whitespace().count() >= 2
        && term.split_whitespace().any(|w| {
            stems
                .iter()
                .any(|s| w.to_lowercase().starts_with(s.as_str()))
        })
}

fn phrase_term(text: &str, terms: Terms) -> usize {
    let mut length = term_length(text, terms).unwrap_or_else(|| first_word(text));
    // The dictionary can stop short of a word before the senses: "give onto (give onto something)
    // …".
    let rest = &text[length..];
    let marker = rest.find(['(', '[', '|']).unwrap_or(rest.len());
    let gap = rest[..marker].trim();
    if !gap.is_empty()
        && gap.split_whitespace().count() <= 2
        && !gap.contains(['.', ':', ';', '—'])
        && !gap
            .split_whitespace()
            .any(|w| w.chars().all(|c| c.is_ascii_digit()))
        && marker < rest.len()
    {
        length += rest[..marker].trim_end().len();
    }
    if text[length..].starts_with(" —") {
        length += " —".len();
    }
    length
}

fn phrases(content: &str, kind: &str, entry: &str, headword: &str, terms: Terms) -> Vec<Phrase> {
    let mut phrases = Vec::new();
    let mut start = 0;
    while start < content.len() {
        let text = &content[start..];
        let term_length = phrase_term(text, terms);
        let ends = sentence_ends(text);
        let next = ends
            .into_iter()
            .filter(|&end| end >= term_length)
            .map(|end| end + 2)
            .find(|&next| phrase_starts(&text[next..], content, entry, headword, terms));
        let body_end = next.map_or(text.len(), |n| n - 1);
        phrases.push(phrase(
            &text[..term_length],
            &text[term_length..body_end],
            kind,
        ));
        match next {
            Some(next) => start += next,
            None => break,
        }
    }
    phrases
}

fn phrase(term: &str, body: &str, kind: &str) -> Phrase {
    let mut body = body.trim();
    let mut pronunciation = None;
    if let Some(after) = body.strip_prefix("| ")
        && let Some(end) = after.find(" |")
    {
        pronunciation = Some(after[..end].trim().to_owned());
        body = after[end + 2..].trim_start();
    }
    if body.starts_with("(also")
        && let Some(close) = closing(body, 0)
    {
        body = body[close + 1..].trim_start();
    }
    let mut origin = None;
    if body.ends_with(']') {
        let depth = depths(body);
        if let Some(open) = (0..body.len())
            .rev()
            .find(|&i| body.as_bytes()[i] == b'[' && depth[i] == 0)
            && body[..open].trim_end().ends_with('.')
        {
            origin = Some(body[open + 1..body.len() - 1].trim().to_owned());
            body = body[..open].trim_end();
        }
    }
    Phrase {
        term: term.trim().to_owned(),
        pronunciation,
        parts: vec![group(kind, body, false)],
        origin,
    }
}

fn derivatives(content: &str) -> Vec<Derivative> {
    let mut found = Vec::new();
    let mut s = content.trim();
    while !s.is_empty() {
        let word_end = (1..s.len())
            .filter(|&i| s.is_char_boundary(i) && s.as_bytes()[i - 1] == b' ')
            .find(|&i| s[i..].starts_with("| ") || part_of_speech(&s[i..]).is_some())
            .map(|i| i - 1);
        let Some(word_end) = word_end else { break };
        let word = s[..word_end].trim();
        let mut rest = s[word_end..].trim_start();
        if let Some(after) = rest.strip_prefix("| ")
            && let Some(end) = after.find(" |")
        {
            rest = after[end + 2..].trim_start();
        }
        let Some(length) = part_of_speech(rest) else {
            break;
        };
        found.push(Derivative {
            word: word.to_owned(),
            part_of_speech: rest[..length].to_owned(),
        });
        rest = rest[length..].trim_start();
        if rest.starts_with('(')
            && let Some(close) = closing(rest, 0)
        {
            rest = rest[close + 1..].trim_start();
        }
        s = rest;
    }
    found
}
