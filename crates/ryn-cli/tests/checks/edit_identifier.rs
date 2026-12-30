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
