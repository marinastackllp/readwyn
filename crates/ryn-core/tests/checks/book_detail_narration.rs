use crate::support::Env;
use ryn_api::calls::*;
use ryn_fixtures::narration::{self, Voice};
use ryn_fixtures::{BookSpec, books};

#[test]
fn the_detail_of_a_book_says_whether_it_has_read_along_audio() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let narrated = narration::epub(&Voice::Tone).unwrap();
    let silent = books::epub(&BookSpec::new("Emma", "Jane Austen"));
    for (name, bytes, expected) in [("narrated", narrated, true), ("silent", silent, false)] {
        let file = env.file(&format!("{name}.epub"), &bytes);
        let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
        for read in ["first", "kept"] {
            let detail = env.core.book(&lib, book).unwrap();
            assert_eq!(detail.narrated, expected, "{name}, the {read} answer");
        }
    }
}
