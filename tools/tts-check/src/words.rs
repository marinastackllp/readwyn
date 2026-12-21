//! The words of a sentence for the word error rate, and the alignment of two sentences.
//!
//! Both sides go through [`normalize`]: lower case, no punctuation, and every number as
//! digits. Whisper writes most numbers as digits, so the number words of the language
//! become digits on both sides: "forty-two" and "42" are the same word ("триста" and
//! "300" in Russian). An apostrophe joins its neighbours, and a hyphen splits a word
//! ([`tokens`]).

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// The words of `text` in the language `lang` (a primary tag: "en").
pub fn normalize(lang: &str, text: &str) -> Vec<String> {
    let text = &fold(lang, text);
    // Chinese and Japanese have no spaces: each Han character and each kana is one unit,
    // so the rate is a character error rate.
    if matches!(lang, "zh" | "ja") {
        return tokens(text)
            .into_iter()
            .flat_map(|t| {
                if t.bytes().all(|b| b.is_ascii_digit()) {
                    vec![t]
                } else {
                    t.chars().map(String::from).collect()
                }
            })
            .collect();
    }
    // German and Italian write a number as one compound word: both sides get their
    // numbers as the words of `ryn_tts::numbers` instead. The day of a German date is
    // its ordinal on both sides: Whisper writes "am zwölften Oktober" as "am 12. Oktober".
    if lang == "de" {
        let text = ryn_tts::numbers::german_dates(text);
        return tokens(&ryn_tts::numbers::spell(&text, lang));
    }
    if lang == "it" {
        return tokens(&ryn_tts::numbers::spell(text, lang));
    }
    let mut words = tokens(text);
    // A Dutch ordinal is its number in digits ("25ste", "25e", "vijfentwintigste" as
    // "25"): Whisper writes it as "25e" or "25". The tokens split "25ste" into "25" and
    // "ste".
    if lang == "nl" {
        let mut out: Vec<String> = Vec::with_capacity(words.len());
        let mut it = words.into_iter().peekable();
        while let Some(w) = it.next() {
            let digits = !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
            if digits
                && it
                    .peek()
                    .is_some_and(|s| matches!(s.as_str(), "e" | "ste" | "sten" | "de" | "den"))
            {
                it.next();
                out.push(w);
            } else if let Some(n) = dutch_ordinal(&w) {
                out.push(n.to_string());
            } else {
                out.push(w);
            }
        }
        words = out;
    }
    join_numbers(numbers(lang, &words))
}

/// The value of a Dutch ordinal word ("vijfentwintigste", "derde", "honderdeerste").
fn dutch_ordinal(word: &str) -> Option<u64> {
    // Not UI text: Dutch ordinal words, data of the check.
    if let Some(head) = word.strip_suffix("eerste") {
        return if head.is_empty() {
            Some(1)
        } else {
            dutch_number(&format!("{head}een"))
        };
    }
    if let Some(head) = word.strip_suffix("derde") {
        return dutch_number(&format!("{head}drie"));
    }
    let head = word
        .strip_suffix("ste")
        .or_else(|| word.strip_suffix("de"))?;
    dutch_number(head).filter(|&n| n > 0)
}

/// Two spellings of one sound become one: in Hindi the chandrabindu (ँ) is the anusvara
/// (ं) and the nukta (़ of ज़, ख़, फ़) goes, as Whisper writes them; in Russian ё is е.
/// A nukta that makes another sound stays: ड़ and ढ़ are not ड and ढ. In Chinese a
/// Traditional character is its Simplified character: many books are in Traditional
/// characters, and Whisper writes Simplified characters.
fn fold(lang: &str, text: &str) -> String {
    match lang {
        "hi" => {
            // In NFD every nukta is its own mark (U+093C) after its letter.
            let chars: Vec<char> = text.nfd().collect();
            let mut out = String::with_capacity(text.len());
            for (i, &c) in chars.iter().enumerate() {
                match c {
                    '\u{901}' => out.push('\u{902}'),
                    '\u{93C}' if i > 0 && !matches!(chars[i - 1], '\u{921}' | '\u{922}') => {}
                    _ => out.push(c),
                }
            }
            out
        }
        "ru" => text.replace('ё', "е").replace('Ё', "Е"),
        "zh" => fast2s::convert(text),
        _ => text.to_owned(),
    }
}

