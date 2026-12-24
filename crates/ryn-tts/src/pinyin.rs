//! The Chinese Piper voice learned an initial ("zh"), a final ("ang"), and a tone (1 to 5), with
//! "Ø" for no initial. espeak-ng with the voice `cmn` and `-x` writes codes: "ts.A21N" is "zhang3".

/// Longest first.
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

/// Longest first.
const WRITTEN_INITIALS: [&str; 23] = [
    "zh", "ch", "sh", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "j", "q", "x", "r",
    "z", "c", "s", "y", "w",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllable {
    spelling: String,
    tone: u8,
}

impl Syllable {
    pub fn written(&self) -> String {
        format!("{}{}", self.spelling, self.tone)
    }

    pub fn tokens(&self) -> String {
        let (initial, rest) = split(&self.spelling);
        format!("{} {} {}", initial.unwrap_or("Ø"), rest, self.tone)
    }

    pub fn symbols(&self) -> String {
        let (initial, rest) = split(&self.spelling);
        format!("{}{}{}", initial.unwrap_or("Ø"), rest, self.tone)
    }
}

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

fn syllable(chars: &[char], i: &mut usize) -> Option<Syllable> {
    let rest: String = chars[*i..].iter().collect();
    let rest = rest.trim_start_matches('\'');
    let skipped = chars[*i..].iter().take_while(|&&c| c == '\'').count();
    let (initial, used) = INITIALS
        .iter()
        .find(|(code, _)| rest.starts_with(code))
        .map_or(("", 0), |&(code, pinyin)| (pinyin, code.chars().count()));
    let mut at = *i + skipped + used;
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
    // A glide ("w", "j") after "n" starts a new syllable: espeak-ng writes "n" with a medial as
    // "nua", not "nwa".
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

fn tone(digits: &str) -> u8 {
    match digits {
        "55" => 1,
        "35" => 2,
        "214" | "21" => 3,
        "51" | "53" => 4,
        _ => 5,
    }
}

fn final_of(vowels: &str, coda: &str) -> String {
    let vowels = vowels.replace('\'', "");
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

/// The voice learned one pad after `^`, after each syllable, and after each mark. The model card
/// does not say so: the pronunciation check measured it.
/// With a pad after each symbol, as for the other voices, it babbles. Without the pad after the
/// marks, the first syllable of each clause loses its initial.
pub fn symbols(codes: &str) -> String {
    syllables(codes)
        .iter()
        .map(|s| format!("{}_", s.symbols()))
        .collect()
}

/// espeak-ng 1.52 spells these syllables in English.
const UNKNOWN: [(&str, &str); 8] = [
    ("S;jong55", "兄兇凶匈哅忷恟汹洶胷胸芎訩詾讻賯㐫"),
    ("S;jong35", "熊赨雄䧺"),
    ("S;jong51", "夐敻詗诇"),
    ("tS;hjong55", "匔焪"),
    (
        "tS;hjong35",
        "儝卭宆惸桏棾橩焭煢琼瓊睘瞏穷穹窮竆笻筇茕藑藭蛩赹跫輁邛銎㒌㧭㮪㷀㼇䅃䆳䊄䓖䛪䠻",
    ),
    ("tS;jong55", "冂冋坰埛扃蘏蘔駫"),
    (
        "tS;jong214",
        "侰僒冏囧幜泂炯烱煚煛熲皛窘絅綗褧迥逈顈颎駉㓏㖥㢠㤯㷗㷡䌹䐃䢛",
    ),
    ("tS;jong51", "澃㑋"),
];

pub fn with_codes(clause: &str) -> String {
    let mut out = String::with_capacity(clause.len());
    for c in clause.chars() {
        if let Some((code, _)) = UNKNOWN.iter().find(|(_, letters)| letters.contains(c)) {
            // espeak-ng drops a code directly after a mark such as "《".
            out.push_str(&format!(" [[{code}]]"));
        } else if matches!(c, '儿' | '兒') {
            // espeak-ng spells "花儿" and a "兒" alone in English, and a space does not part a word.
            if !out.is_empty() {
                out.push(',');
            }
            out.push('儿');
        } else {
            out.push(c);
        }
    }
    out
}

pub fn mandarin(line: &str) -> String {
    let mut parts = line.split('(');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        if let Some(codes) = part.strip_prefix("cmn)") {
            out.push_str(codes);
        }
    }
    out
}

const DIGITS: [char; 10] = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];

fn digit_words(digits: &[char]) -> String {
    digits
        .iter()
        .filter_map(|d| d.to_digit(10))
        .map(|d| DIGITS[d as usize])
        .collect()
}

/// espeak-ng reads "1000000" as 一万, and "105" as 一百五, which is 150.
pub fn numbers(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let run = digits_at(&chars, i);
        if run == 0 {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let end = i + run;
        let decimals = i >= 2 && chars[i - 1] == '.' && chars[i - 2].is_ascii_digit();
        if decimals {
            out.extend(&chars[i..end]);
        } else if run == 4 && chars.get(end) == Some(&'年') && is_calendar_year(&chars, i) {
            out.push_str(&digit_words(&chars[i..end]));
        } else if run <= 2
            && chars.get(end) == Some(&':')
            && value(&chars[i..end]) <= 24
            && digits_at(&chars, end + 1) == 2
            && value(&chars[end + 1..end + 3]) < 60
        {
            out.extend(&chars[i..end]);
            out.push('点');
            i = end + 1;
            continue;
        } else if let Some((words, stop)) = whole_number(&chars, i) {
            out.push_str(&words);
            i = stop;
            continue;
        } else {
            out.extend(&chars[i..end]);
        }
        i = end;
    }
    out
}

fn digits_at(chars: &[char], at: usize) -> usize {
    chars
        .iter()
        .skip(at)
        .take_while(|c| c.is_ascii_digit())
        .count()
}

fn is_calendar_year(chars: &[char], start: usize) -> bool {
    let year = value(&chars[start..start + 4]);
    let after: String = chars[start + 5..].iter().take(3).collect();
    let starts = |words: &[&str]| words.iter().any(|w| after.starts_with(w));
    let has = start > 0 && chars[start - 1] == '有';
    let ends = chars
        .get(start + 8)
        .is_none_or(|c| *c == '了' || !c.is_alphanumeric());
    let round = year.is_multiple_of(100);
    let counted = (starts(&["的历史", "的歷史"]) && (has || ends || year > 2100))
        || ((round || year > 2100)
            && starts(&["前", "后", "後", "来", "來", "间", "間"])
            && !starts(&["前后", "前後", "来到", "來到"]));
    let amount = round && (year > 2100 || (year.is_multiple_of(1000) && year != 2000));
    !counted && !amount
}

fn value(digits: &[char]) -> u64 {
    digits
        .iter()
        .filter_map(|d| d.to_digit(10))
        .fold(0, |n, d| n * 10 + u64::from(d))
}

fn whole_number(chars: &[char], start: usize) -> Option<(String, usize)> {
    let mut end = start + digits_at(chars, start);
    if end - start <= 3 && chars[start] != '0' {
        while chars.get(end) == Some(&',') && digits_at(chars, end + 1) == 3 {
            end += 4;
        }
    }
    let digits: Vec<char> = chars[start..end]
        .iter()
        .copied()
        .filter(char::is_ascii_digit)
        .collect();
    if digits.len() < 3 {
        return None;
    }
    let mut words = if digits[0] == '0' || digits.len() > 16 {
        digit_words(&digits)
    } else {
        let words = amount(value(&digits));
        match words.strip_prefix("一十") {
            Some(rest) => format!("十{rest}"),
            None => words,
        }
    };
    let decimals = digits_at(chars, end + 1);
    if chars.get(end) == Some(&'.') && decimals > 0 {
        words.push('点');
        words.push_str(&digit_words(&chars[end + 1..=end + decimals]));
        end += 1 + decimals;
    }
    Some((words, end))
}

fn amount(value: u64) -> String {
    for (unit, name) in [
        (100_000_000, '亿'),
        (10_000, '万'),
        (1000, '千'),
        (100, '百'),
        (10, '十'),
    ] {
        if value < unit {
            continue;
        }
        let (high, low) = (value / unit, value % unit);
        let mut out = if high == 2 && unit >= 10_000 {
            "两".to_owned()
        } else {
            amount(high)
        };
        out.push(name);
        if low > 0 {
            if low < unit / 10 {
                out.push('零');
            }
            out.push_str(&amount(low));
        }
        return out;
    }
    DIGITS[value as usize].to_string()
}

#[cfg(test)]
#[path = "pinyin_tests.rs"]
mod tests;
