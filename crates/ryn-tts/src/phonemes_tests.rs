use super::*;

#[test]
fn a_time_and_a_dash_are_written_for_the_phonemizer() {
    assert_eq!(normalize("at 7:30 sharp"), "at 7 30 sharp");
    assert_eq!(normalize("ratio 2:1"), "ratio 2:1");
    assert_eq!(normalize("well—no"), "well, no");
    assert_eq!(normalize("A –– B"), "A, B");
    // A Child's History of England, Charles Dickens, Project Gutenberg #699: a dash after
    // a comma or a stop adds no second mark.
    assert_eq!(normalize("America,—a land"), "America, a land");
    assert_eq!(normalize("he left.—Then"), "he left. Then");
}

#[test]
fn kokoro_english_has_kokoro_symbols() {
    let p = for_kokoro("en-US").expect("phonemizer");
    let s = p.phonemes("It was the best of times.").expect("phonemes");
    assert!(s.contains("tˈImz"), "{s}");
}

#[test]
fn a_possessive_before_a_mark_is_one_word() {
    // Silas Marner, Project Gutenberg #550: the last words of Chapter XIV.
    let end = "the hand may be a little child’s";
    for tag in ["en-US", "en-GB"] {
        let p = for_kokoro(tag).expect("phonemizer");
        for mark in ["", ".", ",", ";", "!", "?", ".”"] {
            let s = p.phonemes(&format!("{end}{mark}")).expect("phonemes");
            assert!(s.contains("ʧˈIldz"), "{tag} {mark}: {s}");
        }
        // The quotes around the words stay quotes.
        let s = p.phonemes("‘It is the child’s,’ he said.").expect("ok");
        assert!(s.contains("ʧˈIldz,”"), "{tag}: {s}");
    }
}

#[test]
fn a_word_outside_the_lexicon_still_has_sounds() {
    let p = for_kokoro("en-GB").expect("phonemizer");
    let s = p.phonemes("Blorptastic.").expect("phonemes");
    assert!(!s.contains('❓'), "{s}");
    assert!(s.chars().filter(|c| c.is_alphabetic()).count() >= 5, "{s}");
}

#[test]
fn a_name_outside_the_lexicon_is_read_and_not_spelled() {
    if crate::espeak::find().is_none() {
        ryn_test_rules::skip("espeak-ng is not found: the test does not run");
        return;
    }
    // Pride and Prejudice, Project Gutenberg #1342.
    let p = for_kokoro("en-GB").expect("phonemizer");
    let s = p
        .phonemes("Netherfield is taken by a young man.")
        .expect("phonemes");
    let name = s.split(' ').next().unwrap_or_default();
    // Spelled, the name has ten letters and as many stress marks.
    assert!(name.contains('ð'), "{s}");
    assert!(name.chars().filter(|&c| c == 'ˈ').count() <= 2, "{s}");
}

#[test]
fn espeak_style_ipa_maps_to_kokoro_symbols() {
    assert_eq!(kokoro_symbols("tʃeɪn", false), "ʧAn");
    assert_eq!(kokoro_symbols("hoʊm", false), "hOm");
    assert_eq!(kokoro_symbols("hoʊm", true), "hQm");
    assert_eq!(kokoro_symbols("biːd", false), "bid");
}

#[test]
fn the_private_use_characters_become_ipa() {
    let p = for_piper("es-ES", None).expect("phonemizer");
    let s = p.phonemes("Mancha.").expect("phonemes");
    assert!(s.contains("tʃ"), "{s}");
    assert!(
        !s.chars().any(|c| ('\u{E000}'..='\u{F8FF}').contains(&c)),
        "{s}"
    );
}

#[test]
fn a_language_without_a_phonemizer_is_an_error() {
    assert!(for_piper("de-DE", None).is_err());
    assert!(for_kokoro("ja").is_err());
}

#[test]
fn a_named_token_becomes_its_sound() {
    let fr = for_piper("fr-FR", None).expect("phonemizer");
    let s = fr.phonemes("sur la lune").expect("phonemes");
    assert!(!s.contains("vowel"), "{s}");
    assert!(s.contains('y'), "{s}");
    let es = for_piper("es-ES", None).expect("phonemizer");
    let s = es.phonemes("perro").expect("phonemes");
    assert!(!s.contains("rr"), "{s}");
    assert!(s.contains('r'), "{s}");
}

#[test]
fn a_nasal_vowel_has_its_tilde_apart() {
    let pt = for_piper("pt-BR", None).expect("phonemizer");
    let s = pt.phonemes("não").expect("phonemes");
    assert!(!s.chars().any(|c| "ãẽĩõũ".contains(c)), "{s}");
    assert!(s.contains('\u{303}'), "{s}");
}

#[test]
fn numbers_are_read_as_words() {
    let es = for_piper("es-ES", None).expect("phonemizer");
    assert_eq!(
        es.phonemes("En 1984.").expect("phonemes"),
        es.phonemes("En mil novecientos ochenta y cuatro.")
            .expect("phonemes")
    );
    let en = for_piper("en-US", None).expect("phonemizer");
    assert_eq!(
        en.phonemes("At 42.").expect("phonemes"),
        en.phonemes("At forty-two.").expect("phonemes")
    );
}

