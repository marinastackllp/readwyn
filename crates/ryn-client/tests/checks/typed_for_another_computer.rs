use std::slice::from_ref;

use ryn_api::calls::*;
use ryn_api::{BookId, Computer as Of, Level, LibraryId, WaitingNote};

use crate::other_computer::highlight_with;
use crate::two_computers::{Computer, small_book};

const TYPED: &str = "Typed for one of the two";

/// `here` and `there` have a copy of one library: the IDs are equal.
struct Copies {
    here: Computer,
    there: Computer,
    library: LibraryId,
    book: BookId,
    /// On `here`, and on `there`.
    highlights: [String; 2],
}

impl Copies {
    fn new() -> Copies {
        let (mut here, there) = (Computer::new(), Computer::new());
        let spec = small_book("The Long Road");
        let (library, book) = there.library_with(&spec);
        let (own, own_book) = here.library_with(&spec);
        assert_eq!(own_book, book);
        let highlights = [(&here, &own), (&there, &library)].map(|(computer, library)| {
            let new = highlight_with(None);
            let made = computer.client.create_highlight(library, book, &new);
            made.unwrap().id
        });
        let list = here.paths().app_support.join("libraries.json");
        let libraries = std::fs::read_to_string(&list).unwrap();
        let id = format!("\"id\": \"{}\"", own.0);
        assert!(libraries.contains(&id), "{libraries}");
        let copied = libraries.replace(&id, &format!("\"id\": \"{}\"", library.0));
        here.start_with(|| std::fs::write(&list, copied).unwrap());
        here.pair_with(&there, Level::Admin);
        Copies {
            here,
            there,
            library,
            book,
            highlights,
        }
    }

    fn show(&self, is_there: bool) {
        let shown = if is_there {
            let address = self.there.server.tcp_address().unwrap().to_string();
            self.here.client.connect_to(&address)
        } else {
            self.here.client.use_this_mac()
        };
        assert_eq!(shown.unwrap().shows_another_mac(), is_there);
    }

    fn review(&self, is_there: bool) -> Option<String> {
        let computer = if is_there { &self.there } else { &self.here };
        let core = computer.server.core();
        core.book(&self.library, self.book).unwrap().review
    }

    fn note(&self, is_there: bool) -> Option<String> {
        let computer = if is_there { &self.there } else { &self.here };
        let detail = computer.server.core().book(&self.library, self.book);
        detail.unwrap().annotations.remove(0).note
    }

    fn typed_for(&self, computer: Of) -> WaitingNote {
        WaitingNote {
            computer,
            library: self.library.clone(),
            book: self.book,
            highlight: None,
            text: Some(TYPED.into()),
            replaces: vec![None],
            joined: Vec::new(),
        }
    }

    fn in_the_file(&self) -> Vec<WaitingNote> {
        let file = self.here.paths().app_support.join("waiting-notes.json");
        std::fs::read(file).map_or_else(
            |_| Vec::new(),
            |bytes| serde_json::from_slice(&bytes).unwrap(),
        )
    }

    fn start_again(&mut self) {
        self.here.start_again();
        self.here.client.waiting_notes_come_first().unwrap();
    }

    /// As the page of the book does.
    fn open_the_page(&self) -> Vec<WaitingNote> {
        let client = &self.here.client;
        let page = client.book(&self.library, self.book).unwrap();
        client.store_notes_of_last_run().unwrap();
        client.waiting_reviews(&self.library, self.book, page.review.as_deref())
    }
}

#[test]
fn waiting_texts_go_only_to_the_copy_of_its_computer() {
    for is_for_there in [false, true] {
        let mut copies = Copies::new();
        copies.show(true);
        let there = Of::from(&copies.here.client.connection().unwrap());
        let this = Of::default();
        let review = copies.typed_for(if is_for_there { there } else { this });
        let note = WaitingNote {
            highlight: Some(copies.highlights[usize::from(is_for_there)].clone()),
            ..review.clone()
        };
        let typed = [note, review];

        copies.show(!is_for_there);
        let client = &copies.here.client;
        client.keep_waiting_notes(&typed, &[]).unwrap();
        assert_eq!(client.store_waiting_notes(&typed), []);
        assert_eq!(copies.in_the_file(), typed, "the quit");
        copies.start_again();
        assert_eq!(copies.open_the_page(), [], "a page of the other computer");
        assert_eq!(copies.review(!is_for_there), None);
        assert_eq!(copies.in_the_file(), typed, "the next start");

        copies.show(is_for_there);
        assert_eq!(copies.open_the_page(), []);
        assert_eq!(copies.review(is_for_there).as_deref(), Some(TYPED));
        assert_eq!(copies.note(is_for_there).as_deref(), Some(TYPED));
        assert_eq!(copies.note(!is_for_there), None);
        assert_eq!(copies.review(!is_for_there), None);
        assert_eq!(copies.in_the_file(), []);
    }
}

#[test]
fn a_quit_says_that_a_review_of_another_computer_is_left() {
    let copies = Copies::new();
    copies.show(true);
    let typed = copies.typed_for(Of::default());
    let client = &copies.here.client;
    let ends = client.store_notes_in_libraries(from_ref(&typed));
    assert_eq!(ends, [ryn_api::NoteEnd::Left], "the quit asks about it");
    assert_eq!(copies.review(true), None);
}
