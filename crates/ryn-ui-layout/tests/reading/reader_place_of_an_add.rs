use std::path::PathBuf;

use crate::common;
use crate::common::comic::{comic, comic_detail};
use crate::reader_note_end_of_app::end;
use crate::reader_opened_file::{
    Act, DRACULA, FRANKENSTEIN, act_during, act_in_steps_during, added, answer_add, back, message,
    open_path, with_dracula,
};

use common::*;
use gpui::{Context, Entity, TestAppContext, VisualTestContext, Window};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::comic::ComicEvent;
use ryn_ui::reader::ReaderEvent;
use ryn_view::reader::source::Source;

type View = Entity<LibraryWindow>;
type Prepare = fn(&mut Fake);

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn file_outside(is_comic: bool) -> Fake {
    let mut fake = with_dracula();
    fake.reader_settings.page_turn = PageTurn::None;
    if is_comic {
        let comic = comic(ReadingDirection::LeftToRight);
        fake.comic = Some(comic.clone());
        let mut detail = comic_detail();
        detail.row.percent_read = None;
        fake.details.lock().unwrap()[0] = detail;
        let mut files = fake.files.lock().unwrap();
        if let Some(FileOpening::Outside(file)) = files.get_mut(&PathBuf::from(FRANKENSTEIN)) {
            file.content = FileContent::Comic(comic);
        }
    }
    answer_add(&fake, added());
    fake
}

fn turn_page(view: &mut LibraryWindow, cx: &mut Context<LibraryWindow>) {
    if let Some(comic) = view.comic.clone() {
        comic.update(cx, |comic, cx| comic.next_page(cx));
    } else {
        let reader = view.reader.clone().expect("the reader is open");
        reader.update(cx, |reader, cx| reader.next_page(cx));
    }
}

fn shown_place(view: &View, vcx: &mut VisualTestContext) -> ReadingPosition {
    view.read_with(vcx, |v, cx| match (&v.reader, &v.comic) {
        (Some(reader), _) => {
            let model = &reader.read(cx).model;
            ReadingPosition {
                chapter: model.doc.book.chapters[model.place.spread.chapter as usize].clone(),
                offset: model.current_offset().expect("the page shows"),
            }
        }
        (_, Some(comic)) => {
            let state = &comic.read(cx).state;
            state.comic.position_of(state.page)
        }
        _ => panic!("no book is open"),
    })
}

fn read_on(cx: &mut TestAppContext, fake: Fake) -> (View, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, _, cx| open_path(v, FRANKENSTEIN, cx));
    update(&view, vcx, |v, _, cx| turn_page(v, cx));
    assert!(shown_place(&view, vcx).offset > 0, "a page turned");
    (view, vcx)
}

/// A click on "Add to" lets the add run: here it only starts.
fn add_to_home(view: &mut LibraryWindow, cx: &mut Context<LibraryWindow>) {
    if let Some(comic) = view.comic.clone() {
        comic.update(cx, |comic, cx| {
            assert!(comic.state.start_add());
            cx.emit(ComicEvent::AddFile(home()));
        });
    } else {
        let reader = view.reader.clone().expect("the reader is open");
        reader.update(cx, |reader, cx| {
            assert!(reader.model.doc.start_add());
            cx.emit(ReaderEvent::AddFile(home()));
        });
    }
}

fn add_file(view: &mut LibraryWindow, _: &mut Window, cx: &mut Context<LibraryWindow>) {
    add_to_home(view, cx);
}

#[test]
fn a_reader_that_closes_during_the_add_gives_its_place_to_the_library() {
    for is_comic in [false, true] {
        let mut cx = TestAppContext::single();
        let fake = file_outside(is_comic);
        let (adds, positions) = (fake.on_add_books.clone(), fake.positions.clone());
        let order = fake.call_order.clone();
        let (view, vcx) = read_on(&mut cx, fake);
        let place = shown_place(&view, vcx);
        act_during(&adds, &view, vcx, back);
        update(&view, vcx, add_file);
        view.read_with(vcx, |v, _| assert!(v.reader.is_none() && v.comic.is_none()));
        assert_eq!(*positions.lock().unwrap(), [place], "comic: {is_comic}");
        let order = order.lock().unwrap();
        let at = |call| order.iter().position(|one| *one == call);
        assert!(at("add_books") < at("set_reading_position"), "{order:?}");
        drop(order);
        assert_eq!(message(&view, vcx), "Added to Home library.");
    }
}