#[test]
fn espeak_ng_phonemizes_piper_and_kokoro_where_it_is_found() {
    let found = crate::espeak::find().is_some();
    let piper = for_piper("fr-FR", Some("fr")).expect("piper");
    assert_eq!(matches!(piper, Phonemizer::Espeak(_)), found, "{piper:?}");
    let kokoro = for_kokoro("pt-BR").expect("kokoro");
    assert_eq!(matches!(kokoro, Phonemizer::Espeak(_)), found, "{kokoro:?}");
    // English Kokoro keeps misaki: Kokoro learned its symbols.
    assert!(matches!(
        for_kokoro("en-US").expect("en"),
        Phonemizer::Misaki(_)
    ));
}

#[test]
fn espeak_ng_reads_the_numbers_itself() {
    if crate::espeak::find().is_none() {
        ryn_test_rules::skip("espeak-ng is not found: the test does not run");
        return;
    }
    let espeak = match for_piper("en-US", Some("en-us")).expect("piper") {
        Phonemizer::Espeak(espeak) => espeak,
        other => panic!("espeak-ng is found, but the phonemizer is {other:?}"),
    };
    let ipa = Phonemizer::Espeak(espeak)
        .phonemes("It was 1984.")
        .expect("ipa");
    assert!(ipa.contains("nˈaɪntiːn"), "{ipa}");
}

#[test]
fn a_model_of_text_takes_the_letters_in_lower_case() {
    let p = for_piper_model("uk-UA", Some("uk"), Some("text"), None).expect("text");
    assert!(matches!(p, Phonemizer::Text), "{p:?}");
    assert_eq!(
        p.phonemes("Привіт, Світе!").expect("text"),
        "привіт, світе!"
    );
}

#[test]
fn the_text_of_a_book_reads_its_roman_numerals_as_numbers() {
    // The Hound of the Baskervilles, Project Gutenberg #2852.
    assert_eq!(
        book_text("Chapter III. The Problem", "en-GB"),
        "Chapter 3. The Problem"
    );
    assert_eq!(book_text("CHAPITRE IV", "fr-FR"), "Chapitre 4");
}

#[test]
fn a_run_of_words_in_capitals_is_read_as_words() {
    // Pride and Prejudice, Project Gutenberg #1342, after its drop cap.
    assert_eq!(
        book_text("MR. BENNET was among the earliest", "en-GB"),
        "Mr. Bennet was among the earliest"
    );
    // A Child's History of England, Project Gutenberg #699.
    assert_eq!(book_text("BLUFF KING HAL", "en-GB"), "Bluff King Hal");
    assert_eq!(
        book_text("He heard it on the BBC. NASA and THE BBC", "en-GB"),
        "He heard it on the BBC. NASA and The BBC"
    );
    // Die Verwandlung, Project Gutenberg #22367.
    assert_eq!(book_text("DIE VERWANDLUNG", "de-DE"), "Die Verwandlung");
    // Max Havelaar, Project Gutenberg #11024: a speaker of a scene.
    assert_eq!(book_text("GERECHTSDIENAAR.", "nl-NL"), "Gerechtsdienaar.");
    assert_eq!(book_text("RECHTER.", "nl-NL"), "Rechter.");
    assert_eq!(book_text("het ABC", "nl-NL"), "het ABC");
    // Ricordi del 1870-71, Project Gutenberg #42541: "DI" is a word.
    assert_eq!(
        book_text("LA BATTAGLIA DI SOLFERINO", "it-IT"),
        "La Battaglia Di Solferino"
    );
    assert_eq!(book_text("VIVE HENRI XIV", "es-ES"), "Vive Henri 14");
}

#[test]
fn abbreviations_in_a_list_keep_their_capitals() {
    for text in [
        "Troops from the US, UK and France",
        "the FBI, CIA and police",
        "HIV/AIDS",
        "the WHO (UN)",
    ] {
        assert_eq!(book_text(text, "en-US"), text);
    }
    assert_eq!(book_text("the US & UK", "en-US"), "the US and UK");
    // A sentence or a quotation in capitals is no list.
    assert_eq!(book_text("OH, GOD, HELP ME.", "en-US"), "Oh, God, Help Me.");
    assert_eq!(
        book_text("‘YES, SIR,’ he said to the FBI, CIA", "en-US"),
        "‘Yes, Sir,’ he said to the FBI, CIA"
    );
    let p = for_kokoro("en-US").expect("phonemizer");
    let s = p
        .phonemes(&book_text("the US, UK and France", "en-US"))
        .expect("phonemes");
    assert!(s.contains("jˌuˈɛs"), "{s}");
}

#[test]
fn a_word_in_capitals_with_an_apostrophe_is_one_word() {
    // A Child's History of England, Project Gutenberg #699: the title page.
    assert_eq!(
        book_text("A CHILD’S HISTORY OF ENGLAND", "en-GB"),
        "A Child’s History Of England"
    );
    assert_eq!(
        book_text("NEW YORK: CHARLES SCRIBNER’S SONS", "en-US"),
        "New York: Charles Scribner’s Sons"
    );
    // Le tour du monde en quatre-vingts jours, Project Gutenberg #800.
    assert_eq!(
        book_text("OÙ S'ENGAGE UNE CONVERSATION", "fr-FR"),
        "Où S'engage Une Conversation"
    );
    // Paris, Project Gutenberg #19657.
    assert_eq!(
        book_text("PARIS À VOL D'OISEAU.", "fr-FR"),
        "Paris À Vol D'oiseau."
    );
    assert_eq!(book_text("the BBC’s news", "en-GB"), "the BBC’s news");
}

