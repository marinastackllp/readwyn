use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{ApiError, ApiResult, BookId, LibraryId, PartialBackend};

use super::*;
use crate::edit::tests::{form, middlemarch};

#[derive(Default)]
struct Disk {
    kept: Mutex<Vec<TypedDetails>>,
    is_full: AtomicBool,
}

impl PartialBackend for Disk {
    fn keep_typed_details(&self, sheet: &SheetOf, typed: Option<&TypedDetails>) -> ApiResult<()> {
        if self.is_full.load(Ordering::SeqCst) {
            return Err(ApiError::other("The disk is full."));
        }
        let mut kept = self.kept.lock();
        kept.retain(|older| !older.sheet.has_same_books(sheet));
        kept.extend(typed.cloned());
        Ok(())
    }
}

impl Disk {
    fn titles(&self) -> Vec<String> {
        let kept = self.kept.lock();
        let title = |typed: &TypedDetails| match &typed.changes {
            TypedChanges::One(one) => one.values.title.clone(),
            TypedChanges::Many(_) => String::new(),
        };
        kept.iter().map(title).collect()
    }
}

fn of_last_run(typed: Option<TypedDetails>) -> KeptDetails {
    let mut kept = KeptDetails::default();
    kept.came(typed.into_iter().collect());
    kept
}

/// The sheet of the next start, over the details that the library has by then.
fn shown_over(mut fresh: EditForm, typed: &EditForm) -> EditForm {
    of_last_run(typed.typed()).show_in(&mut fresh);
    fresh
}

#[test]
fn each_changed_field_of_one_book_comes_back() {
    let mut typed = form();
    typed.values.title = "Middlemarch".into();
    typed.values.published = "no date".into();
    typed.values.series = "Folio".into();
    typed.values.number = "3".into();
    typed.values.section = Some(ryn_api::Genre::Poetry);
    typed.add_identifier("amazon");
    typed.set_text(&Field::Identifier("amazon".into()), "B00".into());
    typed.set_cover(None, None);
    let shown = shown_over(form(), &typed);
    assert_eq!(shown.values, typed.values);
    assert_eq!(shown.cover, Some(None));
    assert_eq!(shown.changes(), typed.changes());
    assert_eq!(form().typed(), None, "a sheet without a change");
}

#[test]
fn a_change_that_the_library_has_by_now_is_no_change() {
    let mut typed = form();
    typed.values.title = "Middlemarch".into();
    let mut fresh = form();
    fresh.stored.title = "Middlemarch".into();
    fresh.values = fresh.stored.clone();
    assert_eq!(shown_over(fresh, &typed).changes(), 0);
}

#[test]
fn a_save_keeps_what_another_computer_stored_meanwhile() {
    let mut typed = form();
    typed.values.genres.push("Novel".into());
    let mut detail = middlemarch();
    detail.genres.push("From elsewhere".into());
    detail.publisher = Some("Other".into());
    let fresh = EditForm::new(form().library, &detail, "A provincial town.", None);
    let edit = shown_over(fresh, &typed).edit().unwrap();
    assert_eq!(edit.genres, Some(typed.values.genres));
    assert_eq!(edit.seen.genres, Some(form().stored.genres));
    assert_eq!(edit.publisher, None);
}

#[test]
fn a_field_that_a_save_replaces_shows_what_another_computer_stored_meanwhile() {
    let changed = |title: &str, language: &str, section: ryn_api::Genre| {
        let mut values = form().stored;
        values.title = title.into();
        values.publisher = title.into();
        values.published = title.into();
        values.pages = title.into();
        values.description = title.into();
        values.voice = Some(title.into());
        values.language = Some(language.into());
        values.section = Some(section);
        values.identifiers = vec![("isbn".into(), title.into())];
        values
    };
    let mut typed = form();
    typed.values = changed("Typed", "de", ryn_api::Genre::Poetry);
    let mut fresh = form();
    fresh.stored = changed("Elsewhere", "fr", ryn_api::Genre::Fantasy);
    fresh.values = fresh.stored.clone();
    let shown = shown_over(fresh.clone(), &typed);
    assert_eq!(shown.values, typed.values);
    assert_eq!(shown.stored, fresh.stored);
    assert_eq!(shown.was(&Field::Title).unwrap(), "Elsewhere");
}

#[test]
fn the_typed_series_shows_what_another_computer_stored_meanwhile() {
    let series = |mut form: EditForm, (name, number): (&str, &str)| {
        form.values.series = name.into();
        form.values.number = number.into();
        form
    };
    let stored = |at| {
        let mut form = series(form(), at);
        form.stored = form.values.clone();
        form
    };
    for (typed, elsewhere, shown) in [
        (("Typed", "1"), ("Folio", "2"), ("Typed", "2")),
        (("Typed", "1"), ("Other", "2"), ("Typed", "1")),
        (("Folio", "3"), ("Other", "1"), ("Other", "3")),
        (("Folio", "3"), ("Folio", "2"), ("Folio", "3")),
        (("Folio", "3"), ("", ""), ("Folio", "3")),
        (("", ""), ("Other", "2"), ("", "")),
        (("", "1"), ("Other", "2"), ("", "2")),
        (("Folio", "1"), ("Other", "2"), ("Other", "2")),
    ] {
        let case = (typed, elsewhere);
        let mut typed = series(stored(("Folio", "1")), typed);
        typed.values.title = "Typed".into();
        let fresh = stored(elsewhere);
        let over = shown_over(fresh.clone(), &typed);
        let values = (over.values.series.as_str(), over.values.number.as_str());
        assert_eq!(values, shown, "{case:?}");
        assert_eq!(over.stored.series, fresh.stored.series, "{case:?}");
        assert_eq!(over.stored.number, fresh.stored.number, "{case:?}");
    }
}

