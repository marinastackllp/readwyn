use super::*;

#[test]
fn a_title_folds_case_accents_punctuation_articles_and_the_subtitle() {
    assert_eq!(
        title_key("The Hobbit: or There and Back Again", None),
        "hobbit"
    );
    assert_eq!(title_key("HOBBIT", None), "hobbit");
    assert_eq!(title_key("Les Misérables", Some("fra")), "miserables");
    assert_eq!(title_key("Les Misérables", None), "les miserables");
    for (title, language, key) in [
        ("Der Prozess", "deu", "prozess"),
        ("La casa de los espíritus", "spa", "casa de los espiritus"),
        ("Il nome della rosa", "ita", "nome della rosa"),
        ("O Alquimista", "por", "alquimista"),
        ("Het diner", "nld", "diner"),
        ("En man som heter Ove", "swe", "man som heter ove"),
    ] {
        assert_eq!(title_key(title, Some(language)), key, "{title}");
    }
    for title in ["L'Étranger", "L’Étranger", "LʼÉtranger", "L‘Étranger"] {
        assert_eq!(title_key(title, Some("fra")), "etranger", "{title}");
    }
    assert_eq!(title_key("A", None), "a");
    assert_eq!(title_key("Don’t Look Now", None), "dont look now");
    assert_eq!(title_key("Don't look now!", None), "dont look now");
}

#[test]
fn an_author_folds_the_order_and_the_initials() {
    let key = author_key("J. R. R. Tolkien");
    assert_eq!(key, "jrr tolkien");
    assert_eq!(author_key("J.R.R. Tolkien"), key);
    assert_eq!(author_key("Tolkien, J. R. R."), key);
    assert_eq!(author_key("Tolkien, J.R.R."), key);
    assert_eq!(author_key("Brontë, Charlotte"), "charlotte bronte");
    assert_eq!(author_key("Miller| Madeline"), "madeline miller");
    assert_ne!(author_key("Anne Brontë"), author_key("Charlotte Brontë"));
    assert!(authors_key(&["Unknown".into()]).is_empty());
}

#[test]
fn an_isbn_compares_as_isbn_13_and_a_wrong_check_digit_is_invalid() {
    assert_eq!(isbn13("0-14-143954-8").as_deref(), Some("9780141439549"));
    assert_eq!(
        isbn13("978-0-14-143954-9").as_deref(),
        Some("9780141439549")
    );
    assert_eq!(isbn13("080442957X").as_deref(), Some("9780804429573"));
    assert_eq!(isbn13("9780141439548"), None, "wrong check digit");
    assert_eq!(isbn13("12345"), None, "wrong length");
}

#[test]
fn a_text_in_one_case_is_found() {
    assert_eq!(one_case("MIDDLEMARCH"), Some(OneCase::Upper));
    assert_eq!(one_case("the remains of the day"), Some(OneCase::Lower));
    assert_eq!(one_case("Middlemarch"), None);
    assert_eq!(one_case("BBC"), None, "an acronym");
    assert_eq!(one_case("1984"), None);
    assert_eq!(one_case("பொன்னியின் செல்வன்"), None, "a script without case");
    for text in ["SQL 必知必会", "NHK ラジオ", "DMK வரலாறு"] {
        assert_eq!(one_case(text), None, "an acronym: {text}");
    }
    assert_eq!(one_case("MIDDLEMARCH 必知"), Some(OneCase::Upper));
}

#[test]
fn a_new_title_has_the_capitals_of_an_english_title() {
    assert_eq!(
        title_case("the remains of the day"),
        "The Remains of the Day"
    );
    assert_eq!(title_case("A TALE OF TWO CITIES"), "A Tale of Two Cities");
    assert_eq!(
        title_case("dune: the graphic novel"),
        "Dune: The Graphic Novel"
    );
}

#[test]
fn a_new_name_has_a_capital_at_the_start_of_each_part() {
    assert_eq!(name_case("KAZUO ISHIGURO"), "Kazuo Ishiguro");
    assert_eq!(name_case("flann o'brien"), "Flann O'Brien");
    assert_eq!(name_case("J.R.R. TOLKIEN"), "J.R.R. Tolkien");
}

#[test]
fn series_information_in_a_title_is_found() {
    assert_eq!(
        series_in_title("Leviathan Wakes (The Expanse, Book 1)"),
        Some(TitleSeries {
            title: "Leviathan Wakes".into(),
            series: Some("The Expanse".into()),
            index: 1.0
        })
    );
    assert_eq!(
        series_in_title("Caliban's War (Book 2)"),
        Some(TitleSeries {
            title: "Caliban's War".into(),
            series: None,
            index: 2.0
        })
    );
    assert_eq!(
        series_in_title("Abaddon's Gate #3").map(|s| s.index),
        Some(3.0)
    );
    assert_eq!(
        series_in_title("Persepolis Rising, Book Seven").map(|s| s.index),
        Some(7.0)
    );
    // The lowercase of `İ` is longer, and the lowercase of the Kelvin sign is shorter.
    for (title, series) in [
        ("Foo (İİİ book 2)", "İİİ"),
        ("Foo (\u{212A}\u{212A} book 2)", "\u{212A}\u{212A}"),
    ] {
        assert_eq!(
            series_in_title(title),
            Some(TitleSeries {
                title: "Foo".into(),
                series: Some(series.into()),
                index: 2.0,
            }),
            "{title}"
        );
    }
    assert_eq!(series_in_title("Catch-22"), None);
    assert_eq!(series_in_title("The Ministry for the Future"), None);
    assert_eq!(
        series_in_title("Fahrenheit 451 (Penguin Modern Classics)"),
        None
    );
}

