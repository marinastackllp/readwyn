//! The automatic voice of an English book: the variety of English that it speaks.
//!
//! [`detect`] reads the evidence of one book: its language tag, its ISBNs, its publisher,
//! and its text. It decides in this order, and the first rule that holds wins:
//!
//! 1. The setting: dense Australian, Canadian, or Indian words in the text ("arvo",
//!    "toque", "lakh"). The words of the speakers win over the edition. Australian or
//!    Canadian words need five words of at least two kinds; Indian words need ten words
//!    of at least three kinds.
//! 2. An Indian ISBN (registration group 978-81 or 978-93), or a "first published in
//!    India" line.
//! 3. American spelling ("color", "center"): "-or" and "-er" at 80 % or more of at least
//!    20 variant words gives en-US.
//! 4. A language tag with a region other than US or GB, an Australian or Canadian ISBN
//!    publisher prefix, an Australian or Canadian publisher, or a "first published in
//!    Australia" or "first published in Canada" line. A Canadian ISBN, publisher, or line on a text in British house
//!    style (single quotes) does not count: multinational houses share them. A "first
//!    published in" line that names New Zealand gives en-NZ.
//! 5. Canadian house style (British "-our" with "-ize" and double quotes) with Canadian
//!    words or places: en-CA. Canadian house style without Canadian words or places
//!    decides nothing, and no later step runs.
//! 6. British spelling ("colour", "centre"): en-GB.
//! 7. A British language tag, ISBN prefix, publisher, or "first published in" line, unless
//!    a "first published in" line names the US: then nothing decides.
//!
//! Otherwise nothing decides, and the system voice of the language speaks.
//!
//! The word lists and the publisher prefixes are Readwyn's own selection.

use ryn_api::VoiceSource;

/// The version of the rules. A book detected with an older version is detected again.
pub const RULES: u32 = 1;

#[derive(Debug, Clone, Default)]
pub struct Evidence<'a> {
    /// The language tags of the book file, as the file has them ("en-AU", "eng").
    pub languages: &'a [String],
    /// The ISBN-13s of the book, digits only.
    pub isbns: &'a [String],
    pub publisher: Option<&'a str>,
    pub text: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variety {
    pub tag: String,
    pub source: VoiceSource,
}

// Spelling: each stem takes a British ending ("-our", "-ise") or an American one ("-or",
// "-ize"), then one of the suffixes. The suffixes keep derived forms ("colourful") and
// leave out forms that both varieties spell alike ("honorary", "humorous").
const OUR_STEMS: &[&str] = &[
    "col", "fav", "hon", "neighb", "behavi", "hum", "harb", "rum", "flav", "vap", "sav", "parl",
    "arm", "od", "endeav", "val", "clam", "splend", "ard", "rig", "cand", "ferv", "tum", "savi",
];
const OUR_SUFFIXES: &[&str] = &[
    "", "s", "ed", "ing", "ite", "ites", "able", "ably", "ful", "fully", "less", "er", "ers",
    "hood", "hoods", "al", "ally",
];
const IZE_STEMS: &[&str] = &[
    "real",
    "organ",
    "recogn",
    "critic",
    "apolog",
    "emphas",
    "special",
    "final",
    "character",
    "civil",
    "author",
    "symbol",
    "summar",
    "memor",
    "minim",
    "util",
    "sympath",
    "agon",
    "terror",
    "scrutin",
    "satir",
    "mesmer",
    "fertil",
    "legal",
    "neutral",
    "normal",
    "visual",
    "central",
    "general",
    "mobil",
    "modern",
    "global",
    "standard",
    "categor",
    "prior",
    "stabil",
    "privat",
    "capital",
    "idol",
    "ideal",
    "harmon",
    "colon",
    "patron",
    "tantal",
    "vandal",
    "hospital",
    "familiar",
    "fantas",
    "jeopard",
    "trivial",
    "vocal",
    "steril",
];
const IZE_SUFFIXES: &[&str] = &["e", "es", "ed", "ing", "ation", "ations", "er", "ers"];
const YSE_STEMS: &[&str] = &["anal", "paral", "catal"];
const YSE_SUFFIXES: &[&str] = &["e", "es", "ed", "ing"];
/// Words in "-re" that American spelling writes "-er".
const RE_PAIRS: &[(&str, &str)] = &[
    ("centre", "center"),
    ("centres", "centers"),
    ("theatre", "theater"),
    ("theatres", "theaters"),
    ("fibre", "fiber"),
    ("sombre", "somber"),
    ("spectre", "specter"),
    ("lustre", "luster"),
    ("litre", "liter"),
    ("litres", "liters"),
    ("sabre", "saber"),
    ("meagre", "meager"),
    ("metres", "meters"),
];

