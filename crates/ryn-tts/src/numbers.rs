//! espeak-ng and Kokoro English read numbers themselves. The MIT phonemizers and Pocket TTS get
//! words: `piper-plus-g2p` reads no digits in Spanish, French, Portuguese, and Swedish, and its
//! English rules run a number together ("42" as one word).

use ryn_parse::roman::roman;

/// espeak-ng reads a year as an amount ("one thousand eight hundred forty-two").
pub fn years(text: &str, tag: &str) -> String {
    if crate::catalog::primary(tag) == "nl" {
        return each_year(text, nl_year);
    }
    let Some(lang) = Lang::of(tag).filter(|lang| lang.reads_years()) else {
        return text.to_owned();
    };
    each_year(text, |n| year(n, lang))
}

fn each_year(text: &str, words: impl Fn(u64) -> String) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i;
        while chars.get(i).is_some_and(char::is_ascii_digit) {
            i += 1;
        }
        let joined = |at: Option<&char>, beyond: Option<&char>| {
            at.is_some_and(|c| c.is_alphanumeric())
                || (at.is_some_and(|c| matches!(c, '.' | ',' | ':'))
                    && beyond.is_some_and(char::is_ascii_digit))
        };
        let before = start.checked_sub(1).and_then(|j| chars.get(j));
        let before_beyond = start.checked_sub(2).and_then(|j| chars.get(j));
        let part = joined(before, before_beyond) || joined(chars.get(i), chars.get(i + 1));
        let run: String = chars[start..i].iter().collect();
        match run.parse::<u64>() {
            Ok(n)
                if run.len() == 4
                    && !part
                    && !is_amount(&chars, start, i)
                    && (1100..2000).contains(&n) =>
            {
                out.push_str(&words(n));
            }
            _ => out.push_str(&run),
        }
    }
    out
}

/// misaki speaks the currency only if the number after the sign is in digits.
fn is_amount(chars: &[char], start: usize, end: usize) -> bool {
    let sign = |c: Option<&char>| c.is_some_and(|c| matches!(c, '$' | '£' | '€'));
    let before = match &chars[..start] {
        [before @ .., space] if space.is_whitespace() => before,
        before => before,
    };
    sign(before.last()) || sign(chars.get(end))
}

pub fn spell(text: &str, tag: &str) -> String {
    let Some(lang) = Lang::of(tag) else {
        return text.to_owned();
    };
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == ':'
            && i > 0
            && chars[i - 1].is_ascii_digit()
            && (1..3).all(|k| chars.get(i + k).is_some_and(char::is_ascii_digit))
        {
            out.push(' ');
            i += 1;
            continue;
        }
        if !chars[i].is_ascii_digit() || (i > 0 && chars[i - 1].is_alphanumeric()) {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let (number, grouped, end) = read_whole(&chars, i, lang);
        let mut spoken = match number {
            Some(n)
                if !grouped
                    && lang.reads_years()
                    && (1100..2000).contains(&n)
                    && !is_amount(&chars, i, end) =>
            {
                year(n, lang)
            }
            Some(n) => words_of(n, lang),
            None => digits(&chars[i..end], lang),
        };
        let mut next = end;
        if chars.get(end) == Some(&lang.decimal_mark())
            && chars.get(end + 1).is_some_and(char::is_ascii_digit)
        {
            let mut stop = end + 1;
            while chars.get(stop).is_some_and(char::is_ascii_digit) {
                stop += 1;
            }
            spoken.push(' ');
            spoken.push_str(lang.point());
            spoken.push(' ');
            spoken.push_str(&digits(&chars[end + 1..stop], lang));
            next = stop;
        }
        out.push_str(&spoken);
        i = next;
    }
    out
}

pub fn join_thousands(text: &str, tag: &str) -> String {
    let marks = match (Lang::of(tag), crate::catalog::primary(tag).as_str()) {
        (Some(lang), _) => lang.thousands(),
        (None, "nl") => &['.'],
        (None, "ru") => SPACES,
        _ => return text.to_owned(),
    };
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let (number, _, end) = read_groups(&chars, i, marks);
            out.push_str(&number);
            i = end;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

pub fn words(n: u64, tag: &str) -> String {
    match Lang::of(tag) {
        Some(lang) => words_of(n, lang),
        None => n.to_string(),
    }
}

const SPACES: &[char] = &[' ', '\u{a0}', '\u{202f}'];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lang {
    En,
    Es,
    Fr,
    PtBr,
    PtPt,
    Sv,
    De,
    It,
}

impl Lang {
    fn of(tag: &str) -> Option<Lang> {
        let mut parts = tag.split(['-', '_']);
        let primary = parts.next().unwrap_or_default().to_ascii_lowercase();
        let region = parts.next().unwrap_or_default().to_ascii_uppercase();
        Some(match primary.as_str() {
            "en" => Lang::En,
            "es" => Lang::Es,
            "fr" => Lang::Fr,
            "pt" if region == "PT" => Lang::PtPt,
            "pt" => Lang::PtBr,
            "sv" => Lang::Sv,
            "de" => Lang::De,
            "it" => Lang::It,
            _ => return None,
        })
    }

    fn reads_years(self) -> bool {
        matches!(self, Lang::En | Lang::Sv | Lang::De)
    }

    fn decimal_mark(self) -> char {
        if self == Lang::En { '.' } else { ',' }
    }

    fn thousands(self) -> &'static [char] {
        match self {
            Lang::En => &[','],
            Lang::Fr | Lang::Sv => SPACES,
            Lang::De => &['.', ' ', '\u{a0}', '\u{202f}', '\'', '’'],
            _ => &['.'],
        }
    }

    fn point(self) -> &'static str {
        match self {
            Lang::En => "point",
            Lang::Es => "coma",
            Lang::Fr => "virgule",
            Lang::PtBr | Lang::PtPt => "vírgula",
            Lang::Sv => "komma",
            // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
            Lang::De => "Komma",
            Lang::It => "virgola",
        }
    }
}

fn read_groups(chars: &[char], start: usize, marks: &[char]) -> (String, bool, usize) {
    let mut i = start;
    let mut text = String::new();
    while chars.get(i).is_some_and(char::is_ascii_digit) {
        text.push(chars[i]);
        i += 1;
    }
    let mut grouped = false;
    if text.len() <= 3
        && !text.starts_with('0')
        && let Some(sep) = chars.get(i)
        && marks.contains(sep)
    {
        while chars.get(i) == Some(sep)
            && (0..3).all(|k| chars.get(i + 1 + k).is_some_and(char::is_ascii_digit))
            && !chars.get(i + 4).is_some_and(char::is_ascii_digit)
        {
            text.extend(&chars[i + 1..i + 4]);
            i += 4;
            grouped = true;
        }
    }
    (text, grouped, i)
}

fn read_whole(chars: &[char], start: usize, lang: Lang) -> (Option<u64>, bool, usize) {
    let (text, grouped, end) = read_groups(chars, start, lang.thousands());
    // Two digits with a zero are a part of a time or a date ("08:30", "03.05.").
    let code = text.len() >= 3 && text.starts_with('0');
    let value = if text.len() <= 12 && !code {
        text.parse().ok()
    } else {
        None
    };
    (value, grouped, end)
}

