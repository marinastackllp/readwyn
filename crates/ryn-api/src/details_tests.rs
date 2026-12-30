use super::*;

#[test]
fn progress_reads_with_or_without_its_percent_sign() {
    assert_eq!(parse_progress(" 34% "), Ok(34.0));
    assert_eq!(parse_progress("34"), Ok(34.0));
    assert!(parse_progress("a third").is_err());
}

#[test]
fn the_key_of_an_identifier_is_the_key_of_itself() {
    for (scheme, key) in [
        (" ISBN ", "isbn"),
        ("КНИГА", "книга"),
        ("ΣΟΦΟΣ", "σοφος"),
        ("İD", "i\u{307}d"),
    ] {
        assert_eq!(identifier_key(scheme), key);
        assert_eq!(identifier_key(key), key);
    }
}

#[test]
fn a_stored_scheme_is_found_by_its_own_text_first() {
    let two = ["КНИГА", "книга"].map(|s| (s.to_owned(), String::new()));
    let stored = BTreeMap::from(two);
    for scheme in ["КНИГА", "книга"] {
        assert_eq!(stored_scheme(&stored, scheme), Some(scheme));
    }
    assert_eq!(stored_scheme(&stored, "Книга"), Some("КНИГА"));
    assert_eq!(stored_scheme(&stored, "isbn"), None);
}

#[test]
fn the_year_of_a_date_is_its_first_four_digits() {
    assert_eq!(pubdate_year(Some("1871-12-01")), Some("1871".to_owned()));
    assert_eq!(pubdate_year(Some("1871")), Some("1871".to_owned()));
    assert_eq!(pubdate_year(Some("sometime")), None);
    assert_eq!(pubdate_year(Some("71")), None);
    assert_eq!(pubdate_year(None), None);
}

fn date(text: &str) -> Option<String> {
    parse_pubdate(text).unwrap()
}

#[test]
fn a_typed_date_is_stored_as_precisely_as_it_was_typed() {
    assert_eq!(date("1871").as_deref(), Some("1871"));
    assert_eq!(date(" 1871 ").as_deref(), Some("1871"));
    assert_eq!(date("Apr 2003").as_deref(), Some("2003-04"));
    assert_eq!(date("april 2003").as_deref(), Some("2003-04"));
    assert_eq!(date("29 Apr 2003").as_deref(), Some("2003-04-29"));
    assert_eq!(date("29 April 2003").as_deref(), Some("2003-04-29"));
    assert_eq!(date("April 29, 2003").as_deref(), Some("2003-04-29"));
    assert_eq!(date("2003-04-29").as_deref(), Some("2003-04-29"));
    assert_eq!(date("2003-04").as_deref(), Some("2003-04"));
    assert_eq!(date(""), None);
    assert_eq!(date("  "), None);
}

#[test]
fn a_date_that_does_not_read_says_how_to_write_it() {
    for text in [
        "yesterday",
        "31 Feb 2003",
        "2003-13-01",
        "71",
        "Apr",
        "29 Foo 2003",
    ] {
        assert_eq!(
            parse_pubdate(text),
            Err(
                "Write the year, or the day, the month and the year: 1871, 29 Apr 2003.".to_owned()
            ),
            "{text}"
        );
    }
}

#[test]
fn a_stored_date_shows_with_the_short_month_name() {
    assert_eq!(pubdate_text("1871"), "1871");
    assert_eq!(pubdate_text("2003-04"), "Apr 2003");
    assert_eq!(pubdate_text("2003-04-29"), "29 Apr 2003");
    assert_eq!(pubdate_text("2003-04-09"), "9 Apr 2003");
    assert_eq!(pubdate_text("sometime"), "sometime");
    for stored in ["1871", "2003-04", "2003-04-29"] {
        assert_eq!(date(&pubdate_text(stored)).as_deref(), Some(stored));
    }
}

#[test]
fn a_date_reads_back_with_the_month_name_of_each_language() {
    for language in ryn_text::languages() {
        let texts = Box::leak(Box::new(ryn_text::texts_of_file(language, "details.ftl")));
        let name = |month: usize| {
            (1..=12)
                .contains(&month)
                .then(|| texts.message(format!("details-month-{month}").leak()))
        };
        for month in 1..=12 {
            let shown = name(month).unwrap();
            assert_eq!(
                parse_pubdate_with(&format!("28 {shown} 2003"), name),
                Ok(Some(format!("2003-{month:02}-28"))),
                "{language}: {shown}"
            );
            assert_eq!(
                parse_pubdate_with(&format!("{} 2003", shown.trim_end_matches('.')), name),
                Ok(Some(format!("2003-{month:02}"))),
                "{language}: {shown}"
            );
        }
        assert_eq!(
            parse_pubdate_with("29 Apr 2003", name),
            Ok(Some("2003-04-29".to_owned())),
            "{language}"
        );
    }
}

#[test]
fn a_page_count_reads_with_or_without_its_estimate_mark() {
    assert_eq!(parse_page_count("880"), Ok(Some(880)));
    assert_eq!(parse_page_count("~880"), Ok(Some(880)));
    assert_eq!(parse_page_count(" 1,024 "), Ok(Some(1024)));
    assert_eq!(parse_page_count(""), Ok(None));
    assert!(parse_page_count("many").is_err());
    assert!(parse_page_count("-3").is_err());
}

