use crate::common;

use std::sync::atomic::Ordering;
use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::library3d::{Library3dEvent, Library3dView, ReturnPhase};
use ryn_ui::reader::print::PRINT_HEIGHT;
use ryn_view::library3d::state::Card;
use ryn_view::state::Screen;

fn book_3d(id: u64, title: &str, author: &str, genre: Genre) -> Library3dBook {
    Library3dBook {
        language: None,
        spine_ratio: None,
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        surname: author.rsplit(' ').next().unwrap().into(),
        series: None,
        year: Some(1989),
        pages: Some(333),
        genre,
        genre_chosen: false,
        has_cover: false,
        cover_color: None,
        readable: true,
        status: Some(ReadingStatus::ToRead),
        percent_read: None,
    }
}

pub fn fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(
        1,
        "A Winter in Ostrava Road",
        &["Ingrid Greer"],
    ))]);
    fake.facets.total = 22;
    fake.books_3d = (1..=22)
        .map(|i| {
            book_3d(
                i,
                if i == 1 {
                    "A Winter in Ostrava Road"
                } else {
                    "Gardens of the North"
                },
                if i == 1 { "Ingrid Greer" } else { "Ann Lee" },
                if i % 2 == 0 {
                    Genre::LiteraryFiction
                } else {
                    Genre::Fantasy
                },
            )
        })
        .collect();
    fake
}

/// Longer than a frame of the app, so that a test draws few frames.
const FRAME: Duration = Duration::from_millis(50);

fn play(vcx: &mut VisualTestContext, seconds: f64) {
    for _ in 0..(seconds / FRAME.as_secs_f64()).round() as usize {
        vcx.executor().advance_clock(FRAME);
        settle(vcx);
    }
}

fn play_until(
    vcx: &mut VisualTestContext,
    what: &str,
    done: impl Fn(&mut VisualTestContext) -> bool,
) {
    for _ in 0..400 {
        if done(vcx) {
            return;
        }
        play(vcx, FRAME.as_secs_f64());
    }
    panic!("after 20 s: {what}");
}

/// The clock stands still: the layout of the reader takes a number of frames that follows the speed
/// of the computer.
fn draw_until(
    vcx: &mut VisualTestContext,
    what: &str,
    done: impl Fn(&mut VisualTestContext) -> bool,
) {
    for _ in 0..5000 {
        if done(vcx) {
            return;
        }
        settle(vcx);
    }
    panic!("after 5000 frames: {what}");
}

fn view_3d(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Entity<Library3dView> {
    view.read_with(vcx, |v, _| v.library3d.clone())
        .expect("the 3D library is open")
}

fn enter(
    fake: Fake,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &'static mut VisualTestContext,
) {
    enter_in(Box::leak(Box::new(TestAppContext::single())), fake)
}

pub fn enter_in(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &mut VisualTestContext,
) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    let l3d = view_3d(&view, vcx);
    (view, l3d, vcx)
}

#[test]
fn the_entry_is_off_without_books() {
    let mut cx = TestAppContext::single();
    let mut fake = fake();
    fake.facets.total = 0;
    let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 800.);
    let button = find_node(vcx, Role::Button, "Enter the 3D library").expect("the button");
    assert!(button.is_disabled());
    assert_eq!(button.description(), Some("Add books to fill your library"));
    let closed = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| {
            v.state.screen == Screen::Library && v.library3d.is_none()
        })
    };
    click_on(vcx, "enter-library-3d");
    assert!(closed(vcx), "the button");
    update(&view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    assert!(closed(vcx), "the shortcut and the menu");
}

#[test]
fn the_3d_library_fills_the_window_with_its_top_bar_beside_the_window_controls() {
    let (view, l3d, vcx) = enter(fake());
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library3d
    );
    let bar = bounds(vcx, "library3d-bar");
    let left = if cfg!(target_os = "linux") { 20. } else { 92. };
    assert_eq!((f(bar.origin.x), f(bar.origin.y)), (left, 9.));
    assert_eq!(f(bar.size.height), 34.);
    assert!(vcx.debug_bounds("library3d-window").is_none());
    assert!(vcx.debug_bounds("window-close").is_none());
    assert_eq!(f(bar.origin.y) + f(bar.size.height) / 2., 26.);
    let scene = bounds(vcx, "library3d-scene");
    assert_eq!((f(scene.size.width), f(scene.size.height)), (1280., 800.));
    l3d.read_with(vcx, |l, _| {
        assert_eq!(l.screen.tier, Some(ryn_library3d::Tier::Nook));
        assert_eq!(l.screen.count, 22);
        assert_eq!(l.card(), Some(&Card::Controls));
    });
    let card = bounds(vcx, "library3d-controls");
    assert_eq!(f(card.size.width), 400.);
    assert!((f(card.center().x) - 640.).abs() < 1.);
}

#[test]
fn got_it_closes_the_controls_for_good_and_question_mark_shows_them_again() {
    let fake = fake();
    let stored = fake.settings_3d.clone();
    let (_view, l3d, vcx) = enter(fake);
    l3d.update(vcx, |l, cx| l.close_card(cx));
    settle(vcx);
    assert!(l3d.read_with(vcx, |l, _| l.card().is_none()));
    assert!(stored.lock().unwrap().controls_shown);
    let state = stored.lock().unwrap().library(&LibraryId("home".into()));
    assert_eq!(state.shown.as_deref(), Some("nook"));
    l3d.update(vcx, |l, cx| l.show_controls(cx));
    settle(vcx);
    assert_eq!(
        l3d.read_with(vcx, |l, _| l.card().cloned()),
        Some(Card::Controls)
    );
}

#[test]
fn a_book_taken_out_shows_its_panel_at_the_right() {
    let fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    let (_view, l3d, vcx) = enter(fake);
    let slot = l3d.read_with(vcx, |l, _| {
        l.library.as_ref().unwrap().slot_of(BookId(1)).unwrap()
    });
    l3d.update(vcx, |l, cx| l.take_out(slot, cx));
    settle(vcx);
    let panel = bounds(vcx, "library3d-panel");
    assert_eq!(f(panel.size.width), 340.);
    assert_eq!(f(panel.right()), 1280. - 24.);
    let p = l3d.read_with(vcx, |l, _| l.panel()).unwrap();
    assert_eq!(p.title, "A Winter in Ostrava Road");
    assert_eq!(p.kicker, "Speculative › Fantasy");
    assert_eq!(p.primary, ryn_view::state::PrimaryAction::Read);
    l3d.update(vcx, |l, cx| l.put_back(cx));
    settle(vcx);
    assert!(l3d.read_with(vcx, |l, _| l.panel().is_none()));
}

#[test]
fn back_on_a_book_that_the_3d_library_opened_says_back_to_the_3d_library() {
    let fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    let (view, _l3d, vcx) = enter(fake);
    vcx.update(|window, _| window.set_a11y_forced(true));
    let back = |vcx: &mut VisualTestContext| -> Vec<String> {
        let mut names = names_of_role(vcx, Role::Button);
        names.retain(|n| n.starts_with("Back"));
        names
    };
    update(&view, vcx, |v, _, cx| {
        v.state.open_book_from_3d(BookId(1));
        cx.notify();
    });
    assert_eq!(back(vcx), ["Back to the 3D library"]);
}