// Words of the setting and its speakers, case-sensitive: "ute" is a word, "Ute" a name.
const AUSTRALIAN: &[&str] = &[
    "arvo",
    "servo",
    "bottle-o",
    "dunny",
    "doona",
    "esky",
    "ute",
    "utes",
    "mozzie",
    "mozzies",
    "g'day",
    "dinkum",
    "bogan",
    "bogans",
    "larrikin",
    "larrikins",
    "stubbie",
    "stubbies",
    "billabong",
    "jackaroo",
    "jumbuck",
    "swagman",
    "drongo",
    "sanga",
    "smoko",
    "cozzie",
    "cozzies",
    "cossie",
    "maccas",
    "ocker",
];
const CANADIAN: &[&str] = &[
    "toque",
    "toques",
    "tuque",
    "loonie",
    "loonies",
    "toonie",
    "toonies",
    "double-double",
    "chesterfield",
    "washroom",
    "washrooms",
    "poutine",
    "mountie",
    "mounties",
    "RCMP",
    "eavestrough",
];
const INDIAN: &[&str] = &[
    "lakh",
    "lakhs",
    "crore",
    "crores",
    "yaar",
    "rupee",
    "rupees",
    "bhai",
    "didi",
    "dhaba",
    "chappal",
    "chappals",
    "dupatta",
    "kurta",
    "saree",
    "paise",
    "bindi",
    "ghee",
    "rickshaw",
    "rickshaws",
    "bhaiya",
];
/// Canadian places: weak support for a Canadian house style only.
// Not UI text: names in the text and the metadata of a book, data that the choice of the variety of English reads.
const CANADIAN_PLACES: &[&str] = &[
    "Toronto",
    "Ontario",
    "Quebec",
    "Montreal",
    "Vancouver",
    "Saskatchewan",
    "Manitoba",
    "Alberta",
    "Winnipeg",
    "Calgary",
    "Ottawa",
];

// ISBN publisher prefixes (registration group and registrant) of one country, from
// catalogue records. A prefix that one multinational publisher shares across countries,
// such as Penguin's 978-0-14, is not here.
// Not UI text: names in the text and the metadata of a book, data that the choice of the variety of English reads.
const AUSTRALIAN_ISBNS: &[&str] = &[
    "9780646", "9780645", "9780648", "9780642", "9780643", "97814607", "97807322",
];
// Not UI text: names in the text and the metadata of a book, data that the choice of the variety of English reads.
const CANADIAN_ISBNS: &[&str] = &["97814434", "97807352", "978177"];
// Not UI text: names in the text and the metadata of a book, data that the choice of the variety of English reads.
const BRITISH_ISBNS: &[&str] = &["9780241", "97814059", "97814735", "97814481", "978000"];