fn digits(chars: &[char], lang: Lang) -> String {
    chars
        .iter()
        .filter_map(|c| c.to_digit(10))
        .map(|d| words_of(u64::from(d), lang))
        .collect::<Vec<_>>()
        .join(" ")
}

fn nl_below_hundred(n: u64) -> String {
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    const SMALL: [&str; 20] = [
        "",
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
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    const TENS: [&str; 10] = [
        "", "", "twintig", "dertig", "veertig", "vijftig", "zestig", "zeventig", "tachtig",
        "negentig",
    ];
    let n = n as usize;
    match n {
        0..20 => SMALL[n].to_owned(),
        _ if n.is_multiple_of(10) => TENS[n / 10].to_owned(),
        _ => {
            let unit = SMALL[n % 10];
            let and = if unit.ends_with('e') { "ën" } else { "en" };
            format!("{unit}{and}{}", TENS[n / 10])
        }
    }
}

fn nl_year(n: u64) -> String {
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    format!(
        "{}honderd{}",
        nl_below_hundred(n / 100),
        nl_below_hundred(n % 100)
    )
}

pub(crate) fn nl_ordinal(n: u64) -> Option<String> {
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    const SMALL: [&str; 20] = [
        "",
        "eerste",
        "tweede",
        "derde",
        "vierde",
        "vijfde",
        "zesde",
        "zevende",
        "achtste",
        "negende",
        "tiende",
        "elfde",
        "twaalfde",
        "dertiende",
        "veertiende",
        "vijftiende",
        "zestiende",
        "zeventiende",
        "achttiende",
        "negentiende",
    ];
    match n {
        1..20 => Some(SMALL[n as usize].to_owned()),
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        20..100 => Some(format!("{}ste", nl_below_hundred(n))),
        100..1000 => {
            let hundreds = match n / 100 {
                1 => String::new(),
                h => nl_below_hundred(h),
            };
            // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
            Some(match n % 100 {
                0 => format!("{hundreds}honderdste"),
                rest => format!("{hundreds}honderd{}", nl_ordinal(rest)?),
            })
        }
        _ => None,
    }
}

fn year(n: u64, lang: Lang) -> String {
    let (high, low) = (n / 100, n % 100);
    match lang {
        Lang::En => match low {
            // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
            0 => format!("{} hundred", en(high)),
            // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
            1..=9 => format!("{} oh {}", en(high), en(low)),
            _ => format!("{} {}", en(high), en(low)),
        },
        Lang::Sv => format!(
            // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
            "{}hundra{}",
            sv(high),
            if low == 0 { String::new() } else { sv(low) }
        ),
        Lang::De => format!(
            // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
            "{}hundert{}",
            de(high, false),
            if low == 0 {
                String::new()
            } else {
                de(low, true)
            }
        ),
        _ => words_of(n, lang),
    }
}

fn words_of(n: u64, lang: Lang) -> String {
    match lang {
        Lang::En => en(n),
        Lang::Es => es(n),
        Lang::Fr => fr(n),
        Lang::PtBr => pt(n, false),
        Lang::PtPt => pt(n, true),
        Lang::Sv => sv(n),
        Lang::De => de(n, true),
        Lang::It => it(n),
    }
}

fn scales(n: u64) -> [u64; 4] {
    [
        n / 1_000_000_000,
        n / 1_000_000 % 1000,
        n / 1000 % 1000,
        n % 1000,
    ]
}

const EN_ONES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const EN_TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

fn en_below_1000(n: u64) -> String {
    let (h, rest) = (n / 100, n % 100);
    let mut parts = Vec::new();
    if h > 0 {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        parts.push(format!("{} hundred", EN_ONES[h as usize]));
    }
    if rest > 0 {
        parts.push(if rest < 20 {
            EN_ONES[rest as usize].to_owned()
        } else if rest % 10 == 0 {
            EN_TENS[(rest / 10) as usize].to_owned()
        } else {
            format!(
                "{}-{}",
                EN_TENS[(rest / 10) as usize],
                EN_ONES[(rest % 10) as usize]
            )
        });
    }
    parts.join(" ")
}

fn en(n: u64) -> String {
    if n == 0 {
        return EN_ONES[0].to_owned();
    }
    let names = ["billion", "million", "thousand", ""];
    let mut parts = Vec::new();
    for (value, name) in scales(n).into_iter().zip(names) {
        if value > 0 {
            let group = en_below_1000(value);
            parts.push(if name.is_empty() {
                group
            } else {
                format!("{group} {name}")
            });
        }
    }
    parts.join(" ")
}

const ES_ONES: [&str; 30] = [
    "cero",
    "uno",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "once",
    "doce",
    "trece",
    "catorce",
    "quince",
    "dieciséis",
    "diecisiete",
    "dieciocho",
    "diecinueve",
    "veinte",
    "veintiuno",
    "veintidós",
    "veintitrés",
    "veinticuatro",
    "veinticinco",
    "veintiséis",
    "veintisiete",
    "veintiocho",
    "veintinueve",
];
const ES_TENS: [&str; 10] = [
    "",
    "",
    "veinte",
    "treinta",
    "cuarenta",
    "cincuenta",
    "sesenta",
    "setenta",
    "ochenta",
    "noventa",
];
const ES_HUNDREDS: [&str; 10] = [
    "",
    "ciento",
    "doscientos",
    "trescientos",
    "cuatrocientos",
    "quinientos",
    "seiscientos",
    "setecientos",
    "ochocientos",
    "novecientos",
];

fn es_below_1000(n: u64) -> String {
    if n == 100 {
        return "cien".to_owned();
    }
    let (h, rest) = (n / 100, n % 100);
    let mut parts = Vec::new();
    if h > 0 {
        parts.push(ES_HUNDREDS[h as usize].to_owned());
    }
    if rest > 0 {
        parts.push(if rest < 30 {
            ES_ONES[rest as usize].to_owned()
        } else if rest % 10 == 0 {
            ES_TENS[(rest / 10) as usize].to_owned()
        } else {
            format!(
                "{} y {}",
                ES_TENS[(rest / 10) as usize],
                ES_ONES[(rest % 10) as usize]
            )
        });
    }
    parts.join(" ")
}

fn es_apocope(words: String) -> String {
    if let Some(stem) = words.strip_suffix("veintiuno") {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        format!("{stem}veintiún")
    } else if let Some(stem) = words.strip_suffix("uno") {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        format!("{stem}un")
    } else {
        words
    }
}

fn es(n: u64) -> String {
    if n == 0 {
        return ES_ONES[0].to_owned();
    }
    let [billions, millions, thousands, rest] = scales(n);
    let mut parts = Vec::new();
    let millions_all = billions * 1000 + millions;
    if millions_all == 1 {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        parts.push("un millón".to_owned());
    } else if millions_all > 1 {
        let count = if millions_all >= 1000 {
            let high = millions_all / 1000;
            let low = millions_all % 1000;
            let mut s = if high == 1 {
                "mil".to_owned()
            } else {
                // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
                format!("{} mil", es_apocope(es_below_1000(high)))
            };
            if low > 0 {
                s.push(' ');
                s.push_str(&es_apocope(es_below_1000(low)));
            }
            s
        } else {
            es_apocope(es_below_1000(millions_all))
        };
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        parts.push(format!("{count} millones"));
    }
    if thousands == 1 {
        parts.push("mil".to_owned());
    } else if thousands > 1 {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        parts.push(format!("{} mil", es_apocope(es_below_1000(thousands))));
    }
    if rest > 0 {
        parts.push(es_below_1000(rest));
    }
    parts.join(" ")
}

const FR_ONES: [&str; 20] = [
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze",
    "douze", "treize", "quatorze", "quinze", "seize", "dix-sept", "dix-huit", "dix-neuf",
];
const FR_TENS: [&str; 7] = [
    "",
    "",
    "vingt",
    "trente",
    "quarante",
    "cinquante",
    "soixante",
];

fn fr_below_100(n: u64, last: bool) -> String {
    let n = n as usize;
    match n {
        0..=19 => FR_ONES[n].to_owned(),
        20..=69 => {
            let (t, u) = (n / 10, n % 10);
            match u {
                0 => FR_TENS[t].to_owned(),
                // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
                1 => format!("{} et un", FR_TENS[t]),
                _ => format!("{}-{}", FR_TENS[t], FR_ONES[u]),
            }
        }
        70..=79 => {
            let u = n - 60;
            if u == 11 {
                // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
                "soixante et onze".to_owned()
            } else {
                format!("soixante-{}", FR_ONES[u])
            }
        }
        80 => if last {
            "quatre-vingts"
        } else {
            "quatre-vingt"
        }
        .to_owned(),
        _ => format!("quatre-vingt-{}", FR_ONES[n - 80]),
    }
}

fn fr_below_1000(n: u64, last: bool) -> String {
    let (h, rest) = (n / 100, n % 100);
    let mut parts = Vec::new();
    match h {
        0 => {}
        1 => parts.push("cent".to_owned()),
        _ => parts.push(format!(
            "{} {}",
            FR_ONES[h as usize],
            if rest == 0 && last { "cents" } else { "cent" }
        )),
    }
    if rest > 0 {
        parts.push(fr_below_100(rest, last));
    }
    parts.join(" ")
}

fn fr(n: u64) -> String {
    if n == 0 {
        return FR_ONES[0].to_owned();
    }
    let [billions, millions, thousands, rest] = scales(n);
    let mut parts = Vec::new();
    for (value, one, many) in [
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        (billions, "un milliard", "milliards"),
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        (millions, "un million", "millions"),
    ] {
        if value == 1 {
            parts.push(one.to_owned());
        } else if value > 1 {
            parts.push(format!("{} {many}", fr_below_1000(value, true)));
        }
    }
    if thousands == 1 {
        parts.push("mille".to_owned());
    } else if thousands > 1 {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        parts.push(format!("{} mille", fr_below_1000(thousands, false)));
    }
    if rest > 0 {
        parts.push(fr_below_1000(rest, true));
    }
    parts.join(" ")
}

fn pt_ones(n: usize, european: bool) -> &'static str {
    const ONES: [&str; 20] = [
        "zero",
        "um",
        "dois",
        "três",
        "quatro",
        "cinco",
        "seis",
        "sete",
        "oito",
        "nove",
        "dez",
        "onze",
        "doze",
        "treze",
        "catorze",
        "quinze",
        "dezesseis",
        "dezessete",
        "dezoito",
        "dezenove",
    ];
    match (n, european) {
        (16, true) => "dezasseis",
        (17, true) => "dezassete",
        (19, true) => "dezanove",
        _ => ONES[n],
    }
}