#[test]
fn the_typed_fields_of_many_books_come_back() {
    let form = crate::many::tests::form;
    let mut typed = form();
    typed.set_mode(ManyField::Tags, Mode::Add);
    typed.add_name(ManyField::Tags, "Tea");
    typed.set_text(ManyText::From, "4".into());
    typed.set_text(ManyText::Published, "no date".into());
    typed.language = Some(None);
    let mut shown = form();
    let sheet = shown.sheet();
    of_last_run(typed.typed()).show_in_many(&sheet, &mut shown);
    assert_eq!(shown, typed);
}

#[test]
fn a_write_that_failed_goes_to_the_disk_with_the_next_store() {
    let disk = Disk::default();
    let mut kept = KeptDetails::default();
    let mut form = form();
    form.values.title = "First".into();
    kept.keep(form.typed());
    disk.is_full.store(true, Ordering::SeqCst);
    kept.take_new_writes().unwrap().store(&disk);
    assert!(disk.titles().is_empty());
    assert!(kept.take_new_writes().is_none(), "no store in each frame");

    disk.is_full.store(false, Ordering::SeqCst);
    kept.open_writes().unwrap().store(&disk);
    assert_eq!(disk.titles(), ["First"]);
    assert!(kept.open_writes().is_none());

    kept.keep(None);
    kept.take_new_writes().unwrap().store(&disk);
    assert!(disk.titles().is_empty());
}

#[test]
fn an_open_sheet_takes_nothing_of_another_sheet_off_the_disk() {
    let typed_for = |book: u64, title: &str| {
        let mut form = form();
        form.book = BookId(book);
        form.values.title = title.into();
        form.typed().unwrap()
    };
    let disk = Disk::default();
    let (away, other) = (typed_for(1, "Away"), typed_for(2, "Other"));
    disk.kept.lock().extend([away.clone(), other]);
    let mut kept = KeptDetails::default();
    kept.came(disk.kept.lock().clone());
    let (here, elsewhere) = (away.sheet.library.clone(), LibraryId("other".into()));
    let newest = kept.next(&here, |_| true).unwrap().sheet.clone();
    assert_eq!(newest.books, [BookId(2)]);
    kept.set_opens(&newest, Opens::OnlyByHand);
    assert_eq!(kept.next(&elsewhere, |_| true), Some(&away));
    kept.set_opens(&away.sheet, Opens::InItsLibrary);
    assert_eq!(kept.next(&elsewhere, |_| true), None);
    assert_eq!(kept.next(&here, |_| true), Some(&away));
    kept.set_opens(&away.sheet, Opens::OnlyByHand);
    assert_eq!(kept.next(&here, |_| true), None);

    let mut by_hand = form();
    by_hand.book = BookId(2);
    kept.show_in(&mut by_hand);
    assert_eq!(by_hand.values.title, "Other");
    kept.keep(None);
    kept.take_new_writes().unwrap().store(&disk);
    assert_eq!(disk.titles(), ["Away"]);
}

#[test]
fn a_sheet_whose_library_goes_away_comes_back() {
    let mut form = form();
    form.values.title = "Typed".into();
    let mut kept = KeptDetails::default();
    kept.keep(form.typed());
    kept.sheet_went();
    assert!(!kept.follows());
    assert_eq!(kept.next(&form.library, |_| true), form.typed().as_ref());
}

#[test]
fn the_same_books_in_another_order_are_the_same_sheet() {
    let sheet = |library: &str, books: &[u64]| SheetOf {
        library: LibraryId(library.into()),
        books: books.iter().copied().map(BookId).collect(),
    };
    assert!(sheet("home", &[1, 2]).has_same_books(&sheet("home", &[2, 1])));
    assert!(!sheet("home", &[1, 2]).has_same_books(&sheet("work", &[1, 2])));
    assert!(!sheet("home", &[1, 2]).has_same_books(&sheet("home", &[1])));
}

#[test]
fn a_library_that_is_not_in_the_list_does_not_hide_the_changes_of_another_one() {
    let typed_in = |library: &str| {
        let mut form = form();
        form.library = LibraryId(library.into());
        form.values.title = "Typed".into();
        form.typed().unwrap()
    };
    let mut kept = KeptDetails::default();
    kept.came(vec![typed_in("home"), typed_in("removed")]);
    let home = LibraryId("home".into());
    let next = kept.next(&home, |library| *library == home);
    assert_eq!(next, Some(&typed_in("home")));
}
