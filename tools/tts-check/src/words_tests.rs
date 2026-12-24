use super::*;

fn words(lang: &str, text: &str) -> String {
    normalize(lang, text).join(" ")
}

#[test]
fn case_and_punctuation_go() {
    assert_eq!(
        words("en", "\"Mind the step,\" whispered Oliver."),
        "mind the step whispered oliver"
    );
    assert_eq!(
        words("fr", "« Crois-tu vraiment qu'il reviendra ? »"),
        "crois tu vraiment quil reviendra"
    );
    assert_eq!(words("es", "¿Por qué?"), "por qué");
}

#[test]
fn the_curly_apostrophe_is_the_straight_one() {
    assert_eq!(words("en", "professor’s"), words("en", "professor's"));
}

#[test]
fn a_time_is_one_number() {
    assert_eq!(words("en", "at 3:15,"), "at 315");
    assert_eq!(words("en", "at 3.15"), "at 315");
    assert_eq!(words("en", "at 315"), "at 315");
    assert_eq!(words("fr", "à 3h15"), "à 315");
    assert_eq!(words("fr", "à 3 h 15"), "à 315");
    assert_eq!(words("en", "In 1984, 42 hours"), "in 1984 42 hours");
}

#[test]
fn a_german_day_in_words_and_in_digits_is_one_word() {
    assert_eq!(
        normalize("de", "Am 12. Oktober, den 30. Mai"),
        normalize("de", "am zwölften Oktober den dreißigsten Mai")
    );
}

#[test]
fn a_dutch_ordinal_in_words_and_in_digits_is_one_word() {
    assert_eq!(
        words("nl", "den vijfentwintigste augustus"),
        "den 25 augustus"
    );
    assert_eq!(words("nl", "den 25ste augustus"), "den 25 augustus");
    assert_eq!(words("nl", "in de derde compagnie"), "in de 3 compagnie");
    assert_eq!(words("nl", "de honderdeerste, de eerste"), "de 101 de 1");
    assert_eq!(
        words("nl", "de beste, het laatste einde"),
        "de beste het laatste einde"
    );
}

#[test]
fn a_dutch_article_after_a_number_in_digits_stays() {
    assert_eq!(
        words("nl", "Toen in 1830 de opstand begon"),
        "toen in 1830 de opstand begon"
    );
    assert_eq!(words("nl", "in 1830 den oorlog"), "in 1830 den oorlog");
    assert_eq!(words("nl", "om 3, de deur"), "om 3 de deur");
    assert_eq!(words("nl", "de 2de, 4den en 19e man"), "de 2 4 en 19 man");
}

#[test]
fn dutch_number_words_become_digits() {
    assert_eq!(words("nl", "sedert achttienhonderdvijftien"), "sedert 1815");
    assert_eq!(words("nl", "duizend achthonderdvijftien"), "1815");
    assert_eq!(words("nl", "tweeëntwintig en zevenenveertig"), "22 en 47");
    assert_eq!(words("nl", "vijf honderd"), "500");
    assert_eq!(words("nl", "een man"), "een man");
}

#[test]
fn english_number_words_become_digits() {
    assert_eq!(words("en", "forty-two hours"), "42 hours");
    assert_eq!(words("en", "three hundred passengers"), "300 passengers");
    assert_eq!(words("en", "in nineteen eighty-four"), "in 1984");
    assert_eq!(words("en", "two thousand and twelve"), "2012");
    assert_eq!(words("en", "three fifteen"), "315");
    assert_eq!(words("en", "seventeen shillings"), "17 shillings");
    assert_eq!(words("en", "bread and butter"), "bread and butter");
    assert_eq!(words("en", "one and two"), "1 and 2");
}

#[test]
fn french_number_words_become_digits() {
    assert_eq!(words("fr", "mille neuf cent quatre-vingt-quatre"), "1984");
    assert_eq!(words("fr", "quarante-deux heures"), "42 heures");
    assert_eq!(words("fr", "trois cents voyageurs"), "300 voyageurs");
    assert_eq!(words("fr", "dix-sept francs"), "17 francs");
    assert_eq!(words("fr", "soixante et onze"), "71");
    assert_eq!(words("fr", "quatre-vingt-dix-sept"), "97");
    assert_eq!(words("fr", "vingt et un"), "21");
}

#[test]
fn spanish_and_portuguese_number_words_become_digits() {
    assert_eq!(words("es", "mil novecientos ochenta y cuatro"), "1984");
    assert_eq!(words("es", "cuarenta y dos horas"), "42 horas");
    assert_eq!(words("es", "trescientos pasajeros"), "300 pasajeros");
    assert_eq!(words("es", "pan y vino"), "pan y vino");
    assert_eq!(words("pt", "mil novecentos e oitenta e quatro"), "1984");
    assert_eq!(words("pt", "quarenta e duas horas"), "42 horas");
    assert_eq!(words("pt", "dois e três"), "2 e 3");
    assert_eq!(words("pt", "a chuva e o vento"), "a chuva e o vento");
}

#[test]
fn swedish_compound_numbers_become_digits() {
    assert_eq!(words("sv", "år nittonhundraåttiofyra"), "år 1984");
    assert_eq!(words("sv", "fyrtiotvå timmar"), "42 timmar");
    assert_eq!(words("sv", "trehundra passagerare"), "300 passagerare");
    assert_eq!(words("sv", "tre hundra"), "300");
    assert_eq!(words("sv", "tioåring"), "tioåring");
}