/// Two numbers in a row, the first of one or two digits and the second of two, are one
/// number: a time ("3:15", "three fifteen", "315") or a year ("nineteen eighty-four").
fn join_numbers(words: Vec<String>) -> Vec<String> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    for w in words {
        if let Some(last) = out.last_mut()
            && digits(last)
            && last.len() <= 2
            && digits(&w)
            && w.len() == 2
        {
            last.push_str(&w);
            continue;
        }
        out.push(w);
    }
    out
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’' | 'ʼ' | '‘')
}

/// The tokens of `text`: runs of letters and runs of digits, in lower case. An
/// apostrophe joins its neighbours ("qu'il" is "quil"). A single "h" between two numbers
/// goes ("3h15" is "3 15").
fn tokens(text: &str) -> Vec<String> {
    let text: String = text.nfc().collect::<String>().to_lowercase();
    let mut out: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut digits = false;
    let flush = |word: &mut String, out: &mut Vec<String>| {
        if !word.is_empty() {
            out.push(std::mem::take(word));
        }
    };
    for c in text.chars() {
        if c.is_ascii_digit() {
            if !digits {
                flush(&mut word, &mut out);
            }
            digits = true;
            word.push(c);
        } else if c.is_alphanumeric() || (is_combining_mark(c) && !word.is_empty()) {
            if digits {
                flush(&mut word, &mut out);
            }
            digits = false;
            word.push(c);
        } else if is_apostrophe(c) && !word.is_empty() && !digits {
            // Joins the two sides of the apostrophe.
        } else {
            flush(&mut word, &mut out);
            digits = false;
        }
    }
    flush(&mut word, &mut out);
    let is_number = |s: Option<&String>| s.is_some_and(|s| s.chars().all(|c| c.is_ascii_digit()));
    let mut kept = Vec::with_capacity(out.len());
    for (i, t) in out.iter().enumerate() {
        if t == "h" && i > 0 && is_number(out.get(i - 1)) && is_number(out.get(i + 1)) {
            continue;
        }
        kept.push(t.clone());
    }
    kept
}

/// What a number word does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Morpheme {
    /// A value below 1000 that adds: "four", "forty", "trescientos".
    Value(u64),
    /// "hundred": multiplies what comes before it.
    Hundred,
    /// "thousand", "million": closes a group.
    Scale(u64),
}