// Not UI text: names in the text and the metadata of a book, data that the choice of the variety of English reads.
const AUSTRALIAN_PUBLISHERS: &[&str] = &[
    "allen & unwin",
    "allen and unwin",
    "text publishing",
    "scribe publications",
    "university of queensland press",
    "pan macmillan australia",
    "penguin random house australia",
    "penguin books australia",
    "harpercollins australia",
    "hachette australia",
    "pty ltd",
    "pty. ltd",
];
// Not UI text: names in the text and the metadata of a book, data that the choice of the variety of English reads.
const CANADIAN_PUBLISHERS: &[&str] = &[
    "mcclelland",
    "house of anansi",
    "coach house",
    "ecw press",
    "penguin random house canada",
    "penguin canada",
    "random house canada",
    "harpercollins canada",
    "knopf canada",
    "doubleday canada",
    "vintage canada",
    "goose lane",
    "arsenal pulp",
    "douglas & mcintyre",
];
// Not UI text: names in the text and the metadata of a book, data that the choice of the variety of English reads.
const BRITISH_PUBLISHERS: &[&str] = &[
    "penguin books ltd",
    "penguin random house uk",
    "random house uk",
    "faber",
    "bloomsbury",
    "jonathan cape",
    "hamish hamilton",
    "chatto",
    "harvill",
    "fourth estate",
    "harpercollins uk",
    "harpercollins publishers ltd",
    "hodder",
    "headline",
    "canongate",
    "virago",
];
/// The country names of a "first published in" line, with their variety.
// Not UI text: names in the text and the metadata of a book, data that the choice of the variety of English reads.
const COUNTRIES: &[(&str, &str)] = &[
    ("great britain", "en-GB"),
    ("the united kingdom", "en-GB"),
    ("the uk", "en-GB"),
    ("britain", "en-GB"),
    ("england", "en-GB"),
    ("scotland", "en-GB"),
    ("australia", "en-AU"),
    ("new zealand", "en-NZ"),
    ("canada", "en-CA"),
    ("the united states", "en-US"),
    ("the usa", "en-US"),
    ("the us", "en-US"),
    ("america", "en-US"),
    ("india", "en-IN"),
];
/// The characters at each end of the text that hold the copyright page.
const FRONT_AND_BACK: usize = 30_000;

/// Counts of the text: the British and the American forms of each spelling class, the
/// opening quotes of dialogue, and the setting words of each variety.
#[derive(Debug, Default)]
struct Counts {
    our: (usize, usize),
    ise: (usize, usize),
    re: (usize, usize),
    single_quotes: usize,
    double_quotes: usize,
    australian: Words,
    canadian: Words,
    indian: Words,
    canadian_places: usize,
}

/// The hits of a word list: in all, and how many different words.
#[derive(Debug, Default)]
struct Words {
    hits: usize,
    distinct: Vec<&'static str>,
}

