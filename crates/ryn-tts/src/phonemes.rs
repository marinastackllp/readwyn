use ryn_text::text;
use std::path::{Path, PathBuf};

use misaki_rs::fallback::FallbackError;
use misaki_rs::{Fallback, G2P, Language};
use piper_plus_g2p::Phonemizer as PlusPhonemizer;
use unicode_normalization::UnicodeNormalization;

use crate::TtsError;
use crate::espeak::Espeak;

pub enum Phonemizer {
    Misaki(Box<G2P>),
    Plus(Box<dyn PlusPhonemizer>, String),
    Espeak(Espeak),
    Text,
}

impl std::fmt::Debug for Phonemizer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Phonemizer::Misaki(_) => f.write_str("Phonemizer::Misaki"),
            Phonemizer::Plus(_, tag) => write!(f, "Phonemizer::Plus({tag})"),
            Phonemizer::Espeak(e) => write!(f, "Phonemizer::Espeak({e:?})"),
            Phonemizer::Text => f.write_str("Phonemizer::Text"),
        }
    }
}

fn region(tag: &str) -> String {
    tag.split(['-', '_'])
        .nth(1)
        .unwrap_or_default()
        .to_ascii_uppercase()
}

pub fn pronunciation_folder(pack: Option<&Path>) -> PathBuf {
    match pack {
        Some(pack) => pack.join("pronunciation"),
        None => ryn_knobs::TTS_PRONUNCIATION
            .var_os()
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../site/static/voices/pronunciation/1")
            }),
    }
}

pub fn plus(tag: &str, pronunciation: &Path) -> Result<Box<dyn PlusPhonemizer>, TtsError> {
    use piper_plus_g2p::{english, french, portuguese, spanish, swedish};
    Ok(match crate::catalog::primary(tag).as_str() {
        "en" => {
            let path = pronunciation.join("cmudict_data.json");
            let json = std::fs::read(&path)
                .map_err(|e| TtsError::Phonemes(format!("{}: {e}", path.display())))?;
            Box::new(
                english::EnglishPhonemizer::from_json_bytes(&json)
                    .map_err(|e| TtsError::Phonemes(e.to_string()))?,
            )
        }
        "es" => Box::new(spanish::SpanishPhonemizer::new()),
        "fr" => Box::new(french::FrenchPhonemizer::new()),
        "pt" if region(tag) == "PT" => Box::new(portuguese::EuropeanPortuguesePhonemizer::new()),
        "pt" => Box::new(portuguese::PortuguesePhonemizer::new()),
        "sv" => Box::new(swedish::SwedishPhonemizer::new()),
        // Not UI text: an error for developers: each voice of the catalog has a phonemizer.
        other => return Err(TtsError::Phonemes(format!("no phonemizer for “{other}”"))),
    })
}

pub fn for_kokoro(tag: &str) -> Result<Phonemizer, TtsError> {
    for_kokoro_in(tag, None)
}

pub fn for_kokoro_in(tag: &str, pack: Option<&Path>) -> Result<Phonemizer, TtsError> {
    if crate::catalog::primary(tag) == "en" {
        let british = region(tag) == "GB";
        let language = if british {
            Language::EnglishGB
        } else {
            Language::EnglishUS
        };
        let folder = pronunciation_folder(pack);
        let fallback = WordFallback {
            espeak: Espeak::new(if british { "en-gb" } else { "en-us" }, pack),
            rules: plus("en", &folder)?,
            british,
        };
        let g2p = G2P::with_fallback(language, &folder, Some(Box::new(fallback)))
            .map_err(TtsError::Phonemes)?;
        return Ok(Phonemizer::Misaki(Box::new(g2p)));
    }
    if let Some(espeak) = crate::espeak::kokoro_voice(tag).and_then(|v| Espeak::new(v, pack)) {
        return Ok(Phonemizer::Espeak(espeak));
    }
    Ok(Phonemizer::Plus(
        plus(tag, &pronunciation_folder(pack))?,
        tag.to_owned(),
    ))
}

pub fn for_piper(tag: &str, espeak_voice: Option<&str>) -> Result<Phonemizer, TtsError> {
    for_piper_model(tag, espeak_voice, None, None)
}

pub fn for_piper_model(
    tag: &str,
    espeak_voice: Option<&str>,
    phoneme_type: Option<&str>,
    pack: Option<&Path>,
) -> Result<Phonemizer, TtsError> {
    if phoneme_type == Some("text") {
        return Ok(Phonemizer::Text);
    }
    if phoneme_type == Some("pinyin") {
        return Espeak::pinyin(espeak_voice.unwrap_or("cmn"), pack)
            .map(Phonemizer::Espeak)
            .ok_or_else(|| TtsError::Phonemes(text!("tts-espeak-missing").to_owned()));
    }
    if let Some(espeak) = espeak_voice.and_then(|v| Espeak::new(v, pack)) {
        return Ok(Phonemizer::Espeak(espeak));
    }
    Ok(Phonemizer::Plus(
        plus(tag, &pronunciation_folder(pack))?,
        tag.to_owned(),
    ))
}

impl Phonemizer {
    pub fn phonemes(&self, text: &str) -> Result<String, TtsError> {
        let text = self.input(text);
        match self {
            Phonemizer::Misaki(g2p) => g2p
                .g2p(&text)
                .map(|(phonemes, _)| phonemes.replace(&g2p.unk, ""))
                .map_err(|e| TtsError::Phonemes(format!("{e:?}"))),
            Phonemizer::Plus(p, _) => p
                .phonemize_with_prosody(&text)
                .map(|(tokens, _)| ipa(&tokens))
                .map_err(|e| TtsError::Phonemes(e.to_string())),
            Phonemizer::Espeak(espeak) => espeak.phonemes(&text),
            Phonemizer::Text => Ok(text.to_lowercase()),
        }
    }

    /// `piper-plus-g2p` reads no digits. espeak-ng reads the numbers itself, but not all in Chinese.
    pub fn input(&self, text: &str) -> String {
        let text = match self {
            // Before `normalize`, which takes the colon out of "3:15".
            Phonemizer::Espeak(espeak) if espeak.is_pinyin() => {
                normalize(&crate::pinyin::numbers(text))
            }
            _ => normalize(text),
        };
        match self {
            Phonemizer::Plus(_, tag) => crate::numbers::spell(&text, tag),
            Phonemizer::Misaki(_) => straight_apostrophes(&text),
            Phonemizer::Espeak(_) | Phonemizer::Text => text,
        }
    }
}

/// "ã" becomes "a" and the combining tilde: the symbols of Piper and Kokoro have the tilde apart.
pub fn ipa(tokens: &[String]) -> String {
    let mut out = String::new();
    for token in tokens {
        for c in token.chars() {
            match piper_plus_g2p::token_map::pua_to_token(c) {
                Some("rr") => out.push('r'),
                Some("y_vowel") => out.push('y'),
                Some(t) => out.push_str(t),
                None => match nasal(c) {
                    Some(vowel) => {
                        out.push(vowel);
                        out.push('\u{303}');
                    }
                    None => out.push(c),
                },
            }
        }
    }
    out
}

fn nasal(c: char) -> Option<char> {
    Some(match c {
        'ã' => 'a',
        'ẽ' => 'e',
        'ĩ' => 'i',
        'õ' => 'o',
        'ũ' => 'u',
        'ỹ' => 'y',
        _ => return None,
    })
}

pub fn book_text(text: &str, tag: &str) -> String {
    let text: &str = &text.nfc().collect::<String>();
    let lang = crate::catalog::primary(tag);
    // The words of one language first: "D. Alonso" is "don Alonso" before "D" can be a numeral.
    let text = match lang.as_str() {
        "en" => english(text),
        "es" => spanish(text),
        "nl" => dutch(text),
        "it" => italian(text),
        "fr" => french(text),
        // Finnish ordinals come after the Roman numerals: "III." is "3.", then "kolmas".
        "fi" => text.to_owned(),
        "ru" => russian(text),
        "de" => german(text),
        "pt" => portuguese(text),
        "cs" => czech(text),
        "zh" => chinese(text),
        _ => text.to_owned(),
    };
    let text = crate::numbers::roman_numerals(&bold_marks(&text), tag);
    let text = match lang.as_str() {
        "ru" => russian_words(&text),
        "fi" => crate::numbers::finnish_ordinals(&text),
        "de" => crate::numbers::german_dates(&text),
        _ => text,
    };
    let text = crate::numbers::years(&text, tag);
    signs(&capitals(&text, &lang), &lang)
}

