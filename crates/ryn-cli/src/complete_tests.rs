use super::*;

fn words(line: &str) -> Vec<String> {
    let mut words: Vec<String> = line.split(' ').map(str::to_owned).collect();
    if line.is_empty() {
        words = vec![String::new()];
    }
    words
}

fn values(line: &str) -> Vec<String> {
    candidates(&words(line), None, None)
        .into_iter()
        .map(|c| c.value)
        .collect()
}

#[test]
fn the_first_word_completes_to_the_commands_and_help() {
    let all = values("");
    for word in ["book", "books", "smart-shelf", "completions", "help"] {
        assert!(all.contains(&word.to_owned()), "{word}: {all:?}");
    }
    assert!(!all.contains(&COMPLETE.to_owned()));
    assert_eq!(values("smart"), ["smart-shelf"]);
}

#[test]
fn the_second_word_of_a_group_completes_with_its_summary() {
    assert_eq!(values("book sh"), ["show"]);
    let found = candidates(&words("smart-shelf s"), None, None);
    let names: Vec<&str> = found.iter().map(|c| c.value.as_str()).collect();
    assert_eq!(names, ["show", "save"]);
    assert!(found[0].description.is_some());
}

#[test]
fn an_option_completes_to_the_options_of_the_command_and_of_every_command() {
    assert_eq!(values("books --st"), ["--status"]);
    assert!(values("books --").contains(&"--library".to_owned()));
    assert!(values("book show 3 --").contains(&"--pretty".to_owned()));
}

#[test]
fn the_value_of_an_option_or_an_argument_completes_from_its_kind() {
    assert!(values("books --status ").contains(&"currently-reading".to_owned()));
    assert_eq!(values("books --status n"), ["next-up", "none"]);
    assert_eq!(values("book status 3 4 did"), ["did-not-finish"]);
    assert!(values("facets ").contains(&"genres".to_owned()));
    assert_eq!(values("completions p"), ["powershell"]);
    assert_eq!(values("health findings series-g"), ["series-gap"]);
    assert_eq!(values("books --sort=ti --kind "), ["ebook", "comic"]);
    // A value of the libraries needs the libraries: without them, none.
    assert_eq!(values("book show "), Vec::<String>::new());
}

#[test]
fn each_shell_has_a_script_that_runs_the_hidden_command() {
    for shell in SHELLS {
        let text = script(shell).unwrap();
        assert!(text.contains(&format!("{PROGRAM} {COMPLETE}")), "{shell}");
    }
    assert_eq!(script("tcsh"), None);
}

#[test]
fn a_line_of_the_answer_holds_the_value_and_its_description() {
    assert_eq!(
        Candidate::described("12", "Moby-Dick;\nor, The Whale").line(),
        "12\tMoby-Dick; or, The Whale"
    );
    assert_eq!(Candidate::plain("read").line(), "read");
}