const PT_TENS: [&str; 10] = [
    "",
    "",
    "vinte",
    "trinta",
    "quarenta",
    "cinquenta",
    "sessenta",
    "setenta",
    "oitenta",
    "noventa",
];
const PT_HUNDREDS: [&str; 10] = [
    "",
    "cento",
    "duzentos",
    "trezentos",
    "quatrocentos",
    "quinhentos",
    "seiscentos",
    "setecentos",
    "oitocentos",
    "novecentos",
];

fn pt_below_1000(n: u64, european: bool) -> String {
    if n == 100 {
        return "cem".to_owned();
    }
    let (h, rest) = (n / 100, n % 100);
    let mut parts = Vec::new();
    if h > 0 {
        parts.push(PT_HUNDREDS[h as usize].to_owned());
    }
    if rest > 0 {
        parts.push(if rest < 20 {
            pt_ones(rest as usize, european).to_owned()
        } else if rest % 10 == 0 {
            PT_TENS[(rest / 10) as usize].to_owned()
        } else {
            format!(
                "{} e {}",
                PT_TENS[(rest / 10) as usize],
                pt_ones((rest % 10) as usize, european)
            )
        });
    }
    parts.join(" e ")
}

fn pt(n: u64, european: bool) -> String {
    if n == 0 {
        return pt_ones(0, false).to_owned();
    }
    let [billions, millions, thousands, rest] = scales(n);
    let mut parts: Vec<String> = Vec::new();
    let (billion_one, billion_many) = if european {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        ("mil milhões", "mil milhões")
    } else {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        ("um bilhão", "bilhões")
    };
    if billions == 1 {
        parts.push(billion_one.to_owned());
    } else if billions > 1 {
        parts.push(format!(
            "{} {billion_many}",
            pt_below_1000(billions, european)
        ));
    }
    if millions == 1 {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        parts.push("um milhão".to_owned());
    } else if millions > 1 {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        parts.push(format!("{} milhões", pt_below_1000(millions, european)));
    }
    if thousands == 1 {
        parts.push("mil".to_owned());
    } else if thousands > 1 {
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        parts.push(format!("{} mil", pt_below_1000(thousands, european)));
    }
    if rest > 0 {
        let words = pt_below_1000(rest, european);
        if !parts.is_empty() && (rest < 100 || rest % 100 == 0) {
            parts.push(format!("e {words}"));
        } else {
            parts.push(words);
        }
    }
    parts.join(" ")
}

const SV_ONES: [&str; 20] = [
    "noll", "ett", "två", "tre", "fyra", "fem", "sex", "sju", "åtta", "nio", "tio", "elva", "tolv",
    "tretton", "fjorton", "femton", "sexton", "sjutton", "arton", "nitton",
];
const SV_TENS: [&str; 10] = [
    "", "", "tjugo", "trettio", "fyrtio", "femtio", "sextio", "sjuttio", "åttio", "nittio",
];

fn sv_below_1000(n: u64) -> String {
    let (h, rest) = (n / 100, n % 100);
    let mut s = String::new();
    if h > 0 {
        s.push_str(if h == 1 {
            "etthundra"
        } else {
            SV_ONES[h as usize]
        });
        if h > 1 {
            s.push_str("hundra");
        }
    }
    if rest > 0 {
        if rest < 20 {
            s.push_str(SV_ONES[rest as usize]);
        } else {
            s.push_str(SV_TENS[(rest / 10) as usize]);
            if rest % 10 > 0 {
                s.push_str(SV_ONES[(rest % 10) as usize]);
            }
        }
    }
    s
}

