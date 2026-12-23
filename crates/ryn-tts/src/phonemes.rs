//! Text to sounds.
//!
//! - English for Kokoro: `misaki-rs` without its `espeak` feature. A word that its
//!   lexicons do not have goes to espeak-ng, else to the English rules of
//!   `piper-plus-g2p` ([`WordFallback`]), and Readwyn maps that IPA to the symbols of
//!   Kokoro ([`kokoro_symbols`]). Without that fallback, misaki writes "❓" for the word.
//! - The Piper voices and the Kokoro voices of other languages: espeak-ng as a separate
//!   program ([`crate::espeak`]), where it is found. These voices learned its IPA.
//! - Without espeak-ng (a build of `ryn-tts` on a computer without espeak-ng, or the raw
//!   binary of `tools/readwyn-vm run`): `piper-plus-g2p` (MIT), for the languages that it
//!   has: English, Spanish, French, Portuguese, and Swedish. It writes
//!   some sounds as characters of the Private Use Area; [`ipa`] gives them back as IPA.
//!
//! Before the phonemizer, [`normalize`] writes what the phonemizers do not read: a time
//! ("7:30") and a run of dashes or dots.

use ryn_text::text;
use std::path::{Path, PathBuf};

use misaki_rs::fallback::FallbackError;
use misaki_rs::{Fallback, G2P, Language};
use piper_plus_g2p::Phonemizer as PlusPhonemizer;

use crate::TtsError;
use crate::espeak::Espeak;

/// A phonemizer of one language.
pub enum Phonemizer {
    /// Kokoro English: Kokoro's own symbols.
    Misaki(Box<G2P>),
    /// IPA in the style of espeak-ng, and the tag of its language ("es-ES").
    Plus(Box<dyn PlusPhonemizer>, String),
    /// The IPA of espeak-ng itself.
    Espeak(Espeak),
    /// The letters of the text in lower case, for a Piper model of `phoneme_type`
    /// "text".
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

/// The folder of the pronunciation data: `pronunciation/` of the folder of the pack. Without a
/// pack (the tests and the tools), the knob `RYN_TTS_PRONUNCIATION`
/// ([`ryn_knobs::TTS_PRONUNCIATION`]), else the copy for readwyn.com in the checkout.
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

/// The IPA phonemizer of `piper-plus-g2p` for `tag`, if it has the language. English reads
/// `cmudict_data.json` of `pronunciation` ([`pronunciation_folder`]).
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

/// The phonemizer of Kokoro for `tag`, with the data of espeak-ng that the program knows.
pub fn for_kokoro(tag: &str) -> Result<Phonemizer, TtsError> {
    for_kokoro_in(tag, None)
}

/// The phonemizer of Kokoro for `tag`. `pack` is the folder of the pack: espeak-ng reads
/// its `espeak-ng-data` ([`Espeak::new`]), and misaki its `pronunciation`
/// ([`pronunciation_folder`]).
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

/// The phonemizer of Piper for `tag`: espeak-ng with `espeak_voice`, the voice that the
/// model file names (`espeak.voice` of `model.onnx.json`), else `piper-plus-g2p`.
pub fn for_piper(tag: &str, espeak_voice: Option<&str>) -> Result<Phonemizer, TtsError> {
    for_piper_model(tag, espeak_voice, None, None)
}

/// The phonemizer of a Piper model of `phoneme_type` (of `model.onnx.json`): the letters
/// for "text", else [`for_piper`]. `pack` is the folder of the pack, with the data of
/// espeak-ng.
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
    /// The phonemes of `text` as one string: Kokoro symbols for [`Phonemizer::Misaki`],
    /// IPA for the others. espeak-ng reads the numbers itself.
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

    /// The text that the phonemizer reads for `text` ([`normalize`]). The rules of
    /// `piper-plus-g2p` read no digits: they get the numbers as words
    /// ([`crate::numbers`]). misaki gets the straight apostrophe in a word
    /// ([`straight_apostrophes`]).
    pub fn input(&self, text: &str) -> String {
        let text = normalize(text);
        match self {
            Phonemizer::Plus(_, tag) => crate::numbers::spell(&text, tag),
            Phonemizer::Misaki(_) => straight_apostrophes(&text),
            Phonemizer::Espeak(_) | Phonemizer::Text => text,
        }
    }
}