fn lexicon(lang: &str) -> &'static [(&'static str, Morpheme)] {
    use Morpheme::{Hundred, Scale, Value as V};
    match lang {
        "en" => &[
            ("zero", V(0)),
            ("one", V(1)),
            ("two", V(2)),
            ("three", V(3)),
            ("four", V(4)),
            ("five", V(5)),
            ("six", V(6)),
            ("seven", V(7)),
            ("eight", V(8)),
            ("nine", V(9)),
            ("ten", V(10)),
            ("eleven", V(11)),
            ("twelve", V(12)),
            ("thirteen", V(13)),
            ("fourteen", V(14)),
            ("fifteen", V(15)),
            ("sixteen", V(16)),
            ("seventeen", V(17)),
            ("eighteen", V(18)),
            ("nineteen", V(19)),
            ("twenty", V(20)),
            ("thirty", V(30)),
            ("forty", V(40)),
            ("fifty", V(50)),
            ("sixty", V(60)),
            ("seventy", V(70)),
            ("eighty", V(80)),
            ("ninety", V(90)),
            ("hundred", Hundred),
            ("thousand", Scale(1000)),
            ("million", Scale(1_000_000)),
        ],
        "fr" => &[
            ("zéro", V(0)),
            ("un", V(1)),
            ("une", V(1)),
            ("deux", V(2)),
            ("trois", V(3)),
            ("quatre", V(4)),
            ("cinq", V(5)),
            ("six", V(6)),
            ("sept", V(7)),
            ("huit", V(8)),
            ("neuf", V(9)),
            ("dix", V(10)),
            ("onze", V(11)),
            ("douze", V(12)),
            ("treize", V(13)),
            ("quatorze", V(14)),
            ("quinze", V(15)),
            ("seize", V(16)),
            ("vingt", V(20)),
            ("vingts", V(20)),
            ("trente", V(30)),
            ("quarante", V(40)),
            ("cinquante", V(50)),
            ("soixante", V(60)),
            ("cent", Hundred),
            ("cents", Hundred),
            ("mille", Scale(1000)),
            ("million", Scale(1_000_000)),
            ("millions", Scale(1_000_000)),
        ],
        "es" => &[
            ("cero", V(0)),
            ("uno", V(1)),
            ("un", V(1)),
            ("una", V(1)),
            ("dos", V(2)),
            ("tres", V(3)),
            ("cuatro", V(4)),
            ("cinco", V(5)),
            ("seis", V(6)),
            ("siete", V(7)),
            ("ocho", V(8)),
            ("nueve", V(9)),
            ("diez", V(10)),
            ("once", V(11)),
            ("doce", V(12)),
            ("trece", V(13)),
            ("catorce", V(14)),
            ("quince", V(15)),
            ("dieciséis", V(16)),
            ("diecisiete", V(17)),
            ("dieciocho", V(18)),
            ("diecinueve", V(19)),
            ("veinte", V(20)),
            ("veintiuno", V(21)),
            ("veintiún", V(21)),
            ("veintiuna", V(21)),
            ("veintidós", V(22)),
            ("veintitrés", V(23)),
            ("veinticuatro", V(24)),
            ("veinticinco", V(25)),
            ("veintiséis", V(26)),
            ("veintisiete", V(27)),
            ("veintiocho", V(28)),
            ("veintinueve", V(29)),
            ("treinta", V(30)),
            ("cuarenta", V(40)),
            ("cincuenta", V(50)),
            ("sesenta", V(60)),
            ("setenta", V(70)),
            ("ochenta", V(80)),
            ("noventa", V(90)),
            ("cien", V(100)),
            ("ciento", V(100)),
            ("doscientos", V(200)),
            ("doscientas", V(200)),
            ("trescientos", V(300)),
            ("trescientas", V(300)),
            ("cuatrocientos", V(400)),
            ("cuatrocientas", V(400)),
            ("quinientos", V(500)),
            ("quinientas", V(500)),
            ("seiscientos", V(600)),
            ("seiscientas", V(600)),
            ("setecientos", V(700)),
            ("setecientas", V(700)),
            ("ochocientos", V(800)),
            ("ochocientas", V(800)),
            ("novecientos", V(900)),
            ("novecientas", V(900)),
            ("mil", Scale(1000)),
            ("millón", Scale(1_000_000)),
            ("millones", Scale(1_000_000)),
        ],
        "pt" => &[
            ("zero", V(0)),
            ("um", V(1)),
            ("uma", V(1)),
            ("dois", V(2)),
            ("duas", V(2)),
            ("três", V(3)),
            ("quatro", V(4)),
            ("cinco", V(5)),
            ("seis", V(6)),
            ("sete", V(7)),
            ("oito", V(8)),
            ("nove", V(9)),
            ("dez", V(10)),
            ("onze", V(11)),
            ("doze", V(12)),
            ("treze", V(13)),
            ("catorze", V(14)),
            ("quatorze", V(14)),
            ("quinze", V(15)),
            ("dezesseis", V(16)),
            ("dezasseis", V(16)),
            ("dezessete", V(17)),
            ("dezassete", V(17)),
            ("dezoito", V(18)),
            ("dezenove", V(19)),
            ("dezanove", V(19)),
            ("vinte", V(20)),
            ("trinta", V(30)),
            ("quarenta", V(40)),
            ("cinquenta", V(50)),
            ("sessenta", V(60)),
            ("setenta", V(70)),
            ("oitenta", V(80)),
            ("noventa", V(90)),
            ("cem", V(100)),
            ("cento", V(100)),
            ("duzentos", V(200)),
            ("duzentas", V(200)),
            ("trezentos", V(300)),
            ("trezentas", V(300)),
            ("quatrocentos", V(400)),
            ("quatrocentas", V(400)),
            ("quinhentos", V(500)),
            ("quinhentas", V(500)),
            ("seiscentos", V(600)),
            ("seiscentas", V(600)),
            ("setecentos", V(700)),
            ("setecentas", V(700)),
            ("oitocentos", V(800)),
            ("oitocentas", V(800)),
            ("novecentos", V(900)),
            ("novecentas", V(900)),
            ("mil", Scale(1000)),
            ("milhão", Scale(1_000_000)),
            ("milhões", Scale(1_000_000)),
        ],
        "sv" => &[
            ("noll", V(0)),
            ("en", V(1)),
            ("ett", V(1)),
            ("två", V(2)),
            ("tre", V(3)),
            ("fyra", V(4)),
            ("fem", V(5)),
            ("sex", V(6)),
            ("sju", V(7)),
            ("åtta", V(8)),
            ("nio", V(9)),
            ("tio", V(10)),
            ("elva", V(11)),
            ("tolv", V(12)),
            ("tretton", V(13)),
            ("fjorton", V(14)),
            ("femton", V(15)),
            ("sexton", V(16)),
            ("sjutton", V(17)),
            ("arton", V(18)),
            ("aderton", V(18)),
            ("nitton", V(19)),
            ("tjugo", V(20)),
            ("trettio", V(30)),
            ("fyrtio", V(40)),
            ("femtio", V(50)),
            ("sextio", V(60)),
            ("sjuttio", V(70)),
            ("åttio", V(80)),
            ("nittio", V(90)),
            ("hundra", Hundred),
            ("tusen", Scale(1000)),
            ("miljon", Scale(1_000_000)),
            ("miljoner", Scale(1_000_000)),
        ],
        // Russian in the nominative, with ё as е (`fold`): "триста" is "300", as Whisper
        // writes it.
        "ru" => &[
            ("ноль", V(0)),
            ("один", V(1)),
            ("одна", V(1)),
            ("одно", V(1)),
            ("два", V(2)),
            ("две", V(2)),
            ("три", V(3)),
            ("четыре", V(4)),
            ("пять", V(5)),
            ("шесть", V(6)),
            ("семь", V(7)),
            ("восемь", V(8)),
            ("девять", V(9)),
            ("десять", V(10)),
            ("одиннадцать", V(11)),
            ("двенадцать", V(12)),
            ("тринадцать", V(13)),
            ("четырнадцать", V(14)),
            ("пятнадцать", V(15)),
            ("шестнадцать", V(16)),
            ("семнадцать", V(17)),
            ("восемнадцать", V(18)),
            ("девятнадцать", V(19)),
            ("двадцать", V(20)),
            ("тридцать", V(30)),
            ("сорок", V(40)),
            ("пятьдесят", V(50)),
            ("шестьдесят", V(60)),
            ("семьдесят", V(70)),
            ("восемьдесят", V(80)),
            ("девяносто", V(90)),
            ("сто", V(100)),
            ("двести", V(200)),
            ("триста", V(300)),
            ("четыреста", V(400)),
            ("пятьсот", V(500)),
            ("шестьсот", V(600)),
            ("семьсот", V(700)),
            ("восемьсот", V(800)),
            ("девятьсот", V(900)),
            ("тысяча", Scale(1000)),
            ("тысячи", Scale(1000)),
            ("тысяч", Scale(1000)),
            ("миллион", Scale(1_000_000)),
            ("миллиона", Scale(1_000_000)),
            ("миллионов", Scale(1_000_000)),
        ],
        _ => &[],
    }
}

