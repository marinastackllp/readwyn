//! The parser of the flat text of a dictionary entry, as `DCSCopyTextDefinition` gives
//! it, into an [`Entry`].
//!
//! The flat text keeps the order of the entry but loses its markup:
//!
//! ```text
//! forlorn | fəˈlɔːn | adjective 1 pitifully sad and abandoned or lonely: forlorn figures
//! at bus stops. 2 (of an aim or endeavour) unlikely to succeed … PHRASES forlorn hope |
//! fəˈlɔːn həʊp | a persistent or desperate hope … DERIVATIVES forlornly | fəˈlɔːnli |
//! adverb … ORIGIN Old English forloren …
//! ```
//!
//! - The header is the headword, then the pronunciation between bars. The American
//!   dictionary repeats the headword in syllables ("forlorn for·lorn").
//! - A part of speech starts the body or follows the end of a sentence. Its forms
//!   ("(wads, wadding, wadded)") and grammar labels ("[with object]") follow it.
//! - Numbers start the senses, bullets start the sub-senses. A sense starts with its
//!   labels; a colon separates the definition from the examples, and a bar separates the
//!   examples.
//! - Upper-case words start the sections: PHRASES, PHRASAL VERBS, DERIVATIVES, ORIGIN.
//!
//! Nothing marks where the term of a phrase ends and its definition starts ("give the
//! game away inadvertently reveal something secret"). The parser asks the dictionary:
//! `terms` gives the length in bytes of the longest dictionary term at the start of a
//! text, as `DCSGetTermRangeInString` does.

use ryn_api::{Derivative, Entry, PartOfSpeech, Phrase, Sense};

/// Gives the length in bytes of the longest dictionary term at the start of a text.
pub type Terms<'a> = &'a dyn Fn(&str) -> Option<usize>;

/// The parts of speech, longest first, so "phrasal verb" wins over "verb".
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

/// The section headings, longest first.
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

/// Parses the flat text of an entry. It returns `None` if the text is empty.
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
            Section::Phrases => entry
                .phrases
                .extend(phrases(content, "", &entry.headword, terms)),
            Section::PhrasalVerbs => {
                entry
                    .phrases
                    // Not UI text: the words of the text of an English dictionary, data that the parser reads.
                    .extend(phrases(content, "phrasal verb", &entry.headword, terms))
            }
            Section::Derivatives => entry.derivatives.extend(derivatives(content)),
            // An origin inside the phrases, before another section, is the origin of the
            // last phrase ("shoot one's wad"). The last one is the entry's.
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

/// The headword of the flat text of an entry: the dictionary form of the term that was
/// looked up, for example "give" for "gave".
pub fn headword(text: &str, terms: Terms) -> Option<String> {
    let text = text.trim();
    let body = &text[..sections(text).first().map_or(text.len(), |s| s.0)];
    let (headword, _, _) = header(body, terms);
    (!headword.is_empty()).then_some(headword)
}

/// The entry of a phrase of `entry`, with `entry` as its parent: "give up" inside
/// "give".
pub fn phrase_entry(entry: &Entry, term: &str) -> Option<Entry> {
    let wanted = normalize(term);
    let phrase = entry
        .phrases
        .iter()
        .find(|p| normalize(&p.term) == wanted)?;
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

/// A term for comparison: lower case, straight apostrophes, single spaces.
pub fn normalize(term: &str) -> String {
    term.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace(['’', '‘'], "'")
}

/// The sections: where each heading starts, its kind, and its content.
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

/// The headword, the pronunciation, and the rest of the body.
fn header<'a>(body: &'a str, terms: Terms) -> (String, Option<String>, &'a str) {
    if let Some(first) = body.find(" | ") {
        let head = &body[..first];
        let after = &body[first + 3..];
        let plausible = head.split_whitespace().count() <= 8 && !head.contains([':', '•']);
        if plausible && let Some(second) = after.find(" |") {
            let pronunciation = after[..second].trim();
            let rest = &after[second + 2..];
            return (
                clean_headword(head),
                (!pronunciation.is_empty()).then(|| pronunciation.to_owned()),
                rest.trim_start(),
            );
        }
    }
    // No pronunciation ("Peter, St an Apostle; …"): the dictionary tells where the
    // headword ends.
    let length = term_length(body, terms).unwrap_or_else(|| first_word(body));
    (
        clean_headword(&body[..length]),
        None,
        body[length..].trim_start(),
    )
}

