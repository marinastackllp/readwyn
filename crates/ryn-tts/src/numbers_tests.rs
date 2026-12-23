use super::*;

#[test]
fn spanish_numbers_are_words() {
    assert_eq!(
        spell("En 1984, perro", "es-ES"),
        "En mil novecientos ochenta y cuatro, perro"
    );
    assert_eq!(words(21, "es"), "veintiuno");
    assert_eq!(words(100, "es"), "cien");
    assert_eq!(words(115, "es"), "ciento quince");
    assert_eq!(words(21_000, "es"), "veintiún mil");
    assert_eq!(words(1_000_000, "es"), "un millón");
    assert_eq!(words(3_000_000, "es"), "tres millones");
    assert_eq!(spell("a las 3:15 con", "es-ES"), "a las tres quince con");
    assert_eq!(
        spell("pesa 2,5 kilos", "es-ES"),
        "pesa dos coma cinco kilos"
    );
    assert_eq!(spell("son 12.000 libros", "es-ES"), "son doce mil libros");
}

#[test]
fn french_numbers_are_words() {
    assert_eq!(words(21, "fr"), "vingt et un");
    assert_eq!(words(71, "fr"), "soixante et onze");
    assert_eq!(words(80, "fr"), "quatre-vingts");
    assert_eq!(words(81, "fr"), "quatre-vingt-un");
    assert_eq!(words(99, "fr"), "quatre-vingt-dix-neuf");
    assert_eq!(words(200, "fr"), "deux cents");
    assert_eq!(words(201, "fr"), "deux cent un");
    assert_eq!(words(1984, "fr"), "mille neuf cent quatre-vingt-quatre");
    assert_eq!(words(200_000, "fr"), "deux cent mille");
    assert_eq!(words(2_000_000, "fr"), "deux millions");
}

#[test]
fn portuguese_numbers_are_words() {
    assert_eq!(words(21, "pt-BR"), "vinte e um");
    assert_eq!(words(16, "pt-BR"), "dezesseis");
    assert_eq!(words(16, "pt-PT"), "dezasseis");
    assert_eq!(words(100, "pt-BR"), "cem");
    assert_eq!(words(134, "pt-BR"), "cento e trinta e quatro");
    assert_eq!(words(1100, "pt-BR"), "mil e cem");
    assert_eq!(words(1234, "pt-BR"), "mil duzentos e trinta e quatro");
    assert_eq!(words(2_000_000, "pt-BR"), "dois milhões");
}

#[test]
fn swedish_german_and_italian_numbers_are_words() {
    assert_eq!(words(21, "sv"), "tjugoett");
    assert_eq!(spell("1984", "sv"), "nittonhundraåttiofyra");
    assert_eq!(words(2024, "sv"), "tvåtusentjugofyra");
    assert_eq!(words(1984, "sv"), "ettusenniohundraåttiofyra");
    assert_eq!(words(21, "de"), "einundzwanzig");
    assert_eq!(words(101, "de"), "hunderteins");
    assert_eq!(spell("1984", "de"), "neunzehnhundertvierundachtzig");
    assert_eq!(words(3_000_000, "de"), "drei Millionen");
    assert_eq!(words(21, "it"), "ventuno");
    assert_eq!(words(23, "it"), "ventitré");
    assert_eq!(words(1984, "it"), "millenovecentottantaquattro");
    assert_eq!(words(2000, "it"), "duemila");
}

#[test]
fn english_numbers_and_years_are_words() {
    assert_eq!(words(42, "en"), "forty-two");
    assert_eq!(spell("1984", "en"), "nineteen eighty-four");
    assert_eq!(words(2005, "en"), "two thousand five");
    assert_eq!(
        spell("about 1,250 pages", "en-US"),
        "about one thousand two hundred fifty pages"
    );
    assert_eq!(spell("3.5 miles", "en-GB"), "three point five miles");
}

#[test]
fn a_mark_that_is_not_part_of_a_number_stays() {
    assert_eq!(spell("1, 2, 3.", "es-ES"), "uno, dos, tres.");
    assert_eq!(spell("Chapter 7.", "en-US"), "Chapter seven.");
    assert_eq!(spell("no digits", "fr-FR"), "no digits");
    // A language without number words keeps its digits.
    assert_eq!(spell("42", "ja"), "42");
}

