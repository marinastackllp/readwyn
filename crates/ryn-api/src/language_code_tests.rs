use super::*;

#[test]
fn a_two_letter_code_gets_its_three_letter_code() {
    assert_eq!(three_letter("pl"), "pol");
    assert_eq!(three_letter("pl-PL"), "pol");
    assert_eq!(three_letter(" PL_pl "), "pol");
    assert_eq!(three_letter("pol"), "pol");
    assert_eq!(three_letter("tam"), "tam");
    assert_eq!(three_letter("en-US"), "eng");
    assert_eq!(three_letter("el"), "ell");
    assert_eq!(three_letter("ko"), "kor");
    assert_eq!(three_letter("cs"), "ces");
    assert_eq!(three_letter("ta"), "tam");
}

#[test]
fn a_bibliographic_code_gets_its_terminology_code() {
    assert_eq!(three_letter("ger"), "deu");
    assert_eq!(three_letter("fre"), "fra");
    assert_eq!(three_letter("cze"), "ces");
    assert_eq!(three_letter("gre"), "ell");
}

#[test]
fn an_english_name_of_a_language_gets_its_three_letter_code() {
    assert_eq!(three_letter("English"), "eng");
    assert_eq!(three_letter(" CHINESE "), "zho");
    assert_eq!(three_letter("english-us"), "eng");
    assert_eq!(three_letter("Klingon"), "klingon");
}

#[test]
fn an_unknown_code_stays_as_its_primary_subtag() {
    assert_eq!(three_letter("grc"), "grc");
    assert_eq!(three_letter("XX-yy"), "xx");
    assert_eq!(three_letter("xx"), "xx");
    assert_eq!(three_letter(""), "");
}

#[test]
fn a_three_letter_code_gets_its_two_letter_code() {
    assert_eq!(two_letter("pol"), Some("pl"));
    assert_eq!(two_letter("ger"), Some("de"));
    assert_eq!(two_letter("DEU"), Some("de"));
    assert_eq!(two_letter("ell"), Some("el"));
    assert_eq!(two_letter("grc"), None);
    assert_eq!(two_letter("pl"), None);
}

#[test]
fn the_tables_agree() {
    for (two, three) in CODES {
        assert_eq!(three_letter(two), three);
        assert_eq!(two_letter(three), Some(two));
    }
    for (bibliographic, terminology) in BIBLIOGRAPHIC {
        assert!(
            CODES.iter().any(|(_, t)| *t == terminology),
            "{bibliographic}"
        );
    }
    for (name, code) in NAMES {
        assert!(CODES.iter().any(|(_, t)| *t == code), "{name}");
    }
}

#[test]
fn mut_every_form_of_a_code_becomes_its_two_letter_code() {
    for (two, three) in CODES {
        let two = if three == "nor" { "nb" } else { two };
        assert_eq!(two_letter_of(three).as_deref(), Some(two), "{three}");
        let dressed = format!(" {}-XX ", three.to_uppercase());
        assert_eq!(two_letter_of(&dressed).as_deref(), Some(two), "{dressed}");
        assert_eq!(
            two_letter_of(&format!("{three}_YY")).as_deref(),
            Some(two),
            "{three}_YY"
        );
    }
    assert_eq!(two_letter_of("ger").as_deref(), Some("de"));
    assert_eq!(two_letter_of("nor").as_deref(), Some("nb"));
    assert_eq!(two_letter_of("DE-de").as_deref(), Some("de"));
    assert_eq!(two_letter_of("xyz"), None);
    assert_eq!(two_letter_of(""), None);
    assert_eq!(two_letter_of("deutsch"), None);
    assert_eq!(two_letter_of("English").as_deref(), Some("en"));
}