#[test]
fn a_series_number_is_a_whole_or_a_decimal_number() {
    assert_eq!(parse_series_index("2"), Ok(Some(2.0)));
    assert_eq!(parse_series_index("2.5"), Ok(Some(2.5)));
    assert_eq!(parse_series_index("#3"), Ok(Some(3.0)));
    assert_eq!(parse_series_index(""), Ok(None));
    assert!(parse_series_index("two").is_err());
    assert_eq!(series_index_text(2.0), "2");
    assert_eq!(series_index_text(2.5), "2.5");
}

#[test]
fn an_edit_without_changes_is_empty() {
    assert!(BookEdit::default().is_empty());
    let edit = BookEdit {
        title: Some("Middlemarch".into()),
        ..BookEdit::default()
    };
    assert!(!edit.is_empty());
}

#[test]
fn a_description_collapses_the_white_space_of_its_html() {
    assert_eq!(
        description_text("<p>One\n  two</p>\n\n<p>Three&#8217;s</p>"),
        "One two\nThree’s"
    );
}

#[test]
fn a_description_decodes_the_common_html_names() {
    let shown = "Don’t miss this café — now…";
    assert_eq!(
        description_text("<p>Don&rsquo;t miss this caf&eacute; &mdash; now&hellip;</p>"),
        shown
    );
    assert_eq!(
        description_text("Don&rsquo;t miss this caf&eacute; &mdash; now&hellip;"),
        shown
    );
}

#[test]
fn a_description_keeps_each_reference_that_it_cannot_decode() {
    assert_eq!(
        description_text("&#xD800; &#x110000; &#xZZ; &#; &#x;"),
        "&#xD800; &#x110000; &#xZZ; &#; &#x;"
    );
    assert_eq!(description_text("a&#0;b"), "a\0b");
    assert_eq!(description_text("&#+65;"), "A");
    assert_eq!(description_text("&#000000065;"), "A");
    assert_eq!(description_text("&#0000000065;"), "&#0000000065;");
    assert_eq!(description_text("a & b &amp c"), "a & b &amp c");
}

#[test]
fn breaks_and_blocks_start_one_new_line() {
    assert_eq!(
        description_text("<div>First line<br/>second  line</div>  <div><br></div><p> Last </p>"),
        "First line\nsecond line\nLast"
    );
    assert_eq!(
        description_text("<section>One</section>Two<hr>Three<tr><td>Four</td></tr>Five"),
        "One\nTwo\nThree\nFour\nFive"
    );
}

#[test]
fn a_description_without_tags_keeps_its_line_breaks() {
    assert_eq!(
        description_text("  First paragraph.\nSecond &amp; last.\n"),
        "First paragraph.\nSecond & last."
    );
}

#[test]
fn the_stored_unknown_author_is_no_author() {
    let unknown = vec!["Unknown".to_owned()];
    assert!(named_authors(&unknown).is_empty());
    let named = vec!["Euclid".to_owned()];
    assert_eq!(named_authors(&named), named.as_slice());
    let both = vec!["Unknown".to_owned(), "Euclid".to_owned()];
    assert_eq!(named_authors(&both), both.as_slice());
    assert!(named_authors(&[]).is_empty());
}

#[test]
fn every_removal_of_an_edit_survives_json() {
    let edit = BookEdit {
        series: Some(None),
        publisher: Some(None),
        pubdate: Some(None),
        language: Some(None),
        page_count: Some(None),
        description: Some(None),
        cover: Some(None),
        spine: Some(None),
        voice: Some(None),
        section: Some(None),
        ..BookEdit::default()
    };
    let text = serde_json::to_string(&edit).unwrap();
    let back: BookEdit = serde_json::from_str(&text).unwrap();
    assert_eq!(back, edit, "{text}");

    let set = BookEdit {
        spine: Some(Some(crate::SpineSource::BookFile)),
        ..BookEdit::default()
    };
    for edit in [set, BookEdit::default()] {
        let text = serde_json::to_string(&edit).unwrap();
        let back: BookEdit = serde_json::from_str(&text).unwrap();
        assert_eq!(back, edit, "{text}");
    }
}

#[test]
fn a_description_shows_no_code_of_its_script_and_style_elements() {
    assert_eq!(
        description_text(
            "<p>A desert planet.</p><SCRIPT type=\"x\">fetch(\"http://zoo.invalid/\")</script ><style>body { display: none }</STYLE><p>End</p>"
        ),
        "A desert planet.\nEnd"
    );
}

#[test]
fn a_code_element_without_its_end_runs_to_the_end_and_one_that_closes_itself_is_empty() {
    assert_eq!(without_code_and_comments("a<script>b"), "a");
    assert_eq!(without_code_and_comments("a<script/>b"), "ab");
    assert_eq!(
        without_code_and_comments("<scripts>a</scripts>"),
        "<scripts>a</scripts>"
    );
    assert!(matches!(
        without_code_and_comments("<p>plain</p>"),
        std::borrow::Cow::Borrowed(_)
    ));
}
