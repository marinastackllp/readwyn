//! `book edit --description` takes plain text: a `<` of the text is no tag.

mod common;

use common::Home;
use ryn_fixtures::books::BookSpec;

#[test]
fn a_description_of_the_command_line_shows_each_character_that_was_given() {
    let home = Home::new();
    let id = home.add(&BookSpec::new("Emma", "Jane Austen")).to_string();
    let given = "Learn vector<int> and when a<b holds. The end.";
    home.run(&["book", "edit", &id, "--description", given])
        .json();
    let detail = home.run(&["book", "show", &id]).json();
    let stored = detail["description"].as_str().unwrap();
    assert_eq!(ryn_api::details::description_text(stored), given);
}
