use crate::common::Home;
use ryn_fixtures::books::BookSpec;

#[test]
fn the_command_line_changes_and_removes_an_identifier_of_each_case() {
    let home = Home::new();
    let id = home.add(&BookSpec::new("Emma", "Jane Austen")).to_string();
    let after = |pair: &str| {
        home.run(&["book", "edit", &id, "--identifier", pair])
            .json();
        home.run(&["book", "show", &id]).json()["identifiers"]["σοφος"].clone()
    };
    assert_eq!(after("ΣΟΦΟΣ=11"), "11");
    assert_eq!(after("Σοφος=22"), "22");
    assert!(after("ΣΟΦΟΣ=").is_null());
}

#[test]
fn the_last_of_two_options_for_one_identifier_wins() {
    let home = Home::new();
    let id = home.add(&BookSpec::new("Emma", "Jane Austen")).to_string();
    let first = ["--identifier", "Σοφος=11"];
    let last = ["--identifier", "ΣΟΦΟΣ=22"];
    let edit = ["book", "edit", id.as_str()];
    home.run(&[&edit[..], &first, &last].concat()).json();
    let detail = home.run(&["book", "show", &id]).json();
    assert_eq!(detail["identifiers"]["σοφος"], "22");
}
