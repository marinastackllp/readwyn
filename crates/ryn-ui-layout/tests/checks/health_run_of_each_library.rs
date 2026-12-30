use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::health::Check;
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::covers::FindCovers;

use crate::health::{checks_of, found_details, missing_details, small_cover};

pub fn found_covers() -> FindCovers {
    let size = |width, height| CoverSize { width, height };
    FindCovers {
        job: Some(JobId(7)),
        library: Some(LibraryId("home".into())),
        found: Some(FoundCovers {
            job: Some(JobId(7)),
            books: 6,
            changes: vec![CoverChange {
                book: BookId(1),
                title: "Middlemarch".into(),
                authors: vec!["George Eliot".into()],
                current: None,
                current_size: Some(size(326, 500)),
                found: "/cache/found-covers/a.jpg".into(),
                found_size: size(781, 1200),
                source: "openlibrary".into(),
                source_name: "Open Library".into(),
            }],
            kept: Vec::new(),
        }),
        ..FindCovers::default()
    }
}

fn open_found(
    cx: &mut TestAppContext,
    mut fake: Fake,
    check: Check,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    fake.libraries.push(library("work", "Work library"));
    let (view, vcx) = open_a11y(cx, fake, Appearance::default(), 1280., 800.);
    checks_of(&view, vcx, check);
    update(&view, vcx, |v, window, cx| match check {
        Check::SmallCover => v.set_find_covers(found_covers(), window, cx),
        _ => v.set_fetch_details(found_details(), window, cx),
    });
    (view, vcx)
}

fn offers(vcx: &mut VisualTestContext, review: &str) -> bool {
    buttons(vcx).iter().any(|name| name == review)
}

fn show(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, library: &str, check: Check) {
    update(view, vcx, |v, _, cx| {
        v.select_library(LibraryId(library.into()), cx)
    });
    settle(vcx);
    checks_of(view, vcx, check);
}

#[test]
fn a_library_keeps_its_found_details_and_covers_while_another_library_searches() {
    for (check, fake, button, review) in [
        (
            Check::MissingDetails,
            missing_details(),
            "health-fetch-details",
            "Review details",
        ),
        (
            Check::SmallCover,
            small_cover(),
            "health-fetch-covers",
            "Review covers",
        ),
    ] {
        let mut cx = TestAppContext::single();
        let fetches = fake.health_fetches.clone();
        let (view, vcx) = open_found(&mut cx, fake, check);
        assert!(offers(vcx, review), "precondition: {review}");

        show(&view, vcx, "work", check);
        assert!(!offers(vcx, review), "{review} of home");
        click_on(vcx, button);
        assert_eq!(*fetches.lock().unwrap(), vec![check]);

        show(&view, vcx, "home", check);
        assert!(
            offers(vcx, review),
            "{review} is gone after the search of another library"
        );
    }
}

struct Search {
    check: Check,
    fake: Fake,
    button: &'static str,
    review: &'static str,
    title: &'static str,
    keep: fn(&mut VisualTestContext),
}

#[test]
fn a_second_search_for_details_asks_before_it_replaces_what_nobody_reviewed() {
    a_second_search_asks(Search {
        check: Check::MissingDetails,
        fake: missing_details(),
        button: "health-fetch-details",
        review: "Review details",
        title: "Replace the details that you did not review?",
        keep: |vcx| press(vcx, "escape"),
    });
}

#[test]
fn a_second_search_for_covers_asks_before_it_replaces_what_nobody_reviewed() {
    a_second_search_asks(Search {
        check: Check::SmallCover,
        fake: small_cover(),
        button: "health-fetch-covers",
        review: "Review covers",
        title: "Replace the covers that you did not review?",
        keep: |vcx| click_on(vcx, "health-fetch-replace-cancel"),
    });
}

fn a_second_search_asks(search: Search) {
    let mut cx = TestAppContext::single();
    let fetches = search.fake.health_fetches.clone();
    let (_view, vcx) = open_found(&mut cx, search.fake, search.check);
    let asks =
        |vcx: &mut VisualTestContext| labeled(&tree(vcx), Role::Dialog, search.title).is_some();

    click_on(vcx, search.button);
    assert_eq!(*fetches.lock().unwrap(), Vec::new(), "the search asks");
    assert!(asks(vcx));
    (search.keep)(vcx);
    assert!(!asks(vcx));
    assert!(offers(vcx, search.review), "{} stays", search.review);
    assert_eq!(*fetches.lock().unwrap(), Vec::new());

    click_on(vcx, search.button);
    click_on(vcx, "health-fetch-replace-search");
    assert!(!asks(vcx));
    assert_eq!(*fetches.lock().unwrap(), vec![search.check]);
    assert!(
        !offers(vcx, search.review),
        "{} was replaced",
        search.review
    );
}

#[test]
fn a_fetch_for_the_selection_asks_before_it_replaces_what_nobody_reviewed() {
    let mut cx = TestAppContext::single();
    let fake = missing_details();
    let fetches = fake.selection_fetches.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 880.);
    update(&view, vcx, |v, window, cx| {
        v.set_fetch_details(found_details(), window, cx);
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.toggle_menu(Menu::SelectionMore, cx);
    });
    settle(vcx);
    click_on(vcx, "selection-fetch-details");
    assert_eq!(fetches.lock().unwrap().len(), 0, "the fetch asks");
    click_on(vcx, "health-fetch-replace-search");
    assert_eq!(*fetches.lock().unwrap(), vec![vec![BookId(2), BookId(3)]]);
}