#[test]
fn a_reader_that_closes_while_the_added_book_opens_gives_its_place_to_the_library() {
    let mut cx = TestAppContext::single();
    let fake = file_outside(false);
    let (opens, positions) = (fake.on_open_reader.clone(), fake.positions.clone());
    let (view, vcx) = read_on(&mut cx, fake);
    let place = shown_place(&view, vcx);
    act_during(&opens, &view, vcx, back);
    update(&view, vcx, add_file);
    view.read_with(vcx, |v, _| assert!(v.reader.is_none()));
    assert_eq!(*positions.lock().unwrap(), [place]);
}

#[test]
fn an_add_that_outlives_its_window_stores_the_place() {
    assert_the_end_of_an_add(false, false, false);
}

#[test]
fn an_add_of_a_closed_file_that_outlives_its_window_stores_the_place() {
    assert_the_end_of_an_add(false, true, false);
}

#[test]
fn an_add_of_a_comic_that_outlives_its_window_stores_the_place() {
    assert_the_end_of_an_add(true, false, false);
}

#[test]
fn an_add_of_a_closed_comic_that_outlives_its_window_stores_the_place() {
    assert_the_end_of_an_add(true, true, false);
}

#[test]
fn a_quit_does_not_run_the_add() {
    assert_the_end_of_an_add(false, false, true);
}

#[test]
fn a_quit_does_not_run_the_add_of_a_closed_file() {
    assert_the_end_of_an_add(false, true, true);
}

/// The process of a closed window goes on, and so does its add. A quit does not wait for the add.
fn assert_the_end_of_an_add(is_comic: bool, closes: bool, quit: bool) {
    let mut cx = TestAppContext::single();
    let fake = file_outside(is_comic);
    let (files, positions) = (fake.added.clone(), fake.positions.clone());
    let (view, vcx) = read_on(&mut cx, fake);
    let place = shown_place(&view, vcx);
    view.update(vcx, add_to_home);
    if closes {
        view.update(vcx, back);
    }
    assert!(files.lock().unwrap().is_empty(), "the add did not run yet");
    end(quit, view, vcx);
    let (adds, places) = if quit { (0, vec![]) } else { (1, vec![place]) };
    assert_eq!(files.lock().unwrap().len(), adds);
    assert_eq!(*positions.lock().unwrap(), places);
}

#[test]
fn an_add_that_gives_no_book_stores_no_place() {
    let failed = AddReport {
        failed: vec![(
            FRANKENSTEIN.into(),
            ryn_api::ApiError::other("The disk is full."),
        )],
        ..AddReport::default()
    };
    for report in [failed, AddReport::default()] {
        let mut cx = TestAppContext::single();
        let fake = file_outside(false);
        answer_add(&fake, report);
        let (adds, positions) = (fake.on_add_books.clone(), fake.positions.clone());
        let (view, vcx) = read_on(&mut cx, fake);
        act_during(&adds, &view, vcx, back);
        update(&view, vcx, add_file);
        assert_eq!(*positions.lock().unwrap(), []);
        let said = message(&view, vcx);
        assert!(said.starts_with("Could not add “Frankenstein”."), "{said}");
    }
}

#[test]
fn the_place_that_the_library_has_stays_after_an_add_whose_reader_closed() {
    let read = |fake: &mut Fake| {
        fake.details.lock().unwrap()[0].row.percent_read = Some(100.);
    };
    let placed = |fake: &mut Fake| {
        let (book, _) = fake.reader.as_mut().expect("the book");
        book.position = Some(ReadingPosition {
            chapter: book.chapters[0].clone(),
            offset: 3,
        });
    };
    let other_text = |fake: &mut Fake| {
        let (book, _) = fake.reader.as_mut().expect("the book");
        book.chapters = vec!["another.xhtml".into()];
    };
    let ways: [(&str, Prepare); 3] = [
        ("read to its end", read),
        ("a place in its first percent", placed),
        ("another text", other_text),
    ];
    for (what, prepare) in ways {
        let mut cx = TestAppContext::single();
        let mut fake = file_outside(false);
        prepare(&mut fake);
        let (adds, positions) = (fake.on_add_books.clone(), fake.positions.clone());
        let (view, vcx) = read_on(&mut cx, fake);
        act_during(&adds, &view, vcx, back);
        update(&view, vcx, add_file);
        assert_eq!(*positions.lock().unwrap(), [], "{what}");
    }
}