#[test]
fn st_before_a_name_is_saint() {
    // Pride and Prejudice, Project Gutenberg #1342.
    assert_eq!(
        book_text("his presentation at St. James's had made him", "en-GB"),
        "his presentation at Saint James's had made him"
    );
    // Uncle Tom's Cabin, Project Gutenberg #203: a name before a saint is no street.
    for text in ["Augustine St. Clare was rich.", "At St. James's"] {
        assert!(!book_text(text, "en-GB").contains("Street"), "{text}");
    }
}

#[test]
fn st_after_the_name_of_a_street_is_street() {
    for (text, spoken) in [
        (
            "He lived in Baker St. Then he left.",
            "He lived in Baker Street. Then he left.",
        ),
        ("at 221 Baker St., London", "at 221 Baker Street, London"),
        ("Baker St. is quiet.", "Baker Street is quiet."),
        (
            "on 42nd St. and in Wall St",
            "on 42nd Street and in Wall Street",
        ),
        ("“I live in Baker St.”", "“I live in Baker Street.”"),
    ] {
        assert_eq!(book_text(text, "en-GB"), spoken);
    }
    let p = for_kokoro("en-GB").expect("phonemizer");
    let s = p
        .phonemes(&book_text("He lived in Baker St.", "en-GB"))
        .expect("phonemes");
    assert!(s.contains("stɹˈit") || s.contains("stɹˈiːt"), "{s}");
}

#[test]
fn the_old_spanish_accent_on_a_one_letter_word_goes() {
    // La Barraca, Project Gutenberg #14944.
    assert_eq!(
        book_text("cómo á mediados de 1895 volví á España", "es-ES"),
        "cómo a mediados de 1895 volví a España"
    );
    assert_eq!(
        book_text("é iban deslizándose", "es-ES"),
        "e iban deslizándose"
    );
    // Italian "è" is a word.
    assert_eq!(book_text("è vero", "it-IT"), "è vero");
}

#[test]
fn don_and_dona_are_read_as_words() {
    // Trafalgar, Project Gutenberg #16961.
    assert_eq!(
        book_text("le dijo D. Alonso a D.ª Francisca", "es-ES"),
        "le dijo don Alonso a doña Francisca"
    );
    assert_eq!(book_text("Dª Paca", "es-ES"), "doña Paca");
    // "D." before the name of a woman, without "ª", is "doña" too.
    assert_eq!(
        book_text("los pescozones que me aplicó D. Francisca, movida", "es-ES"),
        "los pescozones que me aplicó doña Francisca, movida"
    );
    assert_eq!(book_text("D. Mercedes", "es-ES"), "doña Mercedes");
    // La Barraca, Vicente Blasco Ibáñez, Project Gutenberg #14944.
    assert_eq!(
        book_text("Edición en 16 vol., con un retrato del autor.", "es-ES"),
        "Edición en 16 volúmenes, con un retrato del autor."
    );
    assert_eq!(book_text("en 1 vol.", "es-ES"), "en 1 volumen.");
    // An initial at the end of a name stays.
    assert_eq!(book_text("Juan D. y Pedro", "es-ES"), "Juan D. y Pedro");
}

#[test]
fn the_ampersand_and_the_number_sign_are_read_as_words() {
    // Pinocchio, Project Gutenberg #52484.
    assert_eq!(
        book_text("FIRENZE R. Bemporad & Figlio — Editori.", "it-IT"),
        "Firenze R. Bemporad e Figlio — Editori."
    );
    // Max Havelaar, Project Gutenberg #11024.
    assert_eq!(
        book_text("Lauriergracht, N° 37.", "nl-NL"),
        "Lauriergracht, nummer 37."
    );
    // Les trois mousquetaires, Project Gutenberg #13951: the sign in lower case.
    assert_eq!(
        book_text("coté le n° 4772 ou 4773", "fr-FR"),
        "coté le numéro 4772 ou 4773"
    );
    assert_eq!(
        book_text("bread, cheese, &c. and AT&T", "en-GB"),
        "bread, cheese, et cetera. and AT&T"
    );
}