impl Words {
    fn add(&mut self, list: &[&'static str], word: &str) {
        if let Some(found) = list.iter().find(|w| **w == word) {
            self.hits += 1;
            if !self.distinct.contains(found) {
                self.distinct.push(found);
            }
        }
    }

    /// True if the words are dense enough to name the setting.
    fn dense(&self, hits: usize, distinct: usize) -> bool {
        self.hits >= hits && self.distinct.len() >= distinct
    }
}

/// `Some(true)` for the British form of a spelling class, `Some(false)` for the American
/// form, `None` if the word is not in the class.
fn form(
    word: &str,
    stems: &[&str],
    british: &str,
    american: &str,
    suffixes: &[&str],
) -> Option<bool> {
    for stem in stems {
        let Some(rest) = word.strip_prefix(stem) else {
            continue;
        };
        for (ending, is_british) in [(british, true), (american, false)] {
            if let Some(suffix) = rest.strip_prefix(ending)
                && suffixes.contains(&suffix)
            {
                return Some(is_british);
            }
        }
    }
    None
}

fn tally(pair: &mut (usize, usize), british: Option<bool>) {
    match british {
        Some(true) => pair.0 += 1,
        Some(false) => pair.1 += 1,
        None => {}
    }
}

fn count(text: &str) -> Counts {
    let mut counts = Counts::default();
    let mut word = String::new();
    let flush = |word: &mut String, counts: &mut Counts| {
        let token = word.trim_matches(|c| c == '\'' || c == '-');
        if !token.is_empty() {
            counts.australian.add(AUSTRALIAN, token);
            counts.canadian.add(CANADIAN, token);
            counts.indian.add(INDIAN, token);
            if CANADIAN_PLACES.contains(&token) {
                counts.canadian_places += 1;
            }
            for part in token.split('-') {
                let lower = part.to_lowercase();
                tally(
                    &mut counts.our,
                    form(&lower, OUR_STEMS, "our", "or", OUR_SUFFIXES),
                );
                tally(
                    &mut counts.ise,
                    form(&lower, IZE_STEMS, "is", "iz", IZE_SUFFIXES),
                );
                tally(
                    &mut counts.ise,
                    form(&lower, YSE_STEMS, "ys", "yz", YSE_SUFFIXES),
                );
                if let Some((_, _)) = RE_PAIRS.iter().find(|(uk, _)| *uk == lower) {
                    counts.re.0 += 1;
                } else if RE_PAIRS.iter().any(|(_, us)| *us == lower) {
                    counts.re.1 += 1;
                }
            }
        }
        word.clear();
    };
    let mut chars = text.chars().peekable();
    let mut previous = None;
    while let Some(c) = chars.next() {
        let before = previous.replace(c);
        if c.is_alphabetic() || ((c == '\'' || c == '\u{2019}' || c == '-') && !word.is_empty()) {
            word.push(if c == '\u{2019}' { '\'' } else { c });
            continue;
        }
        flush(&mut word, &mut counts);
        // An opening quote of dialogue: at the start, after white space, a dash, or a
        // bracket, and before a letter.
        if c == '\u{2018}' || c == '\u{201c}' {
            let after_break = before.is_none_or(|b: char| {
                b.is_whitespace() || matches!(b, '\u{2014}' | '\u{2013}' | '(')
            });
            let before_letter = chars.peek().is_some_and(|n| n.is_alphabetic());
            if after_break && before_letter {
                if c == '\u{2018}' {
                    counts.single_quotes += 1;
                } else {
                    counts.double_quotes += 1;
                }
            }
        }
    }
    flush(&mut word, &mut counts);
    counts
}

/// The share of the British forms, if there are at least `min` forms.
fn british_share(pair: (usize, usize), min: usize) -> Option<f64> {
    let total = pair.0 + pair.1;
    (total >= min && total > 0).then(|| pair.0 as f64 / total as f64)
}

/// The varieties that the "first published in" lines of the copyright page name.
fn first_published(text: &str) -> Vec<&'static str> {
    let chars: Vec<char> = text.chars().collect();
    let ends: String = if chars.len() > 2 * FRONT_AND_BACK {
        chars[..FRONT_AND_BACK]
            .iter()
            .chain(&[' '])
            .chain(&chars[chars.len() - FRONT_AND_BACK..])
            .collect()
    } else {
        chars.iter().collect()
    };
    let lower = ends.to_lowercase();
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("published ") {
        let start = from + at + "published ".len();
        // The rest of the sentence, up to 100 bytes: "in Great Britain by Penguin".
        let tail = &lower[start..];
        let end = tail
            .char_indices()
            .find(|(i, c)| *i >= 100 || *c == '\n' || *c == '.')
            .map_or(tail.len(), |(i, _)| i);
        let sentence = &tail[..end];
        for (name, variety) in COUNTRIES {
            // Not UI text: a phrase of the text of a book, data that the choice reads.
            let phrase = format!("in {name}");
            if let Some(pos) = sentence.find(&phrase) {
                let after = sentence[pos + phrase.len()..].chars().next();
                if after.is_none_or(|c| !c.is_alphanumeric()) && !found.contains(variety) {
                    found.push(*variety);
                    break;
                }
            }
        }
        from = start;
    }
    found
}

/// The language tag with a region of the book file, normalized: "en_ca" → "en-CA".
fn tagged_region(languages: &[String]) -> Option<String> {
    languages.iter().find_map(|tag| {
        let mut parts = tag.trim().split(['-', '_']);
        let primary = parts.next()?.to_ascii_lowercase();
        let region = parts.next()?.to_ascii_uppercase();
        (primary == "en" && region.len() == 2).then(|| format!("en-{region}"))
    })
}

fn has_prefix(isbns: &[String], prefixes: &[&str]) -> bool {
    isbns
        .iter()
        .any(|isbn| prefixes.iter().any(|p| isbn.starts_with(p)))
}

fn names(publisher: Option<&str>, list: &[&str]) -> bool {
    publisher.is_some_and(|p| {
        let p = p.to_lowercase();
        list.iter().any(|name| p.contains(name))
    })
}