#[test]
fn a_roman_numeral_after_the_word_of_a_chapter_reads_as_a_number() {
    // Pride and Prejudice, Project Gutenberg #1342.
    assert_eq!(roman_numerals("CHAPTER XIV.", "en-US"), "CHAPTER 14.");
    assert_eq!(roman_numerals("Chapter I.", "en-GB"), "Chapter 1.");
    // Les trois mousquetaires, Project Gutenberg #13951.
    assert_eq!(roman_numerals("CHAPITRE IV", "fr-FR"), "CHAPITRE 4");
    assert_eq!(roman_numerals("Capítulo IX", "es-ES"), "Capítulo 9");
    assert_eq!(roman_numerals("Глава XII", "ru-RU"), "Глава 12");
}

#[test]
fn a_heading_of_a_roman_numeral_alone_reads_as_a_number() {
    assert_eq!(roman_numerals("XIV.", "en-US"), "14.");
    assert_eq!(roman_numerals("I.", "de-DE"), "1.");
    assert_eq!(roman_numerals("IV. The ball", "en-US"), "4. The ball");
    // Trafalgar, Project Gutenberg #16961: an initial at the start of a unit.
    assert_eq!(roman_numerals("D. Alonso", "es-ES"), "D. Alonso");
    assert_eq!(
        roman_numerals("M. Dupont entra.", "fr-FR"),
        "M. Dupont entra."
    );
    assert_eq!(roman_numerals("C.", "en-US"), "100.");
    // Episodios Nacionales, Trafalgar, Project Gutenberg #16961.
    assert_eq!(roman_numerals("-IV-", "es-ES"), "-4-");
    assert_eq!(roman_numerals("[XII]", "en-US"), "[12]");
    // El amigo Manso, Project Gutenberg #17340: a title in lower case after the dashes,
    // and a comma after them in the table of contents.
    assert_eq!(roman_numerals("-I- Perdido", "es-ES"), "-1- Perdido");
    assert_eq!(roman_numerals("-V- Trabajo.", "es-ES"), "-5- Trabajo.");
    assert_eq!(roman_numerals("-I-,", "es-ES"), "-1-,");
    assert_eq!(roman_numerals("-XVII-,", "es-ES"), "-17-,");
    assert_eq!(roman_numerals("I, too.", "en-GB"), "I, too.");
    assert_eq!(roman_numerals("I,", "en-GB"), "I,");
}

#[test]
fn a_czech_v_after_a_name_is_a_word_and_a_century_before_its_word_is_a_number() {
    // R.U.R., Project Gutenberg #13083: the speaker, then the line.
    assert_eq!(
        roman_numerals("Fabry V elektrárně, učený pane.", "cs-CZ"),
        "Fabry V elektrárně, učený pane."
    );
    // Project Gutenberg #34225: "stol." is "století" before this step.
    assert_eq!(
        roman_numerals("Koncem XVII. století ležela Větka", "cs-CZ"),
        "Koncem 17. století ležela Větka"
    );
    assert_eq!(roman_numerals("Karel IV.", "cs-CZ"), "Karel čtvrtý.");
}

#[test]
fn a_word_alone_that_is_a_numeral_stays_a_word() {
    // Ricordi del 1870-71, Project Gutenberg #42541: the title page has "DI" on a line.
    assert_eq!(roman_numerals("DI", "it-IT"), "DI");
    assert_eq!(roman_numerals("MI", "es-ES"), "MI");
    assert_eq!(roman_numerals("DI.", "en-GB"), "501.");
}

#[test]
fn a_roman_numeral_after_an_abbreviation_of_a_volume_reads_as_a_number() {
    // Le opere di Giuseppe Parini, Project Gutenberg #45334.
    assert_eq!(roman_numerals("Vol. I.", "it-IT"), "Vol. 1.");
    assert_eq!(roman_numerals("Vol. II.", "pt-BR"), "Vol. 2.");
}