/// espeak-ng reads the marks of bold of a plain text ("=Российская Федерация=") as "equals". The
/// "=" of "2 = 2", "a=b", and "f(x)=-1" stays.
fn bold_marks(text: &str) -> String {
    if !text.contains('=') {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let word = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric());
    let edge = |c: Option<&char>| c.is_none_or(|c| c.is_whitespace() || c.is_ascii_punctuation());
    let starts = |before: &[char]| {
        before
            .last()
            .is_none_or(|c| c.is_whitespace() || "([{«“„".contains(*c))
            || before.ends_with(&['-', '-'])
    };
    let ends = |after: &[char]| {
        after.first().is_none_or(|c| {
            c.is_whitespace() || (".,;:!?)]}\"'»”_".contains(*c) && !word(after.get(1)))
        })
    };
    let mut out = String::with_capacity(text.len());
    let mut open = false;
    for (i, &c) in chars.iter().enumerate() {
        let (before, after) = (&chars[..i], &chars[i + 1..]);
        if c == '=' {
            let opens = word(after.first())
                && match before {
                    [rest @ .., '"' | '\'' | '_'] => starts(rest),
                    _ => starts(before),
                };
            // The opening mark can be in the sentence before, which `text` does not have.
            let closes = before.last().is_some_and(|c| {
                (c.is_alphanumeric() || ".!?…»)".contains(*c))
                    && (ends(after)
                        || after.starts_with(&['-', '-'])
                        || ((open || ".?…»".contains(*c)) && edge(after.first())))
            });
            if opens || closes {
                open = opens;
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// Mends two faults of espeak-ng 1.52:
/// - It drops the soft "н" and "л": "день" is "dʲˈen" and not "dʲˈenʲ". It marks the softness with
///   the phoneme `;` and drops it before a consonant and at the end of a word.
/// - Because of that, the Piper voices learned "ɭ" before a consonant for both "л" and "ль", and
///   "холмов" is heard as "хормов". So a hard "л" before a consonant is "l".
///
/// A hard "л" at the end of a word stays "ɭ": with "l", `standard-dmitri` adds a vowel ("прошептал"
/// heard as "прошептала").
///
/// espeak-ng reads digits, Latin letters, and capitals as more words. So the words go in pairs only
/// before the first of these and after the last.
pub fn russian_ipa(clause: &str, ipa: &str) -> String {
    let words: Vec<Vec<char>> = clause
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .chars()
                .flat_map(char::to_lowercase)
                .collect::<Vec<char>>()
        })
        .filter(|w| !w.is_empty())
        .collect();
    let breaks = |w: &str| {
        let letters = w.trim_matches(|c: char| !c.is_alphanumeric());
        letters
            .chars()
            .any(|c| c.is_ascii_alphanumeric() || c.is_numeric())
            || (letters.chars().count() >= 2 && letters.chars().all(char::is_uppercase))
    };
    let originals: Vec<&str> = clause
        .split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .collect();
    let mut sounds: Vec<String> = ipa.split(' ').map(str::to_owned).collect();
    let first = originals.iter().position(|w| breaks(w));
    let last = originals.iter().rposition(|w| breaks(w));
    let pairs: Vec<(usize, usize)> = match (first, last) {
        (None, _) | (_, None) if words.len() == sounds.len() => {
            (0..words.len()).map(|k| (k, k)).collect()
        }
        (Some(first), Some(last)) if sounds.len() >= first + words.len() - last => {
            let tail = words.len() - last - 1;
            (0..first)
                .map(|k| (k, k))
                .chain((0..tail).map(|t| (last + 1 + t, sounds.len() - tail + t)))
                .collect()
        }
        _ => Vec::new(),
    };
    for &(w, s) in &pairs {
        sounds[s] = soft_word(&words[w], &sounds[s]);
    }
    hard_l(&sounds.join(" "))
}

fn hard_l(ipa: &str) -> String {
    let chars: Vec<char> = ipa.chars().collect();
    let vowel = |c: char| "aɑeɛiɪoɔuʊyɨʌəɐɵʉæ".contains(c);
    let consonant = |c: char| c.is_alphabetic() && !vowel(c) && !"ʲˈˌː^".contains(c);
    (0..chars.len())
        .map(|i| {
            if chars[i] == 'ɭ' && chars.get(i + 1).is_some_and(|&n| consonant(n)) {
                'l'
            } else {
                chars[i]
            }
        })
        .collect()
}

fn soft_word(word: &[char], sound: &str) -> String {
    let soft = |i: usize| {
        word.get(i + 1) == Some(&'ь')
            && word
                .get(i + 2)
                .is_none_or(|c| !c.is_alphabetic() || !"аеёиоуыэюяъь".contains(*c))
    };
    let mut out: Vec<char> = sound.chars().collect();
    for (letter, symbol) in [('н', 'n'), ('л', 'ɭ')] {
        let letters: Vec<usize> = (0..word.len()).filter(|&i| word[i] == letter).collect();
        let symbols: Vec<usize> = (0..out.len()).filter(|&i| out[i] == symbol).collect();
        if letters.len() != symbols.len() {
            continue;
        }
        // From the end: an inserted "ʲ" moves the places after it.
        for (&i, &at) in letters.iter().zip(&symbols).rev() {
            if soft(i) && out.get(at + 1) != Some(&'ʲ') {
                out.insert(at + 1, 'ʲ');
            }
        }
    }
    out.into_iter().collect()
}

/// The numerals of two letters or more that [`crate::numbers::roman_numerals`] left ("XVI-XVII",
/// also with a Cyrillic "Х" or "І"): espeak-ng reads them with English letters.
/// espeak-ng reads "руб." and "коп." as syllables. They take the form of a number directly before
/// them ("1 рубль", "22 копейки", "по 1 рублю"), else the form after 5 ("рублей").
/// espeak-ng reads the mark of a note with its word ("географіи2").
fn russian_words(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut last_number: Option<u64> = None;
    let mut after_po = false;
    let starts_word = |i: usize| i == 0 || !chars[i - 1].is_alphanumeric();
    let rest = |i: usize, s: &str| {
        let r: String = chars[i..].iter().take(s.chars().count()).collect();
        r == s
    };
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() && starts_word(i) {
            let start = i;
            while chars.get(i).is_some_and(char::is_ascii_digit) {
                i += 1;
            }
            let digits: String = chars[start..i].iter().collect();
            last_number = digits.parse().ok();
            let before = out.trim_end_matches(' ');
            // Not UI text: the Russian preposition "по", which takes the dative.
            let po = ["по", "По"];
            after_po = out.ends_with(' ')
                && po.iter().any(|p| before.ends_with(p))
                && before
                    .chars()
                    .rev()
                    .nth(2)
                    .is_none_or(|c| !c.is_alphanumeric());
            out.push_str(&digits);
            if rest(i, "руб.") || rest(i, "коп.") {
                out.push(' ');
            }
            continue;
        }
        let glued = i > 0 && chars[i - 1].is_ascii_digit() && (rest(i, "руб.") || rest(i, "коп."));
        if !(c.is_alphabetic() && (starts_word(i) || glued)) {
            out.push(c);
            i += 1;
            continue;
        }
        let start = i;
        while chars.get(i).is_some_and(|c| c.is_alphabetic()) {
            i += 1;
        }
        let word: String = chars[start..i].iter().collect();
        // Not UI text: Russian words that the voice speaks for abbreviations.
        let money = match word.as_str() {
            "руб" => Some((["рубль", "рубля", "рублей"], "рублю")),
            "коп" => Some((["копейка", "копейки", "копеек"], "копейке")),
            _ => None,
        };
        if money.is_none() {
            last_number = None;
            after_po = false;
        }
        if let Some((forms, dative)) = money
            && chars.get(i) == Some(&'.')
        {
            let form = russian_form(last_number.unwrap_or(5));
            out.push_str(if form == 0 && after_po {
                dative
            } else {
                forms[form]
            });
            if (chars.get(i + 1) == Some(&' ')
                && chars.get(i + 2).is_some_and(|c| !c.is_uppercase()))
                || chars
                    .get(i + 1)
                    .is_some_and(|c| matches!(c, ',' | ';' | ':'))
            {
                i += 1;
            }
            continue;
        }
        if word == "т" && (rest(i, ".е.") || rest(i, ". е.")) {
            // Not UI text: the words of the Russian abbreviation "т.е.".
            out.push_str("то есть");
            i += if rest(i, ".е.") { 3 } else { 4 };
            continue;
        }
        if word == "др" && chars.get(i) == Some(&'.') && out.ends_with("и ") {
            // Not UI text: the word of the Russian abbreviation "и др.".
            out.push_str("другие");
            continue;
        }
        let latin: String = word
            .chars()
            .map(|c| match c {
                'Х' => 'X',
                'І' => 'I',
                c => c,
            })
            .collect();
        let has_latin = word.chars().any(|c| "IVXLCDM".contains(c));
        if has_latin
            && latin.chars().count() >= 2
            && let Some(value) = ryn_parse::roman::roman(&latin)
            // "CD", "XL", and "DVI" are abbreviations; "LXX" and "MCMXVII" are not.
            && (value < 40 || latin.len() > 3 || (latin.len() == 3 && value < 100))
        {
            out.push_str(&value.to_string());
            continue;
        }
        out.push_str(&word);
        let latin_word = word.chars().all(|c| c.is_ascii_alphabetic());
        if word.chars().last().is_some_and(char::is_lowercase) && !latin_word {
            let mut end = i;
            while chars.get(end).is_some_and(char::is_ascii_digit) {
                end += 1;
            }
            // Not UI text: the Russian units that have a square or a cube.
            let unit = ["м", "км", "дм", "см", "мм", "с", "сек"].contains(&word.as_str())
                && matches!(chars[i..end], ['2' | '3']);
            if (1..=2).contains(&(end - i))
                && !unit
                && chars.get(end).is_none_or(|c| !c.is_alphanumeric())
            {
                i = end;
            }
        }
    }
    out
}

fn russian_form(n: u64) -> usize {
    match (n % 10, n % 100) {
        (_, 11..=14) => 2,
        (1, _) => 0,
        (2..=4, _) => 1,
        _ => 2,
    }
}

fn and_word(lang: &str) -> Option<&'static str> {
    // Not UI text: the word that the voice speaks for "&" in the language of the book.
    Some(match lang {
        "en" => "and",
        "de" => "und",
        "nl" => "en",
        "fr" => "et",
        "es" => "y",
        "pt" | "it" => "e",
        "sv" => "och",
        "fi" => "ja",
        "ru" | "uk" => "и",
        "cs" => "a",
        "pl" => "i",
        _ => return None,
    })
}

