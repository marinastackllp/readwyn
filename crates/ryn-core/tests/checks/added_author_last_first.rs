use crate::support::Env;
use ryn_api::calls::*;
use ryn_fixtures::books::{self, BookSpec};

#[test]
fn an_author_last_first_of_a_book_file_is_stored_first_last() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    for (title, in_the_file, stored) in [
        ("Walden", "Thoreau, Henry David", "Henry David Thoreau"),
        (
            "Strength to Love",
            "Martin Luther King, Jr.",
            "Martin Luther King, Jr.",
        ),
        ("Wizard of Oz", "L. Frank Baum", "L. Frank Baum"),
        (
            "Good Omens",
            "Terry Pratchett, Neil Gaiman",
            "Terry Pratchett, Neil Gaiman",
        ),
    ] {
        let epub = books::epub(&BookSpec::new(title, in_the_file));
        let file = env.file(&format!("{title}.epub"), &epub);
        let report = env.core.add_books(&lib, &[file]).unwrap();
        assert_eq!(report.added.len(), 1, "{in_the_file}: {report:?}");
        let book = env.core.book(&lib, report.added[0]).unwrap();
        assert_eq!(book.row.authors, [stored], "{in_the_file}");
    }
}