#[test]
fn details_opens_the_page_of_the_book_and_back_puts_the_book_on_its_shelf() {
    let (view, l3d, vcx) = enter_with_controls_known(fake());
    let slot = slot_of(&l3d, vcx, 1);
    l3d.update(vcx, |l, cx| l.take_out(slot, cx));
    settle(vcx);
    click_on(vcx, "library3d-details");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Book);
        assert_eq!(v.state.book.selected, Some(BookId(1)));
    });
    update(&view, vcx, |v, _, cx| v.back_to_library(cx));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library3d
    );
    assert_eq!(view_3d(&view, vcx), l3d);
    assert!(l3d.read_with(vcx, |l, _| l.panel().is_none() && !l.book_out()));
}

#[test]
fn the_next_visit_starts_where_the_last_visit_ended() {
    let (view, l3d, vcx) = enter_with_controls_known(fake());
    let entrance = l3d.read_with(vcx, |l, _| l.pose()).unwrap();
    l3d.update(vcx, |l, cx| l.walk_to_book(21, cx));
    play_until(vcx, "the camera does not arrive", |vcx| {
        !l3d.read_with(vcx, |l, _| l.is_moving())
    });
    let left = l3d.read_with(vcx, |l, _| l.pose()).unwrap();
    assert!(left.eye.distance(entrance.eye) > 0.5);
    l3d.update(vcx, |l, cx| l.leave(cx));
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    assert!(view.read_with(vcx, |v, _| v.library3d.is_none()));
    assert!(vcx.update(|w, cx| w.is_action_available(&ryn_ui::EnterLibrary3d, cx)));
    update(&view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    let again = view_3d(&view, vcx).read_with(vcx, |l, _| l.pose()).unwrap();
    assert!(again.eye.distance(left.eye) < 1e-6, "{again:?} {left:?}");
    assert!((again.yaw - left.yaw).abs() < 1e-6, "{again:?} {left:?}");
}

#[test]
fn the_search_lists_the_matches_under_the_top_bar() {
    let fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    let (_view, l3d, vcx) = enter(fake);
    vcx.update(|w, cx| l3d.update(cx, |l, cx| l.open_search(w, cx)));
    l3d.update(vcx, |l, cx| l.search("ostr", cx));
    settle(vcx);
    let panel = bounds(vcx, "library3d-search-panel");
    assert_eq!(f(panel.size.width), 560.);
    assert_eq!(f(panel.origin.y), 64.);
    assert!((f(panel.center().x) - 640.).abs() < 1.);
    let rows = l3d.read_with(vcx, |l, _| l.search_rows());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "A Winter in Ostrava Road");
    let first = bounds(vcx, "library3d-match-0");
    assert!(first.top() > panel.top());
}

#[test]
fn put_back_locks_the_pointer_again_if_it_was_locked_before_the_take_out() {
    let fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    let (_view, l3d, vcx) = enter(fake);
    let slot = l3d.read_with(vcx, |l, _| {
        l.library.as_ref().unwrap().slot_of(BookId(1)).unwrap()
    });
    let locked = |vcx: &mut VisualTestContext| l3d.read_with(vcx, |l, _| l.pointer_locked());
    let take = |vcx: &mut VisualTestContext| {
        l3d.update(vcx, |l, cx| l.take_out(slot, cx));
        settle(vcx);
        assert!(l3d.read_with(vcx, |l, _| l.panel().is_some()));
    };
    vcx.update(|w, _| w.activate_window());
    settle(vcx);
    assert!(vcx.update(|w, _| w.is_window_active()));
    l3d.update(vcx, |l, cx| l.lock_pointer(cx));
    settle(vcx);
    assert!(locked(vcx));
    take(vcx);
    assert!(!locked(vcx), "the panel needs the pointer");
    l3d.update(vcx, |l, cx| l.put_back(cx));
    settle(vcx);
    assert!(locked(vcx), "after Put back");
    take(vcx);
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert!(l3d.read_with(vcx, |l, _| l.panel().is_none()));
    assert!(locked(vcx), "after Esc");
    take(vcx);
    vcx.simulate_keystrokes("w");
    settle(vcx);
    assert!(l3d.read_with(vcx, |l, _| l.panel().is_none()));
    assert!(locked(vcx), "after W");
    take(vcx);
    vcx.simulate_click(
        gpui::point(gpui::px(400.), gpui::px(400.)),
        gpui::Modifiers::none(),
    );
    settle(vcx);
    assert!(l3d.read_with(vcx, |l, _| l.panel().is_none()));
    assert!(locked(vcx), "after a click on the scene");
    take(vcx);
    vcx.update(|w, cx| l3d.update(cx, |l, cx| l.open_search(w, cx)));
    settle(vcx);
    assert!(!locked(vcx), "the search needs the pointer");
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert!(!locked(vcx));
    take(vcx);
    l3d.update(vcx, |l, cx| l.put_back(cx));
    settle(vcx);
    assert!(!locked(vcx), "free before the take-out");
    l3d.update(vcx, |l, cx| l.lock_pointer(cx));
    take(vcx);
    vcx.deactivate_window();
    settle(vcx);
    l3d.update(vcx, |l, cx| l.put_back(cx));
    settle(vcx);
    assert!(!locked(vcx), "not the key window");
}

#[test]
fn c_crouches_v_rises_on_tiptoe_and_a_movement_key_stands() {
    use ryn_library3d::movement::EYE;
    use ryn_library3d::movement::player::{CROUCH_EYE, TIPTOE_EYE};
    let fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    let (_view, l3d, vcx) = enter(fake);
    let feet = l3d.read_with(vcx, |l, _| l.pose().unwrap().eye.y) - EYE;
    let eye =
        |vcx: &mut VisualTestContext| l3d.read_with(vcx, |l, _| l.pose().unwrap().eye.y) - feet;
    vcx.simulate_keystrokes("c");
    play(vcx, 1.2);
    assert!((eye(vcx) - CROUCH_EYE).abs() < 0.01, "{}", eye(vcx));
    vcx.simulate_keystrokes("v");
    play(vcx, 1.2);
    assert!((eye(vcx) - TIPTOE_EYE).abs() < 0.01, "{}", eye(vcx));
    vcx.simulate_keystrokes("s");
    play(vcx, 1.2);
    assert!((eye(vcx) - EYE).abs() < 0.01, "{}", eye(vcx));
    l3d.update(vcx, |l, cx| l.take_out(0, cx));
    settle(vcx);
    vcx.simulate_keystrokes("c");
    play(vcx, 0.5);
    l3d.update(vcx, |l, cx| l.put_back(cx));
    play(vcx, 0.5);
    assert!((eye(vcx) - EYE).abs() < 0.01, "{}", eye(vcx));
}

#[test]
fn c_at_rest_asks_for_frames_until_the_eye_is_down() {
    use ryn_library3d::movement::EYE;
    use ryn_library3d::movement::player::CROUCH_EYE;
    let fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    let (_view, l3d, vcx) = enter(fake);
    let changes = |vcx: &mut VisualTestContext| l3d.read_with(vcx, |l, _| l.motion().stance);
    let eye = |vcx: &mut VisualTestContext| l3d.read_with(vcx, |l, _| l.pose().unwrap().eye.y);
    let floor = eye(vcx) - EYE;
    assert!(!changes(vcx));
    vcx.simulate_keystrokes("c");
    assert!(changes(vcx), "no frame follows the press");
    play_until(vcx, "the frames never end", |vcx| !changes(vcx));
    let height = eye(vcx) - floor;
    assert!((height - CROUCH_EYE).abs() < 0.001, "{height}");
}

fn with_book_out(
    readable: bool,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &'static mut VisualTestContext,
) {
    let mut fake = fake();
    fake.books_3d[0].readable = readable;
    book_out(fake, None)
}

fn book_out(
    fake: Fake,
    share: Option<f32>,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &'static mut VisualTestContext,
) {
    book_out_in(Box::leak(Box::new(TestAppContext::single())), fake, share)
}