fn number_word(lang: &str) -> Option<&'static str> {
    // Not UI text: the word that the voice speaks for "N°" in the language of the book.
    Some(match lang {
        "en" => "number",
        "de" => "Nummer",
        "nl" => "nummer",
        "fr" => "numéro",
        "es" | "pt" => "número",
        "it" => "numero",
        "sv" => "nummer",
        "fi" => "numero",
        "ru" | "uk" => "номер",
        "cs" => "číslo",
        "pl" => "numer",
        _ => return None,
    })
}

/// The voice skips wide digits and misreads wide letters ("９月", "Ｎ市"). Some books mark their notes
/// with a kana or "々" ("ヾN指南京"), and espeak-ng reads "々" as "3005".
fn chinese(text: &str) -> String {
    text.chars()
        .filter(|&c| !matches!(c as u32, 0x3005 | 0x3041..=0x30FF))
        .map(|c| match c as u32 {
            0xFF10..=0xFF19 | 0xFF21..=0xFF3A | 0xFF41..=0xFF5A => {
                char::from_u32(c as u32 - 0xFEE0).unwrap_or(c)
            }
            _ => c,
        })
        .collect()
}

/// Writes the abbreviations of the notes of a translator, and "stol.", as words: espeak-ng reads
/// "př." as "pš".
fn czech(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let words = word_ranges(&chars);
    let stop = |k: usize| chars.get(words[k].end) == Some(&'.');
    let word = |k: usize| chars[words[k].clone()].iter().collect::<String>();
    let mut changes: Vec<(usize, &str, usize)> = Vec::new();
    let mut k = 0;
    while k < words.len() {
        let w = word(k);
        // Not UI text: the words that the voice speaks for abbreviations of Czech.
        let change = match w.as_str() {
            "Pozn" | "pozn"
                if stop(k)
                    && words
                        .get(k + 1)
                        .is_some_and(|n| n.start == words[k].end + 2)
                    && word(k + 1) == "př"
                    && stop(k + 1) =>
            {
                let with = if w == "Pozn" {
                    "Poznámka"
                } else {
                    "poznámka"
                };
                changes.push((k, with, 1));
                changes.push((k + 1, "překladatele", 0));
                k += 2;
                continue;
            }
            "Přel" | "přel" if stop(k) => Some(("překladatel", 1)),
            "stol" if stop(k) => Some(("století", 1)),
            _ => None,
        };
        if let Some((with, extra)) = change {
            changes.push((k, with, extra));
        }
        k += 1;
    }
    replace(&chars, &words, &changes)
}