/// The word that joins two parts of a number: "forty and two" does not occur, but "two
/// thousand and twelve", "vingt et un", "cuarenta y dos", and "quarenta e dois" do.
fn connector(lang: &str) -> Option<&'static str> {
    match lang {
        "en" => Some("and"),
        "fr" => Some("et"),
        "es" => Some("y"),
        "pt" => Some("e"),
        _ => None,
    }
}

/// The morphemes of one word: the word itself, or, in Swedish, the parts of a compound
/// ("nittonhundraåttiofyra"). `None` if the word is not a number word.
fn morphemes(lang: &str, word: &str) -> Option<Vec<Morpheme>> {
    if lang == "nl" {
        return dutch_morphemes(word);
    }
    let lex = lexicon(lang);
    if let Some((_, m)) = lex.iter().find(|(w, _)| *w == word) {
        return Some(vec![*m]);
    }
    if lang != "sv" {
        return None;
    }
    let mut out = Vec::new();
    let mut rest = word;
    while !rest.is_empty() {
        let (w, m) = lex
            .iter()
            .filter(|(w, _)| rest.starts_with(w))
            .max_by_key(|(w, _)| w.len())?;
        out.push(*m);
        rest = &rest[w.len()..];
    }
    Some(out)
}

/// The parts of a Dutch number word. Dutch writes a number below a million as one word
/// ("achttienhonderdvijftien", "tweeëntwintig"), the unit before the tens. The article
/// "een" alone stays a word.
fn dutch_morphemes(word: &str) -> Option<Vec<Morpheme>> {
    match word {
        "honderd" => Some(vec![Morpheme::Hundred]),
        "duizend" => Some(vec![Morpheme::Scale(1000)]),
        "miljoen" => Some(vec![Morpheme::Scale(1_000_000)]),
        "een" | "één" => None,
        _ => dutch_number(word).map(|n| vec![Morpheme::Value(n)]),
    }
}

