mod common;

use common::{Home, moby};
use ryn_fixtures::books::BookSpec;

fn lines(home: &Home, words: &[&str]) -> Vec<String> {
    let mut args = vec!["__complete"];
    args.extend_from_slice(words);
    let run = home.run(&args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    run.stdout.lines().map(str::to_owned).collect()
}

#[test]
fn each_shell_prints_a_script_that_runs_the_hidden_command() {
    let home = Home::new();
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let run = home.run(&["completions", shell]);
        assert_eq!(run.code, 0);
        assert!(run.stdout.contains("readwyn-cli __complete"), "{shell}");
    }
    assert_eq!(home.run(&["completions", "tcsh"]).code, 2);
}

#[test]
fn a_book_completes_to_its_id_with_its_title() {
    let home = Home::new();
    let moby = home.add(&moby());
    home.add(&BookSpec::new("Emma", "Jane Austen"));
    assert_eq!(
        lines(&home, &["book", "show", "moby"]),
        [format!("{moby}\tMoby-Dick")]
    );
    assert_eq!(lines(&home, &["book", "show", ""]).len(), 2);
    assert_eq!(
        lines(&home, &["book", "status", &moby.to_string(), "em"]).len(),
        1
    );
}

#[test]
fn the_commands_options_and_values_of_the_libraries_complete() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&["shelf", "add", "Classics", &id]).json();
    assert!(lines(&home, &[""]).iter().any(|l| l.starts_with("books\t")));
    assert_eq!(lines(&home, &["books", "--sh"]).len(), 1);
    assert_eq!(lines(&home, &["books", "--shelf", "cl"]), ["Classics"]);
    assert_eq!(lines(&home, &["shelf", "remove", ""]), ["Classics"]);
    let libraries = home.run(&["libraries"]).json();
    let name = libraries[0]["name"].as_str().unwrap().to_owned();
    assert_eq!(lines(&home, &["books", "--library", ""]), [name]);
    assert!(!home.run(&["help"]).stdout.contains("__complete"));
}

#[test]
fn a_name_that_the_user_starts_with_a_quote_completes() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&["shelf", "add", "Summer reading", &id]).json();
    for typed in ["\"Sum", "'Summer r", r"Summer\ r"] {
        assert_eq!(
            lines(&home, &["books", "--shelf", typed]),
            ["Summer reading"],
            "{typed}"
        );
    }
    assert_eq!(lines(&home, &["books", "--status", "\"next"]), ["next-up"]);
}
