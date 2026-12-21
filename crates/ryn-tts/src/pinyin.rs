//! Pinyin from the codes of espeak-ng.
//!
//! The Chinese Piper voice learned pinyin: an initial ("zh"), a final ("ang"), and a
//! tone (1 to 5), with "Ø" for a syllable without an initial. espeak-ng with the voice
//! `cmn` and `-x` writes each syllable as its own codes: "ts.A21N" is "zhang3".
//!
//! - A code of espeak-ng gives the initial: "ts." is "zh", "tS;h" is "q", "X" is "h".
//! - The vowels give the final; "j" and "w" before them are the medials "i" and "u".
//! - The digits give the tone by its pitch: 55 is the first, 35 the second, 214 and 21
//!   the third, 51 and 53 the fourth. Other digits are the neutral tone, 5.
//! - "n" or "N" after the digits ends the final ("an", "ang"). An "n" before a vowel
//!   starts the next syllable, but not before the glides "w" and "j".
//! - The spelling rules of pinyin then apply: "iou" is "iu" after an initial, "ü" is
//!   "u" after "j", "q", "x" and "v" after the others.

/// The codes of espeak-ng for each initial, longest first, with its pinyin.
const INITIALS: [(&str, &str); 21] = [
    ("tS;h", "q"),
    ("ts.h", "ch"),
    ("tS;", "j"),
    ("ts.", "zh"),
    ("tsh", "c"),
    ("ts", "z"),
    ("S;", "x"),
    ("s.", "sh"),
    ("z.", "r"),
    ("ph", "p"),
    ("th", "t"),
    ("kh", "k"),
    ("p", "b"),
    ("t", "d"),
    ("k", "g"),
    ("m", "m"),
    ("f", "f"),
    ("n", "n"),
    ("l", "l"),
    ("X", "h"),
    ("s", "s"),
];

/// The initials of written pinyin, longest first, with "y" and "w".
const WRITTEN_INITIALS: [&str; 23] = [
    "zh", "ch", "sh", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "j", "q", "x", "r",
    "z", "c", "s", "y", "w",
];

/// One syllable: its written pinyin without the tone ("hao"), and its tone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllable {
    spelling: String,
    tone: u8,
}

impl Syllable {
    /// The written syllable with its tone: "hao3", "nv3".
    pub fn written(&self) -> String {
        format!("{}{}", self.spelling, self.tone)
    }

    /// The symbols of the voice, separated by spaces: "h ao 3", "Ø an 4".
    pub fn tokens(&self) -> String {
        let (initial, rest) = split(&self.spelling);
        format!("{} {} {}", initial.unwrap_or("Ø"), rest, self.tone)
    }

    /// The symbols of the voice, joined: "hao3", "Øan4". Each symbol is a key of the
    /// voice, and the longest key at each place is the right one.
    pub fn symbols(&self) -> String {
        let (initial, rest) = split(&self.spelling);
        format!("{}{}{}", initial.unwrap_or("Ø"), rest, self.tone)
    }
}

/// The written initial of `spelling` and the rest.
fn split(spelling: &str) -> (Option<&'static str>, &str) {
    for initial in WRITTEN_INITIALS {
        if let Some(rest) = spelling.strip_prefix(initial)
            && !rest.is_empty()
        {
            return (Some(initial), rest);
        }
    }
    (None, spelling)
}

fn is_vowel_code(c: char) -> bool {
    matches!(
        c,
        'a' | 'A' | 'e' | 'E' | 'i' | 'o' | 'u' | 'y' | '@' | '&' | 'j' | 'w' | '\''
    )
}

/// The syllables of the codes of espeak-ng. Codes that make no syllable are left out.
pub fn syllables(codes: &str) -> Vec<Syllable> {
    let mut out = Vec::new();
    for word in codes.split(|c: char| c.is_whitespace() || c == '|' || c == '_') {
        let chars: Vec<char> = word.chars().filter(|&c| c != ',' && c != '%').collect();
        let mut i = 0;
        while i < chars.len() {
            match syllable(&chars, &mut i) {
                Some(s) => out.push(s),
                None => i += 1,
            }
        }
    }
    out
}

/// The syllable that starts at `chars[*i]`, and moves `i` past it.
fn syllable(chars: &[char], i: &mut usize) -> Option<Syllable> {
    let rest: String = chars[*i..].iter().collect();
    let rest = rest.trim_start_matches('\'');
    let skipped = chars[*i..].iter().take_while(|&&c| c == '\'').count();
    let (initial, used) = INITIALS
        .iter()
        .find(|(code, _)| rest.starts_with(code))
        .map_or(("", 0), |&(code, pinyin)| (pinyin, code.chars().count()));
    let mut at = *i + skipped + used;
    // The vowels, up to the tone.
    let mut vowels = String::new();
    while at < chars.len() && !chars[at].is_ascii_digit() {
        let c = chars[at];
        if c != '\'' && !is_vowel_code(c) && !matches!(c, '.' | '[' | '-' | 'r' | 'n' | 'g') {
            break;
        }
        vowels.push(c);
        at += 1;
    }
    let digits: String = chars[at..]
        .iter()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if vowels.is_empty() || digits.is_empty() {
        return None;
    }
    at += digits.len();
    // The coda: "N", or an "n" that no vowel follows. A glide ("w", "j") after "n" starts
    // a syllable without an initial: espeak-ng writes "n" with a medial as "nua", not "nwa".
    let mut coda = "";
    match chars.get(at) {
        Some('N') => {
            coda = "ng";
            at += 1;
        }
        Some('n')
            if !chars
                .get(at + 1)
                .copied()
                .is_some_and(|c| is_vowel_code(c) && c != 'w' && c != 'j') =>
        {
            coda = "n";
            at += 1;
        }
        _ => {}
    }
    *i = at;
    let spelling = spell(initial, &final_of(&vowels, coda));
    Some(Syllable {
        spelling,
        tone: tone(&digits),
    })
}