/// The print of the pages is small: at its full size, a debug build paints it in 270 ms.
pub fn text_of_the_book(share: Option<f32>) -> (ReaderBook, RenderChapter) {
    book_of(chapter(PROSE, 40, vec![]), share)
}

fn book_of(chapter: RenderChapter, share: Option<f32>) -> (ReaderBook, RenderChapter) {
    PRINT_HEIGHT.store(96, Ordering::Relaxed);
    let mut book = reader_book("A Winter in Ostrava Road", &chapter, 3);
    book.position = share.map(|s| ReadingPosition {
        chapter: chapter.path.clone(),
        offset: (chapter.length as f32 * s) as u32,
    });
    (book, chapter)
}

fn book_out_in(
    cx: &mut TestAppContext,
    mut fake: Fake,
    share: Option<f32>,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &mut VisualTestContext,
) {
    fake.settings_3d.lock().unwrap().controls_shown = true;
    if fake.comic.is_none() && fake.reader.is_none() {
        fake.reader = Some(text_of_the_book(share));
    }
    let (view, l3d, vcx) = enter_in(cx, fake);
    let slot = l3d.read_with(vcx, |l, _| {
        l.library.as_ref().unwrap().slot_of(BookId(1)).unwrap()
    });
    l3d.update(vcx, |l, cx| l.take_out(slot, cx));
    settle(vcx);
    (view, l3d, vcx)
}

#[test]
fn read_carries_the_book_to_the_table_then_the_reader_opens_and_back_returns_to_the_shelf() {
    use ryn_ui::library3d::ReadPhase as Phase;
    let (view, l3d, vcx) = with_book_out(true);
    let stood = l3d.read_with(vcx, |l, _| l.place()).unwrap();
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    l3d.read_with(vcx, |l, _| {
        assert!(l.panel().is_none());
        assert!(
            matches!(l.read_phase(), Some(Phase::Walk | Phase::Lay)),
            "{:?}",
            l.read_phase()
        );
    });
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_some()),
        "the reader is open"
    );
    assert_eq!(l3d.read_with(vcx, |l, _| l.read_phase()), Some(Phase::Done));
    let place = l3d.read_with(vcx, |l, _| l.place()).unwrap();
    assert!(place.1.eye.distance(stood.1.eye) < 1e-9);
    let reader = view.read_with(vcx, |v, _| v.reader.clone().unwrap());
    reader.update(vcx, |r, cx| r.close_book(cx));
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library3d
    );
    l3d.read_with(vcx, |l, _| {
        assert_eq!(l.read_phase(), None);
        assert_eq!(l.return_phase(), Some(ReturnPhase::Unwash));
        assert!(l.panel().is_none());
        let back = l.place().unwrap();
        assert!(
            back.1.eye.distance(stood.1.eye) < 1e-9,
            "{back:?} {stood:?}"
        );
    });
    vcx.simulate_keystrokes("enter");
    settle(vcx);
    l3d.read_with(vcx, |l, _| {
        assert_eq!(l.return_phase(), None);
        assert!(!l.book_out() && l.panel().is_none());
        let back = l.place().unwrap();
        assert!(
            back.1.eye.distance(stood.1.eye) < 1e-9,
            "{back:?} {stood:?}"
        );
        assert!((back.1.yaw - stood.1.yaw).abs() < 1e-9);
    });
}

fn back_from_the_reader(
    view: &Entity<LibraryWindow>,
    l3d: &Entity<Library3dView>,
    vcx: &mut VisualTestContext,
) {
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    let reader = view.read_with(vcx, |v, _| v.reader.clone().unwrap());
    reader.update(vcx, |r, cx| r.close_book(cx));
    settle(vcx);
    assert!(l3d.read_with(vcx, |l, _| l.return_phase().is_some()));
}

#[test]
fn back_from_the_reader_walks_back_and_locks_the_pointer_again() {
    let mut fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    fake.reader = Some(text_of_the_book(None));
    let (view, l3d, vcx) = enter(fake);
    vcx.update(|w, _| w.activate_window());
    settle(vcx);
    l3d.update(vcx, |l, cx| l.lock_pointer(cx));
    settle(vcx);
    let slot = l3d.read_with(vcx, |l, _| {
        l.library.as_ref().unwrap().slot_of(BookId(1)).unwrap()
    });
    l3d.update(vcx, |l, cx| l.take_out(slot, cx));
    settle(vcx);
    let stood = l3d.read_with(vcx, |l, _| l.place()).unwrap();
    back_from_the_reader(&view, &l3d, vcx);
    assert!(!l3d.read_with(vcx, |l, _| l.pointer_locked()));
    let mut phases = Vec::new();
    for _ in 0..160 {
        play(vcx, FRAME.as_secs_f64());
        let phase = l3d.read_with(vcx, |l, _| l.return_phase());
        if phases.last() != Some(&phase) {
            phases.push(phase);
        }
        if phase.is_none() {
            break;
        }
    }
    assert_eq!(
        phases,
        [
            Some(ReturnPhase::Unwash),
            Some(ReturnPhase::Close),
            Some(ReturnPhase::Stand),
            Some(ReturnPhase::Walk),
            None
        ]
    );
    l3d.read_with(vcx, |l, _| {
        assert!(!l.book_out());
        let pose = l.pose().unwrap();
        assert!(pose.eye.distance(stood.1.eye) < 1e-6, "{pose:?} {stood:?}");
        assert!(l.pointer_locked(), "the pointer locks again");
    });
}

#[test]
fn a_movement_key_stops_the_way_back_and_the_book_goes_back() {
    let (view, l3d, vcx) = with_book_out(true);
    back_from_the_reader(&view, &l3d, vcx);
    l3d.update(vcx, |l, cx| l.cancel_return(cx));
    settle(vcx);
    l3d.read_with(vcx, |l, _| {
        assert_eq!(l.return_phase(), None);
        assert!(l.book_out(), "the book is on its way back");
        assert!(l.panel().is_none());
    });
}

#[test]
fn a_click_ends_the_way_back() {
    let (view, l3d, vcx) = with_book_out(true);
    let stood = l3d.read_with(vcx, |l, _| l.place()).unwrap();
    back_from_the_reader(&view, &l3d, vcx);
    vcx.simulate_click(
        gpui::point(gpui::px(400.), gpui::px(400.)),
        gpui::Modifiers::none(),
    );
    settle(vcx);
    l3d.read_with(vcx, |l, _| {
        assert_eq!(l.return_phase(), None);
        assert!(!l.book_out());
        assert!(l.pose().unwrap().eye.distance(stood.1.eye) < 1e-6);
    });
}

#[test]
fn a_movement_key_stops_the_read_and_the_book_goes_back() {
    let (view, l3d, vcx) = with_book_out(true);
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    l3d.update(vcx, |l, cx| l.cancel_read(cx));
    settle(vcx);
    l3d.read_with(vcx, |l, _| {
        assert_eq!(l.read_phase(), None);
        assert!(l.book_out(), "the book is on its way back");
        assert!(l.panel().is_none());
    });
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
}

#[test]
fn open_for_a_book_without_an_epub_takes_the_same_way_and_comes_back() {
    let (view, l3d, vcx) = with_book_out(false);
    let stood = l3d.read_with(vcx, |l, _| l.place()).unwrap();
    assert_eq!(
        l3d.read_with(vcx, |l, _| l.panel()).unwrap().primary,
        ryn_view::state::PrimaryAction::Open
    );
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    assert!(l3d.read_with(vcx, |l, _| l.read_phase().is_some()));
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    l3d.read_with(vcx, |l, _| {
        assert_eq!(l.read_phase(), None);
        assert!(!l.book_out());
        assert!(l.place().unwrap().1.eye.distance(stood.1.eye) < 1e-9);
    });
}

