//! The library of a completion: `--library` of the command line, else `READWYN_LIBRARY`, else
//! the first library, as in the run of a command. Each library counts its book IDs from 1, so
//! an ID of another library names another book.

mod common;

use common::{Home, moby};
use ryn_cli::Env;
use ryn_fixtures::books::BookSpec;

/// A home with Moby-Dick on the shelf Classics in the first library, and Emma on the shelf
/// Courses in `second`. The two books have the same ID.
fn two_libraries(second: &str) -> (Home, u64) {
    let home = Home::new();
    let id = home.add(&moby());
    home.run(&["shelf", "add", "Classics", &id.to_string()])
        .json();
    home.run(&["library", "create", second]).json();
    let emma = home.book_file(&BookSpec::new("Emma", "Jane Austen"));
    let added = home
        .run(&["book", "add", "--library", second, common::path(&emma)])
        .json();
    assert_eq!(added["added"][0].as_u64(), Some(id));
    home.run(&["shelf", "add", "-l", second, "Courses", &id.to_string()])
        .json();
    (home, id)
}

/// The answer of `__complete WORDS` while `READWYN_LIBRARY` is `variable`.
fn lines(home: &Home, variable: Option<&str>, words: &[&str]) -> Vec<String> {
    let env = Env {
        library: variable.map(str::to_owned),
        ..Env::default()
    };
    let mut args = vec!["__complete"];
    args.extend_from_slice(words);
    let run = home.run_with(&env, &args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    run.stdout.lines().map(str::to_owned).collect()
}

#[test]
fn the_values_come_from_the_library_of_the_command_line() {
    let (home, id) = two_libraries("Work");
    let emma = [format!("{id}\tEmma")];
    // bash gives `--library=Work` as three words.
    for library in [
        &["--library", "Work"][..],
        &["--library=Work"],
        &["-l", "work"],
        &["--library", "=", "Work"],
    ] {
        let complete = |before: &[&str], current: &str| {
            let words = [before, library, &[current]].concat();
            lines(&home, None, &words)
        };
        assert_eq!(complete(&["book", "remove"], ""), emma, "{library:?}");
        assert_eq!(complete(&["book", "remove"], "em"), emma, "{library:?}");
        assert!(complete(&["book", "remove"], "moby").is_empty());
        assert_eq!(complete(&["shelf", "add"], ""), ["Courses"], "{library:?}");
        // The options of every command can come before the command.
        let words = [library, &["book", "remove", ""]].concat();
        assert_eq!(lines(&home, None, &words), emma, "{library:?}");
    }
}

#[test]
fn the_values_come_from_the_library_of_the_variable_if_the_line_names_none() {
    let (home, id) = two_libraries("Work");
    let words = ["book", "remove", ""];
    assert_eq!(lines(&home, Some("Work"), &words), [format!("{id}\tEmma")]);
    assert_eq!(lines(&home, None, &words), [format!("{id}\tMoby-Dick")]);
    let words = ["book", "remove", "--library", "My library", ""];
    assert_eq!(
        lines(&home, Some("Work"), &words),
        [format!("{id}\tMoby-Dick")]
    );
}

#[test]
fn a_library_that_does_not_exist_gives_no_values() {
    let (home, _) = two_libraries("Work");
    let words = ["book", "remove", "--library", "Wrok", ""];
    assert!(lines(&home, None, &words).is_empty());
    assert!(lines(&home, Some("Wrok"), &["book", "remove", ""]).is_empty());
}

/// bash, zsh, and PowerShell give each word as the user typed it, with its quotes.
#[test]
fn a_library_in_quotes_is_the_library_of_the_name() {
    let (home, id) = two_libraries("Reader's club");
    for library in [
        r"Reader's club",
        r#""Reader's club""#,
        r"Reader\'s\ club",
        r"'Reader'\''s club'",
    ] {
        let words = ["book", "remove", "--library", library, ""];
        assert_eq!(
            lines(&home, None, &words),
            [format!("{id}\tEmma")],
            "{library}"
        );
    }
}