/// The value of a Dutch number word below a million.
fn dutch_number(word: &str) -> Option<u64> {
    // Not UI text: Dutch number words, data of the check.
    let split = |word: &str, scale: &str| -> Option<(u64, u64)> {
        let at = word.find(scale)?;
        let (head, tail) = (&word[..at], &word[at + scale.len()..]);
        let high = if head.is_empty() {
            Some(1)
        } else {
            dutch_number(head)
        }?;
        let low = if tail.is_empty() {
            Some(0)
        } else {
            dutch_number(tail)
        }?;
        Some((high, low))
    };
    if let Some((high, low)) = split(word, "duizend") {
        return Some(high * 1000 + low);
    }
    if let Some((high, low)) = split(word, "honderd") {
        return Some(high * 100 + low);
    }
    const SMALL: [&str; 20] = [
        "nul",
        "een",
        "twee",
        "drie",
        "vier",
        "vijf",
        "zes",
        "zeven",
        "acht",
        "negen",
        "tien",
        "elf",
        "twaalf",
        "dertien",
        "veertien",
        "vijftien",
        "zestien",
        "zeventien",
        "achttien",
        "negentien",
    ];
    const TENS: [&str; 8] = [
        "twintig", "dertig", "veertig", "vijftig", "zestig", "zeventig", "tachtig", "negentig",
    ];
    if let Some(n) = SMALL
        .iter()
        .position(|w| *w == word)
        .or_else(|| (word == "één").then_some(1))
    {
        return Some(n as u64);
    }
    for (t, tens) in (2u64..).zip(TENS) {
        let Some(head) = word.strip_suffix(tens) else {
            continue;
        };
        if head.is_empty() {
            return Some(t * 10);
        }
        let unit = head
            .strip_suffix("ën")
            .or_else(|| head.strip_suffix("en"))?;
        let unit = SMALL[1..10].iter().position(|w| *w == unit)? as u64 + 1;
        return Some(t * 10 + unit);
    }
    None
}

/// A number that is read word by word.
#[derive(Debug, Default)]
struct Reading {
    total: u64,
    group: u64,
    last: Option<Morpheme>,
    /// The smallest scale so far, 0 before the first.
    scale: u64,
}

impl Reading {
    /// Whether `m` continues the number.
    fn takes(&self, lang: &str, m: Morpheme) -> bool {
        let Some(last) = self.last else {
            return true;
        };
        match m {
            Morpheme::Scale(s) => self.scale == 0 || s < self.scale,
            Morpheme::Hundred => self.group < 100,
            Morpheme::Value(v) => {
                if self.group == 0 {
                    return true;
                }
                match last {
                    Morpheme::Hundred | Morpheme::Scale(_) => true,
                    Morpheme::Value(l) if l >= 100 => self.group.is_multiple_of(100) && v < 100,
                    Morpheme::Value(l) => {
                        let tens = l >= 20 && l.is_multiple_of(10);
                        (tens && v < 10 && v > 0)
                            || (lang == "fr" && (l == 60 || l == 80) && (10..20).contains(&v))
                            || (lang == "fr" && l == 10 && (7..10).contains(&v))
                            || (lang == "fr" && l == 4 && v == 20)
                    }
                }
            }
        }
    }

    fn add(&mut self, lang: &str, m: Morpheme) {
        match m {
            Morpheme::Scale(s) => {
                self.total += self.group.max(1) * s;
                self.group = 0;
                self.scale = s;
            }
            Morpheme::Hundred => self.group = self.group.max(1) * 100,
            Morpheme::Value(v) => {
                if lang == "fr" && v == 20 && self.last == Some(Morpheme::Value(4)) {
                    self.group = self.group - 4 + 80;
                    self.last = Some(Morpheme::Value(80));
                    return;
                }
                self.group += v;
            }
        }
        self.last = Some(m);
    }

    fn value(&self) -> u64 {
        self.total + self.group
    }
}

