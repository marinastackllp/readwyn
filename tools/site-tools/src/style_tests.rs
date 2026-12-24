use super::*;

fn tags() -> HashSet<String> {
    ["kobo", "calibre", "reading"]
        .iter()
        .map(|t| t.to_string())
        .collect()
}

const DESC: &str = "A plain description of the post that is long enough to pass the check.";

fn post(front: &str, body: &str) -> String {
    format!("+++\n{front}\n+++\n{body}")
}

fn good_front() -> String {
    format!(
        "title = \"Sync a Kobo\"\ndescription = \"{DESC}\"\n[extra]\ntags = [\"kobo\", \"calibre\"]\nshare_alt = \"The sync window\""
    )
}

fn problems(body: &str) -> Vec<String> {
    check("p.md", &post(&good_front(), body), &tags())
}

#[test]
fn a_clean_post_has_no_problems() {
    assert_eq!(
        problems("\nPlug in the Kobo and press Sync.\n"),
        Vec::<String>::new()
    );
}

#[test]
fn a_file_without_front_matter_is_one_problem() {
    assert_eq!(
        check("p.md", "no front matter", &tags()),
        ["p.md: no front matter"]
    );
}

#[test]
fn dashes_as_punctuation_are_reported() {
    assert_eq!(
        problems("\nOne \u{2014} two.\nThree - four.\nFive -- six.\nA well-known word.\n"),
        [
            "p.md: line 9: a dash as punctuation ('\u{2014}'): One \u{2014} two.",
            "p.md: line 10: a dash as punctuation ('-'): Three - four.",
            "p.md: line 11: a dash as punctuation ('--'): Five -- six.",
        ]
    );
}

#[test]
fn verbatim_text_is_skipped() {
    let body = "\nThe line reads \u{201c}pp. 12\u{2013}13 of 24\u{201d}.\n\
            Run `tools/site seo -- x` now.\n```\nrm -- x \u{2014} y!\n```\n\
            See [the page](/a-b/?x=1 - 2).\n{{<plate screen=\"a - b\" w={1 - 2} />}}\n\
            <!-- a comment! -->\n";
    assert_eq!(problems(body), Vec::<String>::new());
}

#[test]
fn a_code_block_in_a_list_step_is_skipped() {
    let block = "```\n   rm -- x \u{2014} y!\n   ```\n";
    assert_eq!(
        problems(&format!("\n1. Run this:\n\n   {block}\n2. Great!\n")),
        ["p.md: line 15: an exclamation mark"]
    );
    assert_eq!(
        problems(&format!("\n1. {block}\nGreat!\n")),
        ["p.md: line 13: an exclamation mark"]
    );
}

#[test]
fn banned_words_are_reported_at_word_boundaries() {
    assert_eq!(
        problems("\nIt elevates the reading.\nLet's go.\nA non-robust test.\nDelving.\n"),
        [
            "p.md: line 9: 'elevates': It elevates the reading.",
            "p.md: line 10: \"Let's\": Let's go.",
            "p.md: line 12: 'Delving': Delving.",
        ]
    );
    assert_eq!(
        problems("\nIt is not only fast but small.\n"),
        ["p.md: line 9: 'not only fast but': It is not only fast but small."]
    );
}

#[test]
fn a_banned_phrase_is_reported_with_each_form_of_the_apostrophe() {
    assert_eq!(
        problems("\nLet\u{2019}s go.\nIt helps whether you\u{2019}re new or not.\n"),
        [
            "p.md: line 9: 'Let\u{2019}s': Let\u{2019}s go.",
            "p.md: line 10: 'whether you\u{2019}re': It helps whether you\u{2019}re new or not.",
        ]
    );
}

#[test]
fn exclamation_marks_and_emoji_are_reported() {
    assert_eq!(
        problems("\nGreat!\nA star \u{2b50}\u{fe0f}.\nA book \u{1f4da}.\n"),
        [
            "p.md: line 9: an exclamation mark",
            "p.md: line 11: an emoji",
        ]
    );
}

#[test]
fn a_report_names_the_line_of_the_file() {
    for before in [
        "",
        "```\na\nb\n```\n",
        "1. Run this:\n\n   ```\n   a\n   ```\n",
        "See [the page](/a-b/\n\"The page\").\n",
        "{{<plate screen=\"a\nb\" w={1\n2} />}}\n",
    ] {
        let raw = post(&good_front(), &format!("\n{before}Great!\n"));
        let line = raw.lines().position(|line| line == "Great!").expect("line") + 1;
        assert_eq!(
            check("p.md", &raw, &tags()),
            [format!("p.md: line {line}: an exclamation mark")],
            "{before}"
        );
    }
}

#[test]
fn a_closing_heading_is_reported() {
    assert_eq!(
        problems("\n## Plug it in\n\n## Conclusion\n"),
        ["p.md: a heading that only sums up: '## Conclusion'"]
    );
}