fn sv(n: u64) -> String {
    if n == 0 {
        return SV_ONES[0].to_owned();
    }
    let [billions, millions, thousands, rest] = scales(n);
    let mut parts = Vec::new();
    for (value, one, many) in [
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        (billions, "en miljard", "miljarder"),
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        (millions, "en miljon", "miljoner"),
    ] {
        if value == 1 {
            parts.push(one.to_owned());
        } else if value > 1 {
            parts.push(format!("{} {many}", sv_below_1000(value)));
        }
    }
    let mut tail = String::new();
    if thousands > 0 {
        tail.push_str(
            if thousands == 1 {
                "ettusen".to_owned()
            } else {
                // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
                format!("{}tusen", sv_below_1000(thousands))
            }
            .as_str(),
        );
    }
    if rest > 0 {
        tail.push_str(&sv_below_1000(rest));
    }
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts.join(" ")
}

const DE_ONES: [&str; 20] = [
    "null",
    "eins",
    "zwei",
    "drei",
    "vier",
    "fünf",
    "sechs",
    "sieben",
    "acht",
    "neun",
    "zehn",
    "elf",
    "zwölf",
    "dreizehn",
    "vierzehn",
    "fünfzehn",
    "sechzehn",
    "siebzehn",
    "achtzehn",
    "neunzehn",
];
const DE_TENS: [&str; 10] = [
    "", "", "zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig",
];

fn de_below_1000(n: u64, alone: bool) -> String {
    let (h, rest) = (n / 100, n % 100);
    let mut s = String::new();
    if h > 0 {
        if h > 1 {
            s.push_str(DE_ONES[h as usize]);
        }
        s.push_str("hundert");
    }
    if rest > 0 {
        if rest == 1 {
            s.push_str(if alone { "eins" } else { "ein" });
        } else if rest < 20 {
            s.push_str(DE_ONES[rest as usize]);
        } else {
            let u = rest % 10;
            if u > 0 {
                s.push_str(if u == 1 { "ein" } else { DE_ONES[u as usize] });
                s.push_str("und");
            }
            s.push_str(DE_TENS[(rest / 10) as usize]);
        }
    }
    s
}

fn de(n: u64, alone: bool) -> String {
    if n == 0 {
        return DE_ONES[0].to_owned();
    }
    let [billions, millions, thousands, rest] = scales(n);
    let mut parts = Vec::new();
    for (value, one, many) in [
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        (billions, "eine Milliarde", "Milliarden"),
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        (millions, "eine Million", "Millionen"),
    ] {
        if value == 1 {
            parts.push(one.to_owned());
        } else if value > 1 {
            parts.push(format!("{} {many}", de_below_1000(value, false)));
        }
    }
    let mut tail = String::new();
    if thousands > 0 {
        if thousands > 1 {
            tail.push_str(&de_below_1000(thousands, false));
        }
        tail.push_str("tausend");
    }
    if rest > 0 {
        tail.push_str(&de_below_1000(rest, alone));
    }
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts.join(" ")
}

const IT_ONES: [&str; 20] = [
    "zero",
    "uno",
    "due",
    "tre",
    "quattro",
    "cinque",
    "sei",
    "sette",
    "otto",
    "nove",
    "dieci",
    "undici",
    "dodici",
    "tredici",
    "quattordici",
    "quindici",
    "sedici",
    "diciassette",
    "diciotto",
    "diciannove",
];
const IT_TENS: [&str; 10] = [
    "",
    "",
    "venti",
    "trenta",
    "quaranta",
    "cinquanta",
    "sessanta",
    "settanta",
    "ottanta",
    "novanta",
];

fn it_below_100(n: u64) -> String {
    let n = n as usize;
    if n < 20 {
        return IT_ONES[n].to_owned();
    }
    let (t, u) = (n / 10, n % 10);
    let tens = IT_TENS[t];
    match u {
        0 => tens.to_owned(),
        1 | 8 => format!("{}{}", &tens[..tens.len() - 1], IT_ONES[u]),
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        3 => format!("{tens}tré"),
        _ => format!("{tens}{}", IT_ONES[u]),
    }
}

fn it_below_1000(n: u64) -> String {
    let (h, rest) = (n / 100, n % 100);
    let mut s = String::new();
    if h > 0 {
        if h > 1 {
            s.push_str(IT_ONES[h as usize]);
        }
        s.push_str("cento");
    }
    if rest > 0 {
        let tail = it_below_100(rest);
        if h > 0 && tail.starts_with('o') {
            s.pop();
        }
        s.push_str(&tail);
    }
    s
}

fn it(n: u64) -> String {
    if n == 0 {
        return IT_ONES[0].to_owned();
    }
    let [billions, millions, thousands, rest] = scales(n);
    let mut parts = Vec::new();
    for (value, one, many) in [
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        (billions, "un miliardo", "miliardi"),
        // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
        (millions, "un milione", "milioni"),
    ] {
        if value == 1 {
            parts.push(one.to_owned());
        } else if value > 1 {
            parts.push(format!("{} {many}", it_below_1000(value)));
        }
    }
    let mut tail = String::new();
    if thousands == 1 {
        tail.push_str("mille");
    } else if thousands > 1 {
        tail.push_str(&it_below_1000(thousands));
        tail.push_str("mila");
    }
    if rest > 0 {
        tail.push_str(&it_below_1000(rest));
    }
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts.join(" ")
}

fn part_words(lang: &str) -> &'static [&'static str] {
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    match lang {
        "en" => &[
            "chapter", "chap", "book", "part", "volume", "vol", "act", "scene", "canto", "section",
            "letter", "stave", "no", "number", "psalm", "lecture", "lesson",
        ],
        "fr" => &[
            "chapitre", "livre", "tome", "partie", "acte", "scène", "volume", "lettre", "chant",
            "section",
        ],
        "es" => &[
            "capítulo",
            "capitulo",
            "libro",
            "tomo",
            "parte",
            "acto",
            "escena",
            "volumen",
            "carta",
            "canto",
        ],
        "pt" => &[
            "capítulo",
            "capitulo",
            "livro",
            "tomo",
            "parte",
            "acto",
            "ato",
            "scena",
            "cena",
            "volume",
            "vol",
            "carta",
            "canto",
        ],
        "it" => &[
            "capitolo", "libro", "tomo", "parte", "atto", "scena", "volume", "vol", "lettera",
            "canto",
        ],
        "de" => &[
            "kapitel",
            "buch",
            "teil",
            "band",
            "akt",
            "aufzug",
            "szene",
            "scene",
            "auftritt",
            "abschnitt",
            "brief",
            "gesang",
        ],
        "nl" => &[
            "hoofdstuk",
            "boek",
            "deel",
            "bedrijf",
            "tooneel",
            "toneel",
            "afdeeling",
            "afdeling",
            "zang",
        ],
        "fi" => &["luku", "kirja", "osa", "näytös", "kohtaus"],
        "ru" => &["глава", "книга", "часть", "том", "действие", "явление"],
        "cs" => &[
            "kapitola",
            "kniha",
            "část",
            "díl",
            "dějství",
            "jednání",
            "výstup",
        ],
        "pl" => &["rozdział", "księga", "część", "tom", "akt", "scena"],
        _ => &[],
    }
}