/// Drops a homograph number ("lead 1") and the headword in syllables ("for·lorn").
fn clean_headword(head: &str) -> String {
    let mut words: Vec<&str> = head
        .split_whitespace()
        .filter(|w| !w.chars().all(|c| c.is_ascii_digit()))
        .collect();
    let half = words.len() / 2;
    if words.len() >= 2
        && words.len().is_multiple_of(2)
        && words[half..]
            .iter()
            .zip(&words[..half])
            .all(|(syllables, word)| syllables.replace('·', "") == *word)
    {
        words.truncate(half);
    }
    words.join(" ").trim_end_matches(',').replace('·', "")
}

fn first_word(text: &str) -> usize {
    text.find(' ').unwrap_or(text.len())
}

/// The term length that `terms` gives, if it ends at a word boundary inside `text`.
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

/// The byte index of the bracket that closes the one at `open`.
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

/// The nesting depth in brackets and parentheses before each byte of `text`.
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

/// The byte indices of the full stops that end a sentence outside brackets: a full stop
/// followed by a space.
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
    // Labels can come before the first part of speech: "(also café) noun",
    // "informal noun".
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
    // A new part of speech follows the end of a sentence.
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

/// Whether the inside of a parenthesis after a part of speech lists its forms:
/// "(wads, wadding, wadded)", "(past gave | ɡeɪv |)", "(plural canopies)".
fn is_forms(inside: &str) -> bool {
    inside.contains(['|', ',', ';'])
        || !inside.trim().contains(' ')
        || ["plural", "past", "comparative", "superlative", "also "]
            .iter()
            .any(|w| inside.trim_start().starts_with(w))
}

/// One part of speech: its forms, its labels, and its senses. A real part of speech
/// (`grammar`) takes the grammar labels in brackets after it as its own label; a
/// phrase leaves them to its sense.
fn group(name: &str, text: &str, grammar: bool) -> PartOfSpeech {
    let mut s = text.trim();
    while grammar && s.starts_with('(') {
        match closing(s, 0) {
            Some(close) if is_forms(&s[1..close]) => s = s[close + 1..].trim_start(),
            _ => break,
        }
    }
    // The grammar labels in brackets after a part of speech are its own.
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
    // Other labels are its own only if numbered senses follow them.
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

/// Splits "1 … 2 … 3 …" into senses. A number counts only if it is the next number and
/// follows the end of a sentence or of a bracket.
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

/// A sense and its sub-senses, which bullets start.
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

/// One sense: its labels, its definition, and its first example.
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

/// An example without the grammar label before it ("[with object] : he gave …") and
/// without its last full stop.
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

/// The labels at the start of a sense, and the rest: grammar labels in brackets,
/// parentheses ("(of an aim or endeavour)"), registers ("informal", "mainly
/// historical"), varieties ("British English") and subjects ("Architecture").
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

/// "British English", "North American English", "Australian and New Zealand English".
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

/// A subject label: one capitalized word before a lower-case word or a parenthesis
/// ("Architecture a projection …", "Baseball (of a base runner) …").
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

/// Whether a phrase of the entry starts at the start of `text`: the dictionary knows a
/// term of two words or more there, and the term holds a word of the headword.
fn phrase_starts(text: &str, headword: &str, terms: Terms) -> bool {
    if !text.chars().next().is_some_and(char::is_lowercase) {
        return false;
    }
    let Some(length) = term_length(text, terms) else {
        return false;
    };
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
    // The dictionary may stop short of a word before the senses: "give onto
    // (give onto something) …".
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
    // A dash for a missing word belongs to the term: "give me —".
    if text[length..].starts_with(" —") {
        length += " —".len();
    }
    length
}

fn phrases(content: &str, kind: &str, headword: &str, terms: Terms) -> Vec<Phrase> {
    let mut phrases = Vec::new();
    let mut start = 0;
    while start < content.len() {
        let text = &content[start..];
        let term_length = phrase_term(text, terms);
        // The phrase ends where a sentence ends and the next phrase starts.
        let ends = sentence_ends(text);
        let next = ends
            .into_iter()
            .filter(|&end| end >= term_length)
            .map(|end| end + 2)
            .find(|&next| phrase_starts(&text[next..], headword, terms));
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
    // The origin of a phrase can follow it in brackets.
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

/// The derivatives: "forlornly | fəˈlɔːnli | adverb forlornness | fəˈlɔːnnəs | noun".
fn derivatives(content: &str) -> Vec<Derivative> {
    let mut found = Vec::new();
    let mut s = content.trim();
    while !s.is_empty() {
        // The word ends before its pronunciation or its part of speech.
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