#[test]
fn a_list_of_roman_numerals_reads_as_numbers() {
    // Pride and Prejudice, Project Gutenberg #1342: the table of contents.
    assert_eq!(
        roman_numerals("Chapter: I., II., III., IV., XLI.", "en-GB"),
        "Chapter: 1., 2., 3., 4., 41."
    );
    assert_eq!(roman_numerals("-I- -II- -III-", "es-ES"), "-1- -2- -3-");
    let text = "I, I think, I—I do not know.";
    assert_eq!(roman_numerals(text, "en-GB"), text);
    let text = "He wrote to C. D. Smith and M. L. Vance.";
    assert_eq!(roman_numerals(text, "en-GB"), text);
}

#[test]
fn the_word_i_stays_a_word() {
    let text = "So I went home, and I slept.";
    assert_eq!(roman_numerals(text, "en-US"), text);
    assert_eq!(roman_numerals("I. ", "en-US"), "1. ");
    assert_eq!(
        roman_numerals("Then Tom and I left.", "en-US"),
        "Then Tom and I left."
    );
    assert_eq!(roman_numerals("Yes, I did.", "en-US"), "Yes, I did.");
}

#[test]
fn a_regnal_number_reads_as_the_language_reads_it() {
    // A Child's History of England, Project Gutenberg #699.
    assert_eq!(
        roman_numerals("Henry VIII was king.", "en-GB"),
        "Henry the eighth was king."
    );
    assert_eq!(
        roman_numerals("Louis XIII et Louis I.", "fr-FR"),
        "Louis 13 et Louis premier."
    );
    assert_eq!(
        roman_numerals("Felipe II y Alfonso XIII", "es-ES"),
        "Felipe segundo y Alfonso 13"
    );
    assert_eq!(roman_numerals("Dom Pedro II", "pt-BR"), "Dom Pedro segundo");
    assert_eq!(
        roman_numerals("Carlo V e Pio IX", "it-IT"),
        "Carlo quinto e Pio nono"
    );
    assert_eq!(
        roman_numerals("Karl V. kam", "de-DE"),
        "Karl der Fünfte kam"
    );
    assert_eq!(
        roman_numerals("unter Karl V.", "de-DE"),
        "unter Karl der Fünfte."
    );
    assert_eq!(roman_numerals("Willem III", "nl-NL"), "Willem de derde");
    assert_eq!(roman_numerals("Пётр I", "ru-RU"), "Пётр первый");
    assert_eq!(roman_numerals("Karel IV.", "cs-CZ"), "Karel čtvrtý.");
    assert_eq!(roman_numerals("Zygmunt III", "pl-PL"), "Zygmunt trzeci");
    assert_eq!(
        roman_numerals("Kustaa II Aadolf", "fi-FI"),
        "Kustaa toinen Aadolf"
    );
}

#[test]
fn a_roman_century_reads_as_an_ordinal() {
    assert_eq!(
        roman_numerals("au XIXe siècle", "fr-FR"),
        "au dix-neuvième siècle"
    );
    assert_eq!(roman_numerals("François Ier", "fr-FR"), "François premier");
    assert_eq!(roman_numerals("el siglo XIX", "es-ES"), "el siglo 19");
}

#[test]
fn a_word_that_looks_like_a_numeral_stays_a_word() {
    for text in ["La Vie est belle.", "Ce Lie.", "Le Ce de Mer"] {
        assert_eq!(roman_numerals(text, "fr-FR"), text);
    }
    assert_eq!(
        roman_numerals("Vitamin C and Block D", "en-US"),
        "Vitamin C and Block D"
    );
    assert_eq!(
        roman_numerals("I promessi sposi", "it-IT"),
        "I promessi sposi"
    );
}