/// Only after these words are "L", "C", "D", and "M" numbers: "Chapter L", but not "Part C". A
/// novel in letters has "LETTER L." as a heading.
fn counts_high(word: &str, heading: bool) -> bool {
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    match word {
        "chapter" | "chap" | "psalm" | "lecture" | "canto" | "chapitre" | "chant" | "capítulo"
        | "capitulo" | "capitolo" | "kapitel" | "gesang" | "hoofdstuk" | "zang" | "luku"
        | "глава" | "kapitola" | "rozdział" => true,
        "letter" | "lettre" | "carta" | "lettera" | "brief" => heading,
        _ => false,
    }
}

fn counts_things(word: &str, lang: &str) -> bool {
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    let words: &[&str] = match lang {
        "en" => &[
            "war", "type", "phase", "class", "stage", "grade", "level", "step", "category",
            "group", "division", "series", "season", "episode", "round", "game", "bowl", "mark",
            "model", "version", "edition", "title", "article", "schedule", "annex", "appendix",
            "exhibit", "figure", "table", "plate", "map", "chart", "note", "rule", "case", "test",
            "problem", "question", "theorem", "essay", "sermon", "sonnet", "poem", "ode", "hymn",
            "elegy", "epistle", "satire", "eclogue", "fable", "tale", "dialogue", "symphony",
            "dynasty", "unit", "legion", "corps", "factor", "vatican", "titan", "fantasy", "rocky",
        ],
        "de" => &[
            "weltkrieg",
            "typ",
            "phase",
            "klasse",
            "stufe",
            "gruppe",
            "kategorie",
            "serie",
            "modell",
            "artikel",
            "anhang",
            "anlage",
            "tafel",
            "tabelle",
            "abbildung",
            "legion",
        ],
        "nl" => &[
            "wereldoorlog",
            "type",
            "fase",
            "klasse",
            "groep",
            "categorie",
            "artikel",
            "bijlage",
            "tabel",
            "figuur",
        ],
        "es" | "pt" | "it" => &["tipo", "fase", "clase", "classe", "grupo", "gruppo"],
        _ => &[],
    };
    matches!(word, "apollo" | "saturn" | "gemini" | "amendment") || words.contains(&word)
}

fn has_letter_as_name(word: &str, letter: &str) -> bool {
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    const TITLES: &[&str] = &[
        "mr",
        "mrs",
        "ms",
        "miss",
        "madam",
        "madame",
        "mister",
        "doctor",
        "dr",
        "prof",
        "agent",
        "captain",
        "colonel",
        "major",
        "count",
        "countess",
        "baron",
        "lord",
        "lady",
        "judge",
        "herr",
        "frau",
        "monsieur",
        "señor",
        "señora",
        "senhor",
        "senhora",
        "signor",
        "signora",
        "meneer",
        "mevrouw",
        "pan",
        "pani",
        "doktor",
        "docteur",
        "dottor",
        "fru",
        "господин",
        "госпожа",
    ];
    const THINGS: &[&str] = &[
        "malcolm", "area", "planet", "project", "model", "brand", "weapon", "patient",
    ];
    TITLES.contains(&word)
        || matches!(
            word,
            "professor" | "inspector" | "mademoiselle" | "fräulein"
        )
        || (letter == "X" && (THINGS.contains(&word) || word == "generation"))
}

fn pronoun_after_thing(chars: &[char], words: &[Word], k: usize) -> bool {
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    const BEFORE_THING: &[&str] = &[
        "the", "this", "that", "my", "your", "his", "her", "its", "our", "their", "every", "each",
        "any", "no", "which", "what", "whose",
    ];
    let word = |j: usize| -> String {
        chars[words[j].start..words[j].end]
            .iter()
            .collect::<String>()
            .to_lowercase()
    };
    let number = match word(k - 1).as_str() {
        "type" | "phase" => true,
        "war" => k >= 2 && word(k - 2) == "world",
        _ => false,
    };
    !number
        || (1..k)
            .rev()
            .take(3)
            .take_while(|&j| chars[words[j - 1].end..words[j].start] == [' '])
            .any(|j| BEFORE_THING.contains(&word(j - 1).as_str()))
}

fn century_words(lang: &str) -> &'static [&'static str] {
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    match lang {
        "es" => &["siglo", "siglos"],
        "pt" => &["século", "seculo", "séculos"],
        _ => &[],
    }
}

fn regnal(n: u64, lang: &str) -> Option<String> {
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    let table: &[&str] = match lang {
        "en" => return Some(format!("the {}", en_ordinal(n))),
        "fr" => {
            return Some(if n == 1 {
                "premier".to_owned()
            } else {
                n.to_string()
            });
        }
        "de" => return Some(format!("der {}", de_ordinal(n)?)),
        "es" => &[
            "primero", "segundo", "tercero", "cuarto", "quinto", "sexto", "séptimo", "octavo",
            "noveno", "décimo",
        ],
        "pt" => &[
            "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo",
            "nono", "décimo",
        ],
        "it" => &[
            "primo",
            "secondo",
            "terzo",
            "quarto",
            "quinto",
            "sesto",
            "settimo",
            "ottavo",
            "nono",
            "decimo",
            "undicesimo",
            "dodicesimo",
            "tredicesimo",
            "quattordicesimo",
            "quindicesimo",
            "sedicesimo",
            "diciassettesimo",
            "diciottesimo",
            "diciannovesimo",
            "ventesimo",
        ],
        "nl" => &[
            "de eerste",
            "de tweede",
            "de derde",
            "de vierde",
            "de vijfde",
            "de zesde",
            "de zevende",
            "de achtste",
            "de negende",
            "de tiende",
            "de elfde",
            "de twaalfde",
            "de dertiende",
            "de veertiende",
            "de vijftiende",
            "de zestiende",
            "de zeventiende",
            "de achttiende",
            "de negentiende",
            "de twintigste",
        ],
        "fi" => &[
            "ensimmäinen",
            "toinen",
            "kolmas",
            "neljäs",
            "viides",
            "kuudes",
            "seitsemäs",
            "kahdeksas",
            "yhdeksäs",
            "kymmenes",
            "yhdestoista",
            "kahdestoista",
            "kolmastoista",
            "neljästoista",
            "viidestoista",
            "kuudestoista",
            "seitsemästoista",
            "kahdeksastoista",
            "yhdeksästoista",
            "kahdeskymmenes",
        ],
        "ru" => &[
            "первый",
            "второй",
            "третий",
            "четвёртый",
            "пятый",
            "шестой",
            "седьмой",
            "восьмой",
            "девятый",
            "десятый",
            "одиннадцатый",
            "двенадцатый",
            "тринадцатый",
            "четырнадцатый",
            "пятнадцатый",
            "шестнадцатый",
            "семнадцатый",
            "восемнадцатый",
            "девятнадцатый",
            "двадцатый",
        ],
        "cs" => &[
            "první",
            "druhý",
            "třetí",
            "čtvrtý",
            "pátý",
            "šestý",
            "sedmý",
            "osmý",
            "devátý",
            "desátý",
            "jedenáctý",
            "dvanáctý",
            "třináctý",
            "čtrnáctý",
            "patnáctý",
            "šestnáctý",
            "sedmnáctý",
            "osmnáctý",
            "devatenáctý",
            "dvacátý",
        ],
        "pl" => &[
            "pierwszy",
            "drugi",
            "trzeci",
            "czwarty",
            "piąty",
            "szósty",
            "siódmy",
            "ósmy",
            "dziewiąty",
            "dziesiąty",
            "jedenasty",
            "dwunasty",
            "trzynasty",
            "czternasty",
            "piętnasty",
            "szesnasty",
            "siedemnasty",
            "osiemnasty",
            "dziewiętnasty",
            "dwudziesty",
        ],
        _ => &[],
    };
    let i = usize::try_from(n).ok()?.checked_sub(1)?;
    table.get(i).map(|w| (*w).to_owned())
}

