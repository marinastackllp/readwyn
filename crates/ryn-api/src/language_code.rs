//! The library stores the three-letter code of ISO 639-2/T, as calibre does. An EPUB names a
//! language with a two-letter code.

const CODES: [(&str, &str); 183] = [
    ("aa", "aar"),
    ("ab", "abk"),
    ("ae", "ave"),
    ("af", "afr"),
    ("ak", "aka"),
    ("am", "amh"),
    ("an", "arg"),
    ("ar", "ara"),
    ("as", "asm"),
    ("av", "ava"),
    ("ay", "aym"),
    ("az", "aze"),
    ("ba", "bak"),
    ("be", "bel"),
    ("bg", "bul"),
    ("bi", "bis"),
    ("bm", "bam"),
    ("bn", "ben"),
    ("bo", "bod"),
    ("br", "bre"),
    ("bs", "bos"),
    ("ca", "cat"),
    ("ce", "che"),
    ("ch", "cha"),
    ("co", "cos"),
    ("cr", "cre"),
    ("cs", "ces"),
    ("cu", "chu"),
    ("cv", "chv"),
    ("cy", "cym"),
    ("da", "dan"),
    ("de", "deu"),
    ("dv", "div"),
    ("dz", "dzo"),
    ("ee", "ewe"),
    ("el", "ell"),
    ("en", "eng"),
    ("eo", "epo"),
    ("es", "spa"),
    ("et", "est"),
    ("eu", "eus"),
    ("fa", "fas"),
    ("ff", "ful"),
    ("fi", "fin"),
    ("fj", "fij"),
    ("fo", "fao"),
    ("fr", "fra"),
    ("fy", "fry"),
    ("ga", "gle"),
    ("gd", "gla"),
    ("gl", "glg"),
    ("gn", "grn"),
    ("gu", "guj"),
    ("gv", "glv"),
    ("ha", "hau"),
    ("he", "heb"),
    ("hi", "hin"),
    ("ho", "hmo"),
    ("hr", "hrv"),
    ("ht", "hat"),
    ("hu", "hun"),
    ("hy", "hye"),
    ("hz", "her"),
    ("ia", "ina"),
    ("id", "ind"),
    ("ie", "ile"),
    ("ig", "ibo"),
    ("ii", "iii"),
    ("ik", "ipk"),
    ("io", "ido"),
    ("is", "isl"),
    ("it", "ita"),
    ("iu", "iku"),
    ("ja", "jpn"),
    ("jv", "jav"),
    ("ka", "kat"),
    ("kg", "kon"),
    ("ki", "kik"),
    ("kj", "kua"),
    ("kk", "kaz"),
    ("kl", "kal"),
    ("km", "khm"),
    ("kn", "kan"),
    ("ko", "kor"),
    ("kr", "kau"),
    ("ks", "kas"),
    ("ku", "kur"),
    ("kv", "kom"),
    ("kw", "cor"),
    ("ky", "kir"),
    ("la", "lat"),
    ("lb", "ltz"),
    ("lg", "lug"),
    ("li", "lim"),
    ("ln", "lin"),
    ("lo", "lao"),
    ("lt", "lit"),
    ("lu", "lub"),
    ("lv", "lav"),
    ("mg", "mlg"),
    ("mh", "mah"),
    ("mi", "mri"),
    ("mk", "mkd"),
    ("ml", "mal"),
    ("mn", "mon"),
    ("mr", "mar"),
    ("ms", "msa"),
    ("mt", "mlt"),
    ("my", "mya"),
    ("na", "nau"),
    ("nb", "nob"),
    ("nd", "nde"),
    ("ne", "nep"),
    ("ng", "ndo"),
    ("nl", "nld"),
    ("nn", "nno"),
    ("no", "nor"),
    ("nr", "nbl"),
    ("nv", "nav"),
    ("ny", "nya"),
    ("oc", "oci"),
    ("oj", "oji"),
    ("om", "orm"),
    ("or", "ori"),
    ("os", "oss"),
    ("pa", "pan"),
    ("pi", "pli"),
    ("pl", "pol"),
    ("ps", "pus"),
    ("pt", "por"),
    ("qu", "que"),
    ("rm", "roh"),
    ("rn", "run"),
    ("ro", "ron"),
    ("ru", "rus"),
    ("rw", "kin"),
    ("sa", "san"),
    ("sc", "srd"),
    ("sd", "snd"),
    ("se", "sme"),
    ("sg", "sag"),
    ("si", "sin"),
    ("sk", "slk"),
    ("sl", "slv"),
    ("sm", "smo"),
    ("sn", "sna"),
    ("so", "som"),
    ("sq", "sqi"),
    ("sr", "srp"),
    ("ss", "ssw"),
    ("st", "sot"),
    ("su", "sun"),
    ("sv", "swe"),
    ("sw", "swa"),
    ("ta", "tam"),
    ("te", "tel"),
    ("tg", "tgk"),
    ("th", "tha"),
    ("ti", "tir"),
    ("tk", "tuk"),
    ("tl", "tgl"),
    ("tn", "tsn"),
    ("to", "ton"),
    ("tr", "tur"),
    ("ts", "tso"),
    ("tt", "tat"),
    ("tw", "twi"),
    ("ty", "tah"),
    ("ug", "uig"),
    ("uk", "ukr"),
    ("ur", "urd"),
    ("uz", "uzb"),
    ("ve", "ven"),
    ("vi", "vie"),
    ("vo", "vol"),
    ("wa", "wln"),
    ("wo", "wol"),
    ("xh", "xho"),
    ("yi", "yid"),
    ("yo", "yor"),
    ("za", "zha"),
    ("zh", "zho"),
    ("zu", "zul"),
];

