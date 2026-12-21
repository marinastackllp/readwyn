use super::*;

const LIMITS: CsvLimits = CsvLimits {
    fields: 30,
    records: 100,
};

fn parse(text: &str) -> Vec<Vec<String>> {
    records(text, LIMITS).unwrap()
}

fn row(fields: &[&str]) -> Vec<String> {
    fields.iter().map(|f| (*f).to_owned()).collect()
}

#[test]
fn plain_fields_and_the_line_break_at_the_end() {
    assert_eq!(
        parse("a,b,c\n1,,3\n"),
        vec![row(&["a", "b", "c"]), row(&["1", "", "3"])]
    );
}

#[test]
fn a_quoted_field_holds_commas_line_breaks_and_double_quotes() {
    let text = "Title,Review\n\"Weir, Andy\",\"One\n\nTwo \"\"three\"\"\"\n";
    assert_eq!(
        parse(text),
        vec![
            row(&["Title", "Review"]),
            row(&["Weir, Andy", "One\n\nTwo \"three\""])
        ]
    );
}

#[test]
fn the_isbn_of_goodreads_keeps_its_equals_sign() {
    assert_eq!(
        parse("ISBN\n\"=\"\"0156012197\"\"\"\n\"=\"\"\"\"\"\n"),
        vec![row(&["ISBN"]), row(&["=\"0156012197\""]), row(&["=\"\""])]
    );
}

#[test]
fn crlf_lines_a_byte_order_mark_and_empty_lines() {
    assert_eq!(
        parse("\u{feff}a,b\r\n\r\n1,2\r\n"),
        vec![row(&["a", "b"]), row(&["1", "2"])]
    );
}

#[test]
fn a_last_record_without_a_line_break_and_an_empty_last_field() {
    assert_eq!(parse("a,b\n1,"), vec![row(&["a", "b"]), row(&["1", ""])]);
}

#[test]
fn a_quote_inside_a_field_without_quotes_is_a_character() {
    assert_eq!(parse("a \"b\" c,d"), vec![row(&["a \"b\" c", "d"])]);
}

#[test]
fn a_quote_that_does_not_close_is_an_error() {
    assert_eq!(
        records("a\n\"open\nstill open", LIMITS),
        Err(CsvError::OpenQuote { line: 2 })
    );
}

#[test]
fn a_character_after_a_closing_quote_is_an_error() {
    assert_eq!(
        records("\"a\"b,c", LIMITS),
        Err(CsvError::AfterQuote { line: 1 })
    );
}

#[test]
fn the_limits_hold() {
    let small = CsvLimits {
        fields: 2,
        records: 2,
    };
    assert_eq!(
        records("a,b\n1,2,3\n", small),
        Err(CsvError::TooManyFields { line: 2 })
    );
    assert_eq!(records("a\nb\nc\n", small), Err(CsvError::TooManyRecords));
    assert_eq!(records("a\nb\n", small).unwrap().len(), 2);
}