fn en_ordinal(n: u64) -> String {
    let words = en(n);
    let cut = words.rfind([' ', '-']).map_or(0, |i| i + 1);
    let (head, last) = words.split_at(cut);
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    let last = match last {
        "one" => "first".to_owned(),
        "two" => "second".to_owned(),
        "three" => "third".to_owned(),
        "five" => "fifth".to_owned(),
        "eight" => "eighth".to_owned(),
        "nine" => "ninth".to_owned(),
        "twelve" => "twelfth".to_owned(),
        w if w.ends_with('y') => format!("{}ieth", &w[..w.len() - 1]),
        w => format!("{w}th"),
    };
    format!("{head}{last}")
}

fn de_ordinal(n: u64) -> Option<String> {
    if !(1..100).contains(&n) {
        return None;
    }
    let words = de(n, true);
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    let word = match n {
        1 => "erste".to_owned(),
        3 => "dritte".to_owned(),
        7 => "siebte".to_owned(),
        8 => "achte".to_owned(),
        2..20 => format!("{words}te"),
        _ => format!("{words}ste"),
    };
    let mut chars = word.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
}

fn fr_ordinal(n: u64) -> String {
    if n == 1 {
        return "premier".to_owned();
    }
    let words = fr(n);
    let cut = words.rfind([' ', '-']).map_or(0, |i| i + 1);
    let (head, last) = words.split_at(cut);
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    let last = match last {
        "un" => "unième".to_owned(),
        "cinq" => "cinquième".to_owned(),
        "neuf" => "neuvième".to_owned(),
        w => format!("{}ième", w.trim_end_matches('s').trim_end_matches('e')),
    };
    format!("{head}{last}")
}

#[derive(Debug, Clone, Copy)]
struct Word {
    start: usize,
    end: usize,
}

fn is_name(word: &[char]) -> bool {
    word.len() >= 2 && word[0].is_uppercase() && word[1..].iter().all(|c| c.is_lowercase())
}

/// Only where a numeral counts: a number in digits ("Chapter XIV", "XIV." alone, "siglo XIX",
/// "World War II"), or an ordinal in words ("XIXe", "Henry VIII").
pub fn roman_numerals(text: &str, tag: &str) -> String {
    let lang = crate::catalog::primary(tag);
    let chars: Vec<char> = text.chars().collect();
    let mut words = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_alphabetic() {
            let start = i;
            while chars.get(i).is_some_and(|c| c.is_alphabetic()) {
                i += 1;
            }
            words.push(Word { start, end: i });
        } else {
            i += 1;
        }
    }
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (k, word) in words.iter().enumerate() {
        let letters: String = chars[word.start..word.end].iter().collect();
        let Some((spoken, end)) = read_numeral(&chars, &words, k, &letters, &lang) else {
            continue;
        };
        out.extend(&chars[copied..word.start]);
        out.push_str(&spoken);
        copied = end;
    }
    out.extend(&chars[copied.min(chars.len())..]);
    out
}

pub(crate) fn is_word_in_capitals(letters: &str, lang: &str) -> bool {
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    match letters {
        "MIX" => true,
        "DIX" => lang == "fr",
        "DI" | "MI" => matches!(lang, "it" | "es" | "pt"),
        _ => false,
    }
}

fn first_word(text: &str) -> &str {
    text.split(|c: char| !c.is_alphabetic())
        .next()
        .unwrap_or_default()
}

fn is_contraction(after: &str) -> bool {
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    after.strip_prefix(['\'', '’']).is_some_and(|rest| {
        matches!(
            first_word(rest).to_lowercase().as_str(),
            "m" | "d" | "ll" | "ve"
        )
    })
}

fn pronoun_after_part(word: &str, gap: &str, after: &str) -> bool {
    if is_contraction(after) {
        return true;
    }
    let no = word.eq_ignore_ascii_case("no");
    let abbreviation = matches!(word, "vol" | "chap") && gap.starts_with('.');
    let rest = if no {
        after.trim_start_matches([' ', ',', '—', '–'])
    } else if word.starts_with(char::is_lowercase) && !abbreviation {
        after.strip_prefix(' ').unwrap_or_default()
    } else {
        return false;
    };
    let next = first_word(rest);
    if no && (trails_off(after) || (rest.is_empty() && after.starts_with(['—', '–']))) {
        return true;
    }
    let shouted =
        next.chars().count() >= 2 && next.chars().all(char::is_uppercase) && roman(next).is_none();
    let goes_on = next.starts_with(char::is_lowercase) || next == "I" || (no && shouted);
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    let after_number = match next.to_lowercase().as_str() {
        "of" | "is" | "has" | "the" => true,
        "a" | "an" | "and" | "or" | "but" | "to" | "in" | "on" | "at" | "by" | "for" | "from"
        | "with" | "as" | "that" | "which" | "where" | "when" | "are" | "we" | "he" | "she"
        | "it" | "they" | "you" | "this" | "there" | "above" | "below" | "scene" | "chapter"
        | "section" | "canto" => !no,
        _ => false,
    };
    goes_on && !after_number
}

fn is_before_pronoun(word: &str) -> bool {
    // Not UI text: the words of a book in its language, which the voice reads: data of that language.
    const SHORT: &[&str] = &[
        "am", "was", "were", "do", "did", "have", "had", "can", "could", "shall", "should", "will",
        "would", "may", "might", "must", "need", "dare", "ought", "and", "but", "or", "nor", "if",
        "so", "yet", "for", "because", "since", "as", "than", "that", "though", "although",
        "while", "whilst", "unless", "whereas", "until", "till", "whether", "lest", "when",
        "whenever", "where", "wherever", "what", "whatever", "who", "whom", "which", "why", "how",
        "however", "not", "no", "yes", "never", "ever", "neither", "either", "then", "now", "here",
        "there", "first", "thus", "hence", "still", "once", "again", "before", "after", "later",
        "soon", "often", "always", "perhaps", "maybe", "indeed", "instead", "besides", "today",
        "tonight", "tomorrow", "even", "just", "also", "too", "like", "except", "say", "said",
        "says", "oh", "ah", "well", "all", "nothing", "it", "this", "these", "those", "better",
        "rather", "quite", "such", "with", "without", "between", "of", "to", "from", "by", "at",
        "in", "on",
    ];
    SHORT.contains(&word)
        || matches!(
            word,
            "therefore" | "sometimes" | "otherwise" | "nevertheless" | "meanwhile" | "yesterday"
        )
}