#[test]
fn the_old_dutch_spelling_of_ij_is_read_as_ij() {
    // Max Havelaar, Project Gutenberg #11024.
    assert_eq!(book_text("Hy moet hangen.", "nl-NL"), "Hij moet hangen.");
    assert_eq!(
        book_text("om zyn bril te zoeken, natuurlyk", "nl-NL"),
        "om zijn bril te zoeken, natuurlijk"
    );
    // Eline Vere, Project Gutenberg #19563: a name and a loanword stay.
    assert_eq!(
        book_text("sprak Betsy tot de baby", "nl-NL"),
        "sprak Betsy tot de baby"
    );
    // De omwenteling van 1830, Project Gutenberg #11287.
    assert_eq!(
        book_text("den 1sten en de 2de", "nl-NL"),
        "den eerste en de tweede"
    );
    // De omwenteling van 1830, Hendrik Conscience, Project Gutenberg #11287: espeak-ng
    // reads "3e" as "derde" and then the letter "e", so the ordinal is a word.
    assert_eq!(
        book_text("(den 31sten November 1830)", "nl-NL"),
        "(den eenendertigste November achttienhonderddertig)"
    );
    assert_eq!(
        book_text("in de 3de compagnie van het 3de bataljon", "nl-NL"),
        "in de derde compagnie van het derde bataljon"
    );
    assert_eq!(
        book_text("den 25sten Augustus, de 100ste, de 112de", "nl-NL"),
        "den vijfentwintigste Augustus, de honderdste, de honderdtwaalfde"
    );
}

#[test]
fn an_english_ligature_is_two_letters() {
    // A Child's History of England, Project Gutenberg #699.
    assert_eq!(
        book_text("The Phœnicians traded with Cæsar.", "en-GB"),
        "The Phoenicians traded with Caesar."
    );
    // French keeps "œ".
    assert_eq!(book_text("son cœur", "fr-FR"), "son cœur");
}

#[test]
fn the_italian_page_abbreviation_is_a_word() {
    // I promessi sposi, Project Gutenberg #45334: the head of the table of contents.
    assert_eq!(book_text("Pag.", "it-IT"), "Pagina");
    // Ricordi del 1870-71, Project Gutenberg #42541: the elided "che" before a vowel.
    assert_eq!(
        book_text("Dimmi ch’è vero, ch'io lo so. Ch'ella venga.", "it-IT"),
        "Dimmi che è vero, che io lo so. Che ella venga."
    );
    assert_eq!(book_text("a pag. 12", "it-IT"), "a pagina 12");
    assert_eq!(book_text("Pagano.", "it-IT"), "Pagano.");
}

#[test]
fn the_french_titles_are_read_as_words() {
    // Le tour du monde en quatre-vingts jours, Project Gutenberg #800.
    assert_eq!(
        book_text("la recommandation de MM. Baring frères", "fr-FR"),
        "la recommandation de messieurs Baring frères"
    );
    // Les trois mousquetaires, Project Gutenberg #13951.
    assert_eq!(
        book_text("LES GARDES DE M. LE CARDINAL", "fr-FR"),
        "Les Gardes De monsieur Le Cardinal"
    );
    assert_eq!(
        book_text("Mme Bonacieux et Mlle Rose", "fr-FR"),
        "madame Bonacieux et mademoiselle Rose"
    );
    assert_eq!(book_text("de 5 mm. Puis", "fr-FR"), "de 5 mm. Puis");
}

#[test]
fn the_old_russian_spelling_is_read_as_the_spelling_of_today() {
    // Московия в представлении иностранцев XVI-XVII в., Project Gutenberg #30774.
    assert_eq!(
        book_text(
            "Особенно цѣннымъ для вопроса, насъ занимающаго нынѣ",
            "ru-RU"
        ),
        "Особенно ценным для вопроса, нас занимающего ныне"
    );
    assert_eq!(
        book_text("русскую жизнь и русскій бытъ, компетентнаго", "ru-RU"),
        "русскую жизнь и русский быт, компетентного"
    );
    // A word of six letters: "Бѣлаго моря" in #30774.
    assert_eq!(
        book_text("до Бѣлаго моря, малаго", "ru-RU"),
        "до Белого моря, малого"
    );
    // A hard sign inside a word, a short word, and a name stay.
    assert_eq!(
        book_text("подъезд, благо, Чикаго", "ru-RU"),
        "подъезд, благо, Чикаго"
    );
}

#[test]
fn the_old_german_sharp_s_after_a_short_vowel_is_read_as_ss() {
    // Die Verwandlung, Franz Kafka, Project Gutenberg #22367.
    assert_eq!(
        book_text(
            "Man sah vom Bett aus, daß er auf vier Uhr richtig eingestellt war; gewiß hatte er auch geläutet.",
            "de-DE"
        ),
        "Man sah vom Bett aus, dass er auf vier Uhr richtig eingestellt war; gewiss hatte er auch geläutet."
    );
    // Effi Briest, Theodor Fontane, Project Gutenberg #5323.
    assert_eq!(
        book_text("wie ihr wißt, Daß er mußte, der Schluß", "de-DE"),
        "wie ihr wisst, Dass er musste, der Schluss"
    );
    // After a long vowel or a diphthong, and before a vowel, "ß" stays.
    assert_eq!(
        book_text("groß, Fuß, saß, weiß, ließ, Muße, müßigen, Spaß", "de-DE"),
        "groß, Fuß, saß, weiß, ließ, Muße, müßigen, Spaß"
    );
    assert_eq!(
        book_text("er müßte es, wenn sie es wüßte", "de-DE"),
        "er müsste es, wenn sie es wüsste"
    );
    // A prefix that ends in a consonant: Project Gutenberg #60703.
    assert_eq!(
        book_text("das den Hirten verläßt und dem Wolf", "de-DE"),
        "das den Hirten verlässt und dem Wolf"
    );
    assert_eq!(
        book_text(
            "ein Entschluß, der Anlaß, ohne Verdruß, ein Verstoß",
            "de-DE"
        ),
        "ein Entschluss, der Anlass, ohne Verdruss, ein Verstoß"
    );
    // Only German.
    assert_eq!(book_text("daß", "nl-NL"), "daß");
}

