use super::*;

fn variety(tag: &str, source: VoiceSource) -> Option<Variety> {
    Some(Variety {
        tag: tag.into(),
        source,
    })
}

fn prose(n: usize, sentence: &str) -> String {
    (0..n).map(|_| sentence).collect::<Vec<_>>().join(" ")
}

const BRITISH: &str = "\u{2018}The colour of the harbour,\u{2019} she said, \u{2018}is a favourite of my neighbour.\u{2019} Mr Hale realised it at the centre.";
const AMERICAN: &str = "\u{201c}The color of the harbor,\u{201d} she said, \u{201c}is a favorite of my neighbor.\u{201d} Mr. Hale realized it at the center.";
const CANADIAN: &str = "\u{201c}The colour of the harbour,\u{201d} she said, \u{201c}is a favourite of my neighbour.\u{201d} Mr. Hale realized it at the centre.";

fn text_only(text: &str) -> Option<Variety> {
    detect(&Evidence {
        text,
        ..Evidence::default()
    })
}

#[test]
fn american_spelling_is_en_us() {
    assert_eq!(
        text_only(&prose(10, AMERICAN)),
        variety("en-US", VoiceSource::Spelling)
    );
}

#[test]
fn british_spelling_is_en_gb() {
    assert_eq!(
        text_only(&prose(10, BRITISH)),
        variety("en-GB", VoiceSource::Spelling)
    );
}

#[test]
fn too_little_text_decides_nothing() {
    assert_eq!(text_only(&prose(2, BRITISH)), None);
    assert_eq!(text_only(""), None);
}

#[test]
fn dense_australian_words_win_over_american_spelling() {
    let text = prose(10, AMERICAN)
        + " He drove the ute to the servo in the arvo. The dunny was out back. He took a smoko.";
    assert_eq!(text_only(&text), variety("en-AU", VoiceSource::Setting));
}

#[test]
fn a_few_australian_words_or_a_name_do_not_decide() {
    let text = prose(10, BRITISH) + " He drove the ute in the arvo. Ute Lemper sang. Ute came.";
    assert_eq!(text_only(&text), variety("en-GB", VoiceSource::Spelling));
}

#[test]
fn dense_indian_words_are_en_in() {
    let text = prose(10, BRITISH)
        + " It cost two lakh rupees, yaar, and the crore was gone. Bhai paid in rupees. \
               A lakh here, a crore there; the dhaba took rupees and the rickshaw took more rupees.";
    assert_eq!(text_only(&text), variety("en-IN", VoiceSource::Setting));
}

#[test]
fn an_indian_isbn_is_en_in() {
    let isbns = ["9789386850492".to_owned()];
    let text = prose(10, BRITISH);
    let found = detect(&Evidence {
        isbns: &isbns,
        text: &text,
        ..Evidence::default()
    });
    assert_eq!(found, variety("en-IN", VoiceSource::Isbn));
}

#[test]
fn canadian_style_with_canadian_words_is_en_ca() {
    let text =
        prose(10, CANADIAN) + " She pulled on her toque and paid with a loonie and a toonie.";
    assert_eq!(text_only(&text), variety("en-CA", VoiceSource::Spelling));
}

#[test]
fn canadian_style_without_canadian_words_decides_nothing() {
    // An Oxford-spelling British edition with double quotes looks the same.
    assert_eq!(text_only(&prose(10, CANADIAN)), None);
}

#[test]
fn a_deliberate_language_tag_names_the_region() {
    let text = prose(10, BRITISH);
    for (tag, expected) in [("en-AU", "en-AU"), ("en_ca", "en-CA"), ("en-NZ", "en-NZ")] {
        let languages = [tag.to_owned()];
        let found = detect(&Evidence {
            languages: &languages,
            text: &text,
            ..Evidence::default()
        });
        assert_eq!(found, variety(expected, VoiceSource::LanguageTag), "{tag}");
    }
}

#[test]
fn a_tag_with_the_region_uk_is_a_british_tag() {
    for tag in ["en-UK", "en_uk"] {
        let languages = [tag.to_owned()];
        for (sentences, source) in [(10, VoiceSource::Spelling), (2, VoiceSource::LanguageTag)] {
            let text = prose(sentences, BRITISH);
            let found = detect(&Evidence {
                languages: &languages,
                text: &text,
                ..Evidence::default()
            });
            assert_eq!(found, variety("en-GB", source), "{tag}, {sentences}");
        }
    }
}

#[test]
fn a_tag_with_the_language_as_its_region_names_no_region() {
    let languages = ["en-EN".to_owned()];
    let text = prose(10, BRITISH);
    let found = detect(&Evidence {
        languages: &languages,
        text: &text,
        ..Evidence::default()
    });
    assert_eq!(found, variety("en-GB", VoiceSource::Spelling));
}

#[test]
fn american_spelling_wins_over_a_british_tag_and_a_british_isbn() {
    let languages = ["en-GB".to_owned()];
    let isbns = ["9781473555921".to_owned()];
    let text = prose(10, AMERICAN);
    let found = detect(&Evidence {
        languages: &languages,
        isbns: &isbns,
        text: &text,
        ..Evidence::default()
    });
    assert_eq!(found, variety("en-US", VoiceSource::Spelling));
}

