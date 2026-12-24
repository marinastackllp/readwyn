use super::json::{Json, dumps, parse, py_float};
use super::*;

#[test]
fn floats_are_written_as_python_writes_them() {
    for (x, s) in [
        (7.0, "7.0"),
        (1.5, "1.5"),
        (-0.0, "-0.0"),
        (0.03443912139564313, "0.03443912139564313"),
        (1e16, "1e+16"),
        (123456789012345.6, "123456789012345.6"),
        (0.0001, "0.0001"),
        (0.00001, "1e-05"),
        (2.5e-123, "2.5e-123"),
        (f64::INFINITY, "Infinity"),
    ] {
        assert_eq!(py_float(x), s, "{x}");
    }
}

#[test]
fn the_json_is_written_as_python_dump_with_indent_1() {
    let value = parse(
        r#"{"b": [1, 2.50, true, null, -3], "a": {}, "c": [], "d": "é \"q\"\n\t\u0001 \u00e9", "e": {"x": 1E2}}"#,
    )
    .unwrap();
    assert_eq!(
        dumps(&value),
        "{\n \"b\": [\n  1,\n  2.5,\n  true,\n  null,\n  -3\n ],\n \"a\": {},\n \"c\": [],\n \
         \"d\": \"é \\\"q\\\"\\n\\t\\u0001 é\",\n \"e\": {\n  \"x\": 100.0\n }\n}"
    );
}