#[test]
fn a_year_reads_as_a_year_and_the_other_numbers_stay() {
    // The Hound of the Baskervilles, Project Gutenberg #2852.
    assert_eq!(
        years(
            "“Presented to James Mortimer, M.R.C.S., from his friends of the C.C.H.,” 1884.",
            "en-GB"
        ),
        "“Presented to James Mortimer, M.R.C.S., from his friends of the C.C.H.,” eighteen eighty-four."
    );
    assert_eq!(
        years("1842 und 2024", "de-DE"),
        "achtzehnhundertzweiundvierzig und 2024"
    );
    assert_eq!(years("år 1842", "sv-SE"), "år artonhundrafyrtiotvå");
    // De Geschiedenis van den Belgischen Opstand, Project Gutenberg #11287: espeak-ng reads
    // "1815" as an amount, "duizend achthonderdvijftien".
    assert_eq!(
        years("Zoo was de toestand sedert 1815.", "nl-NL"),
        "Zoo was de toestand sedert achttienhonderdvijftien."
    );
    assert_eq!(
        years("in 1922, 1900 en 1801", "nl-BE"),
        "in negentienhonderdtweeëntwintig, negentienhonderd en achttienhonderdeen"
    );
    assert_eq!(
        years(
            "A1842, 3.1842, 1842.5, 18:42, 12345, 1,842 and 999",
            "en-GB"
        ),
        "A1842, 3.1842, 1842.5, 18:42, 12345, 1,842 and 999"
    );
    assert_eq!(years("en 1842", "fr-FR"), "en 1842");
}

#[test]
fn a_heading_of_a_numeral_and_a_title_in_capitals_reads_the_number() {
    // Le tour du monde en quatre-vingts jours, Project Gutenberg #800.
    assert_eq!(
        roman_numerals("II OÙ PASSEPARTOUT EST CONVAINCU", "fr-FR"),
        "2 OÙ PASSEPARTOUT EST CONVAINCU"
    );
    // A numeral of one letter in a language where "I", "V", and "X" are no words.
    assert_eq!(
        roman_numerals(
            "I DANS LEQUEL PHILEAS FOGG ET PASSEPARTOUT S'ACCEPTENT RÉCIPROQUEMENT",
            "fr-FR"
        ),
        "1 DANS LEQUEL PHILEAS FOGG ET PASSEPARTOUT S'ACCEPTENT RÉCIPROQUEMENT"
    );
    assert_eq!(
        roman_numerals("V DANS LEQUEL UNE NOUVELLE VALEUR APPARAÎT", "fr-FR"),
        "5 DANS LEQUEL UNE NOUVELLE VALEUR APPARAÎT"
    );
    assert_eq!(
        roman_numerals("X OÙ PASSEPARTOUT EST TROP HEUREUX", "fr-FR"),
        "10 OÙ PASSEPARTOUT EST TROP HEUREUX"
    );
    // "I" is a word of Italian ("the"), and "V" of Czech ("in").
    assert_eq!(
        roman_numerals("I PROMESSI SPOSI", "it-IT"),
        "I PROMESSI SPOSI"
    );
    assert_eq!(roman_numerals("V ELEKTRÁRNĚ", "cs-CZ"), "V ELEKTRÁRNĚ");
    // La Barraca, Vicente Blasco Ibáñez, Project Gutenberg #14944: the Italian title of a
    // translation in a Spanish book.
    assert_eq!(
        roman_numerals("I QUATTRO CAVALIERI DELL'APOCALIPSE. Trad.", "es-ES"),
        "I QUATTRO CAVALIERI DELL'APOCALIPSE. Trad."
    );
    assert_eq!(roman_numerals("I AM HERE", "en-GB"), "I AM HERE");
    assert_eq!(roman_numerals("MIX it well", "en-GB"), "MIX it well");
    // A Child's History of England, Project Gutenberg #699.
    assert_eq!(
        roman_numerals("ENGLAND UNDER HENRY VIII", "en-GB"),
        "ENGLAND UNDER HENRY the eighth"
    );
    assert_eq!(roman_numerals("TOM AND I", "en-GB"), "TOM AND I");
}

#[test]
fn a_german_day_before_a_month_reads_as_an_ordinal() {
    // Aus der Jugendzeit, Project Gutenberg #60703.
    assert_eq!(
        german_dates("Eschau bei Aschaffenburg, den 30. Mai 1851"),
        "Eschau bei Aschaffenburg, den dreißigsten Mai 1851"
    );
    assert_eq!(
        german_dates("Am 12. Oktober 1613, morgens drei Uhr"),
        "Am zwölften Oktober 1613, morgens drei Uhr"
    );
    // After "der", "die", or "das", the ending is "-te".
    assert_eq!(
        german_dates("der 1. März war kalt, bis zum 3. Juli"),
        "der erste März war kalt, bis zum dritten Juli"
    );
    // A number that is no day, or no month after it, stays.
    assert_eq!(
        german_dates("im Jahre 37. Dann kam der 40. Mai, Seite 12. Maier"),
        "im Jahre 37. Dann kam der 40. Mai, Seite 12. Maier"
    );
}