#[test]
fn a_movement_key_stops_a_glide_where_the_glide_is() {
    let fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    let (_view, l3d, vcx) = enter(fake);
    let start = l3d.read_with(vcx, |l, _| l.pose().unwrap());
    let last = l3d.read_with(vcx, |l, _| l.library.as_ref().unwrap().len() - 1);
    l3d.update(vcx, |l, cx| l.glide_to(last, false, cx));
    play(vcx, 0.6);
    let during = l3d.read_with(vcx, |l, _| l.pose().unwrap());
    assert!(
        during.eye.distance(start.eye) > 0.05,
        "the glide has not moved"
    );
    vcx.simulate_keystrokes("w");
    let after = l3d.read_with(vcx, |l, _| l.pose().unwrap());
    assert!(
        after.eye.distance(start.eye) > 0.05,
        "back at the start: {:?} {:?}",
        after.eye,
        start.eye
    );
}

#[test]
fn read_prepares_the_reader_and_the_open_book_shows_its_first_spread() {
    ryn_test_rules::own_process!();
    let fake = fake();
    let (opens, closes) = (fake.opens.clone(), fake.closes.clone());
    let full_size = PRINT_HEIGHT.load(Ordering::Relaxed);
    let (view, l3d, vcx) = book_out(fake, None);
    PRINT_HEIGHT.store(full_size, Ordering::Relaxed);
    l3d.update(vcx, |l, cx| l.read(cx));
    draw_until(vcx, "no pages of the reader", |vcx| {
        l3d.read_with(vcx, |l, _| l.read_pages().is_some())
    });
    let pages = l3d.read_with(vcx, |l, _| l.read_pages().unwrap());
    assert_eq!(pages.book, BookId(1));
    assert_eq!((pages.chapter, pages.page), (0, 0));
    assert!(pages.left);
    assert!(pages.share > 0.0 && pages.share < 0.3, "{}", pages.share);
    assert!(pages.width > 2 * 600 && pages.height > 1000, "{pages:?}");
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_none()),
        "the reader shows at the end"
    );
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_some()),
        "the reader is open"
    );
    assert_eq!(*opens.lock().unwrap(), 1, "the book opened once");
    assert_eq!(*closes.lock().unwrap(), 0);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    assert_eq!((spread.chapter, spread.page), (pages.chapter, pages.page));
}

#[test]
fn continue_reading_shows_the_spread_of_the_place_on_the_open_book() {
    let (view, l3d, vcx) = book_out(fake(), Some(0.5));
    l3d.update(vcx, |l, cx| l.read(cx));
    draw_until(vcx, "no pages of the reader", |vcx| {
        l3d.read_with(vcx, |l, _| l.read_pages().is_some())
    });
    let pages = l3d.read_with(vcx, |l, _| l.read_pages().unwrap());
    assert!(pages.page >= 2 && pages.page % 2 == 0, "{pages:?}");
    assert!(pages.share > 0.35 && pages.share < 0.65, "{}", pages.share);
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    assert_eq!((spread.chapter, spread.page), (pages.chapter, pages.page));
}

/// The scheduler gives the calls of the background a random order, so a list that the app asks for
/// too early comes before the store in about 2 of 3 rounds. In 10 seeds, the first such round was
/// the fourth or an earlier one.
const ROUNDS: usize = 6;

/// The turn of the page changes the place, so the chapter has more than one spread. Its pages have
/// few words: each round paints the pages for the 3D library.
fn with_few_words() -> Fake {
    let mut fake = fake();
    fake.reader = Some(book_of(chapter("Gulls.", 60, vec![]), None));
    fake
}

fn turn_and_close(cx: &mut TestAppContext, fake: Fake, lists_fail: bool) {
    let (order, fails) = (fake.call_order.clone(), fake.lists_fail.clone());
    let (view, l3d, vcx) = book_out_in(cx, fake, None);
    let slot = slot_of(&l3d, vcx, 1);
    for round in 0..ROUNDS {
        *fails.lock().unwrap() = false;
        l3d.update(vcx, |l, cx| {
            l.skip_return(cx);
            l.take_out(slot, cx);
            l.read(cx);
            l.skip_read(cx);
        });
        settle(vcx);
        order.lock().unwrap().clear();
        *fails.lock().unwrap() = lists_fail;
        let (reader, comic) = view.read_with(vcx, |v, _| (v.reader.clone(), v.comic.clone()));
        if let Some(comic) = comic {
            comic.update(vcx, |c, cx| {
                c.next_page(cx);
                c.close(cx);
            });
        } else {
            reader.expect("the reader is open").update(vcx, |r, cx| {
                r.next_page(cx);
                r.close_book(cx);
            });
        }
        settle(vcx);
        let calls = order.lock().unwrap().clone();
        let last = |name| calls.iter().rposition(|call| *call == name);
        let stored = last("set_reading_position").expect("the close stores the place");
        assert!(
            last("library_3d_books") > Some(stored),
            "round {round}, the list fails: {lists_fail}, {calls:?}"
        );
    }
}

#[gpui::test]
fn back_from_the_reader_reads_the_markers_that_the_close_stored(cx: &mut TestAppContext) {
    turn_and_close(cx, with_few_words(), false);
}

#[gpui::test]
fn back_from_the_reader_reads_the_markers_if_the_list_of_the_library_fails(
    cx: &mut TestAppContext,
) {
    turn_and_close(cx, with_few_words(), true);
}

#[gpui::test]
fn back_from_a_comic_reads_the_markers_that_the_close_stored(cx: &mut TestAppContext) {
    let mut fake = fake();
    fake.details.lock().unwrap()[0].row.formats = vec![Format::Cbz];
    let mut comic = one_page_comic();
    comic.pages = vec![comic.pages[0].clone(); 6];
    fake.comic = Some(comic);
    turn_and_close(cx, fake, false);
}

#[test]
fn back_from_the_reader_paints_the_spread_where_the_user_stopped() {
    let (view, l3d, vcx) = book_out(fake(), None);
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    let reader = view.read_with(vcx, |v, _| v.reader.clone().unwrap());
    reader.update(vcx, |r, cx| r.go_to(0, 6000, cx));
    settle(vcx);
    let stopped = reader.read_with(vcx, |r, _| r.model.place.spread);
    assert!(stopped.page >= 2, "{stopped:?}");
    reader.update(vcx, |r, cx| r.close_book(cx));
    settle(vcx);
    draw_until(vcx, "no pages of the way back", |vcx| {
        l3d.read_with(vcx, |l, _| l.back_pages().is_some())
    });
    let back = l3d.read_with(vcx, |l, _| l.back_pages().unwrap());
    assert_eq!((back.chapter, back.page), (stopped.chapter, stopped.page));
    assert!(back.share > 0.0);
    l3d.read_with(vcx, |l, _| {
        assert!(l.return_phase().is_some());
        assert_eq!(l.return_share(), Some(back.share));
    });
}

#[test]
fn the_way_back_waits_a_short_moment_for_the_pages_where_the_user_stopped() {
    let (view, l3d, vcx) = with_book_out(true);
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    let reader = view.read_with(vcx, |v, _| v.reader.clone().unwrap());
    reader.update(vcx, |r, cx| r.close_book(cx));
    let waits = |vcx: &mut VisualTestContext| l3d.read_with(vcx, |l, _| l.return_waits());
    // Without a renderer, the pages never show: the wait is as long as it can be.
    play(vcx, 0.15);
    assert!(waits(vcx));
    play(vcx, 0.2);
    assert!(!waits(vcx));
    let phase = l3d.read_with(vcx, |l, _| l.return_phase());
    assert_eq!(phase, Some(ReturnPhase::Unwash), "the way back goes on");
}