const BIBLIOGRAPHIC: [(&str, &str); 20] = [
    ("alb", "sqi"),
    ("arm", "hye"),
    ("baq", "eus"),
    ("bur", "mya"),
    ("chi", "zho"),
    ("cze", "ces"),
    ("dut", "nld"),
    ("fre", "fra"),
    ("geo", "kat"),
    ("ger", "deu"),
    ("gre", "ell"),
    ("ice", "isl"),
    ("mac", "mkd"),
    ("mao", "mri"),
    ("may", "msa"),
    ("per", "fas"),
    ("rum", "ron"),
    ("slo", "slk"),
    ("tib", "bod"),
    ("wel", "cym"),
];

// Not UI text: some books name their language in English words instead of a code.
const NAMES: [(&str, &str); 73] = [
    ("albanian", "sqi"),
    ("arabic", "ara"),
    ("armenian", "hye"),
    ("basque", "eus"),
    ("belarusian", "bel"),
    ("bengali", "ben"),
    ("bosnian", "bos"),
    ("bulgarian", "bul"),
    ("burmese", "mya"),
    ("catalan", "cat"),
    ("chinese", "zho"),
    ("croatian", "hrv"),
    ("czech", "ces"),
    ("danish", "dan"),
    ("dutch", "nld"),
    ("english", "eng"),
    ("esperanto", "epo"),
    ("estonian", "est"),
    ("finnish", "fin"),
    ("french", "fra"),
    ("galician", "glg"),
    ("georgian", "kat"),
    ("german", "deu"),
    ("greek", "ell"),
    ("gujarati", "guj"),
    ("hebrew", "heb"),
    ("hindi", "hin"),
    ("hungarian", "hun"),
    ("icelandic", "isl"),
    ("indonesian", "ind"),
    ("irish", "gle"),
    ("italian", "ita"),
    ("japanese", "jpn"),
    ("kannada", "kan"),
    ("kazakh", "kaz"),
    ("khmer", "khm"),
    ("korean", "kor"),
    ("latin", "lat"),
    ("latvian", "lav"),
    ("lithuanian", "lit"),
    ("macedonian", "mkd"),
    ("malay", "msa"),
    ("malayalam", "mal"),
    ("maltese", "mlt"),
    ("marathi", "mar"),
    ("mongolian", "mon"),
    ("nepali", "nep"),
    ("norwegian", "nor"),
    ("persian", "fas"),
    ("polish", "pol"),
    ("portuguese", "por"),
    ("punjabi", "pan"),
    ("romanian", "ron"),
    ("russian", "rus"),
    ("sanskrit", "san"),
    ("serbian", "srp"),
    ("sinhala", "sin"),
    ("slovak", "slk"),
    ("slovenian", "slv"),
    ("spanish", "spa"),
    ("swahili", "swa"),
    ("swedish", "swe"),
    ("tamil", "tam"),
    ("telugu", "tel"),
    ("thai", "tha"),
    ("tibetan", "bod"),
    ("turkish", "tur"),
    ("ukrainian", "ukr"),
    ("urdu", "urd"),
    ("uzbek", "uzb"),
    ("vietnamese", "vie"),
    ("welsh", "cym"),
    ("yiddish", "yid"),
];

fn primary(code: &str) -> String {
    code.trim()
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

pub fn is_unknown(code: &str) -> bool {
    primary(code) == "und"
}

pub fn code_of_name(language: &str) -> Option<&'static str> {
    let name = primary(language);
    NAMES
        .iter()
        .find(|(english, _)| *english == name)
        .map(|(_, code)| *code)
}

pub fn three_letter(code: &str) -> String {
    if let Some(code) = code_of_name(code) {
        return code.to_owned();
    }
    let base = primary(code);
    CODES
        .iter()
        .find(|(two, _)| *two == base)
        .or_else(|| BIBLIOGRAPHIC.iter().find(|(b, _)| *b == base))
        .map_or(base, |(_, t)| (*t).to_owned())
}

pub fn full_tag(stored: &str, tags: &[String]) -> String {
    let code = three_letter(stored);
    tags.iter()
        .filter(|tag| three_letter(tag) == code)
        .find_map(|tag| {
            let subtags = tag.trim().replace('_', "-");
            let (_, subtags) = subtags.split_once('-').filter(|(_, s)| !s.is_empty())?;
            let language = two_letter(&code).unwrap_or(&code);
            Some(format!("{language}-{subtags}"))
        })
        .unwrap_or_else(|| stored.to_owned())
}

pub fn two_letter(code: &str) -> Option<&'static str> {
    let code = code.to_ascii_lowercase();
    let terminology = BIBLIOGRAPHIC
        .iter()
        .find(|(b, _)| *b == code)
        .map_or(code.as_str(), |(_, t)| t);
    CODES
        .iter()
        .find(|(_, t)| *t == terminology)
        .map(|(two, _)| *two)
}

pub fn two_letter_of(language: &str) -> Option<String> {
    let language = code_of_name(language).unwrap_or(language);
    let primary = language
        .trim()
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_lowercase();
    match primary.len() {
        2 => Some(primary),
        3 if primary == "nor" => Some("nb".to_owned()),
        3 => two_letter(&primary).map(str::to_owned),
        _ => None,
    }
}

#[cfg(test)]
#[path = "language_code_tests.rs"]
mod tests;
