//! The sheet "Edit details" after another part of the app wrote the details of the book.

use std::sync::Arc;
use std::time::Duration;

use crate::edit_again_after_a_save::{
    FOUND, Load, NEW, TheLibrary, add_tag, open_edit, open_page_of, save, tags_of_the_sheet,
};
use crate::{common, health, health_run_of_each_library};

use common::*;
use gpui::{Context, Entity, Role, TestAppContext, VisualTestContext, Window};
use ryn_api::health::*;
use ryn_api::*;
use ryn_ui::shared;
use ryn_ui::window::LibraryWindow;
use ryn_view::edit::Field;
use ryn_view::edit::writes::{Writing, Written};
use ryn_view::health::{EditFrom, HealthSheet, MergeSheet};
use ryn_view::state::Screen;

type Act = fn(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>);

fn fix_the_author(v: &mut LibraryWindow, _: &mut Window, cx: &mut Context<LibraryWindow>) {
    v.open_fix(FixRequest::Case { book: None }, cx);
    let Some(HealthSheet::Fix(sheet)) = &mut v.state.health.sheet else {
        panic!("the sheet of the fix");
    };
    sheet.preview = Some(FixPreview {
        changes: vec![FixChange {
            book: BookId(1),
            title: "Middlemarch".into(),
            field: FixField::Authors,
            before: "George Eliot".into(),
            after: "Mary Ann Evans".into(),
            authors: vec!["Mary Ann Evans".into()],
            series: None,
        }],
        ..FixPreview::default()
    });
    v.apply_fix(cx);
}

fn merge_the_duplicates(v: &mut LibraryWindow, _: &mut Window, cx: &mut Context<LibraryWindow>) {
    let of = |id| DuplicateBook {
        row: row(id, "Middlemarch", &["George Eliot"]),
        size: 1,
    };
    v.state.health.sheet = Some(HealthSheet::Merge(MergeSheet {
        group: DuplicateGroup {
            strength: MatchStrength::SameText,
            reason: "Same title".into(),
            books: vec![of(1), of(2)],
        },
        keep: BookId(1),
        plan: None,
        files: Vec::new(),
    }));
    v.apply_merge(cx);
}

fn save_the_found_details(
    v: &mut LibraryWindow,
    window: &mut Window,
    cx: &mut Context<LibraryWindow>,
) {
    let mut run = health::found_details();
    run.reviewing = true;
    v.set_fetch_details(run, window, cx);
    v.apply_details(window, cx);
}

fn page_after(
    cx: &mut TestAppContext,
    screen: Screen,
    write: Act,
) -> (
    Arc<TheLibrary>,
    Entity<LibraryWindow>,
    &mut VisualTestContext,
) {
    let (library, view, vcx) = open_page_of(cx);
    update(&view, vcx, |v, _, cx| v.go(screen, cx));
    library.loads(Load::Fails);
    update(&view, vcx, write);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    library.loads(Load::Answers);
    (library, view, vcx)
}