/// The IPA of tokens of `piper-plus-g2p`: a character of the Private Use Area becomes
/// the sound that it stands for ("tʃ"). Two tokens have a name and not IPA: the trill
/// "rr" is `r`, as espeak-ng writes it, and "y_vowel" is `y`. A precomposed nasal vowel
/// ("ã") becomes its vowel and the combining tilde, because the symbols of Piper and
/// Kokoro have the tilde apart.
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

/// The vowel of a precomposed vowel with a tilde.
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

/// The text of a book as every voice reads it, before the phonemizer or the model
/// (`docs/information/listening.md`, "Repair a word that a voice misreads"), in the
/// language of `tag`: a Roman numeral that stands for a number as the number
/// ([`crate::numbers::roman_numerals`]), a year as the words of a year
/// ([`crate::numbers::years`]), a run of words in capitals as words ([`capitals`]), "&" and
/// "N°" as the words of the language, and the rules of one language ([`english`],
/// [`spanish`], [`dutch`]).
pub fn book_text(text: &str, tag: &str) -> String {
    let lang = crate::catalog::primary(tag);
    // The words of one language first: "D. Alonso" is "don Alonso" before "D" can be a
    // numeral.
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

/// The marks of bold of a plain text, "=" at the start and at the end of words
/// ("=Российская Федерация="): espeak-ng reads them as "equals". "=" between two spaces
/// or inside a word or a formula ("2 = 2", "a=b", "f(x)=-1") stays.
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
            // A closing mark can follow the stop of its text ("скота.= Как"). Its opening
            // mark can be in the sentence before, which `text` does not have.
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

/// The IPA of espeak-ng for a Russian `clause`, with two faults of espeak-ng 1.52
/// mended:
///
/// - The soft "н" and "л" that it drops: "ступенька" is "stupʲˈenʲka" and not
///   "stupʲˈenka", "день" is "dʲˈenʲ", "только" is "tˈoɭʲkʌ". espeak-ng marks the softness
///   with a phoneme of its own (`;`) and drops that phoneme before a consonant and at the
///   end of a word, and Russian has no soft "н" and "л" of their own.
/// - A hard "л" before a consonant is "l" and not "ɭ": "холмов" is "xʌlmˈov". Because of
///   the soft "л" that espeak-ng drops, the Piper voices learned "ɭ" before a consonant
///   for both "л" and "ль", and "холмов" is heard as "хормов", "полке" as "польке".
///
/// A hard "л" before a vowel and at the end of a word stays "ɭ": with "l" at the end of a
/// word, `standard-dmitri` adds a vowel ("прошептал" heard as "прошептала").
///
/// A word of the clause goes with a word of `ipa` in order, from the start up to the
/// first word that espeak-ng reads as more words (digits, Latin letters, capitals:
/// "1984", "США"), and from the end back to the last one. The k-th "н" of a word is the
/// k-th "n" of its IPA, and "л" is "ɭ"; a word whose counts differ stays as it is.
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

/// `ipa` with "l" for each "ɭ" before a consonant ([`russian_ipa`]).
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

/// The IPA `sound` of the Russian `word` (in lower case) with "ʲ" after each "n" and "ɭ"
/// whose letter has a "ь" before a consonant or at the end of the word.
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
        // From the end, so that an inserted "ʲ" moves no place that is still to come.
        for (&i, &at) in letters.iter().zip(&symbols).rev() {
            if soft(i) && out.get(at + 1) != Some(&'ʲ') {
                out.insert(at + 1, 'ʲ');
            }
        }
    }
    out.into_iter().collect()
}