#[test]
fn the_old_portuguese_spelling_and_abbreviations_are_read_as_words() {
    // Memorias Posthumas de Braz Cubas, Machado de Assis, Project Gutenberg #54829.
    assert_eq!(
        book_text("que fundou a villa de S. Vicente, onde morreu", "pt-BR"),
        "que fundou a villa de São Vicente, onde morreu"
    );
    // O crime do padre Amaro, Eça de Queiroz, Project Gutenberg #31971: after a feminine
    // article, "S." is "Senhora", the landlady, not a saint.
    assert_eq!(
        book_text(
            "As amigas da S. Joanneira, e a S. Joanneira e A S. Joanneira",
            "pt-PT"
        ),
        "As amigas da Senhora Joanneira, e a Senhora Joanneira e A Senhora Joanneira"
    );
    assert_eq!(
        book_text("daquelles homens, naquellas terras", "pt-BR"),
        "daqueles homens, naquelas terras"
    );
    // Dom Casmurro, Machado de Assis, Project Gutenberg #55752.
    assert_eq!(
        book_text(
            "naquelle anno da graça de 1857, D. Maria da Gloria Fernandes Santiago",
            "pt-BR"
        ),
        "naquele anno da graça de 1857, Dona Maria da Gloria Fernandes Santiago"
    );
    assert_eq!(
        book_text("—Mas, Sr. José Dias, tenho visto", "pt-BR"),
        "—Mas, senhor José Dias, tenho visto"
    );
    // A dash of dialogue right before the title.
    assert_eq!(
        book_text("—D. Gloria, a senhora persiste na ideia", "pt-BR"),
        "—Dona Gloria, a senhora persiste na ideia"
    );
    assert_eq!(
        book_text(
            "para tiral-os outra vez do bolso; fil-a construir; fazel-o; seguil-o",
            "pt-BR"
        ),
        "para tirá-los outra vez do bolso; fi-la construir; fazê-lo; segui-lo"
    );
    assert_eq!(
        book_text("murmurou elle. Ella e elles, aquella casa", "pt-BR"),
        "murmurou ele. Ela e eles, aquela casa"
    );
    // O crime do padre Amaro, Eça de Queirós, Project Gutenberg #31971.
    assert_eq!(
        book_text(
            "o senhor bispo D. Joaquim gemia; o romance do snr. Zola; a snr.a D. Josepha",
            "pt-PT"
        ),
        "o senhor bispo Dom Joaquim gemia; o romance do senhor Zola; a senhora Dona Josepha"
    );
    // A word that ends in "l" before a hyphen and a word that is not a pronoun stays.
    assert_eq!(
        book_text("mal-estar, Portugal-Brasil", "pt-BR"),
        "mal-estar, Portugal-Brasil"
    );
    // Spanish has its own word.
    assert_eq!(book_text("D. Maria", "es-ES"), "doña Maria");
}

#[test]
fn the_old_dutch_sch_is_read_as_s() {
    // Max Havelaar, Multatuli, Project Gutenberg #11024.
    assert_eq!(
        book_text(
            "Ondertusschen wenschte de mensch tusschen de Fransche en Duitschland",
            "nl-NL"
        ),
        "Ondertussen wenste de mens tussen de Franse en Duitsland"
    );
    // "sch" at the start of a syllable, and "-isch", stay.
    assert_eq!(
        book_text("hy schreef, bescherming, landschap, de Belgische", "nl-NL"),
        "hij schreef, bescherming, landschap, de Belgische"
    );
    // Eline Vere, Louis Couperus, Project Gutenberg #19563: a lone French "à".
    assert_eq!(book_text("van 5 à 6 uur", "nl-NL"), "van 5 a 6 uur");
}

#[test]
fn the_old_dutch_spelling_in_capitals_and_in_more_forms_is_read_as_today() {
    // Max Havelaar, Project Gutenberg #11024.
    assert_eq!(
        book_text("NEDERLANDSCHE HANDELMAATSCHAPPY", "nl-NL"),
        "Nederlandse Handelmaatschappij"
    );
    assert_eq!(
        book_text("Mynheer de rechter", "nl-NL"),
        "Mijnheer de rechter"
    );
    assert_eq!(
        book_text(
            "de opvoeding myner kinderen, ter volmaking zyner kennis",
            "nl-NL"
        ),
        "de opvoeding mijner kinderen, ter volmaking zijner kennis"
    );
    assert_eq!(
        book_text(
            "Hy schynt vlug, geen rym, de naastby gelegen dorpen",
            "nl-NL"
        ),
        "Hij schijnt vlug, geen rijm, de naastbij gelegen dorpen"
    );
    // "ei" and "sch" is no ending "-isch": "vereischte" and "eischen" are "vereiste" and
    // "eisen".
    assert_eq!(
        book_text("de vereischte bekwaamheden, scheen te eischen", "nl-NL"),
        "de vereiste bekwaamheden, scheen te eisen"
    );
    assert_eq!(book_text("de Belgische kust", "nl-NL"), "de Belgische kust");
    assert_eq!(
        book_text("Lauriergracht N°. 37", "nl-NL"),
        "Lauriergracht nummer 37"
    );
}