#[test]
fn a_sheet_after_a_write_of_another_part_of_the_app_keeps_what_it_wrote() {
    type Stored = fn(&BookDetail) -> String;
    let genres: Stored = |d| d.genres.join(", ");
    let cases: [(&str, Screen, Act, Field, Stored, &str); 4] = [
        (
            "the fix of Library health",
            Screen::Health,
            fix_the_author,
            Field::Authors,
            |d| d.row.authors.join(", "),
            "Mary Ann Evans, Satire",
        ),
        (
            "the merge of Library health",
            Screen::Health,
            merge_the_duplicates,
            Field::Tags,
            |d| d.tags.join(", "),
            "sea, tea, Satire",
        ),
        (
            "the found details of Library health",
            Screen::Health,
            save_the_found_details,
            Field::Genres,
            genres,
            "Fiction, Classics, Satire",
        ),
        (
            "Fetch details of one book",
            Screen::Book,
            |v, _, cx| v.fetch_metadata(cx),
            Field::Genres,
            genres,
            "Fiction, Classics, Satire",
        ),
    ];
    let mut lost = Vec::new();
    for (what, screen, write, field, stored, wanted) in cases {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = page_after(&mut cx, screen, write);
        open_edit(&view, vcx);
        view.update_in(vcx, |v, _, cx| {
            let form = v.edit_form_mut().expect("the sheet");
            let _ = form.add_name(&field, "Satire");
            v.edit_changed(cx);
        });
        save(&view, vcx);
        settle(vcx);
        let stored = stored(&library.book_now());
        if stored != wanted {
            lost.push(format!("{what}: {stored}, not {wanted}"));
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

fn cover_of_the_sheet(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| {
        let form = v.edit_form().expect("the sheet");
        form.cover_path
            .as_ref()
            .map(|path| path.display().to_string())
    })
}

#[test]
fn a_sheet_after_a_save_of_a_new_cover_shows_it_and_the_next_save_keeps_it() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    open_edit(&view, vcx);
    assert_eq!(cover_of_the_sheet(&view, vcx), None);
    view.update_in(vcx, |v, _, cx| {
        let cover = CoverImage {
            bytes: vec![1],
            extension: "jpg".into(),
            width: 1,
            height: 1,
            origin: CoverOrigin::default(),
            replaces: None,
        };
        v.set_cover(Some(cover), None, cx);
    });
    save(&view, vcx);
    open_edit(&view, vcx);
    assert_eq!(cover_of_the_sheet(&view, vcx).as_deref(), Some(NEW));
    add_tag(&view, vcx, "tea");
    save(&view, vcx);
    settle(vcx);
    let stored = library.book_now();
    assert_eq!(stored.row.cover_path, Some(NEW.into()));
    assert_eq!(stored.tags, ["sea", "tea"]);
}

#[test]
fn a_sheet_after_a_save_of_the_found_covers_shows_the_found_cover() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    health::checks_of(&view, vcx, Check::SmallCover);
    update(&view, vcx, |v, window, cx| {
        let mut run = health_run_of_each_library::found_covers();
        run.reviewing = true;
        v.set_find_covers(run, window, cx);
    });
    library.loads(Load::Fails);
    let nodes = tree(vcx);
    let (id, _) = find_with_id(&nodes, Role::Button, "Replace 1 cover").expect("the button");
    a11y_press(vcx, id);
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    library.loads(Load::Answers);
    open_edit(&view, vcx);
    assert_eq!(cover_of_the_sheet(&view, vcx).as_deref(), Some(FOUND));
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("sea"));
}

/// The windows of the settings take this backend.
#[test]
fn a_write_through_the_backend_of_the_app_makes_the_details_old() {
    let cx = TestAppContext::single();
    let library = Arc::new(TheLibrary::default());
    library
        .books
        .lock()
        .unwrap()
        .push(detail(row(1, "Middlemarch", &["George Eliot"])));
    let is_old = cx.update(|cx| {
        shared::set_backend(library, cx);
        let backend = shared::backend(cx).expect("the backend of the app");
        let fetched = backend.fetch_metadata(&LibraryId("home".into()), BookId(1));
        assert!(fetched.is_ok());
        let writes = shared::open_stores(cx).detail_writes();
        writes.is_old(BookId(1), 0, 0)
    });
    assert!(is_old);
}

fn begin_write(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: u64) -> Writing {
    view.read_with(vcx, |v, _| {
        let writes = &v.state.book.detail_writes;
        writes.begin(Written::Books(vec![BookId(book)]))
    })
}

const OPENS: [(&str, Screen, Act); 2] = [
    ("the page", Screen::Book, |v, window, cx| {
        v.open_edit(window, cx)
    }),
    ("Library health", Screen::Health, |v, window, cx| {
        v.edit_from_health(BookId(1), EditFrom::Plain, window, cx)
    }),
];