pub fn detect(evidence: &Evidence) -> Option<Variety> {
    let found = |tag: &str, source| {
        Some(Variety {
            tag: tag.to_owned(),
            source,
        })
    };
    let counts = count(evidence.text);
    let published = first_published(evidence.text);

    // 1. The setting.
    if counts.indian.dense(10, 3) {
        return found("en-IN", VoiceSource::Setting);
    }
    let setting = [("en-AU", &counts.australian), ("en-CA", &counts.canadian)]
        .into_iter()
        .filter(|(_, words)| words.dense(5, 2))
        .max_by_key(|(_, words)| words.hits);
    if let Some((tag, _)) = setting {
        return found(tag, VoiceSource::Setting);
    }
    // 2. India.
    if has_prefix(evidence.isbns, &["97881", "97893"]) {
        return found("en-IN", VoiceSource::Isbn);
    }
    if published.contains(&"en-IN") {
        return found("en-IN", VoiceSource::Publisher);
    }
    // 3. American spelling: "-or" and "-er".
    let spelling = (counts.our.0 + counts.re.0, counts.our.1 + counts.re.1);
    let share = british_share(spelling, 20);
    if share.is_some_and(|s| s <= 0.2) {
        return found("en-US", VoiceSource::Spelling);
    }
    // 4. A tag, an ISBN, a publisher, or a "first published in" line of Australia or
    // Canada. A Canadian sign does not count on British house style.
    let british_style = share.is_some_and(|s| s >= 0.8);
    let single_quote_style = counts.single_quotes > counts.double_quotes;
    let canada_fits = !(british_style && single_quote_style);
    // No tool writes an Australian or Canadian tag by default: the tag is deliberate.
    if let Some(tag) = tagged_region(evidence.languages)
        && tag != "en-US"
        && tag != "en-GB"
    {
        return found(&tag, VoiceSource::LanguageTag);
    }
    let local = [
        ("en-AU", AUSTRALIAN_ISBNS, AUSTRALIAN_PUBLISHERS, true),
        ("en-CA", CANADIAN_ISBNS, CANADIAN_PUBLISHERS, canada_fits),
    ];
    for (tag, isbns, publishers, fits) in local {
        if !fits {
            continue;
        }
        if has_prefix(evidence.isbns, isbns) {
            return found(tag, VoiceSource::Isbn);
        }
        if names(evidence.publisher, publishers) || published.contains(&tag) {
            return found(tag, VoiceSource::Publisher);
        }
    }
    if published.contains(&"en-NZ") {
        return found("en-NZ", VoiceSource::Publisher);
    }
    // 5. Canadian house style: British "-our" with "-ize" and double quotes.
    let ize = british_share(counts.ise, 10).is_some_and(|s| s <= 0.2);
    let double_quote_style = has_double_quote_style(counts.double_quotes, counts.single_quotes);
    if british_style && ize && double_quote_style {
        if counts.canadian.hits >= 3 || counts.canadian_places >= 10 {
            return found("en-CA", VoiceSource::Spelling);
        }
        return None;
    }
    // 6. British spelling.
    if british_style {
        return found("en-GB", VoiceSource::Spelling);
    }
    // 7. A British tag, ISBN, publisher, or "first published in" line, unless an
    // American line contradicts it.
    if published.contains(&"en-US") {
        return None;
    }
    if tagged_region(evidence.languages).as_deref() == Some("en-GB") {
        return found("en-GB", VoiceSource::LanguageTag);
    }
    if has_prefix(evidence.isbns, BRITISH_ISBNS) {
        return found("en-GB", VoiceSource::Isbn);
    }
    if names(evidence.publisher, BRITISH_PUBLISHERS) || published.contains(&"en-GB") {
        return found("en-GB", VoiceSource::Publisher);
    }
    None
}

/// Canadian house style quotes with double quotes: at least four for each single quote.
fn has_double_quote_style(double_quotes: usize, single_quotes: usize) -> bool {
    double_quotes >= single_quotes.max(1).saturating_mul(4)
}

#[cfg(test)]
#[path = "variety_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "variety_quote_style_panic_tests.rs"]
mod quote_style_panic_tests;