#[test]
fn a_finnish_heading_of_a_roman_numeral_is_an_ordinal() {
    // Project Gutenberg #10481: the Roman numeral becomes "3." first, then the ordinal.
    assert_eq!(book_text("III.", "fi-FI"), "kolmas");
    assert_eq!(book_text("VI.", "fi-FI"), "kuudes");
    assert_eq!(book_text("3. luku", "fi-FI"), "kolmas luku");
}

#[test]
fn the_old_dutch_stem_frisch_and_more_old_forms_are_read_as_today() {
    // Het leven is een droom, Project Gutenberg #11287; Max Havelaar, #11024.
    assert_eq!(
        book_text(
            "mijn hart, frisch en zuiver, de gevischte visch, uitgewischt",
            "nl-NL"
        ),
        "mijn hart, fris en zuiver, de geviste vis, uitgewist"
    );
    assert_eq!(
        book_text("de Belgische en logische kust", "nl-NL"),
        "de Belgische en logische kust"
    );
    assert_eq!(
        book_text("altyd elkaâr, luî", "nl-NL"),
        "altijd elkaar, lui"
    );
    // Het leven is een droom, #11287: "ssch" in a compound ("Intusschentijd").
    assert_eq!(
        book_text("Intusschentijd waren zij er", "nl-NL"),
        "Intussentijd waren zij er"
    );
}

#[test]
fn the_old_dutch_contractions_with_a_circumflex_are_read_as_today() {
    // Eline Vere, Louis Couperus, Project Gutenberg #19563.
    assert_eq!(
        book_text(
            "omdat de kleine Dora weêr niet wel is geweest, zei broêr, levensmoê",
            "nl-NL"
        ),
        "omdat de kleine Dora weer niet wel is geweest, zei broer, levensmoe"
    );
    assert_eq!(book_text("zoû hy meê neêr", "nl-NL"), "zou hij mee neer");
    // A circumflex after a consonant stays: "enquête", "crêpe".
    assert_eq!(book_text("een enquête", "nl-NL"), "een enquête");
}

#[test]
fn the_bold_marks_of_a_plain_text_are_not_read() {
    // Женское международное движение, Project Gutenberg #37196.
    assert_eq!(
        book_text(
            "=Российская Социалистическая Федеративная= Республика",
            "ru-RU"
        ),
        "Российская Социалистическая Федеративная Республика"
    );
    assert_eq!(
        book_text("if =x= is 2 = 2 and a=b", "en-US"),
        "if x is 2 = 2 and a=b"
    );
}

#[test]
fn the_equals_sign_of_a_formula_stays() {
    for text in [
        "If f(x)=2 then x=-1.",
        "y=(a+b), z=[1], y'=2",
        "x >=5 and x=.5",
        "a=\"b\"",
    ] {
        assert_eq!(book_text(text, "en-GB"), text);
    }
    assert_eq!(
        book_text("(=Alma=), \"=Alma=\" and =Alma=--a soul", "en-GB"),
        "(Alma), \"Alma\" and Alma--a soul"
    );
    // The opening mark is in the sentence before.
    assert_eq!(
        book_text("Subject and Predicate.=--Every one", "en-GB"),
        "Subject and Predicate.--Every one"
    );
    assert_eq!(
        book_text("--=The Fox.=--Once, x!=-1", "en-GB"),
        "--The Fox.--Once, x!=-1"
    );
}

#[test]
fn a_latin_abbreviation_of_numeral_letters_in_russian_stays() {
    for text in [
        "Он купил новый CD и CD-диск",
        "Он читал DC Comics и отправил CV",
        "размер XL и кабель DVI",
    ] {
        assert_eq!(book_text(text, "ru-RU"), text);
    }
    assert_eq!(
        book_text("Москва, MCMXVII, на странице XLII и LXX", "ru-RU"),
        "Москва, 1917, на странице 42 и 70"
    );
}

#[test]
fn the_digit_of_a_unit_in_russian_is_no_note_mark() {
    for text in [
        "Площадь участка 50 м2, объём 5 м3.",
        "100 км2 и 30 см2, 9,8 м/с2",
        "файл mp3",
    ] {
        assert_eq!(book_text(text, "ru-RU"), text);
    }
    assert_eq!(
        book_text("длиной 50 м5, по географии2", "ru-RU"),
        "длиной 50 м, по географии"
    );
}