/// The words with each run of number words as digits.
fn numbers(lang: &str, words: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let Some(first) = morphemes(lang, &words[i]) else {
            out.push(words[i].clone());
            i += 1;
            continue;
        };
        // One run of number words: one or more numbers.
        let mut values = Vec::new();
        let mut reading = Reading::default();
        let mut pending = first;
        loop {
            for m in pending {
                if !reading.takes(lang, m) {
                    values.push(reading.value());
                    reading = Reading::default();
                }
                reading.add(lang, m);
            }
            i += 1;
            let next = words.get(i).and_then(|w| morphemes(lang, w));
            if let Some(next) = next {
                pending = next;
                continue;
            }
            // A connector between two parts of one number.
            let joined = connector(lang).is_some_and(|c| words.get(i).is_some_and(|w| w == c));
            if joined
                && let Some(after) = words.get(i + 1).and_then(|w| morphemes(lang, w))
                && after.first().is_some_and(|&m| reading.takes(lang, m))
            {
                i += 1;
                pending = after;
                continue;
            }
            break;
        }
        values.push(reading.value());
        out.extend(values.iter().map(u64::to_string));
    }
    out
}

/// One difference between the reference and what was heard.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Edit {
    Substituted(String, String),
    Deleted(String),
    Inserted(String),
}

/// The alignment of two word lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alignment {
    /// The words of the reference.
    pub reference: usize,
    /// The differences, in the order of the text.
    pub edits: Vec<Edit>,
}

impl Alignment {
    pub fn errors(&self) -> usize {
        self.edits.len()
    }
}

/// One step of an alignment: a word of the reference (index `i`) and a word heard
/// (index `j`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Same(usize, usize),
    Substituted(usize, usize),
    Deleted(usize),
    Inserted(usize),
}

/// The alignment of `heard` with `reference` that has the fewest edits, as steps in the
/// order of the text.
pub fn steps(reference: &[String], heard: &[String]) -> Vec<Step> {
    let (n, m) = (reference.len(), heard.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let same = reference[i - 1] == heard[j - 1];
            d[i][j] = (d[i - 1][j - 1] + usize::from(!same))
                .min(d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1);
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 {
            let same = reference[i - 1] == heard[j - 1];
            if d[i][j] == d[i - 1][j - 1] + usize::from(!same) {
                out.push(if same {
                    Step::Same(i - 1, j - 1)
                } else {
                    Step::Substituted(i - 1, j - 1)
                });
                i -= 1;
                j -= 1;
                continue;
            }
        }
        if i > 0 && d[i][j] == d[i - 1][j] + 1 {
            out.push(Step::Deleted(i - 1));
            i -= 1;
        } else {
            out.push(Step::Inserted(j - 1));
            j -= 1;
        }
    }
    out.reverse();
    out
}

/// The edit of a step, if the step is one.
pub fn edit(step: Step, reference: &[String], heard: &[String]) -> Option<Edit> {
    match step {
        Step::Same(..) => None,
        Step::Substituted(i, j) => Some(Edit::Substituted(reference[i].clone(), heard[j].clone())),
        Step::Deleted(i) => Some(Edit::Deleted(reference[i].clone())),
        Step::Inserted(j) => Some(Edit::Inserted(heard[j].clone())),
    }
}

/// The heard words with each run of two or three words that Whisper wrote apart joined
/// into one word, if the run together is a word of the reference and the reference does
/// not have the run apart: "sinaas appels" is "sinaasappels", "val di mora" is
/// "valdimora". A compound that Whisper splits is an error of the check, not of the
/// voice (`docs/reading/listening-checks.md`, "Reading of the results").
pub fn join_split(reference: &[String], heard: Vec<String>) -> Vec<String> {
    let apart = |run: &[String]| reference.windows(run.len()).any(|w| w == run);
    let mut out = Vec::with_capacity(heard.len());
    let mut i = 0;
    'words: while i < heard.len() {
        for len in [3, 2] {
            let Some(run) = heard.get(i..i + len) else {
                continue;
            };
            let joined = run.concat();
            if reference.contains(&joined) && !apart(run) {
                out.push(joined);
                i += len;
                continue 'words;
            }
        }
        out.push(heard[i].clone());
        i += 1;
    }
    out
}

/// The alignment of `heard` with `reference` that has the fewest edits.
pub fn align(reference: &[String], heard: &[String]) -> Alignment {
    Alignment {
        reference: reference.len(),
        edits: steps(reference, heard)
            .into_iter()
            .filter_map(|step| edit(step, reference, heard))
            .collect(),
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