#[test]
fn a_title_like_a_file_name_is_not_a_title_in_one_case() {
    for title in [
        "the-first-six-books-of-the-elements-of-euclid-pg21076",
        "middlemarch-pg145",
        "the_remains_of_the_day",
    ] {
        assert!(file_name_like(title), "{title}");
    }
    for title in [
        "spider-man",
        "the remains of the day",
        "Middlemarch",
        "x-men: days of future past",
    ] {
        assert!(!file_name_like(title), "{title}");
    }
}

#[test]
fn names_that_differ_in_a_vowel_sign_or_a_voicing_mark_are_two_authors() {
    for (one, other) in [
        ("कमला दास", "कमल दास"),
        ("கமலா", "கமல்"),
        ("かきはら", "がぎはら"),
        ("Андрей", "Андреи"),
    ] {
        assert_ne!(author_key(one), author_key(other), "{one} and {other}");
    }
    assert_ne!(title_key("மலை", None), title_key("மாலை", None));
}

#[test]
fn an_accent_a_vowel_point_and_a_variation_selector_do_not_count_in_a_name() {
    for (one, other) in [
        ("Gabriel García Márquez", "Gabriel Garcia Marquez"),
        ("Νίκος Καζαντζάκης", "Νικος Καζαντζακης"),
        ("Фёдор Достое\u{301}вский", "Федор Достоевский"),
        ("مُحَمَّد", "محمد"),
        ("דָּוִד", "דוד"),
        ("葛\u{E0100}城", "葛城"),
        ("か\u{3099}き", "がき"),
        ("தி. ஜ. ரங்கநாதன்", "திஜ ரங்கநாதன்"),
    ] {
        assert_eq!(author_key(one), author_key(other), "{one} and {other}");
    }
}

#[test]
fn a_joiner_beside_a_virama_does_not_count_in_a_name() {
    assert_eq!(fold("ශ්\u{200D}රී ලංකා"), fold("ශ්රී ලංකා"));
    assert_eq!(fold("क्\u{200C}ष"), fold("क्ष"));
    assert_eq!(fold("র\u{200D}্যাম"), fold("র্যাম"));
    assert_eq!(fold("র\u{200C}্যাম"), fold("র্যাম"));
    assert_eq!(fold("می\u{200C}خواهم"), fold("می خواهم"));
}

#[test]
fn the_letters_after_a_number_stay_small() {
    assert_eq!(title_case("1ST TO DIE"), "1st to Die");
    assert_eq!(title_case("2nd chance"), "2nd Chance");
    assert_eq!(title_case("the 5th wave"), "The 5th Wave");
    assert_eq!(
        title_case("(the 21st-century) mind"),
        "(The 21st-century) Mind"
    );
    assert_eq!(title_case("3D PRINTING"), "3D Printing");
    assert_eq!(title_case("the swinging 1960s"), "The Swinging 1960s");
    assert_eq!(title_case("1984'S LEGACY"), "1984's Legacy");
}

#[test]
fn a_word_that_ends_like_a_marker_of_a_series_is_no_series() {
    for title in [
        "English Grammar (Workbook 1)",
        "Bullet Journal (Notebook 2)",
        "Rust (eBook 2)",
        "City Walls (Rampart 3)",
    ] {
        assert_eq!(series_in_title(title), None, "{title}");
    }
    assert_eq!(
        series_in_title("Dune (Workbook #2)").map(|s| s.index),
        Some(2.0)
    );
}

#[test]
fn a_suffix_after_a_comma_is_not_a_first_name() {
    let king = author_key("Martin Luther King Jr.");
    for name in [
        "Martin Luther King, Jr.",
        "King, Martin Luther, Jr.",
        "King, Martin Luther Jr.",
        "King, Jr., Martin Luther",
        "King Jr., Martin Luther",
        "King| Martin Luther| Jr.",
    ] {
        assert_eq!(author_key(name), king, "{name}");
    }
    assert_ne!(author_key("Martin Luther King"), king);
    assert_eq!(author_key("Time, Inc."), author_key("Time Inc."));
    assert_eq!(author_key("Ben Carson, M.D."), author_key("Ben Carson MD"));
}

#[test]
fn a_first_name_or_initials_like_a_suffix_stay_a_first_name() {
    for (one, other) in [
        ("Rahman, Md.", "Md. Rahman"),
        ("Rahman, Md. Abdul", "Md. Abdul Rahman"),
        ("Smith, I.V.", "I.V. Smith"),
        ("Ward, J.R.", "J.R. Ward"),
        ("Ward, JR", "J. R. Ward"),
        ("Ward, J.R., Jr.", "J.R. Ward Jr."),
        ("Smith, C.O.", "C.O. Smith"),
        ("van Dijk, M.D.", "M.D. van Dijk"),
    ] {
        assert_eq!(author_key(one), author_key(other), "{one} and {other}");
    }
}

#[test]
fn an_isbn_that_no_book_can_have_is_invalid() {
    assert_eq!(isbn13("0000000000"), None);
    assert_eq!(isbn13("0-00-000000-0"), None);
    assert_eq!(isbn13("0000000000000"), None);
    assert_eq!(isbn13("5901234123457"), None, "no prefix 978 or 979");
    assert_eq!(isbn13("9791090636071").as_deref(), Some("9791090636071"));
}