#[test]
fn russian_roman_numerals_money_and_abbreviations_are_read_as_words() {
    // Московия в представлении иностранцев XVI-XVII в., Project Gutenberg #30774: the
    // first "Х" of each numeral is a Cyrillic letter.
    assert_eq!(
        book_text("ИНОСТРАНЦЕВ ХVI-ХVII в", "ru-RU"),
        "Иностранцев 16-17 в"
    );
    // Rubles and kopecks in one sentence (Project Gutenberg #16527).
    assert_eq!(
        book_text("обошлась мне в 31 руб. 25 коп.", "ru-RU"),
        "обошлась мне в 31 рубль 25 копеек."
    );
    assert_eq!(
        book_text(
            "фунт чаю по 1 руб. 60 коп., а продает лот по 6 коп.",
            "ru-RU"
        ),
        "фунт чаю по 1 рублю 60 копеек, а продает лот по 6 копеек."
    );
    // Женское международное движение, Project Gutenberg #37196.
    assert_eq!(
        book_text(
            "колеблется от 5-12 руб. в неделю, т.е. мало; 1 руб. 22 коп.",
            "ru-RU"
        ),
        "колеблется от 5-12 рублей в неделю, то есть мало; 1 рубль 22 копейки."
    );
    // 1001 задача для умственного счета, Project Gutenberg #16527.
    assert_eq!(book_text("25 коп.", "ru-RU"), "25 копеек.");
    // Glued to the number, and after "по" (the dative of a number that ends in 1).
    assert_eq!(
        book_text(
            "по 37руб. и по 1 руб. и по 21 коп. за пуд, простор",
            "ru-RU"
        ),
        "по 37 рублей и по 1 рублю и по 21 копейке за пуд, простор"
    );
    assert_eq!(
        book_text("Корба, Герберштейна и др. Он", "ru-RU"),
        "Корба, Герберштейна и другие. Он"
    );
    // The mark of a note glued to a word in lower case.
    assert_eq!(
        book_text("по исторіи и географіи2; описанія, Величеству5.", "ru-RU"),
        "по истории и географии; описания, Величеству."
    );
    // A name with its regnal number keeps the rule of regnal numbers.
    assert_eq!(
        book_text("при Иване IV", "ru-RU"),
        book_text("при Иване IV", "ru-RU")
    );
    assert!(!book_text("при Иване IV", "ru-RU").contains('4'));
}

#[test]
fn rarer_old_dutch_words_with_y_are_read_with_ij() {
    // De omwenteling van 1830, Hendrik Conscience, Project Gutenberg #11287.
    assert_eq!(
        book_text(
            "de schryver blyft dikwyls naby de maatschappy en de knoeiery",
            "nl-BE"
        ),
        "de schrijver blijft dikwijls nabij de maatschappij en de knoeierij"
    );
    // Words of today with "y" stay.
    assert_eq!(
        book_text("het systeem, de baby, Egypte", "nl-NL"),
        "het systeem, de baby, Egypte"
    );
}

#[test]
fn chinese_wide_digits_and_letters_are_read_and_kana_note_marks_are_not() {
    // 沉淪, Yu Dafu, Project Gutenberg #27636.
    assert_eq!(
        book_text("那一天正是９月的２２日。", "zh-CN"),
        "那一天正是9月的22日。"
    );
    assert_eq!(book_text("到了Ｎ市", "zh-CN"), "到了N市");
    // 吶喊, Lu Xun, Project Gutenberg #27166: kana mark the notes.
    assert_eq!(
        book_text("々魯迅寓居紹興縣館時", "zh-CN"),
        "魯迅寓居紹興縣館時"
    );
    assert_eq!(book_text("ヾN指南京", "zh-CN"), "N指南京");
    // The wide marks stay.
    assert_eq!(book_text("他說：「好。」", "zh-CN"), "他說：「好。」");
}

#[test]
fn czech_abbreviations_of_notes_are_read_as_words() {
    // Zápisky z mrtvého domu, Project Gutenberg #34225; Dvojník, #37525.
    assert_eq!(book_text("Pozn. př.", "cs-CZ"), "Poznámka překladatele.");
    assert_eq!(
        book_text("(Přel. J. Hrubý.)", "cs-CZ"),
        "(překladatel J. Hrubý.)"
    );
    assert!(
        book_text("Koncem XVII. stol. ležela Větka", "cs-CZ").ends_with(" století ležela Větka")
    );
}

#[test]
fn asterisks_alone_are_not_read() {
    // Dvojník, Project Gutenberg #37525: a break of the text; #34225: a note mark.
    assert!(!book_text("NÉTIČKA NEZVÁNOVA A MALINKÝ HRDINA ***", "cs-CZ").contains('*'));
    assert_eq!(
        book_text("*) Koncem roku ležela", "cs-CZ").trim(),
        "Koncem roku ležela"
    );
    assert_eq!(book_text("* * *", "en-GB").trim(), "");
    // An asterisk between two words or numbers stays.
    assert_eq!(book_text("2*3", "en-GB"), "2*3");
}

#[test]
fn the_dutch_ssch_of_today_stays() {
    // Max Havelaar, Multatuli, Project Gutenberg #11024: "mis-schien", where "sch"
    // starts a syllable, is the spelling of today.
    assert_eq!(
        book_text("had misschien aan Ludwig Stern", "nl-NL"),
        "had misschien aan Ludwig Stern"
    );
    assert_eq!(book_text("de bisschop", "nl-NL"), "de bisschop");
    assert_eq!(book_text("Intusschentijd", "nl-NL"), "Intussentijd");
}

