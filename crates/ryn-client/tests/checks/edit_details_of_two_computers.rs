use ryn_api::calls::*;
use ryn_api::{BookDetail, BookEdit, BookId, Level, LibraryId, SeriesRef};
use ryn_view::edit::{EditForm, EditSave, Field, actions};

use crate::quit_with_an_open_book::{Computer, Kind};

struct Shared {
    a: Computer,
    b: Computer,
    library: LibraryId,
    book: BookId,
}

#[derive(Debug, Clone, Copy)]
enum TheOtherWrites {
    BeforeTheSheetOpens,
    WhileTheSheetIsOpen,
}

const BOTH: [TheOtherWrites; 2] = [
    TheOtherWrites::BeforeTheSheetOpens,
    TheOtherWrites::WhileTheSheetIsOpen,
];

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

fn series(name: &str, index: f64) -> Option<SeriesRef> {
    let name = name.to_owned();
    Some(SeriesRef { name, index })
}

impl Shared {
    fn with(first: &BookEdit) -> Shared {
        let (a, b) = (Computer::new(), Computer::new());
        let (library, book) = a.add(Kind::Book);
        b.pair_with(&a, Level::Admin);
        a.client.edit_details(&library, book, first).unwrap();
        Shared {
            a,
            b,
            library,
            book,
        }
    }

    fn save_on_b(
        &self,
        when: TheOtherWrites,
        other: &BookEdit,
        change: impl Fn(&mut EditForm),
    ) -> BookDetail {
        let (a, b) = (&self.a.client, &self.b.client);
        let page = b.book(&self.library, self.book).unwrap();
        let write = || a.edit_details(&self.library, self.book, other).unwrap();
        let open = || EditForm::new(self.library.clone(), &page, "", None);
        let mut form = match when {
            TheOtherWrites::BeforeTheSheetOpens => {
                write();
                open()
            }
            TheOtherWrites::WhileTheSheetIsOpen => {
                let form = open();
                write();
                form
            }
        };
        change(&mut form);
        let Ok(EditSave::Save(request)) = form.save() else {
            panic!("the sheet has a change to save");
        };
        actions::save_edit_now(b, &request).unwrap();
        a.book(&self.library, self.book).unwrap()
    }
}

#[test]
fn a_tag_that_another_computer_added_stays_after_a_save_of_the_tags() {
    for when in BOTH {
        let shared = Shared::with(&BookEdit {
            tags: Some(names(&["sea"])),
            ..BookEdit::default()
        });
        let other = BookEdit {
            tags: Some(names(&["sea", "tea"])),
            ..BookEdit::default()
        };
        let saved = shared.save_on_b(when, &other, |form| {
            form.add_name(&Field::Tags, "gulls");
        });
        assert_eq!(saved.tags, ["sea", "tea", "gulls"], "{when:?}");
    }
}

#[test]
fn a_save_keeps_the_additions_and_the_removals_of_both_computers_in_each_list() {
    for when in BOTH {
        let first = names(&["one", "two", "three"]);
        let shared = Shared::with(&BookEdit {
            authors: Some(first.clone()),
            genres: Some(first.clone()),
            tags: Some(first),
            ..BookEdit::default()
        });
        let of_the_other = names(&["two", "three", "four"]);
        let other = BookEdit {
            authors: Some(of_the_other.clone()),
            genres: Some(of_the_other.clone()),
            tags: Some(of_the_other),
            ..BookEdit::default()
        };
        let saved = shared.save_on_b(when, &other, |form| {
            for field in [Field::Authors, Field::Genres, Field::Tags] {
                form.remove_name(&field, 1);
                form.add_name(&field, "five");
            }
        });
        let wanted = ["three", "four", "five"];
        assert_eq!(saved.row.authors, wanted, "{when:?}");
        assert_eq!(saved.genres, wanted, "{when:?}");
        assert_eq!(saved.tags, wanted, "{when:?}");
    }
}