#[test]
fn a_finnish_ordinal_in_digits_reads_as_an_ordinal() {
    // Välskärin kertomuksia 1, Project Gutenberg #36190.
    assert_eq!(finnish_ordinals("3."), "kolmas");
    assert_eq!(
        finnish_ordinals("syyskuun 8. p:nä 1769"),
        "syyskuun kahdeksantena päivänä 1769"
    );
    assert_eq!(finnish_ordinals("3. luku"), "kolmas luku");
    assert_eq!(
        finnish_ordinals("21. luku"),
        "kahdeskymmenesensimmäinen luku"
    );
    assert_eq!(finnish_ordinals("12. luku"), "kahdestoista luku");
    // A number at the end of a sentence stays.
    assert_eq!(
        finnish_ordinals("Hän tuli vuonna 1769. Sitten 4. Hän"),
        "Hän tuli vuonna 1769. Sitten 4. Hän"
    );
}

#[test]
fn an_amount_of_money_is_no_year() {
    for (text, tag) in [
        ("It cost $1500.", "en-US"),
        ("He earned £1200 a year.", "en-GB"),
        ("It cost €1800 or US$ 1450.", "en-GB"),
        ("Es kostet 1500€.", "de-DE"),
    ] {
        assert_eq!(years(text, tag), text);
    }
    assert_eq!(
        spell("It cost $1500.", "en-US"),
        "It cost $one thousand five hundred."
    );
    assert_eq!(
        years("In 1842 £500 was a fortune.", "en-GB"),
        "In eighteen forty-two £500 was a fortune."
    );
}

#[test]
fn a_letter_that_breaks_off_is_no_heading() {
    for text in ["I...", "I . . .", "I. . . .", "I .", "I—", "I-", "M..."] {
        assert_eq!(roman_numerals(text, "en-US"), text);
    }
    assert_eq!(roman_numerals("I.", "en-US"), "1.");
    assert_eq!(roman_numerals("— I —", "en-US"), "— 1 —");
    assert_eq!(roman_numerals("II...", "en-US"), "2...");
}

#[test]
fn the_word_i_after_a_word_of_a_part_stays_a_word() {
    for text in [
        "No. I don't know him.",
        "No. I, too, saw it.",
        "No. I—I can't.",
        "No. I...",
        "NO. I WILL NOT!",
        "No. I'm sure.",
        "The book I read was long.",
        "That is the part I liked.",
        "He has the letter I wrote and the number I gave him.",
        "The Book I’d read was long.",
        "He read the book. I slept.",
    ] {
        assert_eq!(roman_numerals(text, "en-US"), text);
    }
    for (text, spoken) in [
        ("Book I", "Book 1"),
        ("Exhibit No. I.", "Exhibit No. 1."),
        ("No. I of the series", "No. 1 of the series"),
        ("Act I, Scene II", "Act 1, Scene 2"),
        ("Act I scene II", "Act 1 scene 2"),
        ("Chapter I The Beginning", "Chapter 1 The Beginning"),
        (
            "Book I was printed in Paris.",
            "Book 1 was printed in Paris.",
        ),
        ("Part I's end", "Part 1's end"),
        ("in part I of this book", "in part 1 of this book"),
        ("in chapter I the king dies", "in chapter 1 the king dies"),
        ("see vol. I passim", "see vol. 1 passim"),
    ] {
        assert_eq!(roman_numerals(text, "en-US"), spoken);
    }
}