/// Russian, after the rules of Roman numerals: a numeral of two letters or more that no
/// rule read ("XVI-XVII", with the Cyrillic "Х" and "І" that some books have in it) is
/// its number in digits; "руб." and "коп." after a number, also glued to it, are the
/// word of the number ("1 рубль", "22 копейки", "5 рублей", "по 1 рублю"); "т.е." is "то есть" and "и др." is "и
/// другие"; and the mark of a note of digits glued to a word in lower case
/// ("географіи2") is not read. espeak-ng reads the numeral with English letters, "руб."
/// and "коп." as syllables, and the mark with the word.
fn russian_words(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    // The last number of the text before `i`, and whether "по" is before it.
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
            // "руб." and "коп." glued to the number ("по 37руб.") get a space.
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
        // Not UI text: Russian words that the voice speaks for abbreviations, and the
        // dative after "по" and a number that ends in 1 ("по 1 рублю").
        let money = match word.as_str() {
            "руб" => Some((["рубль", "рубля", "рублей"], "рублю")),
            "коп" => Some((["копейка", "копейки", "копеек"], "копейке")),
            _ => None,
        };
        if let Some((forms, dative)) = money
            && chars.get(i) == Some(&'.')
        {
            let form = russian_form(last_number.unwrap_or(5));
            out.push_str(if form == 0 && after_po {
                dative
            } else {
                forms[form]
            });
            // The stop goes inside a sentence and before another mark ("коп., а"), and
            // stays at its end.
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
        // A note mark: one or two digits glued to a word in lower case, before a space, a
        // mark, or the end. The digit of a Latin word ("mp3") or of a unit ("м2") is none.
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

/// The form of a Russian noun after the number `n`: 0 after 1 ("1 рубль"), 1 after 2 to
/// 4 ("3 рубля"), 2 after the others ("5 рублей", "12 рублей"), by the last digits.
fn russian_form(n: u64) -> usize {
    match (n % 10, n % 100) {
        (_, 11..=14) => 2,
        (1, _) => 0,
        (2..=4, _) => 1,
        _ => 2,
    }
}

/// The word of "&" in a language. `None` keeps the sign.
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

/// The word of "N°" (and "Nº") before a number in a language.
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

/// Chinese: a wide digit or Latin letter ("９月２２日", "Ｎ市") as its narrow form: the
/// voice skips the wide digits and misreads the wide letters. A kana and the mark "々"
/// go: Chinese has no kana, and some books mark their notes with them ("ヾN指南京" in
/// 吶喊); espeak-ng reads "々" as its number, "3005".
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

/// Czech: the abbreviations of the notes of a translator, "Pozn. př." (poznámka
/// překladatele) and "Přel." (překladatel), and "stol." (století), as words: espeak-ng
/// reads "př." as "pš".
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

/// "&" between two words as the word of the language ("R. Bemporad & Figlio"), "&c." in
/// English as "et cetera", and "N°" or "Nº" before a number as the word of the language
/// ("N° 37"). espeak-ng reads "&" in English, and "N°" as a degree. A run of asterisks
/// that stands alone goes.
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
        // A run of asterisks that stands alone ("***", "* * *", the note mark "*)"):
        // espeak-ng reads each as "asterisk". One between two words or numbers stays.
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
                // The note mark "*)" alone or glued to its word ("volosti*),").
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
            // "N°. 37": the stop of the abbreviation goes too.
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

/// The words of `text`: the character range of each run of letters.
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

/// `text` with the word `words[k]` replaced by `with`, for each `(k, with)` of
/// `changes` (in order). A change can take the characters after its word: `(k, with,
/// extra)` replaces `extra` more characters.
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

/// English: "St." before a name is "Saint" ("at St. James's"); after a name it is "Street"
/// ("Baker St.", "42nd St."), which espeak-ng reads as "saint". Between two names ("Augustine St.
/// Clare") it stays. The ligatures "œ" and "æ" are two letters ("Cæsar"): misaki drops them.
fn english(text: &str) -> String {
    // Not UI text: the letters of a ligature of English, which the voice reads.
    const LIGATURES: [(char, &str); 4] = [('œ', "oe"), ('Œ', "Oe"), ('æ', "ae"), ('Æ', "Ae")];
    // Not UI text: English words that start a sentence and are no name of a saint.
    const STARTERS: [&str; 48] = [
        "A", "After", "All", "An", "And", "As", "At", "But", "By", "For", "From", "He", "Her",
        "His", "How", "I", "If", "In", "It", "Its", "My", "No", "Now", "On", "Our", "She", "So",
        "That", "The", "Their", "Then", "There", "These", "They", "This", "Those", "To", "We",
        "What", "When", "Where", "While", "Who", "Why", "With", "Yes", "You", "Your",
    ];
    let text = LIGATURES
        .iter()
        .fold(text.to_owned(), |text, (from, to)| text.replace(*from, to));
    let chars: Vec<char> = text.chars().collect();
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

/// French: "M." and "MM." before a word are "monsieur" and "messieurs", and "Mme" and
/// "Mlle" are "madame" and "mademoiselle": espeak-ng reads "MM." as millimetres and "M."
/// in capitals as the letter.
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
            ['M'] if dot && before_word(1) => Some(("monsieur", 1)),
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

/// Portuguese: the abbreviations before a name ("S. Vicente", "D. Maria", "snr. Zola",
/// "snr.a"), the old forms of a verb with a pronoun ("tiral-os", "fazel-o"), and the old
/// spelling of the pronouns ("elle", "aquella"), as the words: espeak-ng reads the
/// abbreviations as letters, "tiral-os" as "tiraw os", and "elle" as "ellie".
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
    let chars: Vec<char> = text.chars().collect();
    let words = word_ranges(&chars);
    let mut changed: Vec<(usize, String, usize)> = Vec::new();
    let after = |end: usize, s: &str| {
        let rest: String = chars[end..].iter().take(s.chars().count()).collect();
        rest == s
    };
    let name_at = |at: usize| chars.get(at).is_some_and(|c| c.is_uppercase());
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
        // Not UI text: the words that the voice speaks for the abbreviations.
        let abbreviation = match (letters.as_str(), lower.as_str()) {
            // After a feminine article ("a S. Joanneira", "da S. Joanneira"), "S." is
            // "Senhora": "São" takes no feminine article.
            ("S", _) if after(word.end, ". ") && name_at(word.end + 2) && feminine(k) => {
                Some(("Senhora", 1))
            }
            ("S", _) if after(word.end, ". ") && name_at(word.end + 2) => Some(("São", 1)),
            ("D", _) if after(word.end, ". ") && name_at(word.end + 2) => {
                let name: String = chars[word.end + 2..]
                    .iter()
                    .take_while(|c| c.is_alphabetic())
                    .collect();
                Some((if female_name(&name) { "Dona" } else { "Dom" }, 1))
            }
            (_, "sr" | "snr") if after(word.end, ".a ") || after(word.end, ".ª ") => {
                Some(("senhora", 2))
            }
            (_, "sra" | "snra") if after(word.end, ". ") => Some(("senhora", 1)),
            // The stop stays at the end of the text.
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
        // A verb in "-al", "-el", "-il", or "-ol" before "-o", "-a", "-os", or "-as": the
        // old spelling of "-á-lo", "-ê-lo", "-i-lo", and "-ô-lo".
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

/// German: the spelling before 1996 of "ss" as "ß" after a short vowel, at the end of a
/// word or before a consonant ("daß", "gewiß", "mußte", "Schluß"), as "ss": the German
/// voices read "daß" as "da es" and "gewiß" as "gewesen". "ß" after a long vowel or a
/// diphthong stays ("groß", "Fuß", "saß", "weiß"), and so does "ß" before a vowel
/// ("Muße", "müßig").
fn german(text: &str) -> String {
    // Not UI text: the syllables before "ß" with a short vowel in the old spelling of
    // German words (the consonants before the vowel, and the vowel).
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
        // The vowel before "ß": one vowel letter, after a consonant or the start of the
        // word.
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
            // A prefix that ends in a consonant ("ver-", "an-") joins the consonants of
            // the syllable: "verläßt" has the syllable "lä", not "rlä".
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

/// Russian: the spelling before 1918 as the spelling of today. "ѣ" is "е", "і" and "ѵ"
/// are "и", "ѳ" is "ф", the hard sign at the end of a word goes ("бытъ" as "быт"), and
/// the ending "-аго" of a word of six letters or more is "-ого", or "-его" after "ж",
/// "ш", "щ", and "ч" ("занимающаго" as "занимающего", "Бѣлаго" as "Белого"), except in a
/// name of today ("Чикаго"). espeak-ng reads "ѣ" as a number and the hard sign
/// as its name ("твердый знак"). A word of Latin letters with Cyrillic letters that look
/// the same ("іn fоlіо" with the Cyrillic "і" and "о") is Latin ([`latin_letters`]):
/// else the old spelling reads its "і" as "и".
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
        // A lone "ъ" is what a drop cap of "Въ" leaves without its letter.
        if (letters.len() >= 2 || k == 0) && matches!(letters.last(), Some('ъ' | 'Ъ')) {
            letters.pop();
        }
        let n = letters.len();
        // Not UI text: names that end in "-аго" and "-яго" of today.
        let name = ["Чикаго", "Тобаго", "Сантьяго"]
            .iter()
            .any(|w| w.chars().eq(letters.iter().copied()));
        if n >= 6 && !name && letters[n - 2..] == ['г', 'о'] && matches!(letters[n - 3], 'а' | 'я')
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
            // A word that goes takes its space with it.
            let space =
                new.is_empty() && chars.get(words[*k].end).is_some_and(|c| c.is_whitespace());
            (*k, new.as_str(), usize::from(space))
        })
        .collect();
    replace(&chars, &words, &changes)
}

/// `text` with each word that mixes Latin and Cyrillic letters in Latin letters only: a
/// Cyrillic letter that looks like a Latin letter becomes that letter. Unlike the
/// look-alikes of a font name (`ryn-formats`, `font::latin_lookalike`), "і" stays "i":
/// the voice reads the letter, and the font check folds "i" and "l" into one.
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

/// Italian: "Pag." (the page of a table of contents) is "pagina": espeak-ng reads it as a
/// word ("paghi"). The elided "ch'" before a vowel ("ch’è", "ch'io") is "che": espeak-ng
/// reads "ch" alone as the letters "ci acca".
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

/// Dutch: the old spelling of "ij" as "y" in the frequent words ("hy", "zyn", "tyd")
/// and in the ending "-lyk" ("natuurlyk"): espeak-ng reads that "y" as "i". A word in
/// another language with "y" ("baby", "Betsy") stays.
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
        "styl",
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
        let old = OLD.contains(&lower.as_str())
            || ["lyk", "lyke", "lyken", "lykheid", "ery", "eryen"]
                .iter()
                .any(|end| lower.len() > end.len() + 2 && lower.ends_with(end))
            || STEMS.iter().any(|stem| lower.contains(stem));
        if old {
            // A word in capitals ("HANDELMAATSCHAPPY") has "IJ" for each "Y".
            let capitals = letters.chars().all(char::is_uppercase);
            let mut new = String::new();
            for (i, c) in letters.chars().enumerate() {
                match c {
                    'y' => new.push_str("ij"),
                    // "Hy" at the start of a sentence.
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

/// Dutch: the old spelling "sch" for "s" after a letter, at the end of a word, before
/// "e", "en", "er", or "es" at the end of a word, or before a consonant ("mensch",
/// "tusschen", "wenschte", "Fransche", "Duitschland"), as "s": espeak-ng reads it as
/// "sx". "sch" at the start of a syllable ("schreef", "bescherming", "landschap") and the
/// ending "-isch" of today ("Belgische") stay, but not after "e" ("eischen" as "eisen"). A
/// word in capitals has the same rule ("NEDERLANDSCHE"). A lone French "à" ("5 à 6") is "a": espeak-ng
/// reads it as "a grave". The old circumflex of a contraction after a vowel ("weêr",
/// "broêr", "moê", "zoû") goes: espeak-ng reads "weêr" as two syllables.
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
        // The "u" of "qu" is no vowel: "enquête" stays.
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
            // "ssch" is old in any place, also in a compound ("Intusschentijd"), but for a
            // "sch" that starts a syllable of today ("mis-schien", "bis-schop").
            let old = (matches!(chars[i - 1], 's' | 'S')
                && !rest.starts_with("ien")
                && !rest.starts_with("op"))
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

/// True if the "i" at `i` is the vowel of an old stem with "isch" ("frisch", "visch",
/// "wisch", "disch"), alone or after a prefix ("gevischt", "uitgewischt"), and not the
/// ending "-isch" of today ("Belgische", "logisch").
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

/// Dutch: an ordinal in digits with its old ending ("den 1sten", "de 3de") as the word of
/// the ordinal ("eerste", "derde"): espeak-ng reads "3e" as "derde" and the letter "e".
fn dutch_ordinals(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() && (i == 0 || !chars[i - 1].is_alphanumeric()) {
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
            if matches!(suffix.as_str(), "ste" | "sten" | "de" | "den") {
                // espeak-ng reads "3e" as "derde" and the letter "e": the ordinal is a word.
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

/// True if `name`, after "D." in Spanish or Portuguese, is the name of a woman: it ends
/// in "a" ("Francisca"), or it is one of the names of women that do not.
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
    name.ends_with('a') || FEMALE.contains(&name)
}

/// Spanish: the old spelling of the words "a", "e", "o", and "u" with an accent ("volví
/// á España") as the word: espeak-ng reads "á" alone as the name of the letter. "D."
/// before a name is "don" ("D. Alonso"), or "doña" before the name of a woman ("D.
/// Francisca", [`female_name`]), and "D.ª" or "Dª" is "doña". "vol." is "volumen", or
/// "volúmenes" after a number above one: espeak-ng reads it as "bol".
fn spanish(text: &str) -> String {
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
            // The number before it: "16 vol." is "16 volúmenes", "1 vol." is "1 volumen".
            let before: String = chars[..word.start]
                .iter()
                .rev()
                .skip_while(|c| **c == ' ')
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let one = before.is_empty() || before == "1";
            // The stop stays at the end of the text.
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
        } else if rest.starts_with(". ") && next_name(2) {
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

/// A run of words in capitals ("MR. BENNET was", "BLUFF KING HAL", "DIE VERWANDLUNG"),
/// and a word alone in capitals of five letters or more ("GERECHTSDIENAAR."), in title
/// case. misaki spells a word in capitals that its lexicons lack, as it spells "BBC";
/// Pocket TTS and espeak-ng read some as letters. A shorter word alone in capitals and a
/// word without a vowel stay: they are abbreviations ("BBC", "NASA").
fn capitals(text: &str, lang: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    // An apostrophe between letters is in the word: "CHILD’S" and "S'ENGAGE" are one
    // word each, not "CHILD" and a word "S" of one letter that ends the run.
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
    // A Roman numeral that stays keeps its capitals: "Viii" is no word. "DI", "MI", and
    // "CI" are words of Italian and Spanish too.
    let numeral = |r: &std::ops::Range<usize>| {
        let word = &chars[r.clone()];
        ryn_parse::roman::roman(&word.iter().collect::<String>()).is_some()
            && !word_in_capitals(r)
            && (word.len() >= 3 || word.iter().all(|c| matches!(c, 'I' | 'V' | 'X')))
    };
    let upper = |r: &std::ops::Range<usize>| {
        letters(r).count() >= 2 && letters(r).all(|c| c.is_uppercase()) && !numeral(r)
    };
    // The text around `a` and `b`, up to a quotation mark, has no small letter ("“YES,
    // SIR,” he said"): its commas are no marks of a list of abbreviations.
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
    // Two words in capitals in one sentence: no end of a sentence and no mark of a list
    // ("the US, UK") between them, except after a title ("MRS. BENNET").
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

/// Text that the phonemizers read better: "7:30" as "7 30", and a run of dashes or
/// dots as one pause.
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
            // After a mark, the dash adds no second mark ("America,—a").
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

/// The apostrophe of a word as "'": before a mark, misaki takes the "’" of "child’s." for a
/// closing quote and reads "child", then the letter "S". A quote at the start or at the end
/// of a word stays.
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

/// The symbols of Kokoro English for IPA of espeak style: "eɪ" is `A`, "tʃ" is `ʧ`.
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

/// The fallback of misaki for a word outside its lexicons, in Kokoro symbols: the IPA of
/// espeak-ng, else the English rules of `piper-plus-g2p`. The rules spell a word that
/// they cannot read letter by letter ("Netherfield" as "N E T H …"); espeak-ng reads it.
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