/// " ." is the start of a spaced ellipsis that the split of the sentences cut.
fn trails_off(after: &str) -> bool {
    let mut marks = after.chars().filter(|c| !c.is_whitespace());
    marks.next() == Some('.')
        && (after.starts_with(char::is_whitespace) || marks.next() == Some('.'))
}

const FRAME: [char; 8] = ['-', '–', '—', '(', ')', '[', ']', '.'];

fn read_numeral(
    chars: &[char],
    words: &[Word],
    k: usize,
    letters: &str,
    lang: &str,
) -> Option<(String, usize)> {
    let word = words[k];
    // "Vie", "Lie", and "Ce" are words: the ending counts only before "siècle", or for "Ier" and
    // "Ire" after a name.
    if lang == "fr" {
        let next: String = words
            .get(k + 1)
            .map(|w| {
                chars[w.start..w.end]
                    .iter()
                    .collect::<String>()
                    .to_lowercase()
            })
            .unwrap_or_default();
        let after_name = k.checked_sub(1).is_some_and(|j| {
            is_name(&chars[words[j].start..words[j].end])
                && chars[words[j].end..word.start].iter().collect::<String>() == " "
        });
        for suffix in ["ème", "eme", "er", "re", "e"] {
            let Some(core) = letters.strip_suffix(suffix) else {
                continue;
            };
            let Some(n) = roman(core) else {
                continue;
            };
            let century = next.starts_with("siècle");
            let first = n == 1 && matches!(suffix, "er" | "re") && after_name;
            if !century && !first {
                continue;
            }
            let spoken = match (n, suffix) {
                // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
                (1, "re") => "première".to_owned(),
                _ => fr_ordinal(n),
            };
            return Some((spoken, word.end));
        }
    }
    let n = roman(letters)?;
    if is_word_in_capitals(letters, lang) {
        return None;
    }
    let before: Option<String> = k.checked_sub(1).map(|j| {
        chars[words[j].start..words[j].end]
            .iter()
            .collect::<String>()
    });
    let gap: String = match k.checked_sub(1) {
        Some(j) => chars[words[j].end..word.start].iter().collect(),
        None => chars[..word.start].iter().collect(),
    };
    let after: String = chars[word.end..].iter().collect();
    let lower = before.as_deref().map(str::to_lowercase);
    let initial = matches!(letters, "L" | "C" | "D" | "M");
    let heading = k == 1 && matches!(after.trim(), "" | ".");
    let part = lower
        .as_deref()
        .is_some_and(|w| part_words(lang).contains(&w) && (!initial || counts_high(w, heading)))
        && matches!(gap.trim(), "" | ".");
    if part
        && lang == "en"
        && letters == "I"
        && before
            .as_deref()
            .is_some_and(|w| pronoun_after_part(w, &gap, &after))
    {
        return None;
    }
    let century = lower
        .as_deref()
        .is_some_and(|w| century_words(lang).contains(&w))
        && gap.trim().is_empty();
    let frame = |text: &str| {
        text.chars()
            .all(|c| c.is_whitespace() || FRAME.contains(&c))
    };
    let first = k == 0 && frame(&gap);
    // One letter can start a sentence in capitals ("I AM"), and "I" and "V" are words of Italian,
    // Polish, Czech, and Swedish. In French, "I", "V", and "X" are no words.
    let one_letter = matches!(letters, "I" | "V" | "X") && lang == "fr";
    let title_in_capitals = (letters.chars().count() >= 2 || one_letter)
        && after.starts_with(' ')
        && after[1..]
            .split(|c: char| !c.is_alphabetic())
            .next()
            .is_some_and(|w| w.chars().count() >= 2 && w.chars().all(char::is_uppercase));
    let marked = !gap.trim().is_empty();
    let mut rest = after.chars();
    let closed = rest.next().is_some_and(|c| FRAME.contains(&c) && c != '.') && {
        let rest = rest.as_str();
        rest.starts_with(' ') || frame(rest.trim().trim_end_matches([',', ';']))
    };
    // "CI" alone is a word of Italian, Spanish, and Portuguese, but "CAPITOLO CI" is 101.
    let common_word = letters == "CI" && matches!(lang, "it" | "es" | "pt");
    let one = letters.chars().count() == 1;
    let trails_off = one && trails_off(&after);
    let breaks_off = one && !marked && after.starts_with(['—', '–', '-']);
    let alone = first
        && !common_word
        && !trails_off
        && !breaks_off
        && (frame(after.trim().trim_end_matches(['.', ':']))
            || (after.starts_with(". ") && !initial)
            || after.starts_with(") ")
            || (marked && closed)
            || title_in_capitals);
    // Two letters alone are initials ("C. D. Smith") or a word twice ("I, I think").
    let listed = |j: usize, between: &str| {
        let other: String = chars[words[j].start..words[j].end].iter().collect();
        roman(&other).is_some()
            && (letters.chars().count() > 1 || other.chars().count() > 1)
            && !between.trim().is_empty()
            && between
                .chars()
                .all(|c| c.is_whitespace() || FRAME.contains(&c) || matches!(c, ',' | ';'))
    };
    let pronoun = lang == "en" && letters == "I" && {
        let next = first_word(after.trim_start_matches([' ', ',', '—', '–']));
        is_contraction(&after) || next == "I" || (!next.is_empty() && roman(next).is_none())
    };
    let list = k
        .checked_sub(1)
        .is_some_and(|j| !pronoun && listed(j, &gap))
        || words
            .get(k + 1)
            .is_some_and(|w| listed(k + 1, &chars[word.end..w.start].iter().collect::<String>()));
    let century_after = (lang == "cs"
        && after.starts_with(". ")
        && after[2..].trim_start().to_lowercase().starts_with("stol"))
        || (lang == "ru" && after.starts_with(' ') && {
            // Not UI text: the words of a book in its language, which the voice reads: data of that language.
            let next = after.trim_start().to_lowercase();
            ["в.", "вв.", "век", "столет"]
                .iter()
                .any(|w| next.starts_with(w))
        });
    if part || century || alone || list || century_after {
        return Some((n.to_string(), word.end));
    }
    let thing = lower.as_deref().is_some_and(|w| counts_things(w, lang));
    let things = lang == "en"
        && lower
            .as_deref()
            .and_then(|w| w.strip_suffix('s'))
            .is_some_and(|w| {
                (counts_things(w, lang) && w != "mark") || part_words(lang).contains(&w)
            });
    let name = k.checked_sub(1).is_some_and(|j| {
        let before = &chars[words[j].start..words[j].end];
        let capitals = before.len() >= 3
            && before.iter().all(|c| c.is_uppercase())
            && (letters.chars().count() >= 2 || matches!(letters, "V" | "X") || thing);
        (is_name(before) || capitals) && gap == " "
    });
    // "Vitamin C" and "Block D" are no kings, "Type C" has a letter, and "Super Bowl XLII" a
    // number.
    if !name || (n >= 40 && (one || !thing)) {
        return None;
    }
    // "I" is a word in English and in other languages ("I promessi sposi"). "V" is a preposition of
    // Czech, Slovak, and Polish.
    let word_letter = letters == "I" || (letters == "V" && matches!(lang, "cs" | "sk" | "pl"));
    let counted = thing && lang != "it" && !(lang == "en" && pronoun_after_thing(chars, words, k));
    if word_letter && !counted && after.trim_start().starts_with(char::is_alphanumeric) {
        return None;
    }
    if lang == "en"
        && ((letters == "I" && is_contraction(&after))
            || (letters == "I" && lower.as_deref().is_some_and(|w| w.ends_with("ly")))
            || (letters.len() == 1 && lower.as_deref().is_some_and(is_before_pronoun)))
    {
        return None;
    }
    if one
        && lower
            .as_deref()
            .is_some_and(|w| has_letter_as_name(w, letters))
    {
        return None;
    }
    if thing || things {
        return Some((n.to_string(), word.end));
    }
    let mut end = word.end;
    if lang == "de" && after.starts_with('.') && !after[1..].trim().is_empty() {
        end += 1;
    }
    let spoken = regnal(n, lang).unwrap_or_else(|| n.to_string());
    Some((spoken, end))
}