#[test]
fn two_files_whose_readers_close_during_their_adds_keep_their_places() {
    const BOOK: BookId = BookId(2);
    let mut cx = TestAppContext::single();
    let fake = file_outside(true);
    let mut dracula = detail(row(BOOK.0, "Dracula", &["Bram Stoker"]));
    dracula.row.percent_read = None;
    fake.details.lock().unwrap().push(dracula);
    let (adds, answer) = (fake.on_add_books.clone(), fake.add_answer.clone());
    let positions = fake.positions.clone();
    let (view, vcx) = read_on(&mut cx, fake);
    let comic_place = shown_place(&view, vcx);
    let first = answer.lock().unwrap().clone();
    let answers = answer.clone();
    let steps: Vec<Act> = vec![
        Box::new(|v, cx| open_path(v, DRACULA, cx)),
        Box::new(|_, cx| cx.notify()),
        Box::new(turn_page),
        Box::new(|_, cx| cx.notify()),
        Box::new(move |v, cx| {
            *answers.lock().unwrap() = Some(Ok(AddReport {
                added: vec![BOOK],
                ..AddReport::default()
            }));
            add_to_home(v, cx);
            let view = cx.entity();
            cx.defer(move |cx| view.update(cx, back));
        }),
        Box::new(move |_, _| *answer.lock().unwrap() = first),
    ];
    act_in_steps_during(&adds, &view, vcx, steps);
    update(&view, vcx, add_file);
    let stored = positions.lock().unwrap().clone();
    assert_eq!(stored.len(), 2, "{stored:?}");
    assert_eq!(
        (stored[0].chapter.as_str(), stored[0].offset > 0),
        ("c.xhtml", true)
    );
    assert_eq!(stored[1], comic_place);
}

#[test]
fn a_file_that_opens_again_during_its_add_shows_and_keeps_its_place() {
    assert_the_file_keeps_its_place(false, false);
}

#[test]
fn a_file_that_opens_and_closes_again_during_its_add_keeps_its_place() {
    assert_the_file_keeps_its_place(false, true);
}

#[test]
fn a_comic_that_opens_again_during_its_add_shows_and_keeps_its_place() {
    assert_the_file_keeps_its_place(true, false);
}

#[test]
fn a_comic_that_opens_and_closes_again_during_its_add_keeps_its_place() {
    assert_the_file_keeps_its_place(true, true);
}

fn assert_the_file_keeps_its_place(is_comic: bool, closes_again: bool) {
    let mut cx = TestAppContext::single();
    let mut fake = file_outside(is_comic);
    fake.keeps_places = true;
    let (adds, positions) = (fake.on_add_books.clone(), fake.positions.clone());
    let (view, vcx) = read_on(&mut cx, fake);
    let place = shown_place(&view, vcx);
    let mut steps: Vec<Act> = vec![
        Box::new(back),
        Box::new(|v, cx| open_path(v, FRANKENSTEIN, cx)),
    ];
    if closes_again {
        steps.push(Box::new(back));
    }
    act_in_steps_during(&adds, &view, vcx, steps);
    update(&view, vcx, add_file);
    if !closes_again {
        assert_eq!(shown_place(&view, vcx), place);
    }
    let stored = positions.lock().unwrap();
    assert_eq!(stored.last(), Some(&place));
    assert!(stored.iter().all(|one| *one == place), "{stored:?}");
}

#[test]
fn a_file_that_opens_again_during_the_store_of_its_place_stays_at_its_newer_page() {
    for is_comic in [false, true] {
        let mut cx = TestAppContext::single();
        let mut fake = file_outside(is_comic);
        fake.keeps_places = true;
        let (stores, positions) = (fake.on_store_place.clone(), fake.positions.clone());
        let (view, vcx) = read_on(&mut cx, fake);
        let first = shown_place(&view, vcx);
        let steps: Vec<Act> = vec![
            Box::new(|v, cx| open_path(v, FRANKENSTEIN, cx)),
            Box::new(|_, cx| cx.notify()),
            Box::new(turn_page),
        ];
        act_in_steps_during(&stores, &view, vcx, steps);
        view.update(vcx, add_to_home);
        view.update(vcx, back);
        vcx.run_until_parked();
        let last = shown_place(&view, vcx);
        assert!(last.offset > first.offset, "{last:?} is after {first:?}");
        view.read_with(vcx, |v, cx| match (&v.reader, &v.comic) {
            (Some(reader), _) => assert!(reader.read(cx).model.shows_book(&home(), BookId(1))),
            (_, comic) => {
                let comic = comic.as_ref().expect("the comic is open");
                assert!(comic.read(cx).state.source == Source::Library(home()));
            }
        });
        update(&view, vcx, |v, _, cx| back(v, cx));
        let stored = positions.lock().unwrap();
        assert_eq!(stored.first(), Some(&first), "comic: {is_comic}");
        assert_eq!(stored.last(), Some(&last), "comic: {is_comic}");
    }
}