#[test]
fn russian_bold_marks_a_lone_hard_sign_and_a_century() {
    // Женское международное движение, Project Gutenberg #37196: the bold "=" after a
    // full stop.
    assert_eq!(
        book_text(
            "=За сохранение скота.= Как сохранить скот от бескормицы.",
            "ru-RU"
        ),
        "За сохранение скота. Как сохранить скот от бескормицы."
    );
    assert_eq!(
        book_text("=Российская Советская Республика.=", "ru-RU"),
        "Российская Советская Республика."
    );
    // Московия в представлении иностранцев XVI-XVII в., Project Gutenberg #30774: the
    // letter of a drop cap without its text leaves a lone "ъ" ("Въ"), and "XVII в." is a
    // century, not a regnal number after "Московии".
    assert_eq!(
        book_text("ъ Вербное Воскресеніе, 10-го апрѣля", "ru-RU"),
        "Вербное Воскресение, 10-го апреля"
    );
    assert_eq!(
        book_text("для исторіи Московіи XVII в.", "ru-RU"),
        "для истории Московии 17 в."
    );
}

#[test]
fn a_czech_word_in_capitals_and_a_note_mark_after_a_word() {
    // Zápisky z mrtvého domu, Project Gutenberg #34225.
    assert_eq!(book_text("MRTVÝ DŮM.", "cs-CZ"), "Mrtvý Dům.");
    assert_eq!(
        book_text("měl vlastně v jedné volosti*), sousedící s městem", "cs-CZ"),
        "měl vlastně v jedné volosti, sousedící s městem"
    );
    assert_eq!(
        book_text("ba i víno*) pili (ačkoli jen nemnozí)", "cs-CZ"),
        "ba i víno pili (ačkoli jen nemnozí)"
    );
}

#[test]
fn a_soft_sign_after_n_and_l_stays_soft_in_the_ipa_of_espeak() {
    // The IPA of espeak-ng 1.52 for the sentence of the check and for frequent words.
    assert_eq!(
        russian_ipa(
            "ступенька,\" прошептал Олег",
            "stupʲˈenka prʌʃyptˈɑɭ ʌɭʲˈek"
        ),
        "stupʲˈenʲka prʌʃyptˈɑɭ ʌɭʲˈek"
    );
    assert_eq!(
        russian_ipa(
            "день конь соль только больше деньги жизнь письмо",
            "dʲˈen kˈon sˈoɭ tˈoɭkʌ bˈoɭʃy dʲˈenɡʲɪ ʒˈyʑnʲ pʲisʲmˈo"
        ),
        "dʲˈenʲ kˈonʲ sˈoɭʲ tˈoɭʲkʌ bˈoɭʲʃy dʲˈenʲɡʲɪ ʒˈyʑnʲ pʲisʲmˈo"
    );
    // A hard "н" and a soft "л" before a vowel stay as espeak-ng gives them.
    assert_eq!(russian_ipa("банка Ольга", "bˈɑnka ˈoɭʲɡa"), "bˈɑnka ˈoɭʲɡa");
}

#[test]
fn a_hard_l_before_a_consonant_is_not_the_l_of_a_soft_sign() {
    // "холмов" was heard as "хормов" and "полке" as "польке". Before a vowel, "ɭ" stays.
    assert_eq!(
        russian_ipa("холмов полке класса", "xʌɭmˈof pˈoɭkʲi kɭˈɑssa"),
        "xʌlmˈof pˈolkʲi kɭˈɑssa"
    );
}

#[test]
fn a_number_in_a_russian_clause_keeps_the_words_around_it_in_their_places() {
    // "1984" is four words of IPA: the words before it go from the start, the words
    // after it from the end.
    assert_eq!(
        russian_ipa(
            "конь в 1984 году только",
            "kˈon v ʌdnˈɑ tˈysʲitʃʲʌ dʲɪvʲitsˈot vˈosʲɪmdʲɛsʲʌttʃʲɪtˈyrʲɪ ɡˈodu tˈoɭkʌ"
        ),
        "kˈonʲ v ʌdnˈɑ tˈysʲitʃʲʌ dʲɪvʲitsˈot vˈosʲɪmdʲɛsʲʌttʃʲɪtˈyrʲɪ ɡˈodu tˈoɭʲkʌ"
    );
    // Without a number, a clause whose count of words differs from its IPA stays as it
    // is: no word can go with the wrong IPA.
    assert_eq!(russian_ipa("день конь", "dʲˈen"), "dʲˈen");
}

#[test]
fn a_latin_word_with_cyrillic_letters_that_look_latin_stays_latin() {
    // pg30774 writes "in folio" with the Cyrillic "і" and "о"; the old spelling read
    // its "і" as "и", and the voice said "иерное".
    assert_eq!(
        book_text(
            "представляетъ собою томъ \u{456}n f\u{43e}l\u{456}\u{43e}, болѣе",
            "ru"
        ),
        "представляет собою том in folio, более"
    );
    // A Russian word without a Latin letter keeps its Cyrillic letters.
    assert_eq!(book_text("Путешествіе", "ru"), "Путешествие");
}

#[test]
fn kokoro_speaks_the_currency_of_an_amount_that_looks_like_a_year() {
    let p = for_kokoro("en-US").expect("phonemizer");
    for text in ["It cost $1500.", "It cost US$ 1500."] {
        let s = p.phonemes(&book_text(text, "en-US")).expect("phonemes");
        assert!(s.contains("dˈɑləɹz"), "{text}: {s}");
    }
}