#[test]
fn a_sheet_opens_with_the_new_values_when_a_running_write_of_its_book_ends() {
    for (what, screen, open) in OPENS {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        if screen != Screen::Book {
            update(&view, vcx, |v, _, cx| v.go(screen, cx));
        }
        let writing = begin_write(&view, vcx, 1);
        update(&view, vcx, open);
        library.loads(Load::Fails);
        update(&view, vcx, |v, _, cx| v.refresh(cx));
        library.loads(Load::Answers);
        assert_eq!(tags_of_the_sheet(&view, vcx), None, "{what}: it still runs");
        library.write(BookId(1), |detail| detail.tags.push("tea".into()));
        drop(writing);
        vcx.run_until_parked();
        let shown = tags_of_the_sheet(&view, vcx);
        assert_eq!(shown.as_deref(), Some("sea, tea"), "{what}");
    }
}

#[test]
fn a_sheet_loads_the_book_again_if_a_write_ended_during_its_load() {
    for (what, screen, open) in OPENS {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        if screen != Screen::Book {
            update(&view, vcx, |v, _, cx| v.go(screen, cx));
        }
        drop(begin_write(&view, vcx, 1));
        let writing = begin_write(&view, vcx, 2);
        let writes = view.read_with(vcx, |v, _| v.state.book.detail_writes.clone());
        let written = library.clone();
        *library.during_load.lock().unwrap() = Some(Box::new(move || {
            let _writing = writes.begin(Written::Books(vec![BookId(1)]));
            written.write(BookId(1), |detail| detail.tags.push("tea".into()));
        }));
        update(&view, vcx, open);
        let shown = tags_of_the_sheet(&view, vcx);
        assert_eq!(shown.as_deref(), Some("sea, tea"), "{what}");
        drop(writing);
    }
}

#[test]
fn a_sheet_waits_only_for_the_write_of_its_own_book() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = open_page_of(&mut cx);
    let _of_the_first = begin_write(&view, vcx, 1);
    let of_the_second = begin_write(&view, vcx, 2);
    open_edit(&view, vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    open_edit(&view, vcx);
    let book_of_the_sheet = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| v.edit_form().map(|form| form.book))
    };
    assert_eq!(book_of_the_sheet(vcx), None);
    drop(of_the_second);
    vcx.run_until_parked();
    assert_eq!(book_of_the_sheet(vcx), Some(BookId(2)));
}

#[test]
fn a_running_import_blocks_no_sheet_for_longer_than_one_load_of_its_book() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    let import = Job::running(JobId(4), JobKind::Import, &LibraryId("home".into()), 900);
    let polls = |vcx: &mut VisualTestContext| {
        vcx.executor().advance_clock(Duration::from_secs(60));
        settle(vcx);
    };
    *library.jobs.lock().unwrap() = vec![import];
    polls(vcx);
    library.write(BookId(1), |detail| detail.tags.push("tea".into()));
    let loads = *library.book_loads.lock().unwrap();
    open_edit(&view, vcx);
    let shown = tags_of_the_sheet(&view, vcx);
    assert_eq!(shown.as_deref(), Some("sea, tea"));
    assert_eq!(*library.book_loads.lock().unwrap(), loads + 1);
    update(&view, vcx, |v, window, cx| v.close_edit(window, cx));

    library.write(BookId(1), |detail| detail.tags.push("gulls".into()));
    library.loads(Load::Fails);
    library.jobs.lock().unwrap()[0].state = JobState::Done;
    polls(vcx);
    library.loads(Load::Answers);
    open_edit(&view, vcx);
    let shown = tags_of_the_sheet(&view, vcx);
    assert_eq!(shown.as_deref(), Some("sea, tea, gulls"));
}

#[test]
fn a_sheet_that_waits_ends_its_wait_if_the_library_has_no_such_book() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    drop(begin_write(&view, vcx, 1));
    library.books.lock().unwrap().remove(0);
    let loads = *library.book_loads.lock().unwrap();
    open_edit(&view, vcx);
    assert_eq!(tags_of_the_sheet(&view, vcx), None);
    assert_eq!(*library.book_loads.lock().unwrap(), loads + 1);
}