#[test]
fn a_part_with_a_letter_as_its_name_keeps_the_letter() {
    for (text, tag) in [
        ("Medicare Part D pays for it.", "en-US"),
        ("See Section C.", "en-US"),
        ("Part D", "en-US"),
        ("It starts with the letter C.", "en-US"),
        ("Siehe Teil C.", "de-DE"),
        ("la partie D du livre", "fr-FR"),
    ] {
        assert_eq!(roman_numerals(text, tag), text);
    }
    for (text, tag, spoken) in [
        ("CHAPTER L.", "en-US", "CHAPTER 50."),
        ("Psalm C", "en-US", "Psalm 100"),
        ("LETTER L.", "en-GB", "LETTER 50."),
        ("CHAPITRE L", "fr-FR", "CHAPITRE 50"),
        ("Kapitel C", "de-DE", "Kapitel 100"),
        ("Part V and Section X", "en-US", "Part 5 and Section 10"),
        ("Part CD", "en-US", "Part 400"),
    ] {
        assert_eq!(roman_numerals(text, tag), spoken);
    }
}

#[test]
fn the_word_i_after_a_numeral_and_a_comma_stays_a_word() {
    for (text, spoken) in [
        (
            "In Chapter II, I argue that.",
            "In Chapter 2, I argue that.",
        ),
        ("In Chapter II, I've argued.", "In Chapter 2, I've argued."),
        ("In Chapter II, I'm arguing.", "In Chapter 2, I'm arguing."),
        ("In Chapter II, I’d argue.", "In Chapter 2, I’d argue."),
        ("In Chapter II, I mix them.", "In Chapter 2, I mix them."),
        (
            "In Chapter II, I, too, argue.",
            "In Chapter 2, I, too, argue.",
        ),
        ("In Chapter II, I—I argue.", "In Chapter 2, I—I argue."),
        ("Volumes III, I, II", "Volumes 3, 1, 2"),
        ("Volumes II, I.", "Volumes 2, 1."),
    ] {
        assert_eq!(roman_numerals(text, "en-US"), spoken);
    }
}

#[test]
fn a_word_in_capitals_that_is_a_numeral_stays_a_word() {
    for (text, tag) in [
        ("CHAPITRE DIX", "fr-FR"),
        ("CHAPITRE DIX-SEPT", "fr-FR"),
        ("DIX", "fr-FR"),
        ("DIX PETITS", "fr-FR"),
        ("MIX THE BUTTER", "en-GB"),
        ("IL LIBRO DI GIOBBE", "it-IT"),
    ] {
        assert_eq!(roman_numerals(text, tag), text);
    }
    // In capitals, espeak-ng spells the letters of the word.
    for (text, tag, spoken) in [
        ("CHAPITRE DIX", "fr-FR", "Chapitre Dix"),
        ("DIX", "fr-FR", "Dix"),
        ("DIX PETITS NÈGRES", "fr-FR", "Dix Petits Nègres"),
        ("MIX THE BUTTER", "en-GB", "Mix The Butter"),
        ("El agente del MI6", "es-ES", "El agente del MI6"),
    ] {
        assert_eq!(crate::phonemes::book_text(text, tag), spoken);
    }
    assert_eq!(roman_numerals("CHAPITRE XIX", "fr-FR"), "CHAPITRE 19");
    assert_eq!(roman_numerals("CAPITOLO CI", "it-IT"), "CAPITOLO 101");
}

#[test]
fn german_reads_thousands_with_a_space_or_an_apostrophe_as_one_number() {
    for text in [
        "10 000 Einwohner",
        "10\u{a0}000 Einwohner",
        "10\u{202f}000 Einwohner",
        "10'000 Einwohner",
        "10’000 Einwohner",
        "10.000 Einwohner",
    ] {
        assert_eq!(spell(text, "de"), "zehntausend Einwohner");
    }
    assert_eq!(spell("3 500", "de"), "dreitausendfünfhundert");
    assert_eq!(spell("2 000 000", "de"), "zwei Millionen");
    // Two separators are two numbers, and no number starts with a group "0".
    assert_eq!(spell("10.000 500", "de"), "zehntausend fünfhundert");
    assert_eq!(spell("0 500", "de"), "null fünfhundert");
}