/// espeak-ng reads "&" in English, "N°" as a degree, and each "*" as "asterisk".
fn signs(text: &str, lang: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 8);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let space_before = i == 0 || chars[i - 1].is_whitespace();
        if c == '&'
            && lang == "en"
            && chars.get(i + 1) == Some(&'c')
            && chars.get(i + 2) == Some(&'.')
        {
            // Not UI text: the words that the voice speaks for "&c." in English.
            out.push_str("et cetera.");
            i += 3;
            continue;
        }
        if c == '&'
            && space_before
            && chars.get(i + 1).is_some_and(|c| c.is_whitespace())
            && let Some(word) = and_word(lang)
        {
            out.push_str(word);
            i += 1;
            continue;
        }
        if c == '*' {
            let mut j = i + 1;
            loop {
                if chars.get(j) == Some(&'*') {
                    j += 1;
                } else if chars.get(j) == Some(&' ') && chars.get(j + 1) == Some(&'*') {
                    j += 2;
                } else {
                    break;
                }
            }
            let word_before = i > 0 && chars[i - 1].is_alphanumeric();
            let word_after = chars.get(j).is_some_and(|c| c.is_alphanumeric());
            if !(word_before && word_after) {
                if chars.get(j) == Some(&')')
                    && (i == 0 || chars[i - 1].is_whitespace() || word_before)
                {
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        if matches!(c, 'N' | 'n')
            && space_before
            && matches!(chars.get(i + 1), Some('°' | 'º'))
            && let Some(word) = number_word(lang)
        {
            let mut j = i + 2 + usize::from(chars.get(i + 2) == Some(&'.'));
            while chars.get(j) == Some(&' ') {
                j += 1;
            }
            if chars.get(j).is_some_and(char::is_ascii_digit) {
                out.push_str(word);
                out.push(' ');
                i = j;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

fn word_ranges(chars: &[char]) -> Vec<std::ops::Range<usize>> {
    let mut words = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_alphabetic() {
            let start = i;
            while chars.get(i).is_some_and(|c| c.is_alphabetic()) {
                i += 1;
            }
            words.push(start..i);
        } else {
            i += 1;
        }
    }
    words
}

/// `changes` is in the order of the text. Each one is the index of a word, its new text, and the
/// number of characters after the word that go too.
fn replace(
    chars: &[char],
    words: &[std::ops::Range<usize>],
    changes: &[(usize, &str, usize)],
) -> String {
    let mut out = String::with_capacity(chars.len() + 8);
    let mut copied = 0;
    for &(k, with, extra) in changes {
        out.extend(&chars[copied..words[k].start]);
        out.push_str(with);
        copied = words[k].end + extra;
    }
    out.extend(&chars[copied..]);
    out
}

/// "St." before a name is "Saint". After a name or a number it is "Street" ("Baker St.", "42nd
/// St."), which espeak-ng reads as "saint". Between two names ("Augustine St. Clare") it stays.
/// misaki drops "œ" and "æ".
fn english(text: &str) -> String {
    // Not UI text: English words that start a sentence and are no name of a saint.
    const STARTERS: [&str; 48] = [
        "A", "After", "All", "An", "And", "As", "At", "But", "By", "For", "From", "He", "Her",
        "His", "How", "I", "If", "In", "It", "Its", "My", "No", "Now", "On", "Our", "She", "So",
        "That", "The", "Their", "Then", "There", "These", "They", "This", "Those", "To", "We",
        "What", "When", "Where", "While", "Who", "Why", "With", "Yes", "You", "Your",
    ];
    let chars = english_ligatures(text);
    let words = word_ranges(&chars);
    let mut changes = Vec::new();
    for (k, word) in words.iter().enumerate() {
        if chars[word.clone()] != ['S', 't'] {
            continue;
        }
        let before = k
            .checked_sub(1)
            .map(|j| words[j].start)
            .filter(|_| chars[words[k - 1].end..word.start] == [' ']);
        let after_name = before.is_some_and(|b| chars[b].is_uppercase());
        let after_number = before.is_some_and(|b| b > 0 && chars[b - 1].is_ascii_digit());
        let dot = chars.get(word.end) == Some(&'.');
        let rest = &chars[word.end + usize::from(dot)..];
        let next = match rest {
            [c, next @ ..] if c.is_whitespace() => next,
            _ => rest,
        };
        let capital = next.first().is_some_and(|c| c.is_uppercase());
        let next_word: String = next.iter().take_while(|c| c.is_alphabetic()).collect();
        let sentence = dot && STARTERS.contains(&next_word.as_str());
        let glued = rest
            .first()
            .is_some_and(|c| c.is_alphanumeric() || *c == '-');
        if (after_name || after_number) && !glued && (!capital || sentence) {
            let ends_sentence = sentence
                || next
                    .first()
                    .is_none_or(|c| matches!(c, '"' | '\'' | '”' | '’' | '“' | '‘'));
            // Not UI text: the word that the voice speaks for an abbreviation of English.
            changes.push((k, "Street", usize::from(dot && !ends_sentence)));
        } else if dot && rest.first() == Some(&' ') && capital && !after_name {
            // Not UI text: the word that the voice speaks for an abbreviation of English.
            changes.push((k, "Saint", 1));
        }
    }
    replace(&chars, &words, &changes)
}

fn english_ligatures(text: &str) -> Vec<char> {
    let source: Vec<char> = text.chars().collect();
    let capital = |i: Option<usize>| {
        i.and_then(|i| source.get(i))
            .is_some_and(|c| c.is_uppercase())
    };
    let mut out = Vec::with_capacity(source.len());
    for (i, &c) in source.iter().enumerate() {
        let first = match c {
            'æ' => 'a',
            'œ' => 'o',
            'Æ' => 'A',
            'Œ' => 'O',
            _ => {
                out.push(c);
                continue;
            }
        };
        let in_capitals = c.is_uppercase() && (capital(i.checked_sub(1)) || capital(Some(i + 1)));
        out.extend([first, if in_capitals { 'E' } else { 'e' }]);
    }
    out
}

fn is_after_initial(chars: &[char], words: &[std::ops::Range<usize>], k: usize) -> bool {
    let Some(j) = k.checked_sub(1) else {
        return false;
    };
    let gap = &chars[words[j].end..words[k].start];
    if !matches!(chars[words[j].clone()], [c] if c.is_uppercase())
        || !matches!(gap, ['.'] | ['.', ' ' | '-'])
    {
        return false;
    }
    // The numeral of "Charles X. M. de Villèle" ends its sentence.
    let numeral = matches!(chars[words[j].start], 'I' | 'V' | 'X')
        && j.checked_sub(1).is_some_and(|name| {
            let word = &chars[words[name].clone()];
            word.len() >= 2
                && word[0].is_uppercase()
                && chars[words[name].end..words[j].start] == [' ']
        });
    !numeral
}

fn is_name_initial(chars: &[char], words: &[std::ops::Range<usize>], k: usize) -> bool {
    // After any other word, "S." or "D." can be a title: "el Virrey D. Francisco".
    // Not UI text: given names of English.
    const GIVEN: &[&str] = &[
        "Arthur", "Benjamin", "Charles", "Daniel", "David", "Dwight", "Edward", "Frank",
        "Franklin", "George", "Harry", "Henry", "Hunter", "James", "John", "Joseph", "Mary",
        "Michael", "Pearl", "Peter", "Philip", "Richard", "Robert", "Samuel", "Theodore", "Thomas",
        "Ulysses", "Walter", "William",
    ];
    let before_initial = words.get(k + 1).is_some_and(|next| {
        next.len() == 1
            && chars[next.start].is_uppercase()
            && chars.get(next.end) == Some(&'.')
            && chars[words[k].end..next.start] == ['.', ' ']
    });
    let after_given_name = k.checked_sub(1).is_some_and(|j| {
        chars[words[j].end..words[k].start] == [' ']
            && GIVEN
                .iter()
                .any(|name| name.chars().eq(chars[words[j].clone()].iter().copied()))
    });
    is_after_initial(chars, words, k) || before_initial || after_given_name
}

fn ends_sentence(
    chars: &[char],
    words: &[std::ops::Range<usize>],
    k: usize,
    first_words: &[&str],
) -> bool {
    let word = |at: usize| -> String {
        chars[words[at].clone()]
            .iter()
            .collect::<String>()
            .to_lowercase()
    };
    let before = k.checked_sub(1).is_some_and(|j| {
        chars[words[j].end..words[k].start] == [' ']
            && matches!(word(j).as_str(), "vitamina" | "vitaminas" | "letra")
    });
    before || (k + 1 < words.len() && first_words.contains(&word(k + 1).as_str()))
}

/// espeak-ng reads "MM." as millimetres and "M." in capitals as the letter.
fn french(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let words = word_ranges(&chars);
    let mut changes = Vec::new();
    for (k, word) in words.iter().enumerate() {
        let before_word = |skip: usize| {
            chars.get(word.end + skip) == Some(&' ')
                && chars
                    .get(word.end + skip + 1)
                    .is_some_and(|c| c.is_alphabetic())
        };
        let dot = chars.get(word.end) == Some(&'.');
        // Not UI text: the words that the voice speaks for abbreviations of French.
        let spoken = match &chars[word.clone()] {
            ['M'] if dot && before_word(1) && !is_after_initial(&chars, &words, k) => {
                Some(("monsieur", 1))
            }
            ['M', 'M'] if dot && before_word(1) => Some(("messieurs", 1)),
            ['M', 'm', 'e'] if before_word(0) => Some(("madame", 0)),
            ['M', 'l', 'l', 'e'] if before_word(0) => Some(("mademoiselle", 0)),
            _ => None,
        };
        if let Some((with, extra)) = spoken {
            changes.push((k, with, extra));
        }
    }
    replace(&chars, &words, &changes)
}

/// espeak-ng reads the abbreviations before a name ("S. Vicente", "D. Maria") as letters, the old
/// "tiral-os" as "tiraw os", and the old "elle" as "ellie".
fn portuguese(text: &str) -> String {
    // Not UI text: the old spellings of Portuguese pronouns and their spelling of today.
    const PRONOUNS: &[(&str, &str)] = &[
        ("elle", "ele"),
        ("ella", "ela"),
        ("elles", "eles"),
        ("ellas", "elas"),
        ("delle", "dele"),
        ("della", "dela"),
        ("delles", "deles"),
        ("dellas", "delas"),
        ("nelle", "nele"),
        ("nella", "nela"),
        ("nelles", "neles"),
        ("nellas", "nelas"),
        ("aquelle", "aquele"),
        ("aquella", "aquela"),
        ("aquelles", "aqueles"),
        ("aquellas", "aquelas"),
        ("naquelle", "naquele"),
        ("naquella", "naquela"),
        ("daquelle", "daquele"),
        ("daquella", "daquela"),
        ("naquelles", "naqueles"),
        ("naquellas", "naquelas"),
        ("daquelles", "daqueles"),
        ("daquellas", "daquelas"),
    ];
    // Not UI text: frequent first words of a sentence of Portuguese.
    const FIRST_WORDS: &[&str] = &[
        "o", "a", "os", "as", "um", "uma", "em", "é", "no", "na", "nos", "nas", "ao", "se", "não",
        "por", "para", "mas", "com", "ele", "ela", "este", "esta", "isso", "quando", "também",
    ];
    let chars: Vec<char> = text.chars().collect();
    let words = word_ranges(&chars);
    let mut changed: Vec<(usize, String, usize)> = Vec::new();
    let after = |end: usize, s: &str| {
        let rest: String = chars[end..].iter().take(s.chars().count()).collect();
        rest == s
    };
    let name_at = |at: usize| chars.get(at).is_some_and(|c| c.is_uppercase());
    let name = |at: usize| -> String {
        chars[at..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .collect()
    };
    let feminine = |k: usize| {
        k.checked_sub(1).is_some_and(|j| {
            let article: String = chars[words[j].clone()]
                .iter()
                .collect::<String>()
                .to_lowercase();
            chars[words[j].end..words[k].start]
                .iter()
                .all(|c| *c == ' ')
                && matches!(article.as_str(), "a" | "da" | "na" | "à" | "á" | "pela")
        })
    };
    for (k, word) in words.iter().enumerate() {
        let letters: String = chars[word.clone()].iter().collect();
        let lower = letters.to_lowercase();
        let letter = matches!(letters.as_str(), "S" | "D")
            && (is_name_initial(&chars, &words, k)
                || ends_sentence(&chars, &words, k, FIRST_WORDS));
        // Not UI text: the words that the voice speaks for the abbreviations.
        let abbreviation = match (letters.as_str(), lower.as_str()) {
            _ if letter => None,
            // "São" takes no feminine article: "a S. Joanneira" is "a Senhora Joanneira". The "a" of
            // "vou a S. Paulo" is a preposition.
            ("S", _)
                if after(word.end, ". ")
                    && name_at(word.end + 2)
                    && feminine(k)
                    && female_name(&name(word.end + 2)) =>
            {
                Some(("Senhora", 1))
            }
            ("S", _) if after(word.end, ". ") && name_at(word.end + 2) => Some(("São", 1)),
            ("D", _) if after(word.end, ". ") && name_at(word.end + 2) => {
                let female = female_name(&name(word.end + 2));
                Some((if female { "Dona" } else { "Dom" }, 1))
            }
            (_, "sr" | "snr") if after(word.end, ".a ") || after(word.end, ".ª ") => {
                Some(("senhora", 2))
            }
            (_, "sra" | "snra") if after(word.end, ". ") => Some(("senhora", 1)),
            (_, "sr" | "snr") if after(word.end, ". ") => Some(("senhor", 1)),
            (_, "sr" | "snr") if after(word.end, ".") => Some(("senhor", 0)),
            _ => None,
        };
        if let Some((with, extra)) = abbreviation {
            changed.push((k, with.to_owned(), extra));
            continue;
        }
        if let Some((_, new)) = PRONOUNS.iter().find(|(old, _)| *old == lower) {
            let mut new = new.to_string();
            if letters.starts_with(char::is_uppercase) {
                new = new[..1].to_uppercase() + &new[1..];
            }
            changed.push((k, new, 0));
            continue;
        }
        let n = letters.chars().count();
        if n >= 3
            && letters.ends_with('l')
            && chars.get(word.end) == Some(&'-')
            && let Some(next) = words.get(k + 1)
            && next.start == word.end + 1
            && matches!(
                chars[next.clone()].iter().collect::<String>().as_str(),
                "o" | "a" | "os" | "as"
            )
        {
            let stem: String = letters.chars().take(n - 2).collect();
            let vowel = match letters.chars().nth(n - 2) {
                Some('a') => Some('á'),
                Some('e') => Some('ê'),
                Some('i') => Some('i'),
                Some('o') => Some('ô'),
                _ => None,
            };
            if let Some(vowel) = vowel {
                let pronoun: String = chars[next.clone()].iter().collect();
                changed.push((k, format!("{stem}{vowel}-l{pronoun}"), 1 + pronoun.len()));
            }
        }
    }
    let changes: Vec<(usize, &str, usize)> = changed
        .iter()
        .map(|(k, new, extra)| (*k, new.as_str(), *extra))
        .collect();
    replace(&chars, &words, &changes)
}

/// The spelling before 1996 has "ß" for "ss" after a short vowel: the voices read "daß" as "da es"
/// and "gewiß" as "gewesen". "ß" after a long vowel or a diphthong ("groß", "weiß") and before a
/// vowel ("Muße") stays.
fn german(text: &str) -> String {
    // Not UI text: the syllables with a short vowel before "ß", in old German words.
    const SHORT: &[&str] = &[
        "da", "la", "lä", "fa", "pa", "ba", "bla", "na", "nä", "ha", "hä", "e", "me", "pre", "ze",
        "i", "bi", "ri", "wi", "mi", "gi", "ni", "schi", "go", "no", "ro", "schlo", "spro", "mu",
        "wu", "nu", "ku", "kü", "gu", "schu", "schlu", "flu", "dru", "mü", "wü",
    ];
    // Not UI text: the German prefixes that end in a consonant.
    const PREFIXES: &[&str] = &[
        "ver", "zer", "er", "ent", "emp", "an", "ab", "auf", "aus", "un", "ein", "vor", "über",
        "um", "mit", "nach", "durch",
    ];
    const VOWELS: &str = "aeiouäöüyAEIOUÄÖÜY";
    if !text.contains('ß') {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        if c != 'ß' {
            out.push(c);
            continue;
        }
        let next_is_vowel = chars.get(i + 1).is_some_and(|n| VOWELS.contains(*n));
        let vowel = i.checked_sub(1).filter(|&v| VOWELS.contains(chars[v]));
        let single = vowel.is_some_and(|v| v == 0 || !VOWELS.contains(chars[v - 1]));
        let short = single && !next_is_vowel && {
            let v = vowel.unwrap_or(0);
            let mut start = v;
            while start > 0
                && chars[start - 1].is_alphabetic()
                && !VOWELS.contains(chars[start - 1])
            {
                start -= 1;
            }
            let syllable: String = chars[start..=v].iter().collect::<String>().to_lowercase();
            // A prefix joins its consonant to the syllable: "verläßt" has the syllable "lä", not
            // "rlä".
            let mut word = start;
            while word > 0 && chars[word - 1].is_alphabetic() {
                word -= 1;
            }
            let head: String = chars[word..v].iter().collect::<String>().to_lowercase();
            let after_prefix = PREFIXES.iter().find_map(|p| {
                let end = word + p.chars().count();
                (head.starts_with(p) && end > start && end <= v)
                    .then(|| chars[end..=v].iter().collect::<String>().to_lowercase())
            });
            SHORT.contains(&syllable.as_str())
                || after_prefix.is_some_and(|s| SHORT.contains(&s.as_str()))
        };
        out.push_str(if short { "ss" } else { "ß" });
    }
    out
}

/// The spelling before 1918 as the spelling of today: espeak-ng reads "ѣ" as a number and the hard
/// sign as its name.
/// [`latin_letters`] comes first: else the "і" of a Latin word ("іn fоlіо") becomes "и".
fn russian(text: &str) -> String {
    let text = latin_letters(text);
    // Not UI text: the letters of the old Russian spelling and their letters of today.
    const LETTERS: [(char, char); 8] = [
        ('ѣ', 'е'),
        ('Ѣ', 'Е'),
        ('і', 'и'),
        ('І', 'И'),
        ('ѵ', 'и'),
        ('Ѵ', 'И'),
        ('ѳ', 'ф'),
        ('Ѳ', 'Ф'),
    ];
    // Not UI text: names and words that end in "-аго" and "-яго" of today.
    const TODAY: [&str; 11] = [
        "Чикаго",
        "Тобаго",
        "Сантьяго",
        "Сантяго",
        "Картаго",
        "Живаго",
        "Мертваго",
        "Бураго",
        "Веселаго",
        "Дубяго",
        "люмбаго",
    ];
    let text: String = text
        .chars()
        .map(|c| {
            LETTERS
                .iter()
                .find(|(old, _)| *old == c)
                .map_or(c, |(_, new)| *new)
        })
        .collect();
    let chars: Vec<char> = text.chars().collect();
    let words = word_ranges(&chars);
    let mut changed: Vec<(usize, String)> = Vec::new();
    for (k, word) in words.iter().enumerate() {
        let mut letters: Vec<char> = chars[word.clone()].to_vec();
        // A lone "ъ" at the start is the rest of "Въ" whose "В" is a drop cap.
        if (letters.len() >= 2 || k == 0) && matches!(letters.last(), Some('ъ' | 'Ъ')) {
            letters.pop();
        }
        let n = letters.len();
        let of_today = TODAY.iter().any(|w| w.chars().eq(letters.iter().copied()));
        if n >= 6
            && !of_today
            && letters[n - 2..] == ['г', 'о']
            && matches!(letters[n - 3], 'а' | 'я')
        {
            let soft =
                matches!(letters[n - 3], 'я') || matches!(letters[n - 4], 'ж' | 'ш' | 'щ' | 'ч');
            letters[n - 3] = if soft { 'е' } else { 'о' };
        }
        if letters[..] != chars[word.clone()] {
            changed.push((k, letters.into_iter().collect()));
        }
    }
    let changes: Vec<(usize, &str, usize)> = changed
        .iter()
        .map(|(k, new)| {
            let space =
                new.is_empty() && chars.get(words[*k].end).is_some_and(|c| c.is_whitespace());
            (*k, new.as_str(), usize::from(space))
        })
        .collect();
    replace(&chars, &words, &changes)
}

/// Not `font::latin_lookalike` of `ryn-formats`: that one folds "i" and "l" into one, and the voice
/// reads the letter.
fn latin_letters(text: &str) -> String {
    // Not UI text: the Cyrillic letters that look like Latin letters, and those letters.
    const LOOKS: [(char, char); 22] = [
        ('а', 'a'),
        ('е', 'e'),
        ('і', 'i'),
        ('ј', 'j'),
        ('о', 'o'),
        ('р', 'p'),
        ('с', 'c'),
        ('ѕ', 's'),
        ('у', 'y'),
        ('х', 'x'),
        ('А', 'A'),
        ('В', 'B'),
        ('Е', 'E'),
        ('І', 'I'),
        ('К', 'K'),
        ('М', 'M'),
        ('Н', 'H'),
        ('О', 'O'),
        ('Р', 'P'),
        ('С', 'C'),
        ('Т', 'T'),
        ('Х', 'X'),
    ];
    let chars: Vec<char> = text.chars().collect();
    let words = word_ranges(&chars);
    let cyrillic = |c: &char| ('\u{0400}'..='\u{04FF}').contains(c);
    let changed: Vec<(usize, String)> = words
        .iter()
        .enumerate()
        .filter(|(_, w)| {
            let word = &chars[(*w).clone()];
            word.iter().any(char::is_ascii_alphabetic)
                && word.iter().any(cyrillic)
                && word
                    .iter()
                    .filter(|c| cyrillic(c))
                    .all(|c| LOOKS.iter().any(|(from, _)| from == c))
        })
        .map(|(k, w)| {
            let word: String = chars[w.clone()]
                .iter()
                .map(|c| {
                    LOOKS
                        .iter()
                        .find(|(from, _)| from == c)
                        .map_or(*c, |(_, to)| *to)
                })
                .collect();
            (k, word)
        })
        .collect();
    if changed.is_empty() {
        return text.to_owned();
    }
    let changes: Vec<(usize, &str, usize)> =
        changed.iter().map(|(k, w)| (*k, w.as_str(), 0)).collect();
    replace(&chars, &words, &changes)
}

/// espeak-ng reads "Pag." as the word "paghi", and the elided "ch'" ("ch'io") as the letters "ci
/// acca".
fn italian(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let words = word_ranges(&chars);
    let mut changes: Vec<(usize, &str, usize)> = Vec::new();
    for (k, w) in words.iter().enumerate() {
        let word = &chars[w.clone()];
        // Not UI text: the words that the voice speaks for an abbreviation of Italian.
        if matches!(word, ['P' | 'p', 'a', 'g']) && chars.get(w.end) == Some(&'.') {
            changes.push((k, if word[0] == 'P' { "Pagina" } else { "pagina" }, 1));
        } else if matches!(word, ['C' | 'c', 'h'])
            && matches!(chars.get(w.end), Some('\'' | '’'))
            && words.get(k + 1).is_some_and(|n| n.start == w.end + 1)
        {
            // Not UI text: the word that the voice speaks for the elided "ch'" of Italian.
            changes.push((k, if word[0] == 'C' { "Che " } else { "che " }, 1));
        }
    }
    replace(&chars, &words, &changes)
}

/// espeak-ng reads the "y" of the old spelling ("zyn", "natuurlyk") as "i". A foreign word with "y"
/// ("baby", "Betsy") stays.
fn dutch(text: &str) -> String {
    // Not UI text: the old spellings of Dutch words in books, which the voice reads.
    const OLD: &[&str] = &[
        "hy", "zy", "wy", "gy", "my", "by", "bly", "blyde", "zyn", "zyne", "zynen", "myn", "myne",
        "mynen", "dyn", "dyne", "tyd", "tyden", "blyf", "blyft", "blyven", "ryk", "ryke", "ryken",
        "kyk", "kykt", "kyken", "wyk", "wyze", "wys", "wyn", "pyn", "lyf", "vyf", "zyde", "lyden",
        "schryf", "schryft", "schryven", "bly", "gelyk", "gelyke", "eigenlyk", "wyl", "terwyl",
        "vry", "vrye", "vryheid", "dyk", "ryden", "ryst", "begryp", "begrypen", "kryg", "krygen",
        "krygt", "vryen", "vrywel", "myzelf", "zyzelf", "hyzelf", "myner", "zyner", "mynheer",
        "altyd", "naastby", "rym", "rymen",
    ];
    // Not UI text: parts of less frequent old Dutch words with "y" for "ij".
    const STEMS: &[&str] = &[
        "schryv",
        "schryf",
        "schyn",
        "blyk",
        "blyf",
        "blyv",
        "gelyk",
        "naby",
        "zyde",
        "zyt",
        "rytuig",
        "cyfer",
        "vyf",
        "dikwyls",
        "maatschappy",
        "benyd",
        "kopy",
    ];
    let chars: Vec<char> = text.chars().collect();
    let words = word_ranges(&chars);
    let mut changed: Vec<(usize, String)> = Vec::new();
    for (k, word) in words.iter().enumerate() {
        let letters: String = chars[word.clone()].iter().collect();
        let lower = letters.to_lowercase();
        let foreign_by = lower == "by"
            && k.checked_sub(1).is_some_and(|j| {
                let before: String = chars[words[j].clone()].iter().collect();
                chars[words[j].end..word.start] == ['-']
                    && matches!(before.to_lowercase().as_str(), "stand" | "drive" | "fly")
            });
        let styl = lower.split_once("styl").is_some_and(|(first, rest)| {
            // Not UI text: "stylen" and "restylen" are verbs of today, "bouwstylen" is an old plural.
            !rest.starts_with(['a', 'e', 'i', 'o', 'u', 'y'])
                || (rest == "en" && matches!(first, "bouw" | "deur" | "kunst" | "levens"))
        });
        let old = (OLD.contains(&lower.as_str()) && !foreign_by)
            || styl
            || ["lyk", "lyke", "lyken", "lykheid", "ery", "eryen"]
                .iter()
                .any(|end| lower.len() > end.len() + 2 && lower.ends_with(end))
            || STEMS.iter().any(|stem| lower.contains(stem));
        if old {
            let capitals = letters.chars().all(char::is_uppercase);
            let mut new = String::new();
            for (i, c) in letters.chars().enumerate() {
                match c {
                    'y' => new.push_str("ij"),
                    'Y' if i == 0 || capitals => new.push_str("IJ"),
                    other => new.push(other),
                }
            }
            changed.push((k, new));
        }
    }
    let changes: Vec<(usize, &str, usize)> = changed
        .iter()
        .map(|(k, new)| (*k, new.as_str(), 0))
        .collect();
    let text = replace(&chars, &words, &changes);
    dutch_ordinals(&dutch_sch(&text))
}

/// The old spelling "sch" for "s" ("mensch", "tusschen", "Fransche"): espeak-ng reads it as "sx".
/// "sch" at the start of a syllable ("schreef") and the ending "-isch" of today ("Belgische") stay.
/// espeak-ng reads a lone French "à" ("5 à 6") as "a grave", and the old "weêr" as two syllables.
fn dutch_sch(text: &str) -> String {
    const VOWELS: &str = "aeiouyAEIOUY";
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let letter = |at: usize| chars.get(at).is_some_and(|c| c.is_alphabetic());
    while i < chars.len() {
        let c = chars[i];
        if c == 'à' && (i == 0 || !letter(i - 1)) && !letter(i + 1) {
            out.push('a');
            i += 1;
            continue;
        }
        if matches!(c, 'ê' | 'û' | 'â' | 'î' | 'ô')
            && i > 0
            && "aeiouAEIOU".contains(chars[i - 1])
            && !(i > 1 && matches!(chars[i - 1], 'u' | 'U') && matches!(chars[i - 2], 'q' | 'Q'))
        {
            out.push(match c {
                'ê' => 'e',
                'û' => 'u',
                'â' => 'a',
                'î' => 'i',
                _ => 'o',
            });
            i += 1;
            continue;
        }
        let upper = c == 'S';
        let isch = i > 0
            && matches!(chars[i - 1], 'i' | 'I')
            && !(i > 1 && matches!(chars[i - 2], 'e' | 'E'))
            && !old_isch(&chars, i - 1);
        if matches!(c, 's' | 'S')
            && chars.get(i + 1) == Some(if upper { &'C' } else { &'c' })
            && chars.get(i + 2) == Some(if upper { &'H' } else { &'h' })
            && i > 0
            && letter(i - 1)
            && !isch
        {
            let rest: String = chars[i + 3..]
                .iter()
                .take_while(|c| c.is_alphabetic())
                .collect::<String>()
                .to_lowercase();
            let old = old_ssch(&chars[..i], &rest)
                || rest.is_empty()
                || matches!(rest.as_str(), "e" | "en" | "er" | "es" | "ers" | "ere")
                || rest
                    .chars()
                    .next()
                    .is_some_and(|n| !VOWELS.contains(n) && n != 'r');
            if old {
                out.push(c);
                i += 3;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

fn old_ssch(before: &[char], rest: &str) -> bool {
    let start = before
        .iter()
        .rposition(|c| !c.is_alphabetic())
        .map_or(0, |i| i + 1);
    let before: String = before[start..].iter().collect::<String>().to_lowercase();
    if !before.ends_with('s') {
        return false;
    }
    // Not UI text: the words of today "schedel", "schelp", "schep", "scherf", "scherm", "scherp",
    // "scherven", and "scheur" without "sch".
    const TODAY: &[&str] = &["edel", "elp", "ep", "erf", "erm", "erp", "erv", "eur"];
    let today = TODAY.iter().any(|word| rest.starts_with(word))
        && !rest.starts_with("erman")
        && !rest.starts_with("epo");
    let stem = before == "as"
        || ["fles", "mus", "vis"]
            .iter()
            .any(|stem| before.ends_with(stem));
    // Not UI text: the parts of old Dutch words around "sch". "schend", "schenk", "schennis", and
    // "schenen" are words of today.
    (before.ends_with("tus") && rest.starts_with("en"))
        || (stem && rest.starts_with('e') && !today)
        || matches!(rest, "end" | "ende" | "enden")
        || ["elijk", "erij", "ers", "ing"]
            .iter()
            .any(|ending| rest.starts_with(ending))
        || rest
            .strip_prefix("en")
            .is_some_and(|next| !next.starts_with(['d', 'e', 'k', 'n']))
}

fn old_isch(chars: &[char], i: usize) -> bool {
    const VOWELS: &str = "aeiouyAEIOUY";
    let mut start = i;
    while start > 0 && chars[start - 1].is_alphabetic() && !VOWELS.contains(chars[start - 1]) {
        start -= 1;
    }
    let mut word = start;
    while word > 0 && chars[word - 1].is_alphabetic() {
        word -= 1;
    }
    let cluster: String = chars[start..i].iter().collect::<String>().to_lowercase();
    let prefix: String = chars[word..start].iter().collect::<String>().to_lowercase();
    // Not UI text: the consonants of old Dutch stems and the prefixes before them.
    matches!(cluster.as_str(), "fr" | "v" | "w" | "d")
        && matches!(
            prefix.as_str(),
            "" | "ge" | "uitge" | "be" | "ver" | "af" | "op" | "uit" | "weg"
        )
}

/// The ordinals "1sten" and "3de" as words: espeak-ng reads "3e" as "derde" and the letter "e".
fn dutch_ordinals(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let inside_number = matches!(chars[..i], [.., d, '.' | ','] if d.is_ascii_digit());
        if chars[i].is_ascii_digit()
            && !inside_number
            && (i == 0 || !chars[i - 1].is_alphanumeric())
        {
            let start = i;
            while chars.get(i).is_some_and(char::is_ascii_digit) {
                i += 1;
            }
            let digits: String = chars[start..i].iter().collect();
            let mut end = i;
            while chars.get(end).is_some_and(|c| c.is_alphabetic()) {
                end += 1;
            }
            let suffix: String = chars[i..end].iter().collect();
            let exponent = chars.get(end).is_some_and(char::is_ascii_digit);
            if matches!(suffix.as_str(), "ste" | "sten" | "de" | "den" | "e") && !exponent {
                match digits.parse().ok().and_then(crate::numbers::nl_ordinal) {
                    Some(word) => out.push_str(&word),
                    None => {
                        out.push_str(&digits);
                        out.push('e');
                    }
                }
                i = end;
            } else {
                out.push_str(&digits);
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn female_name(name: &str) -> bool {
    // Not UI text: names of women of Spanish and Portuguese that do not end in "a".
    const FEMALE: &[&str] = &[
        "Isabel",
        "Inês",
        "Inés",
        "Ignez",
        "Ines",
        "Beatriz",
        "Leonor",
        "Carmen",
        "Mercedes",
        "Pilar",
        "Dolores",
        "Raquel",
        "Rosario",
        "Consuelo",
        "Soledad",
        "Amparo",
        "Luz",
        "Paz",
        "Asunción",
        "Concepción",
        "Rocío",
    ];
    let name = name.to_lowercase();
    name.ends_with('a') || FEMALE.iter().any(|female| female.to_lowercase() == name)
}

/// The old "á" alone ("volví á España") is "a": espeak-ng reads it as the name of the letter. It
/// reads "vol." as "bol".
fn spanish(text: &str) -> String {
    // Not UI text: frequent first words of a sentence of Spanish.
    const FIRST_WORDS: &[&str] = &[
        "el", "la", "los", "las", "lo", "un", "una", "en", "es", "se", "no", "al", "su", "si",
        "por", "para", "pero", "con", "este", "esta", "esto", "cuando", "también", "y",
    ];
    let chars: Vec<char> = text.chars().collect();
    let words = word_ranges(&chars);
    let mut changes = Vec::new();
    for (k, word) in words.iter().enumerate() {
        let letters = &chars[word.clone()];
        let plain = match letters {
            ['á'] => Some("a"),
            ['é'] => Some("e"),
            ['ó'] => Some("o"),
            ['ú'] => Some("u"),
            _ => None,
        };
        if let Some(plain) = plain {
            changes.push((k, plain, 0));
            continue;
        }
        if letters == ['v', 'o', 'l'] && chars.get(word.end) == Some(&'.') {
            let before: String = chars[..word.start]
                .iter()
                .rev()
                .skip_while(|c| **c == ' ')
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let one = before.is_empty() || before == "1";
            let extra = usize::from(word.end + 1 < chars.len());
            // Not UI text: the words that the voice speaks for an abbreviation of Spanish.
            changes.push((k, if one { "volumen" } else { "volúmenes" }, extra));
            continue;
        }
        // "ª" is a letter: "Dª" is one word.
        if letters == ['D', 'ª'] && chars.get(word.end) == Some(&' ') {
            // Not UI text: the word that the voice speaks for an abbreviation of Spanish.
            changes.push((k, "doña", 0));
            continue;
        }
        if letters != ['D'] {
            continue;
        }
        let rest: String = chars[word.end..].iter().take(4).collect();
        let next_name = |skip: usize| chars.get(word.end + skip).is_some_and(|c| c.is_uppercase());
        if rest.starts_with(".ª ") && next_name(3) {
            // Not UI text: the word that the voice speaks for an abbreviation of Spanish.
            changes.push((k, "doña", 2));
        } else if rest.starts_with(". ")
            && next_name(2)
            && !is_name_initial(&chars, &words, k)
            && !ends_sentence(&chars, &words, k, FIRST_WORDS)
        {
            let name: String = chars[word.end + 2..]
                .iter()
                .take_while(|c| c.is_alphabetic())
                .collect();
            // Not UI text: the words that the voice speaks for an abbreviation of Spanish.
            changes.push((k, if female_name(&name) { "doña" } else { "don" }, 1));
        }
    }
    replace(&chars, &words, &changes)
}

/// misaki spells a word in capitals that its lexicons lack, and Pocket TTS and espeak-ng read some
/// as letters. A run of words ("BLUFF KING HAL") and a word alone of five letters or more go in
/// title case. A shorter word alone and a word without a vowel stay: they are abbreviations
/// ("BBC").
fn capitals(text: &str, lang: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    // "S'ENGAGE" is one word: else the "S" of one letter ends the run.
    let mut words = word_ranges(&chars);
    let mut k = 1;
    while k < words.len() {
        let gap = words[k - 1].end..words[k].start;
        if gap.len() == 1 && matches!(chars[gap.start], '\'' | '’') {
            words[k - 1].end = words[k].end;
            words.remove(k);
        } else {
            k += 1;
        }
    }
    let letters =
        |r: &std::ops::Range<usize>| chars[r.clone()].iter().filter(|c| c.is_alphabetic());
    let word_in_capitals = |r: &std::ops::Range<usize>| {
        crate::numbers::is_word_in_capitals(&chars[r.clone()].iter().collect::<String>(), lang)
    };
    // A Roman numeral keeps its capitals. "DI", "MI", and "CI" are words of Italian and Spanish
    // too.
    let numeral = |r: &std::ops::Range<usize>| {
        let word = &chars[r.clone()];
        ryn_parse::roman::roman(&word.iter().collect::<String>()).is_some()
            && !word_in_capitals(r)
            && (word.len() >= 3 || word.iter().all(|c| matches!(c, 'I' | 'V' | 'X')))
    };
    let upper = |r: &std::ops::Range<usize>| {
        letters(r).count() >= 2 && letters(r).all(|c| c.is_uppercase()) && !numeral(r)
    };
    let quote = |i: usize| {
        let letter = |i: Option<usize>| {
            i.and_then(|i| chars.get(i))
                .is_some_and(|c| c.is_alphabetic())
        };
        "\"“”„«»".contains(chars[i])
            || ("'‘’".contains(chars[i]) && !(letter(i.checked_sub(1)) && letter(Some(i + 1))))
    };
    let all_capitals = |a: &std::ops::Range<usize>, b: &std::ops::Range<usize>| {
        let start = (0..a.start).rev().find(|&i| quote(i)).unwrap_or(0);
        let end = (b.end..chars.len())
            .find(|&i| quote(i))
            .unwrap_or(chars.len());
        !chars[start..end].iter().any(|c| c.is_lowercase())
    };
    let title = |r: &std::ops::Range<usize>| {
        let word: String = chars[r.clone()].iter().collect::<String>().to_lowercase();
        matches!(word.as_str(), "mr" | "mrs" | "ms" | "dr" | "st")
    };
    let together = |a: &std::ops::Range<usize>, b: &std::ops::Range<usize>| {
        upper(a)
            && upper(b)
            && (title(a)
                || !chars[a.end..b.start]
                    .iter()
                    .any(|c| ".!?/".contains(*c) || (",;&()–".contains(*c) && !all_capitals(a, b))))
    };
    let mut out = chars.clone();
    for (k, word) in words.iter().enumerate() {
        let run = k.checked_sub(1).is_some_and(|j| together(&words[j], word))
            || words.get(k + 1).is_some_and(|next| together(word, next));
        let vowel = chars[word.clone()].iter().any(|c| {
            c.to_lowercase()
                .any(|c| "aeiouyäöüéèêëáíóúýàòùâîôûåæøœąęěůаеёиоуыэюяії".contains(c))
        });
        // "MI" alone can be an abbreviation: "MI6".
        let long = upper(word)
            && (letters(word).count() >= 5 || (word.len() == 3 && word_in_capitals(word)));
        if (run || long) && (vowel || title(word)) {
            for c in &mut out[word.start + 1..word.end] {
                *c = c.to_lowercase().next().unwrap_or(*c);
            }
        }
    }
    out.into_iter().collect()
}

pub fn normalize(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let digit = |j: usize| chars.get(j).is_some_and(char::is_ascii_digit);
        if c == ':' && i > 0 && digit(i - 1) && digit(i + 1) && digit(i + 2) {
            out.push(' ');
            i += 1;
            continue;
        }
        if c == '—' || c == '–' {
            while out.ends_with(' ') {
                out.pop();
            }
            if out.ends_with([',', ';', ':', '.', '!', '?']) {
                out.push(' ');
            } else {
                out.push_str(", ");
            }
            while chars
                .get(i)
                .is_some_and(|&c| matches!(c, '—' | '–' | '-') || c.is_whitespace())
            {
                i += 1;
            }
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Before a mark, misaki takes the "’" of "child’s." for a closing quote and reads "child", then
/// the letter "S".
fn straight_apostrophes(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let letter = |i: Option<usize>| {
        i.and_then(|i| chars.get(i))
            .is_some_and(|c| c.is_alphanumeric())
    };
    chars
        .iter()
        .enumerate()
        .map(|(i, &c)| match c {
            '’' if letter(i.checked_sub(1)) && letter(Some(i + 1)) => '\'',
            c => c,
        })
        .collect()
}

pub fn kokoro_symbols(ipa: &str, british: bool) -> String {
    let mut s = ipa.to_owned();
    let pairs: &[(&str, &str)] = &[
        ("tʃ", "ʧ"),
        ("dʒ", "ʤ"),
        ("eɪ", "A"),
        ("aɪ", "I"),
        ("aʊ", "W"),
        ("ɔɪ", "Y"),
        ("ɚ", "əɹ"),
        ("ɝ", "ɜɹ"),
        ("r", "ɹ"),
        ("ɐ", "ə"),
        ("g", "ɡ"),
    ];
    for (from, to) in pairs {
        s = s.replace(from, to);
    }
    if british {
        s = s.replace("əʊ", "Q").replace("oʊ", "Q");
    } else {
        s = s.replace("oʊ", "O").replace("əʊ", "O").replace("ɜː", "ɜɹ");
        s = s.replace('ː', "");
    }
    s
}

/// espeak-ng comes first: the rules of `piper-plus-g2p` spell a word that they cannot read
/// ("Netherfield" as "N E T H …").
struct WordFallback {
    espeak: Option<Espeak>,
    rules: Box<dyn PlusPhonemizer>,
    british: bool,
}

impl Fallback for WordFallback {
    fn phonemize(&self, word: &str) -> Result<String, FallbackError> {
        if let Some(ipa) = self
            .espeak
            .as_ref()
            .and_then(|espeak| espeak.phonemes(word).ok())
            .filter(|ipa| !ipa.trim().is_empty())
        {
            return Ok(kokoro_symbols(ipa.trim(), self.british));
        }
        let (tokens, _) =
            self.rules
                .phonemize_with_prosody(word)
                .map_err(|_| FallbackError::NoPhonemes {
                    word: word.to_owned(),
                })?;
        Ok(kokoro_symbols(ipa(&tokens).trim(), self.british))
    }
}

#[cfg(test)]
#[path = "phonemes_tests.rs"]
mod tests;
