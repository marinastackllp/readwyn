use super::EditValues;
use crate::details::description_text;

fn shown_after_a_save(typed: &str) -> String {
    let values = EditValues {
        title: "Middlemarch".into(),
        description: typed.into(),
        ..EditValues::default()
    };
    let stored = EditValues {
        title: "Middlemarch".into(),
        ..EditValues::default()
    };
    let edit = values.edit_over(&stored).unwrap();
    description_text(&edit.description.flatten().unwrap())
}

#[test]
fn a_saved_description_shows_each_character_that_was_typed() {
    for typed in [
        "Learn vector<int> and when a<b holds. Second part of the text.",
        "The <canvas> element\n\nand the <br> tag, line by line.",
        "Write &lt; for a <, &amp;lt; for that, and &#8217; for an apostrophe.",
        "We <3 it: 3 > 2 & 1 < 2.",
        "Write &eacute; for é.",
        "Tom & Jerry, a Q&A.\nTwo lines.",
    ] {
        assert_eq!(shown_after_a_save(typed), typed);
    }
}