#[test]
fn a_stopped_read_closes_the_prepared_reader() {
    let fake = fake();
    let closes = fake.closes.clone();
    let (view, l3d, vcx) = book_out(fake, None);
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    l3d.update(vcx, |l, cx| l.cancel_read(cx));
    draw_until(vcx, "the prepared reader stays open", |_| {
        *closes.lock().unwrap() == 1
    });
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
}

#[gpui::test(iterations = 2)]
fn a_comic_with_an_epub_opens_in_the_page_reader(cx: &mut TestAppContext) {
    let mut fake = fake();
    fake.details.lock().unwrap()[0].row.formats = vec![Format::Epub, Format::Cbz];
    fake.comic = Some(one_page_comic());
    fake.reader = Some(text_of_the_book(None));
    let opens = fake.opens.clone();
    let (view, l3d, vcx) = book_out_in(cx, fake, None);
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert!(v.comic.is_some(), "the page reader shows");
        assert!(v.reader.is_none(), "the text reader does not show");
    });
    assert_eq!(*opens.lock().unwrap(), 0, "the EPUB does not open");
}

fn read_until_the_book_opened(
    l3d: &Entity<Library3dView>,
    vcx: &mut VisualTestContext,
    opens: &std::sync::Mutex<usize>,
) {
    let before = *opens.lock().unwrap();
    l3d.update(vcx, |l, cx| l.read(cx));
    while *opens.lock().unwrap() == before {
        assert!(vcx.executor().tick(), "the open runs");
    }
}

#[gpui::test(iterations = 2)]
fn a_read_that_stops_while_the_book_opens_closes_the_book(cx: &mut TestAppContext) {
    let fake = fake();
    let (opens, closed) = (fake.opens.clone(), fake.closed_books.clone());
    let (view, l3d, vcx) = book_out_in(cx, fake, None);
    read_until_the_book_opened(&l3d, vcx, &opens);
    l3d.update(vcx, |l, cx| l.cancel_read(cx));
    settle(vcx);
    assert_eq!(*closed.lock().unwrap(), [BookId(1)]);
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
}

#[gpui::test(iterations = 2)]
fn a_read_again_after_a_stop_keeps_the_book_open(cx: &mut TestAppContext) {
    let fake = fake();
    let (opens, closes) = (fake.opens.clone(), fake.closes.clone());
    let (view, l3d, vcx) = book_out_in(cx, fake, None);
    let slot = slot_of(&l3d, vcx, 1);
    read_until_the_book_opened(&l3d, vcx, &opens);
    l3d.update(vcx, |l, cx| l.cancel_read(cx));
    l3d.update(vcx, |l, cx| l.take_out(slot, cx));
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.book.book),
        BookId(1)
    );
    assert_eq!(*opens.lock().unwrap(), 2, "the prepared reader shows");
    assert_eq!(*closes.lock().unwrap(), 0);
}

#[gpui::test(iterations = 2)]
fn a_read_that_opens_late_does_not_replace_the_next_book(cx: &mut TestAppContext) {
    let fake = fake();
    let next = detail(row(2, "Gardens of the North", &["Ann Lee"]));
    fake.details.lock().unwrap().push(next);
    let closed = fake.closed_books.clone();
    let (view, l3d, vcx) = book_out_in(cx, fake, None);
    l3d.update(vcx, |l, cx| l.read(cx));
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    update(&view, vcx, |v, _, cx| {
        v.leave_library_3d(cx);
        v.select_book(BookId(2), cx);
        v.open_reader_as(false, cx);
    });
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.book.book),
        BookId(2)
    );
    assert_eq!(*closed.lock().unwrap(), [BookId(1)]);
}

#[test]
fn a_guest_mac_reads_privately() {
    let mut fake = fake();
    fake.connection = Connection {
        target: ryn_api::server::Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        level: Some(Level::Guest),
        ..Connection::this_mac("Guest of the iMac")
    };
    let (view, l3d, vcx) = book_out(fake, None);
    assert_eq!(
        l3d.read_with(vcx, |l, _| l.panel()).unwrap().primary,
        ryn_view::state::PrimaryAction::ReadPrivately
    );
    l3d.update(vcx, |l, cx| l.read(cx));
    draw_until(vcx, "no pages of the reader", |vcx| {
        l3d.read_with(vcx, |l, _| l.read_pages().is_some())
    });
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    assert!(
        read_reader(&view, vcx, |r| r.model.doc.private),
        "the reader reads privately"
    );
}

fn enter_with_linux_chrome(
    fake: Fake,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &'static mut VisualTestContext,
) {
    let cx = Box::leak(Box::new(TestAppContext::single()));
    cx.update(ryn_ui::chrome::simulate);
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    let l3d = view_3d(&view, vcx);
    (view, l3d, vcx)
}

#[test]
fn with_linux_chrome_the_bar_starts_20_px_in_and_the_controls_stand_at_the_top_right() {
    let (_view, _l3d, vcx) = enter_with_linux_chrome(fake());
    let bar = bounds(vcx, "library3d-bar");
    assert_eq!((f(bar.origin.x), f(bar.origin.y)), (20., 9.));
    assert_eq!(f(bar.size.height), 34.);
    let panel = bounds(vcx, "library3d-window");
    assert_eq!(f(panel.right()), 1280. - 20.);
    assert_eq!((f(panel.origin.y), f(panel.size.height)), (9., 34.));
    assert_eq!(f(panel.size.width), 5. + 24. * 3. + 8. * 2. + 5.);
    let min = bounds(vcx, "window-minimize");
    let max = bounds(vcx, "window-maximize");
    let close = bounds(vcx, "window-close");
    for b in [min, max, close] {
        assert_eq!((f(b.size.width), f(b.size.height)), (24., 24.), "{b:?}");
        assert_eq!(f(b.origin.y) + 12., 26., "{b:?}");
    }
    assert_eq!(f(min.left()), f(panel.left()) + 5.);
    assert_eq!(f(max.left() - min.right()), 8.);
    assert_eq!(f(close.left() - max.right()), 8.);
    assert_eq!(f(close.right()), f(panel.right()) - 5.);
}