#[test]
fn the_order_of_the_authors_that_the_user_set_stays() {
    for (first, of_the_other, in_the_sheet, wanted) in [
        (
            &["Smith"][..],
            &["Smith", "Clark"][..],
            &["Jones", "Smith"][..],
            &["Jones", "Smith", "Clark"][..],
        ),
        (
            &["Smith", "Clark"],
            &["Smith"],
            &["Jones", "Smith", "Clark"],
            &["Jones", "Smith"],
        ),
        (
            &["Smth"],
            &["Smth", "Clark"],
            &["Smith"],
            &["Smith", "Clark"],
        ),
        (
            &["Smith", "Clark", "Jones"],
            &["Clark", "Smith", "Jones"],
            &["Jones", "Smith", "Clark"],
            &["Jones", "Smith", "Clark"],
        ),
    ] {
        let authors = |list| BookEdit {
            authors: Some(names(list)),
            ..BookEdit::default()
        };
        for when in BOTH {
            let shared = Shared::with(&authors(first));
            let saved = shared.save_on_b(when, &authors(of_the_other), |form| {
                for index in (0..first.len()).rev() {
                    form.remove_name(&Field::Authors, index);
                }
                for name in in_the_sheet {
                    form.add_name(&Field::Authors, name);
                }
            });
            let case = format!("{first:?} to {in_the_sheet:?} over {of_the_other:?}, {when:?}");
            assert_eq!(saved.row.authors, wanted, "{case}");
        }
    }
}

#[test]
fn a_new_number_keeps_the_series_that_another_computer_corrected() {
    for when in BOTH {
        let shared = Shared::with(&BookEdit {
            series: Some(series("Harbor", 1.0)),
            ..BookEdit::default()
        });
        let other = BookEdit {
            series: Some(series("Harbour", 1.0)),
            ..BookEdit::default()
        };
        let saved = shared.save_on_b(when, &other, |form| form.values.number = "2".into());
        assert_eq!(saved.row.series, series("Harbour", 2.0), "{when:?}");
    }
}

#[test]
fn a_new_series_name_keeps_the_number_that_another_computer_corrected() {
    for when in BOTH {
        let shared = Shared::with(&BookEdit {
            series: Some(series("Harbor", 1.0)),
            ..BookEdit::default()
        });
        let other = BookEdit {
            series: Some(series("Harbor", 2.0)),
            ..BookEdit::default()
        };
        let saved = shared.save_on_b(when, &other, |form| form.values.series = "Harbour".into());
        assert_eq!(saved.row.series, series("Harbour", 2.0), "{when:?}");
    }
}

#[test]
fn a_field_that_the_user_did_not_change_keeps_the_value_of_another_computer() {
    for when in BOTH {
        let shared = Shared::with(&BookEdit {
            publisher: Some(Some("Old Press".into())),
            ..BookEdit::default()
        });
        let other = BookEdit {
            title: Some("The Harbour".into()),
            publisher: Some(Some("New Press".into())),
            language: Some(Some("fra".into())),
            page_count: Some(Some(120)),
            identifiers: [("isbn".to_owned(), Some("9780306406157".to_owned()))].into(),
            ..BookEdit::default()
        };
        let saved = shared.save_on_b(when, &other, |form| {
            form.add_name(&Field::Tags, "gulls");
        });
        assert_eq!(saved.tags, ["gulls"], "{when:?}");
        assert_eq!(saved.row.title, "The Harbour", "{when:?}");
        assert_eq!(saved.publisher.as_deref(), Some("New Press"), "{when:?}");
        assert_eq!(saved.row.languages[0], "fra", "{when:?}");
        assert_eq!(saved.page_count, Some(120), "{when:?}");
        assert_eq!(saved.identifiers["isbn"], "9780306406157", "{when:?}");
    }
}

#[test]
fn a_number_without_a_name_keeps_the_series_that_another_computer_added() {
    for when in BOTH {
        let shared = Shared::with(&BookEdit {
            series: Some(None),
            ..BookEdit::default()
        });
        let other = BookEdit {
            series: Some(series("Harbour", 3.0)),
            ..BookEdit::default()
        };
        let saved = shared.save_on_b(when, &other, |form| form.values.number = "2".into());
        assert_eq!(saved.row.series, series("Harbour", 3.0), "{when:?}");
    }
}

#[test]
fn a_first_name_in_a_list_keeps_the_name_that_another_computer_added() {
    for when in BOTH {
        let empty = Some(Vec::new());
        let shared = Shared::with(&BookEdit {
            authors: empty.clone(),
            genres: empty.clone(),
            tags: empty,
            ..BookEdit::default()
        });
        let of_the_other = Some(names(&["tea"]));
        let other = BookEdit {
            authors: of_the_other.clone(),
            genres: of_the_other.clone(),
            tags: of_the_other,
            ..BookEdit::default()
        };
        let saved = shared.save_on_b(when, &other, |form| {
            for field in [Field::Authors, Field::Genres, Field::Tags] {
                form.add_name(&field, "gulls");
            }
        });
        let wanted = ["tea", "gulls"];
        assert_eq!(saved.row.authors, wanted, "{when:?}");
        assert_eq!(saved.genres, wanted, "{when:?}");
        assert_eq!(saved.tags, wanted, "{when:?}");
    }
}