#[test]
fn a_place_that_the_library_does_not_take_after_the_add_says_so() {
    for is_added in [false, true] {
        let mut cx = TestAppContext::single();
        let fake = file_outside(false);
        *fake.places_fail.lock().unwrap() = true;
        let closes_during = if is_added {
            fake.on_open_reader.clone()
        } else {
            fake.on_add_books.clone()
        };
        let (view, vcx) = read_on(&mut cx, fake);
        act_during(&closes_during, &view, vcx, back);
        update(&view, vcx, add_file);
        let said = message(&view, vcx);
        let away = "Your place was not saved. The drive is away.";
        assert_eq!(said, away, "is added: {is_added}");
    }
}

#[test]
fn a_file_at_its_end_that_closes_during_its_add_stays_read() {
    assert_the_file_stays_read(ReadingView::Pages, false, false);
}

#[test]
fn a_file_at_its_end_that_opens_and_closes_again_during_its_add_stays_read() {
    assert_the_file_stays_read(ReadingView::Pages, true, true);
}

#[test]
fn a_scrolled_file_at_its_end_that_opens_again_during_its_add_stays_read() {
    assert_the_file_stays_read(ReadingView::Scroll, true, false);
}

fn assert_the_file_stays_read(view_of: ReadingView, opens: bool, closes: bool) {
    let mut cx = TestAppContext::single();
    let mut fake = file_outside(false);
    fake.reader_settings.view = view_of;
    fake.keeps_places = true;
    let (adds, positions) = (fake.on_add_books.clone(), fake.positions.clone());
    let (view, vcx) = read_on(&mut cx, fake);
    let percent = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, cx| {
            let reader = v.reader.as_ref().expect("the reader is open");
            reader.read(cx).model.percent()
        })
    };
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, 3000, cx));
    for _ in 0..40 {
        if percent(vcx) == 100 {
            break;
        }
        update(&view, vcx, |v, _, cx| turn_page(v, cx));
    }
    assert_eq!(percent(vcx), 100, "the user read the file to its end");
    let mut steps: Vec<Act> = vec![Box::new(back)];
    if opens {
        steps.push(Box::new(|v, cx| open_path(v, FRANKENSTEIN, cx)));
        steps.push(Box::new(|_, cx| cx.notify()));
    }
    if closes {
        steps.push(Box::new(back));
    }
    act_in_steps_during(&adds, &view, vcx, steps);
    update(&view, vcx, add_file);
    update(&view, vcx, |_, _, cx| cx.notify());
    let is_open = view.read_with(vcx, |v, _| v.reader.is_some());
    assert_eq!(is_open, opens && !closes);
    if is_open {
        update(&view, vcx, |v, _, cx| back(v, cx));
    }
    let stored = positions.lock().unwrap();
    assert!(!stored.is_empty(), "{stored:?}");
    let end = PARAGRAPHS as u32 * (PROSE.chars().count() as u32 + 1);
    assert!(stored.iter().all(|place| place.offset == end), "{stored:?}");
}

#[test]
fn a_place_that_another_reader_stores_before_the_added_book_opens_shows_and_stays() {
    assert_the_other_place_stays(false, 0);
}

#[test]
fn a_place_that_another_reader_stores_while_the_added_book_opens_shows_and_stays() {
    assert_the_other_place_stays(false, 2);
}

#[test]
fn a_place_that_another_reader_stores_while_the_added_comic_opens_shows_and_stays() {
    assert_the_other_place_stays(true, 1);
}

fn assert_the_other_place_stays(is_comic: bool, read: usize) {
    let mut cx = TestAppContext::single();
    let mut fake = file_outside(is_comic);
    fake.keeps_places = true;
    let other = match (&fake.comic, &fake.reader) {
        (Some(comic), _) => comic.position_of(4),
        (_, Some((book, _))) => ReadingPosition {
            chapter: book.chapters[0].clone(),
            offset: 3000,
        },
        _ => panic!("no book"),
    };
    let (next, positions) = (fake.other_place.clone(), fake.positions.clone());
    let (view, vcx) = read_on(&mut cx, fake);
    let of_file = shown_place(&view, vcx);
    *next.lock().unwrap() = Some((read, other.clone()));
    update(&view, vcx, add_file);
    update(&view, vcx, |_, _, cx| cx.notify());
    let shown = shown_place(&view, vcx).offset;
    assert!(shown > of_file.offset && shown <= other.offset, "{shown}");
    let at_once = positions.lock().unwrap().clone();
    assert_eq!(at_once, std::slice::from_ref(&other));
    update(&view, vcx, |v, _, cx| turn_page(v, cx));
    update(&view, vcx, |v, _, cx| back(v, cx));
    let last = positions.lock().unwrap().last().cloned().unwrap();
    assert!(last.offset > other.offset, "{last:?}");
}