#[test]
fn russian_number_words_become_digits() {
    assert_eq!(
        words("ru", "увозя триста пассажиров"),
        words("ru", "увозя 300 пассажиров")
    );
    assert_eq!(words("ru", "сорок два часа"), "42 часа");
    assert_eq!(words("ru", "тысяча девятьсот восемьдесят четыре"), "1984");
    assert_eq!(words("ru", "две тысячи двадцать шесть"), "2026");
    assert_eq!(words("ru", "семнадцать рублей"), "17 рублей");
}

#[test]
fn a_compound_that_whisper_splits_is_one_word() {
    let join = |reference: &str, heard: &str| {
        join_split(&normalize("nl", reference), normalize("nl", heard)).join(" ")
    };
    assert_eq!(
        join("een kist sinaasappels", "een kist sinaas appels"),
        "een kist sinaasappels"
    );
    assert_eq!(
        join(
            "van een klaslokaal begraven",
            "van een klas lokaal begraven"
        ),
        "van een klaslokaal begraven"
    );
    assert_eq!(join("naar Valdimora", "naar Val di Mora"), "naar valdimora");
    assert_eq!(
        join("klas lokaal of klaslokaal", "klas lokaal of klaslokaal"),
        "klas lokaal of klaslokaal"
    );
    assert_eq!(
        join("de vuurtorenwachter", "de vuurtoor wachten"),
        "de vuurtoor wachten"
    );
}

#[test]
fn digits_stay_digits() {
    assert_eq!(words("en", "In 1984, 42 hours"), "in 1984 42 hours");
}

#[test]
fn an_amount_in_digits_and_in_words_is_one_word() {
    for (lang, spoken, written) in [
        ("en", "ten thousand a year", "10,000 a year"),
        ("en", "three million", "3 million"),
        ("en", "three million", "3,000,000"),
        (
            "en",
            "three million two hundred thousand",
            "3 million 200 thousand",
        ),
        ("en", "five hundred men", "5 hundred men"),
        ("ru", "десять тысяч", "10 тысяч"),
        ("ru", "десять тысяч", "10 000"),
        ("nl", "tienduizend gulden", "10.000 gulden"),
        ("nl", "drie miljoen", "3 miljoen"),
        (
            "nl",
            "in achttienhonderddertig duizend man",
            "in 1830 duizend man",
        ),
        ("fr", "dix mille francs", "10\u{202f}000 francs"),
        ("es", "diez mil reales", "10.000 reales"),
        ("es", "mil doscientos millones", "1.200 millones"),
        ("pt", "dez mil", "10 mil"),
        ("sv", "tio tusen kronor", "10 000 kronor"),
    ] {
        assert_eq!(
            words(lang, spoken),
            words(lang, written),
            "{lang}: {written}"
        );
    }
}

#[test]
fn numbers_in_a_list_stay_apart() {
    assert_eq!(words("en", "42, 300 and 1984, 300"), "42 300 and 1984 300");
    assert_eq!(words("en", "in 1984 a million"), "in 1984 a 1000000");
    assert_eq!(
        words("en", "in eighteen forty 3 million"),
        "in 1840 3000000"
    );
    assert_eq!(
        words("en", "in nineteen hundred 5 thousand"),
        "in 1900 5000"
    );
}

#[test]
fn the_word_error_rate_counts_each_kind_of_edit() {
    let r = |s: &str| s.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let a = align(&r("the cat sat on the mat"), &r("the cat sat on mat"));
    assert_eq!(a.errors(), 1);
    assert_eq!(a.edits, vec![Edit::Deleted("the".into())]);
    let a = align(&r("a b c"), &r("a x c d"));
    assert_eq!(a.errors(), 2);
    assert_eq!(
        a.edits,
        vec![
            Edit::Substituted("b".into(), "x".into()),
            Edit::Inserted("d".into())
        ]
    );
    let a = align(&r("a b"), &r("a b"));
    assert_eq!(a.errors(), 0);
}

#[test]
fn german_and_italian_numbers_are_words_on_both_sides() {
    assert_eq!(
        normalize("de", "Im Jahr 1984"),
        normalize("de", "im Jahr neunzehnhundertvierundachtzig")
    );
    assert_eq!(
        normalize("it", "alle 3:15"),
        normalize("it", "alle tre quindici")
    );
}

#[test]
fn hindi_and_russian_spellings_of_one_sound_are_one_word() {
    assert_eq!(normalize("hi", "गाँव"), normalize("hi", "गांव"));
    assert_eq!(normalize("hi", "आवाज़ ख़ुद"), normalize("hi", "आवाज खुद"));
    assert_eq!(normalize("ru", "вернётся"), normalize("ru", "вернется"));
    assert_ne!(normalize("hi", "चीड़"), normalize("hi", "चीर"));
}

#[test]
fn chinese_and_japanese_compare_character_by_character() {
    assert_eq!(words("zh", "你好，世界。"), "你 好 世 界");
    assert_eq!(words("ja", "こんにちは、世界"), "こ ん に ち は 世 界");
    assert_eq!(words("zh", "在1984年"), "在 1984 年");
}

#[test]
fn traditional_chinese_is_compared_as_simplified() {
    assert_eq!(
        normalize("zh", "我在年青時候也曾經做過許多夢，後來大半忘卻了"),
        normalize("zh", "我在年青时候也曾经做过许多梦后来大半忘却了")
    );
}