#[test]
fn a_code_that_starts_with_zero_reads_digit_by_digit() {
    for (text, tag, spoken) in [
        ("Agent 007 kam", "de", "Agent null null sieben kam"),
        ("01067 Dresden", "de", "null eins null sechs sieben Dresden"),
        ("el agente 007", "es-ES", "el agente cero cero siete"),
        ("0 Grad", "de", "null Grad"),
        ("um 08:30 Uhr", "de", "um acht dreißig Uhr"),
        ("3:05", "de", "drei fünf"),
    ] {
        assert_eq!(spell(text, tag), spoken);
    }
}

#[test]
fn the_word_i_after_the_first_word_of_a_sentence_stays_a_word() {
    for text in [
        "But I’m tired.",
        "If I'd known",
        "When I’ve finished",
        "Tom I’ll miss.",
        "Am I?",
        "Did I?",
        "Where Am I?",
        "And I, for one, agree.",
        "Finally I, too, agreed.",
        "But I—I can't.",
        "Not I.",
        "Whereas I, too, agreed.",
    ] {
        assert_eq!(roman_numerals(text, "en-US"), text);
    }
    for (text, spoken) in [
        ("Henry I.", "Henry the first."),
        ("Queen Emily V", "Queen Emily the fifth"),
        (
            "Under Charles I, he fled.",
            "Under Charles the first, he fled.",
        ),
        ("Elizabeth I’s court", "Elizabeth the first’s court"),
    ] {
        assert_eq!(roman_numerals(text, "en-US"), spoken);
    }
}

#[test]
fn a_numeral_after_a_word_that_is_no_ruler_is_no_ordinal() {
    for (text, tag, spoken) in [
        ("in World War II.", "en-US", "in World War 2."),
        (
            "After World War I, he left.",
            "en-US",
            "After World War 1, he left.",
        ),
        ("WORLD WAR II", "en-US", "WORLD WAR 2"),
        ("Apollo XI landed.", "en-US", "Apollo 11 landed."),
        ("Type II diabetes", "en-US", "Type 2 diabetes"),
        ("Malcolm X spoke", "en-US", "Malcolm X spoke"),
        ("MALCOLM X", "en-US", "MALCOLM X"),
        (
            "World War I began in 1914.",
            "en-US",
            "World War 1 began in 1914.",
        ),
        ("a Type I error", "en-US", "a Type 1 error"),
        ("WORLD WAR I", "en-US", "WORLD WAR 1"),
        ("Super Bowl XLII", "en-US", "Super Bowl 42"),
        ("Chapters II and V", "en-US", "Chapters 2 and V"),
        ("Hepatitis Type C", "en-US", "Hepatitis Type C"),
        (
            "The Case I took was hard.",
            "en-US",
            "The Case I took was hard.",
        ),
        (
            "After the Great War I went home.",
            "en-US",
            "After the Great War I went home.",
        ),
        (
            "After the Second World War I went home.",
            "en-US",
            "After the Second World War I went home.",
        ),
        (
            "I told Mark I was leaving.",
            "en-US",
            "I told Mark I was leaving.",
        ),
        (
            "A Question I Asked Myself",
            "en-US",
            "A Question I Asked Myself",
        ),
        ("The Type I like", "en-US", "The Type I like"),
        ("Mark II", "en-US", "Mark 2"),
        ("John Marks III", "en-US", "John Marks the third"),
        ("Doktor X kam", "de-DE", "Doktor X kam"),
        (
            "Mr X came with Madame V.",
            "en-GB",
            "Mr X came with Madame V.",
        ),
        ("Area X", "en-US", "Area X"),
        ("Herr X kam", "de-DE", "Herr X kam"),
        ("Monsieur X entra", "fr-FR", "Monsieur X entra"),
        ("El Señor X", "es-ES", "El Señor X"),
        ("Henry VIII", "en-US", "Henry the eighth"),
        ("Malcolm III", "en-US", "Malcolm the third"),
        ("John Smith III", "en-US", "John Smith the third"),
        ("Diabetes Typ II ist", "de-DE", "Diabetes Typ 2 ist"),
        ("na Wereldoorlog II.", "nl-NL", "na Wereldoorlog 2."),
    ] {
        assert_eq!(roman_numerals(text, tag), spoken);
    }
}