#[test]
fn a_click_on_the_window_controls_of_the_3d_library_does_not_reach_the_scene() {
    let fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    let (_view, l3d, vcx) = enter_with_linux_chrome(fake);
    let min = bounds(vcx, "window-minimize");
    let gap = gpui::point(min.right() + gpui::px(4.), min.center().y);
    vcx.simulate_click(gap, gpui::Modifiers::none());
    settle(vcx);
    assert!(!l3d.read_with(vcx, |l, _| l.pointer_locked()));
    let tier = bounds(vcx, "library3d-tier");
    vcx.simulate_click(tier.center(), gpui::Modifiers::none());
    settle(vcx);
    assert!(!l3d.read_with(vcx, |l, _| l.pointer_locked()));
    let close = bounds(vcx, "window-close");
    vcx.simulate_click(close.center(), gpui::Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.windows().is_empty(), "the window closed");
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(width, height, image::Rgba([200, 40, 30, 255]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn with_covers(cover: Vec<u8>) -> Fake {
    let mut fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    for book in &mut fake.books_3d {
        book.has_cover = true;
    }
    fake.cover_3d = Some(cover);
    fake
}

fn slot_of(l3d: &Entity<Library3dView>, vcx: &mut VisualTestContext, id: u64) -> usize {
    l3d.read_with(vcx, |l, _| {
        l.library.as_ref().unwrap().slot_of(BookId(id)).unwrap()
    })
}

#[test]
fn a_book_taken_out_asks_for_its_cover_once_and_gives_the_image_to_the_renderer() {
    let fake = with_covers(png(4, 6));
    let asked = fake.covers_3d_asked.clone();
    let (_view, l3d, vcx) = enter(fake);
    let slot = slot_of(&l3d, vcx, 1);
    l3d.update(vcx, |l, cx| l.take_out(slot, cx));
    settle(vcx);
    settle(vcx);
    assert_eq!(*asked.lock().unwrap(), [BookId(1)]);
    assert_eq!(
        l3d.read_with(vcx, |l, _| l.covers_for_renderer()),
        [(slot as u32, (4, 6))]
    );
    l3d.update(vcx, |l, cx| l.come_back(cx));
    settle(vcx);
    l3d.update(vcx, |l, cx| l.take_out(slot, cx));
    settle(vcx);
    assert_eq!(asked.lock().unwrap().len(), 1);
}

#[test]
fn a_cover_that_comes_after_the_book_went_back_is_dropped() {
    let fake = with_covers(png(4, 6));
    let asked = fake.covers_3d_asked.clone();
    let (_view, l3d, vcx) = enter(fake);
    let slot = slot_of(&l3d, vcx, 1);
    l3d.update(vcx, |l, cx| {
        l.take_out(slot, cx);
        l.come_back(cx);
    });
    settle(vcx);
    assert_eq!(*asked.lock().unwrap(), [BookId(1)]);
    assert!(l3d.read_with(vcx, |l, _| l.covers_for_renderer().is_empty()));
}

#[test]
fn a_book_whose_cover_cannot_show_keeps_the_plain_cover_and_asks_at_most_once() {
    let mut fails = with_covers(png(4, 6));
    fails.cover_3d_fails = true;
    let mut without = fake();
    without.settings_3d.lock().unwrap().controls_shown = true;
    without.cover_3d = Some(png(4, 6));
    for (case, fake, count) in [
        ("does not decode", with_covers(vec![1, 2, 3]), 1),
        ("the backend fails", fails, 1),
        ("no cover", without, 0),
    ] {
        let asked = fake.covers_3d_asked.clone();
        let (_view, l3d, vcx) = enter(fake);
        let slot = slot_of(&l3d, vcx, 1);
        for _ in 0..2 {
            l3d.update(vcx, |l, cx| l.take_out(slot, cx));
            settle(vcx);
            settle(vcx);
            l3d.update(vcx, |l, cx| l.come_back(cx));
            settle(vcx);
        }
        assert_eq!(asked.lock().unwrap().len(), count, "{case}");
        assert!(
            l3d.read_with(vcx, |l, _| l.covers_for_renderer().is_empty()),
            "{case}"
        );
    }
}

#[test]
fn the_entry_button_says_that_it_opens_the_3d_library() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_a11y(&mut cx, fake_3d(), Appearance::default(), 1280., 800.);
    let nodes = tree(vcx);
    let button = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some("Enter the 3D library"))
        .expect("the button Enter the 3D library");
    assert_eq!(
        button.description(),
        Some("Opens the 3D library: walk through your books on their shelves.")
    );
}

#[test]
fn the_opening_of_the_3d_library_is_said() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_a11y(&mut cx, fake_3d(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    let opening = "Opening your library…";
    let nodes = tree(vcx);
    let words: Vec<Role> = nodes
        .values()
        .filter(|n| n.label() == Some(opening))
        .map(|n| n.role())
        .collect();
    assert_eq!(words, [Role::Status]);
    let said_now = said(vcx);
    assert!(said_now.iter().any(|s| s == opening), "{said_now:?}");
}

#[test]
fn an_error_of_the_renderer_shows_an_alert_whose_button_goes_back_to_the_library() {
    let (view, l3d, vcx) = enter(fake());
    vcx.update(|window, _| window.set_a11y_forced(true));
    assert!(vcx.debug_bounds("library3d-opening").is_some());
    l3d.update(vcx, |l, cx| l.fail_renderer("no Vulkan GPU", cx));
    settle(vcx);
    assert_eq!(
        l3d.read_with(vcx, |l, _| l.failed()),
        Some(ryn_view::library3d::state::Failure::Renderer)
    );
    let gone = tree(vcx);
    for words in [
        "Opening your library…",
        "Search",
        "Walk through your library",
    ] {
        assert!(
            gone.values().all(|n| n.label() != Some(words)),
            "{words} still shows"
        );
    }
    let alert = bounds(vcx, "library3d-failed");
    assert_eq!(f(alert.size.width), 300.);
    assert!((f(alert.center().x) - 640.).abs() < 1.);
    assert!((f(alert.center().y) - 400.).abs() < 1.);
    let title = "The 3D library could not open";
    let nodes = tree(vcx);
    let spoken = nodes
        .values()
        .find(|n| n.label() == Some(title))
        .expect("the alert has the title as its name");
    assert_eq!(spoken.role(), Role::Alert);
    assert_eq!(
        spoken.description(),
        Some("The graphics of this computer could not draw it. Your books are all in the library.")
    );
    let said_now = said(vcx);
    assert!(said_now.iter().any(|s| s == title), "{said_now:?}");
    assert!(
        nodes
            .values()
            .all(|n| !n.label().is_some_and(|l| l.contains("Vulkan"))),
        "the error is not shown"
    );
    let back = bounds(vcx, "library3d-failed-back");
    vcx.simulate_click(back.center(), gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    assert!(view.read_with(vcx, |v, _| v.library3d.is_none()));
}

#[test]
fn escape_in_the_state_failed_goes_back_to_the_library() {
    let (view, l3d, vcx) = enter(fake());
    l3d.update(vcx, |l, cx| l.fail_renderer("no Vulkan GPU", cx));
    settle(vcx);
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

#[test]
fn a_visit_whose_books_do_not_load_shows_the_alert() {
    let mut fake = fake();
    fake.fail_books_3d = true;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    view.update_in(vcx, |v, w, cx| v.enter_library_3d(w, cx));
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("library3d-failed").is_some(),
        "the alert shows before a test forces a frame"
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let l3d = view_3d(&view, vcx);
    assert_eq!(
        l3d.read_with(vcx, |l, _| l.failed()),
        Some(ryn_view::library3d::state::Failure::Load)
    );
    let nodes = tree(vcx);
    let shows = |words| nodes.values().any(|n| n.label() == Some(words));
    assert!(shows("The 3D library could not open"));
    assert!(!shows("Opening your library…"));
}

#[test]
fn return_on_the_alert_of_a_failed_3d_library_goes_back_to_the_library() {
    for books_fail in [true, false] {
        let mut fake = fake();
        fake.fail_books_3d = books_fail;
        let (view, l3d, vcx) = enter(fake);
        if !books_fail {
            l3d.update(vcx, |l, cx| l.fail_renderer("no Vulkan GPU", cx));
            settle(vcx);
        }
        assert!(l3d.read_with(vcx, |l, _| l.failed()).is_some());
        assert!(
            vcx.update(|window, _| window.focus_visible()),
            "the focus ring shows, the books fail: {books_fail}"
        );
        press(vcx, "enter");
        assert_eq!(
            view.read_with(vcx, |v, _| v.state.screen),
            Screen::Library,
            "the books fail: {books_fail}"
        );
    }
}

fn details_of_a_3d_book(
    fake: Fake,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &'static mut VisualTestContext,
) {
    let (view, l3d, vcx) = enter(fake);
    l3d.update(vcx, |_, cx| cx.emit(Library3dEvent::Details(BookId(1))));
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    assert!(view.read_with(vcx, |v, _| v.library3d.is_some()));
    (view, l3d, vcx)
}

fn library_of_the_next_visit(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> LibraryId {
    update(view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library3d
    );
    view_3d(view, vcx).read_with(vcx, |l, _| l.screen.library_id.clone())
}

pub fn with_two_libraries() -> Fake {
    let two = crate::import_over_a_sheet::two_libraries();
    Fake {
        libraries: two.libraries,
        calibre: two.calibre,
        ..fake()
    }
}

#[test]
fn a_drop_on_a_book_of_the_3d_library_leaves_the_3d_library() {
    let (view, _, vcx) = details_of_a_3d_book(fake());
    update(&view, vcx, |v, _, cx| {
        v.drag_files(vec!["/Downloads/Persuasion.epub".into()], cx)
    });
    update(&view, vcx, |v, window, cx| v.drop_files(window, cx));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    assert!(view.read_with(vcx, |v, _| v.library3d.is_none()));
}

#[test]
fn another_library_leaves_the_3d_library_of_the_library_before() {
    let work = || LibraryId("work".into());
    type Change<'a> = &'a dyn Fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    let changes: [(&str, Change); 2] = [
        ("a switch", &|view, vcx| {
            update(view, vcx, |v, _, cx| v.select_library(work(), cx))
        }),
        ("an import", &|view, vcx| {
            crate::import_over_a_sheet::import_into(view, vcx, 1)
        }),
    ];
    for (case, change) in changes {
        let (view, _, vcx) = details_of_a_3d_book(with_two_libraries());
        change(&view, vcx);
        assert_eq!(
            view.read_with(vcx, |v, _| v.state.screen),
            Screen::Library,
            "{case}"
        );
        assert_eq!(library_of_the_next_visit(&view, vcx), work(), "{case}");
    }
}

#[test]
fn enter_from_the_page_of_a_3d_book_reads_the_books_again() {
    let fake = fake();
    fake.settings_3d.lock().unwrap().controls_shown = true;
    let (view, l3d, vcx) = details_of_a_3d_book(fake);
    library_of_the_next_visit(&view, vcx);
    assert_ne!(view_3d(&view, vcx), l3d);
    press(vcx, "escape");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library,
        "the new view has the keyboard focus"
    );
}

fn enter_with_controls_known(
    mut fake: Fake,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &'static mut VisualTestContext,
) {
    fake.settings_3d.lock().unwrap().controls_shown = true;
    fake.reader = Some(text_of_the_book(None));
    enter(fake)
}

fn take_out_with_return(l3d: &Entity<Library3dView>, vcx: &mut VisualTestContext) {
    press(vcx, "right");
    press(vcx, "enter");
    play_until(vcx, "the book is not out", |vcx| {
        l3d.read_with(vcx, |l, _| l.panel().is_some())
    });
    settle(vcx);
}

#[test]
fn the_keys_work_after_escape_puts_back_a_book_that_return_took_out() {
    let (view, l3d, vcx) = enter_with_controls_known(fake());
    take_out_with_return(&l3d, vcx);
    press(vcx, "escape");
    assert!(l3d.read_with(vcx, |l, _| l.panel().is_none()));
    press(vcx, "escape");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

#[test]
fn a_movement_key_that_puts_the_book_back_stops_at_its_key_up() {
    let (_view, l3d, vcx) = enter_with_controls_known(fake());
    take_out_with_return(&l3d, vcx);
    press(vcx, "w");
    assert!(l3d.read_with(vcx, |l, _| l.panel().is_none() && l.motion().keys));
    vcx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("w").unwrap(),
    });
    settle(vcx);
    assert!(!l3d.read_with(vcx, |l, _| l.motion().keys));
}

#[test]
fn return_after_a_click_on_read_opens_the_reader_at_once() {
    let (view, l3d, vcx) = with_book_out(true);
    let read = bounds(vcx, "library3d-read");
    vcx.simulate_click(read.center(), gpui::Modifiers::none());
    settle(vcx);
    assert!(l3d.read_with(vcx, |l, _| l.read_phase().is_some()));
    press(vcx, "enter");
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()));
}

#[test]
fn the_keys_work_after_a_click_on_open_opened_the_other_app() {
    let (_view, l3d, vcx) = with_book_out(false);
    let open = bounds(vcx, "library3d-read");
    vcx.simulate_click(open.center(), gpui::Modifiers::none());
    settle(vcx);
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    assert!(l3d.read_with(vcx, |l, _| l.read_phase().is_none()));
    press(vcx, "right");
    assert!(l3d.read_with(vcx, |l, _| l.screen.cursor.is_some()));
}

fn escape_works_after_space_on(
    button: &str,
    view: &Entity<LibraryWindow>,
    l3d: &Entity<Library3dView>,
    vcx: &mut VisualTestContext,
) {
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(tab_to(vcx, button, 20), "Tab reaches {button}");
    press(vcx, "space");
    assert_ne!(focused(vcx).map(|(_, name)| name), Some(button.to_owned()));
    press(vcx, "right");
    assert!(l3d.read_with(vcx, |l, _| l.screen.cursor.is_some()));
    press(vcx, "escape");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

#[test]
fn the_keys_work_after_space_on_got_it_closes_the_controls() {
    let (view, l3d, vcx) = enter(fake());
    escape_works_after_space_on("Got it", &view, &l3d, vcx);
}

#[test]
fn the_keys_work_after_space_on_not_now_closes_the_question_of_the_materials() {
    let (view, l3d, vcx) = enter_with_controls_known(fake());
    l3d.update(vcx, |l, cx| {
        l.screen.materials =
            ryn_view::library3d::materials::MaterialsView::Ask { bytes: 84_000_000 };
        cx.notify();
    });
    let not_now = "Not now";
    escape_works_after_space_on(not_now, &view, &l3d, vcx);
}

#[test]
fn a_card_that_closes_over_a_book_leaves_the_focus_on_read() {
    let (_view, l3d, vcx) = enter_with_controls_known(fake());
    vcx.update(|window, _| window.set_a11y_forced(true));
    take_out_with_return(&l3d, vcx);
    let read = focused(vcx);
    assert!(read.as_ref().is_some_and(|(role, _)| *role == Role::Button));
    l3d.update(vcx, |l, cx| l.show_controls(cx));
    settle(vcx);
    press(vcx, "escape");
    assert!(l3d.read_with(vcx, |l, _| l.card().is_none() && l.panel().is_some()));
    assert_eq!(focused(vcx), read);
}

fn assert_at_the_book(l3d: &Entity<Library3dView>, vcx: &mut VisualTestContext, slot: usize) {
    play_until(vcx, "the camera does not arrive", |vcx| {
        !l3d.read_with(vcx, |l, _| l.is_moving())
    });
    l3d.read_with(vcx, |l, _| {
        assert_eq!(l.screen.cursor, Some(slot));
        assert!(l.panel().is_none());
        let (pose, view) = (
            l.pose().unwrap(),
            l.library.as_ref().unwrap().layout.view_of_book(slot),
        );
        assert!(pose.eye.distance(view.eye) < 1e-3, "{pose:?} {view:?}");
    });
}

#[test]
fn an_arrow_key_at_the_end_of_a_row_lets_the_camera_reach_the_book() {
    use ryn_library3d::layout::Move;
    let (_view, l3d, vcx) = enter_with_controls_known(fake());
    let (before, last) = l3d.read_with(vcx, |l, _| {
        let layout = &l.library.as_ref().unwrap().layout;
        (0..22)
            .map(|slot| (slot, layout.nav(slot, Move::Right).slot))
            .find(|&(slot, next)| next != slot && layout.nav(next, Move::Right).slot == next)
            .expect("a row with two books")
    });
    l3d.update(vcx, |l, cx| l.walk_to_book(before, cx));
    assert_at_the_book(&l3d, vcx, before);
    l3d.update(vcx, |l, cx| {
        l.walk(Move::Right, cx);
        l.walk(Move::Right, cx);
    });
    assert_at_the_book(&l3d, vcx, last);

    l3d.update(vcx, |l, cx| l.walk_to_book(before, cx));
    assert_at_the_book(&l3d, vcx, before);
    l3d.update(vcx, |l, cx| {
        l.glide_to(last, false, cx);
        l.walk(Move::Right, cx);
    });
    assert_at_the_book(&l3d, vcx, last);

    let far = l3d.read_with(vcx, |l, _| {
        let layout = &l.library.as_ref().unwrap().layout;
        let eye = layout.view_of_book(last).eye;
        (0..22)
            .max_by_key(|&slot| (layout.view_of_book(slot).eye.distance(eye) * 1e3) as u64)
            .unwrap()
    });
    l3d.update(vcx, |l, cx| {
        l.glide_to(far, false, cx);
        l.screen.walk_to(last);
        l.walk(Move::Right, cx);
    });
    assert_at_the_book(&l3d, vcx, last);
}

fn words_of_the_3d_library(l3d: &Entity<Library3dView>, vcx: &mut VisualTestContext) -> String {
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let words = l3d.read_with(vcx, |l, _| l.screen.spoken_label());
    let said_now = said(vcx);
    assert!(said_now.contains(&words), "{said_now:?}");
    words
}

#[test]
fn the_words_of_a_closed_card_say_that_escape_puts_the_book_back() {
    let (_view, l3d, vcx) = enter_with_controls_known(fake());
    l3d.update(vcx, |l, cx| l.take_out(0, cx));
    settle(vcx);
    l3d.update(vcx, |l, cx| l.show_controls(cx));
    settle(vcx);
    press(vcx, "escape");
    assert!(l3d.read_with(vcx, |l, _| l.card().is_none() && l.panel().is_some()));
    assert_eq!(
        words_of_the_3d_library(&l3d, vcx),
        "The card is closed. Escape puts the book back."
    );
}

#[test]
fn the_words_of_a_closed_card_name_the_next_card() {
    let mut fake = fake();
    fake.books_3d = (1..=230)
        .map(|i| book_3d(i, "Gardens of the North", "Ann Lee", Genre::Fantasy))
        .collect();
    fake.settings_3d.lock().unwrap().set_library(
        &LibraryId("home".into()),
        Library3dState {
            chosen: None,
            automatic: Some("nook".into()),
            shown: Some("nook".into()),
        },
    );
    let (_view, l3d, vcx) = enter(fake);
    assert!(l3d.read_with(vcx, |l, _| matches!(l.card(), Some(Card::Tier { .. }))));
    press(vcx, "escape");
    assert_eq!(
        l3d.read_with(vcx, |l, _| l.card().cloned()),
        Some(Card::Controls)
    );
    assert_eq!(
        words_of_the_3d_library(&l3d, vcx),
        "The card is closed. Another card shows: Escape closes it."
    );
}

pub fn fake_without_materials() -> Fake {
    let mut fake = fake();
    fake.materials_3d = Library3dMaterials {
        missing: 40_000_000,
        ..Library3dMaterials::default()
    };
    fake
}

#[test]
fn a_key_under_the_question_of_the_materials_keeps_the_card_of_the_controls() {
    let fake = fake_without_materials();
    let stored = fake.settings_3d.clone();
    let (_view, l3d, vcx) = enter(fake);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    bounds(vcx, "library3d-materials");
    for key in ["enter", "left", "down", "pagedown", "l"] {
        press(vcx, key);
        assert!(!stored.lock().unwrap().controls_shown, "{key}");
        let words = said(vcx);
        assert!(!words.iter().any(|w| w.contains("closed")), "{words:?}");
    }
    click_on(vcx, "library3d-materials-not-now");
    let card = l3d.read_with(vcx, |l, _| l.card().cloned());
    assert_eq!(card, Some(Card::Controls));
    bounds(vcx, "library3d-controls");
    let words = said(vcx);
    assert!(
        words.iter().any(|w| w.contains("Another card shows")),
        "{words:?}"
    );
    press(vcx, "enter");
    assert!(stored.lock().unwrap().controls_shown);
}

#[test]
fn escape_answers_the_question_of_the_materials_with_not_now_and_stays() {
    for on_a_button in [false, true] {
        let fake = fake_without_materials();
        let stored = fake.settings_3d.clone();
        let (view, l3d, vcx) = enter(fake);
        vcx.update(|window, _| window.set_a11y_forced(true));
        settle(vcx);
        if on_a_button {
            assert!(key_to(vcx, "tab", "Download", 20), "{:?}", focused(vcx));
        }
        press(vcx, "escape");
        assert!(
            !l3d.read_with(vcx, |l, _| l.screen.asks_for_materials()),
            "the question closes"
        );
        assert!(
            view.read_with(vcx, |v, _| v.library3d.is_some()),
            "the user stays in the 3D library"
        );
        bounds(vcx, "library3d-controls");
        assert!(
            !stored.lock().unwrap().controls_shown,
            "the next visit shows the controls too"
        );
        press(vcx, "escape");
        assert!(l3d.read_with(vcx, |l, _| l.card().is_none()));
        assert!(view.read_with(vcx, |v, _| v.library3d.is_some()));
        press(vcx, "escape");
        assert!(view.read_with(vcx, |v, _| v.library3d.is_none()));
    }
}

#[test]
fn escape_puts_the_book_back_and_frees_the_pointer_before_the_question_of_the_materials() {
    let (view, l3d, vcx) = book_out(fake_without_materials(), None);
    let asks =
        |vcx: &mut VisualTestContext| l3d.read_with(vcx, |l, _| l.screen.asks_for_materials());
    assert!(l3d.read_with(vcx, |l, _| l.book_out()));
    press(vcx, "escape");
    assert!(l3d.read_with(vcx, |l, _| l.panel().is_none()), "the book");
    assert!(asks(vcx), "the question waits");

    l3d.update(vcx, |l, cx| l.lock_pointer(cx));
    press(vcx, "escape");
    assert!(!l3d.read_with(vcx, |l, _| l.pointer_locked()));
    assert!(asks(vcx), "the question waits");

    press(vcx, "escape");
    assert!(!asks(vcx), "the question closes");
    assert!(view.read_with(vcx, |v, _| v.library3d.is_some()));
}

#[test]
fn return_on_a_button_of_the_question_of_the_materials_presses_only_the_button() {
    let fake = fake_without_materials();
    let stored = fake.settings_3d.clone();
    let (_view, l3d, vcx) = enter(fake);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(key_to(vcx, "tab", "Not now", 20), "{:?}", focused(vcx));
    press(vcx, "enter");
    l3d.read_with(vcx, |l, _| {
        assert_eq!(l.card(), Some(&Card::Controls));
        assert!(l.panel().is_none() && !l.book_out());
    });
    press(vcx, "enter");
    assert!(stored.lock().unwrap().controls_shown);
    assert!(l3d.read_with(vcx, |l, _| l.card().is_none()));
}