#[test]
fn a_repeated_key_keeps_its_place_and_takes_the_last_value() {
    let value = parse(r#"{"a": 1, "b": 2, "a": 3}"#).unwrap();
    assert_eq!(dumps(&value), "{\n \"a\": 3,\n \"b\": 2\n}");
}

#[test]
fn bad_json_fails() {
    for text in ["{", "[1,]", "{\"a\" 1}", "tru", "\"\\x\"", "1 2"] {
        assert!(parse(text).is_err(), "{text}");
    }
}

#[test]
fn the_baseline_file_reads_and_writes_back_unchanged() {
    let Some(path) = ryn_test_rules::private::file("corpus/pdf/baseline.json") else {
        return;
    };
    let text = std::fs::read_to_string(path).unwrap();
    assert_eq!(dumps(&parse(&text).unwrap()) + "\n", text);
}

#[test]
fn seconds_round_to_three_places() {
    assert_eq!(dumps(&seconds(2.0674999)), "2.067");
    assert_eq!(dumps(&seconds(1.5)), "1.5");
    assert_eq!(dumps(&seconds(12.0)), "12.0");
}

#[test]
fn the_timeout_keeps_its_python_type() {
    assert_eq!(dumps(&Options::default().timeout), "300");
    let options = Options::parse(["--timeout", "600"].map(String::from)).unwrap();
    assert_eq!(dumps(&options.timeout), "600.0");
    assert_eq!(options.timeout_seconds(), 600.0);
}

#[test]
fn a_timeout_that_is_no_length_of_time_is_an_error_of_the_options() {
    // An `Instant` of Windows can hold a time 1e19 seconds from now.
    let too_late = cfg!(unix).then_some("1e19");
    for text in ["-1", "nan", "inf", "1e30"].into_iter().chain(too_late) {
        let error = Options::parse(["--timeout", text].map(String::from)).expect_err(text);
        assert_eq!(error, format!("--timeout takes seconds\n{USAGE}"), "{text}");
    }
}

#[test]
fn the_options_parse() {
    let options = Options::parse(
        ["--only", "1,22", "--keep", "k", "--corpus=c", "--fresh"].map(String::from),
    )
    .unwrap();
    assert_eq!(options.only, Some(vec![1, 22]));
    assert_eq!(options.keep, Some(PathBuf::from("k")));
    assert_eq!(options.corpus, Some(PathBuf::from("c")));
    assert!(options.fresh);
    assert!(Options::parse(["--only", "x"].map(String::from)).is_err());
    assert!(Options::parse(["--bogus"].map(String::from)).is_err());
    assert!(Options::parse(["--keep"].map(String::from)).is_err());
}

fn measures(wer: f64) -> Json {
    parse(&format!(
        r#"{{"reference_words": 10, "word_error_rate": {wer}, "paragraph_f1": 0.5}}"#
    ))
    .unwrap()
}

#[test]
fn the_best_run_has_the_lowest_word_error_rate_and_the_first_on_a_tie() {
    let mut runs = Runs::default();
    runs.set("calibre", "measures", measures(0.2));
    runs.set("pdftohtml", "measures", measures(0.1));
    assert_eq!(runs.best(), Some("pdftohtml".into()));
    let mut runs = Runs::default();
    runs.set("calibre", "measures", measures(0.1));
    runs.set("pdftohtml", "measures", measures(0.1));
    assert_eq!(runs.best(), Some("calibre".into()));
    let mut runs = Runs::default();
    runs.set("calibre", "seconds", Json::Int("300".into()));
    runs.set("pdftohtml", "measures", measures(0.9));
    assert_eq!(runs.best(), Some("pdftohtml".into()));
}

#[test]
fn the_books_to_run_skip_the_ones_that_the_file_has() {
    let manifest = [1, 2, 3];
    let have = [2].into_iter().collect();
    let plan = |only: Option<Vec<i64>>, fresh| to_run(&manifest, &have, only.as_deref(), fresh);
    assert_eq!(plan(None, false), [1, 3]);
    assert_eq!(plan(None, true), [1, 2, 3]);
    assert_eq!(plan(Some(vec![2, 3, 9]), false), [2, 3]);
}

#[test]
fn a_run_of_some_books_never_drops_the_other_books_of_the_file() {
    let old = parse(r#"{"calibre": "A", "books": [{"number": 1}, {"number": 2}, {"number": 3}]}"#)
        .unwrap();
    let kept = |version, only: Option<Vec<i64>>| {
        kept_books(Some(&old), version, &[1, 2, 3], only.as_deref())
            .map(|books| books.into_keys().collect::<Vec<_>>())
    };
    assert_eq!(kept("A", Some(vec![1])), Ok(vec![1, 2, 3]));
    assert_eq!(kept("B", None), Ok(vec![]));
    let error = kept("B", Some(vec![1])).unwrap_err();
    assert!(error.contains("from A, not from B"), "{error}");
}

#[test]
fn a_number_that_is_not_in_the_manifest_is_an_error() {
    let error = kept_books(None, "A", &[1, 2, 3], Some(&[1, 99999])).unwrap_err();
    assert!(error.contains("99999"), "{error}");
}

#[test]
fn the_line_of_a_book() {
    let mut runs = Runs::default();
    runs.set("calibre", "seconds", Json::Int("300".into()));
    runs.set("calibre", "timed_out", Json::Bool(true));
    runs.set("pdftohtml", "seconds", seconds(1.25));
    runs.set("pdftohtml", "measures", measures(0.034439));
    assert_eq!(
        line(13081, "pdftohtml", &runs),
        " 13081 pdftohtml     1.2s  WER 0.0344  F1 0.500  (timed out: calibre)"
    );
}

#[test]
fn the_file_has_the_version_the_commands_and_the_books_by_number() {
    let book = |n: i64| parse(&format!(r#"{{"number": {n}, "pdf": "b{n}.pdf"}}"#)).unwrap();
    let books = [(30, book(30)), (4, book(4))].into_iter().collect();
    let text = dumps(&baseline("ebook-convert (calibre 9.15.0)", &books));
    assert!(text.starts_with(
        "{\n \"calibre\": \"ebook-convert (calibre 9.15.0)\",\n \"commands\": [\n  \
         \"ebook-convert IN.pdf OUT.epub --enable-heuristics --pdf-engine calibre\",\n  \
         \"ebook-convert IN.pdf OUT.epub --enable-heuristics --pdf-engine pdftohtml\"\n ],\n \
         \"books\": [\n  {\n   \"number\": 4,"
    ));
}

#[cfg(unix)]
fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    ryn_test_rules::script::write(&path, &format!("#!/bin/sh\n{body}\n"));
    path
}

#[cfg(unix)]
#[test]
fn a_calibre_run_gives_its_time_or_a_timeout_or_its_error() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.epub");
    let pdf = dir.path().join("in.pdf");
    let writes = script(dir.path(), "writes", "echo \"$3 $4 $5\" > \"$2\"");
    let seconds = run_calibre(&writes, &pdf, &out, "calibre", 10.0).unwrap();
    assert!(seconds.is_some());
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        "--enable-heuristics --pdf-engine calibre\n"
    );
    let slow = script(dir.path(), "slow", "sleep 5");
    let start = std::time::Instant::now();
    assert_eq!(
        run_calibre(&slow, &pdf, &dir.path().join("o2"), "calibre", 0.3).unwrap(),
        None
    );
    assert!(start.elapsed().as_secs_f64() < 3.0);
    let fails = script(
        dir.path(),
        "fails",
        "echo some output; echo broken >&2; exit 3",
    );
    let error = run_calibre(&fails, &pdf, &dir.path().join("o3"), "pdftohtml", 10.0).unwrap_err();
    assert_eq!(error, "ebook-convert (pdftohtml) failed: broken\n");
    let silent = script(dir.path(), "silent", "echo only stdout");
    let error = run_calibre(&silent, &pdf, &dir.path().join("o4"), "calibre", 10.0).unwrap_err();
    assert_eq!(error, "ebook-convert (calibre) failed: only stdout\n");
}

#[test]
fn the_empty_epub_is_a_zip_with_the_mimetype_first() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("e.epub");
    empty_epub(&path).unwrap();
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
    let names: Vec<String> = (0..zip.len())
        .map(|i| zip.by_index(i).unwrap().name().to_string())
        .collect();
    assert_eq!(
        names,
        [
            "mimetype",
            "META-INF/container.xml",
            "content.opf",
            "t.xhtml"
        ]
    );
    let mut mimetype = String::new();
    std::io::Read::read_to_string(&mut zip.by_index(0).unwrap(), &mut mimetype).unwrap();
    assert_eq!(mimetype, "application/epub+zip");
}