#[test]
fn the_front_matter_is_checked() {
    let front = "title = \"Sync \u{2014} now\"\ndescription = \"Too short\"\n[extra]\ntags = [\"kobo\", \"cats\", \"x\", \"y\", \"z\"]";
    assert_eq!(
        check("p.md", &post(front, "\n"), &tags()),
        [
            "p.md: description of 9 characters (50 to 200)",
            "p.md: 5 tags (2 to 4)",
            "p.md: tag 'cats' is not in extra.tags of _index.md",
            "p.md: tag 'x' is not in extra.tags of _index.md",
            "p.md: tag 'y' is not in extra.tags of _index.md",
            "p.md: tag 'z' is not in extra.tags of _index.md",
            "p.md: title: a dash as punctuation ('\u{2014}'): Sync \u{2014} now",
        ]
    );
}

#[test]
fn a_long_line_is_cut_at_80_characters() {
    let line = format!("Seamless {}", "word ".repeat(30));
    let cut: String = line.trim().chars().take(80).collect();
    assert_eq!(
        problems(&format!("\n{line}\n")),
        [format!("p.md: line 9: 'Seamless': {cut}")]
    );
}

fn live_front(date: &str, go_live_at: &str) -> String {
    format!(
        "title = \"Sync a Kobo\"\ndescription = \"{DESC}\"\ndate = {date}\n[extra]\ntags = [\"kobo\", \"calibre\"]\n{go_live_at}"
    )
}

fn live_problems(date: &str, go_live_at: &str) -> Vec<String> {
    check("p.md", &post(&live_front(date, go_live_at), "\n"), &tags())
}

#[test]
fn a_go_live_at_on_the_day_of_the_date_has_no_problems() {
    let line = "go_live_at = \"2026-11-17T13:00:00Z\"";
    assert_eq!(live_problems("2026-11-17", line), Vec::<String>::new());
    assert_eq!(
        live_problems("2026-11-17T04:32:13+05:30", line),
        Vec::<String>::new()
    );
    assert_eq!(live_problems("2026-11-17", ""), Vec::<String>::new());
}

#[test]
fn a_go_live_at_of_another_form_is_reported() {
    for value in [
        "\"2026-11-17\"",
        "\"2026-11-17 13:00:00Z\"",
        "\"2026-11-17T13:00:00+00:00\"",
        "\"2026-11-17T13:00Z\"",
        "\"2026-13-17T13:00:00Z\"",
        "\"2026-11-31T13:00:00Z\"",
        "\"2026-11-17T24:00:00Z\"",
        "\"2026-11-17T13:60:00Z\"",
    ] {
        let shown = value.trim_matches('"');
        assert_eq!(
            live_problems("2026-11-17", &format!("go_live_at = {value}")),
            [format!(
                "p.md: go_live_at '{shown}' is not of the form \"2026-11-17T13:00:00Z\""
            )],
            "{value}"
        );
    }
    for value in ["2026-11-17T13:00:00Z", "17", "true"] {
        assert_eq!(
            live_problems("2026-11-17", &format!("go_live_at = {value}")),
            ["p.md: go_live_at is not a string of the form \"2026-11-17T13:00:00Z\""],
            "{value}"
        );
    }
}

#[test]
fn a_go_live_at_that_the_build_cannot_read_is_reported() {
    for line in [
        "go_live_at = '2026-11-17T13:00:00Z'",
        "go_live_at=\"2026-11-17T13:00:00Z\"",
        "\"go_live_at\" = \"2026-11-17T13:00:00Z\"",
        "go_live_at = \"2026-11-17T13:00:00Z\" # group 1",
    ] {
        assert_eq!(
            live_problems("2026-11-17", line),
            ["p.md: go_live_at is not on a line of the form go_live_at = \"2026-11-17T13:00:00Z\""],
            "{line}"
        );
    }
}

#[test]
fn a_date_that_is_not_the_day_of_go_live_at_is_reported() {
    let line = "go_live_at = \"2026-11-17T13:00:00Z\"";
    assert_eq!(
        live_problems("2026-11-18", line),
        ["p.md: date 2026-11-18 is not the day of go_live_at (2026-11-17)"]
    );
    let front = format!(
        "title = \"Sync a Kobo\"\ndescription = \"{DESC}\"\n[extra]\ntags = [\"kobo\", \"calibre\"]\n{line}"
    );
    assert_eq!(
        check("p.md", &post(&front, "\n"), &tags()),
        ["p.md: no date for go_live_at (2026-11-17)"]
    );
}

#[test]
fn the_time_of_a_post_is_read_as_the_build_reads_it() {
    let raw = post(
        &live_front("2026-11-17", "go_live_at = \"2026-11-17T13:00:00Z\""),
        "\ngo_live_at = \"2030-01-01T00:00:00Z\"\n",
    );
    assert_eq!(go_live_at(&raw), Some("2026-11-17T13:00:00Z"));
    assert_eq!(go_live_at(&post(&good_front(), "\n")), None);
}