/// The tone of the pitch digits.
fn tone(digits: &str) -> u8 {
    match digits {
        "55" => 1,
        "35" => 2,
        "214" | "21" => 3,
        "51" | "53" => 4,
        _ => 5,
    }
}

/// The final in its full form ("iou", "uei", "üan") from the vowel codes and the coda.
fn final_of(vowels: &str, coda: &str) -> String {
    let vowels = vowels.replace('\'', "");
    // The glides: "j" before "i" or "y", and "w" before "u", only spell the syllable.
    let vowels = vowels
        .replace("ji", "i")
        .replace("jy", "y")
        .replace("wu", "u")
        .replace('j', "i")
        .replace('w', "u");
    let letters = vowels
        .replace("i.", "i")
        .replace("i[", "i")
        .replace("o-", "e")
        // Not UI text: the syllables of pinyin, data of the Chinese text that the voice reads.
        .replace("Au", "ao")
        .replace('A', "a")
        .replace(['E', '@'], "e")
        .replace('&', "a")
        .replace('y', "ü");
    match (letters.as_str(), coda) {
        ("ie", "n") => "ian".to_owned(),
        // espeak-ng writes "ün" ("巡", "云", "群") as "y@n" or "yin".
        ("üe" | "üi", "n") => "ün".to_owned(),
        _ => format!("{letters}{coda}"),
    }
}

/// The written syllable of an initial and a final in full form.
fn spell(initial: &str, full: &str) -> String {
    if initial.is_empty() {
        if let Some(rest) = full.strip_prefix('ü') {
            // Not UI text: the syllables of pinyin, data of the Chinese text that the voice reads.
            return format!("yu{rest}");
        }
        if let Some(rest) = full.strip_prefix('i') {
            return match full {
                "i" | "in" | "ing" => format!("y{full}"),
                _ => format!("y{rest}"),
            };
        }
        if let Some(rest) = full.strip_prefix('u') {
            return if rest.is_empty() {
                "wu".to_owned()
            } else {
                format!("w{rest}")
            };
        }
        return full.to_owned();
    }
    let short = match full {
        "iou" => "iu",
        "uei" => "ui",
        "uen" => "un",
        other => other,
    };
    let written = match short.strip_prefix('ü') {
        Some(rest) if matches!(initial, "j" | "q" | "x") => format!("u{rest}"),
        Some(rest) => format!("v{rest}"),
        None => short.to_owned(),
    };
    format!("{initial}{written}")
}

/// The symbols of the voice for one line of codes: each syllable followed by the pad
/// `_`. The voice learned a pad after each syllable and each mark, not after each symbol:
/// one pad after `^`, after each syllable, and after each mark, and none between the
/// symbols of a syllable. The model card does not give this layout: the pronunciation
/// check measured each layout, and `docs/reading/listening-checks.md`, "Voices that ship",
/// gives the rate of the voice. A pad after each symbol, as for the other voices, makes the
/// voice babble. Without the pad after the marks, the first syllable of each clause loses
/// its initial. espeak-ng splits the words of Chinese unevenly ("shi4 jie4" for one word),
/// so the spaces of the codes go away.
pub fn symbols(codes: &str) -> String {
    syllables(codes)
        .iter()
        .map(|s| format!("{}_", s.symbols()))
        .collect()
}

/// Chinese text with the numbers that Chinese reads differently from espeak-ng: a year
/// of four digits digit by digit ("1984年" as "一九八四年"), and a time with "点"
/// ("3:15" as "3点15"). espeak-ng reads the other numbers.
pub fn numbers(text: &str) -> String {
    const DIGITS: [char; 10] = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let run = chars[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        let starts = i == 0 || !chars[i - 1].is_ascii_digit();
        if run == 0 || !starts {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let digits = &chars[i..i + run];
        let after = chars.get(i + run).copied();
        if run == 4 && after == Some('年') {
            for d in digits {
                out.push(DIGITS[d.to_digit(10).unwrap_or(0) as usize]);
            }
        } else if run <= 2
            && after == Some(':')
            && chars.get(i + run + 1).is_some_and(char::is_ascii_digit)
        {
            out.extend(digits);
            out.push('点');
            i += run + 1;
            continue;
        } else {
            out.extend(digits);
        }
        i += run;
    }
    out
}

#[cfg(test)]
#[path = "pinyin_tests.rs"]
mod tests;
