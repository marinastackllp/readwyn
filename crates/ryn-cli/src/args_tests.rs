use super::*;

fn parse_line(line: &str) -> CliResult<Parsed> {
    let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    parse(&args)
}

fn call(line: &str) -> Call {
    match parse_line(line) {
        Ok(Parsed {
            action: Action::Run(call),
            ..
        }) => call,
        Ok(_) => panic!("{line}: no command"),
        Err(e) => panic!("{line}: {e:?}"),
    }
}

#[test]
fn the_longest_command_wins() {
    assert_eq!(
        call("highlights export 3").command.name(),
        "highlights export"
    );
    assert_eq!(call("highlights --book 3").command.name(), "highlights");
    assert_eq!(call("facets authors").command.name(), "facets");
    assert_eq!(
        call("facets authors").positional,
        vec!["authors".to_owned()]
    );
}

#[test]
fn the_options_of_every_command_go_anywhere() {
    let parsed = parse_line("--library Work --pretty book show 3").unwrap();
    assert_eq!(parsed.library.as_deref(), Some("Work"));
    assert!(parsed.pretty);
    assert!(matches!(parsed.action, Action::Run(ref c) if c.command.name() == "book show"));
    let parsed = parse_line("book show 3 -l Work").unwrap();
    assert_eq!(parsed.library.as_deref(), Some("Work"));
    let parsed = parse_line("books --library=Work").unwrap();
    assert_eq!(parsed.library.as_deref(), Some("Work"));
    let search = call("books --search=a=b");
    assert_eq!(search.values, vec![("--search", "a=b".to_owned())]);
}

#[test]
fn an_option_that_repeats_keeps_each_value_and_another_is_refused() {
    let c = call("books --shelf A --shelf B");
    assert_eq!(
        c.values,
        vec![("--shelf", "A".to_owned()), ("--shelf", "B".to_owned())]
    );
    assert!(parse_line("books --search a --search b").is_err());
}

#[test]
fn a_double_dash_ends_the_options() {
    let c = call("book review 3 -- --not-an-option");
    assert_eq!(
        c.positional,
        vec!["3".to_owned(), "--not-an-option".to_owned()]
    );
}

#[test]
fn the_help_comes_for_a_command_a_group_and_the_program() {
    let help = |line: &str| match parse_line(line) {
        Ok(Parsed {
            action: Action::Help(text),
            ..
        }) => text,
        _ => panic!("{line}: no help"),
    };
    assert!(help("help book edit").contains("--series-index"));
    assert!(help("book edit -h").contains("--series-index"));
    assert!(help("help book").contains("book show"));
    assert!(help("-h").contains("Commands:"));
    assert!(help("").contains("Commands:"));
}

#[test]
fn the_count_of_the_arguments_follows_the_usage() {
    assert!(parse_line("book status 3").is_ok());
    assert!(parse_line("book status 3 read").is_ok());
    assert!(parse_line("book status 3 4 read").is_ok());
    assert!(parse_line("book show 3 4").is_err());
    assert!(parse_line("book add").is_err());
    assert!(parse_line("book add a.epub b.epub c.epub").is_ok());
    assert!(parse_line("version now").is_err());
}