fn fi_ordinal(n: u64, essive: bool) -> Option<String> {
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    const NOMINATIVE: [&str; 10] = [
        "",
        "ensimmäinen",
        "toinen",
        "kolmas",
        "neljäs",
        "viides",
        "kuudes",
        "seitsemäs",
        "kahdeksas",
        "yhdeksäs",
    ];
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    const ESSIVE: [&str; 10] = [
        "",
        "ensimmäisenä",
        "toisena",
        "kolmantena",
        "neljäntenä",
        "viidentenä",
        "kuudentena",
        "seitsemäntenä",
        "kahdeksantena",
        "yhdeksäntenä",
    ];
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data
    // of that language.
    const COMPOUND: [&str; 10] = [
        "",
        "yhdes",
        "kahdes",
        "kolmas",
        "neljäs",
        "viides",
        "kuudes",
        "seitsemäs",
        "kahdeksas",
        "yhdeksäs",
    ];
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    const COMPOUND_ESSIVE: [&str; 10] = [
        "",
        "yhdentenä",
        "kahdentena",
        "kolmantena",
        "neljäntenä",
        "viidentenä",
        "kuudentena",
        "seitsemäntenä",
        "kahdeksantena",
        "yhdeksäntenä",
    ];
    let (tens, ones) = ((n / 10) as usize, (n % 10) as usize);
    let (units, compound) = if essive {
        (&ESSIVE, &COMPOUND_ESSIVE)
    } else {
        (&NOMINATIVE, &COMPOUND)
    };
    // Not UI text: the words of a number in the language of the book, which the voice speaks: data of that language.
    let (ten, teen) = if essive {
        ("kymmenentenä", "toista")
    } else {
        ("kymmenes", "toista")
    };
    Some(match (tens, ones) {
        (0, 0) => return None,
        (0, o) => units[o].to_owned(),
        (1, 0) => ten.to_owned(),
        (1, o) => format!("{}{teen}", compound[o]),
        (t, o) if t < 10 => {
            let mut word = format!("{}{ten}", compound[t]);
            if o > 0 {
                word.push_str(units[o]);
            }
            word
        }
        _ => return None,
    })
}

/// With the old spellings.
// Not UI text: the German names of the months, which the voice speaks.
pub(crate) const DE_MONTHS: [&str; 17] = [
    "Januar",
    "Jänner",
    "Februar",
    "Feber",
    "März",
    "Merz",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "October",
    "November",
    "Dezember",
    "December",
];

pub(crate) fn de_day(rest: &[char]) -> Option<(u64, usize)> {
    let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    if !(1..=2).contains(&digits) || rest.get(digits) != Some(&'.') {
        return None;
    }
    let n: u64 = rest[..digits].iter().collect::<String>().parse().ok()?;
    let after: String = rest[digits + 1..].iter().take(12).collect();
    let word: String = after
        .strip_prefix(' ')?
        .chars()
        .take_while(|c| c.is_alphabetic())
        .collect();
    ((1..=31).contains(&n) && DE_MONTHS.contains(&word.as_str())).then_some((n, digits + 1))
}

/// Pocket TTS reads the day of a date ("den 30. Mai") as a cardinal.
pub fn german_dates(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < chars.len() {
        let starts = chars[i].is_ascii_digit() && (i == 0 || !chars[i - 1].is_alphanumeric());
        let day = if starts { de_day(&chars[i..]) } else { None };
        let word = day.and_then(|(n, len)| de_ordinal(n).map(|w| (w, len)));
        let Some((word, len)) = word else {
            out.push(chars[i]);
            i += 1;
            continue;
        };
        let before = out
            .trim_end()
            .rsplit(|c: char| !c.is_alphabetic())
            .next()
            .unwrap_or("")
            .to_lowercase();
        out.push_str(&word.to_lowercase());
        if !matches!(before.as_str(), "der" | "die" | "das") {
            out.push('n');
        }
        i += len;
    }
    out
}

/// espeak-ng reads an ordinal in digits ("3. luku", "8. p:nä") as a cardinal.
pub fn finnish_ordinals(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < chars.len() {
        let starts = chars[i].is_ascii_digit() && (i == 0 || !chars[i - 1].is_alphanumeric());
        if !starts {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i;
        while chars.get(i).is_some_and(char::is_ascii_digit) {
            i += 1;
        }
        let digits: String = chars[start..i].iter().collect();
        let n: u64 = digits.parse().unwrap_or(0);
        let short = i - start <= 2;
        if !short || chars.get(i) != Some(&'.') {
            out.push_str(&digits);
            continue;
        }
        let rest: String = chars[i + 1..].iter().collect();
        let alone = start == 0 && rest.trim().is_empty();
        let date = rest.starts_with(" p:nä");
        let before_word =
            rest.starts_with(' ') && rest[1..].chars().next().is_some_and(char::is_lowercase);
        let word = if date {
            fi_ordinal(n, true).map(|w| (w, 1 + " p:nä".chars().count()))
        } else if alone || before_word {
            fi_ordinal(n, false).map(|w| (w, 1))
        } else {
            None
        };
        match word {
            Some((word, skip)) => {
                out.push_str(&word);
                if date {
                    // Not UI text: the word of a date in Finnish, which the voice speaks.
                    out.push_str(" päivänä");
                }
                i += skip;
            }
            None => out.push_str(&digits),
        }
    }
    out
}

#[cfg(test)]
#[path = "numbers_tests.rs"]
mod tests;