#[test]
fn an_australian_isbn_or_publisher_names_australia() {
    let text = prose(10, BRITISH);
    let isbns = ["9781460716502".to_owned()];
    let found = detect(&Evidence {
        isbns: &isbns,
        text: &text,
        ..Evidence::default()
    });
    assert_eq!(found, variety("en-AU", VoiceSource::Isbn));
    let found = detect(&Evidence {
        publisher: Some("Allen & Unwin"),
        text: &text,
        ..Evidence::default()
    });
    assert_eq!(found, variety("en-AU", VoiceSource::Publisher));
}

#[test]
fn an_isbn_prefix_that_publishers_of_several_countries_share_decides_nothing() {
    let languages = ["en-US".to_owned()];
    let text = prose(2, AMERICAN);
    for isbn in [
        "9780735211292",
        "9781770221314",
        "9781775581598",
        "9781779221438",
        "9781779501110",
        "9780002008167",
        "9780006392859",
    ] {
        let isbns = [isbn.to_owned()];
        let found = detect(&Evidence {
            languages: &languages,
            isbns: &isbns,
            text: &text,
            ..Evidence::default()
        });
        assert_eq!(found, None, "{isbn}");
    }
}

#[test]
fn a_canadian_isbn_names_canada() {
    let text = prose(2, CANADIAN);
    for isbn in [
        "9780735242104",
        "9780735262928",
        "9780735277342",
        "9781770899377",
        "9781771642651",
    ] {
        let isbns = [isbn.to_owned()];
        let found = detect(&Evidence {
            isbns: &isbns,
            text: &text,
            ..Evidence::default()
        });
        assert_eq!(found, variety("en-CA", VoiceSource::Isbn), "{isbn}");
    }
}

#[test]
fn only_a_first_published_line_names_a_country_other_than_the_united_states() {
    let text = prose(10, AMERICAN) + " Her stories have been published in India.";
    assert_eq!(text_only(&text), variety("en-US", VoiceSource::Spelling));
    let text = String::from(
        "Published in the United States of America. Published simultaneously in Canada. ",
    ) + &prose(2, AMERICAN);
    assert_eq!(text_only(&text), None);
    let text = String::from("Published in the United States of America and in Canada by Knopf. ")
        + &prose(2, AMERICAN);
    let british_house = Evidence {
        publisher: Some("Bloomsbury"),
        text: &text,
        ..Evidence::default()
    };
    assert_eq!(detect(&british_house), None);
}

#[test]
fn a_first_published_line_names_the_country() {
    let text = String::from("First published in Australia by Text Publishing, 2019. ")
        + &prose(10, BRITISH);
    assert_eq!(text_only(&text), variety("en-AU", VoiceSource::Publisher));
    let text = String::from("First published in Great Britain in 1999. ") + &prose(2, BRITISH);
    assert_eq!(text_only(&text), variety("en-GB", VoiceSource::Publisher));
    for space in ["\n", "\u{a0}"] {
        let text = format!("First{space}published in Australia, 2019. ") + &prose(10, BRITISH);
        assert_eq!(text_only(&text), variety("en-AU", VoiceSource::Publisher));
    }
}

#[test]
fn a_canadian_publisher_on_british_house_style_does_not_count() {
    let text = prose(10, BRITISH);
    let found = detect(&Evidence {
        publisher: Some("Penguin Random House Canada"),
        text: &text,
        ..Evidence::default()
    });
    assert_eq!(found, variety("en-GB", VoiceSource::Spelling));
}

#[test]
fn spelling_ignores_forms_that_both_varieties_share() {
    let text = prose(30, "An honorary, humorous, laborious, vigorous man.");
    assert_eq!(text_only(&text), None);
}

#[test]
fn an_opening_quote_of_dialogue_follows_a_break_and_comes_before_a_letter() {
    let opening = [
        "\u{2018}Yes",
        "said \u{2018}yes",
        "said\n\u{201c}yes",
        "said\u{2014}\u{201c}yes",
        "said\u{2013}\u{2018}yes",
        "(\u{201c}yes",
    ];
    for text in opening {
        let counts = count(text);
        assert_eq!(counts.single_quotes + counts.double_quotes, 1, "{text:?}");
    }
    let not_opening = [
        "said\u{2018}yes",
        "said \u{2018} yes",
        "said \u{201c}1984",
        "said \u{2018}",
        "\u{201c}",
    ];
    for text in not_opening {
        let counts = count(text);
        assert_eq!(counts.single_quotes + counts.double_quotes, 0, "{text:?}");
    }
    // The rule does not know the word: the apostrophe of "'n'" counts.
    assert_eq!(count("rock \u{2018}n\u{2019} roll").single_quotes, 1);
    let counts =
        count("\u{2018}One,\u{2019} she said. \u{201c}Two\u{201d} and \u{201c}three.\u{201d}");
    assert_eq!((counts.single_quotes, counts.double_quotes), (1, 2));
}
