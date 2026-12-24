use crate::common;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;
use ryn_ui::window::Menu;
use ryn_view::smart::SmartForm;
use ryn_view::state::FacetKind;

fn typed(shelf: &str, name: &str) -> SmartForm {
    let mut form = SmartForm::of_hand_shelf(shelf);
    form.name = name.into();
    form
}

fn library() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.facets.shelves = vec![value("Victorian", 18), value("Book club 2026", 6)];
    fake
}

#[test]
fn a_shelf_by_hand_has_a_pencil_that_opens_its_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, library(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let pencil = bounds(vcx, "shelf-pencil Victorian");
    let count = bounds(vcx, "filter-count Victorian");
    assert_eq!(f(pencil.size.width), 24.);
    assert!(f(pencil.right()) <= f(count.left()));
    update(&view, vcx, |v, _, cx| v.edit_hand_shelf("Victorian", cx));
    let sheet = bounds(vcx, "smart-sheet");
    assert_eq!(f(sheet.size.width), 640.);
    assert!(vcx.debug_bounds("smart-name").is_some());
    assert!(vcx.debug_bounds("smart-panel").is_none());
    assert!(vcx.debug_bounds("smart-rule 0").is_none());
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.desk.menu, None, "the Filter panel closes");
        let form = v.smart_form().unwrap();
        assert!(form.is_by_hand());
        assert_eq!(form.title(), "Edit shelf");
        assert!(form.can_save(&v.state.library.facets));
    });
}

#[test]
fn the_sheet_of_a_shelf_describes_the_kind_of_that_shelf() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, library());
    update(&view, vcx, |v, _, cx| v.edit_hand_shelf("Victorian", cx));
    let (_, dialog) = dialog_of_sheet(&tree(vcx));
    assert_eq!(dialog.label(), Some("Edit shelf"));
    assert_eq!(
        dialog.description(),
        Some(ryn_text::text!("smart-sheet-line-hand"))
    );
    update(&view, vcx, |v, _, cx| {
        v.open_smart_form(SmartForm::default(), cx)
    });
    let (_, dialog) = dialog_of_sheet(&tree(vcx));
    assert_eq!(
        dialog.description(),
        Some(ryn_text::text!("smart-sheet-line"))
    );
}

#[test]
fn a_guest_sees_no_pencil_of_a_shelf_by_hand() {
    let mut cx = TestAppContext::single();
    let mut fake = library();
    fake.connection.target = Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    fake.connection.level = Some(Level::Guest);
    fake.connection.state = LinkState::Connected;
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(vcx.debug_bounds("filter-count Victorian").is_some());
    assert!(vcx.debug_bounds("shelf-pencil Victorian").is_none());
}

#[test]
fn save_renames_the_shelf_and_keeps_it_chosen() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let renamed = fake.shelves_renamed.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let form = typed("Victorian", " Victorian novels ");
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::Shelf, "Victorian", cx);
        v.open_smart_form(form, cx);
        v.save_smart_shelf(cx);
    });
    assert_eq!(
        *renamed.lock().unwrap(),
        [("Victorian".to_owned(), "Victorian novels".to_owned())]
    );
    update(&view, vcx, |v, _, _| {
        assert!(v.smart_form().is_none());
        let library = &v.state.library;
        assert!(library.facet_active(FacetKind::Shelf, "Victorian novels"));
        assert!(!library.facet_active(FacetKind::Shelf, "Victorian"));
    });
}

#[test]
fn a_second_press_before_the_reply_renames_the_shelf_once() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let (renamed, fails) = (fake.shelves_renamed.clone(), fake.saves_fail.clone());
    *fails.lock().unwrap() = true;
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let form = typed("Victorian", "Victorian novels");
    update(&view, vcx, |v, _, cx| {
        v.open_smart_form(form, cx);
        v.save_smart_shelf(cx);
    });
    update(&view, vcx, |v, _, cx| {
        assert!(v.smart_form().is_some(), "the sheet stays after an error");
        *fails.lock().unwrap() = false;
        v.save_smart_shelf(cx);
        v.save_smart_shelf(cx);
    });
    assert_eq!(renamed.lock().unwrap().len(), 1);
    update(&view, vcx, |v, _, _| assert!(v.smart_form().is_none()));
}

#[test]
fn a_taken_name_shows_under_the_field_and_save_stays_off() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let renamed = fake.shelves_renamed.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let form = typed("Victorian", "book club 2026");
    update(&view, vcx, |v, _, cx| v.open_smart_form(form, cx));
    let name = bounds(vcx, "smart-name");
    let line = bounds(vcx, "smart-name-taken");
    assert_eq!(f(line.top()), f(name.bottom()) + 6.);
    update(&view, vcx, |v, _, cx| v.save_smart_shelf(cx));
    assert!(renamed.lock().unwrap().is_empty());
}

#[test]
fn delete_asks_first_and_takes_every_book_off_the_shelf() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let removed = fake.shelves_removed.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::Shelf, "Victorian", cx);
        v.edit_hand_shelf("Victorian", cx);
    });
    assert!(vcx.debug_bounds("smart-delete").is_some());
    update(&view, vcx, |v, window, cx| {
        v.ask_delete_smart_shelf(true, window, cx)
    });
    assert!(vcx.debug_bounds("smart-delete-alert").is_some());
    assert!(removed.lock().unwrap().is_empty());
    update(&view, vcx, |v, _, cx| v.delete_smart_shelf(cx));
    assert_eq!(*removed.lock().unwrap(), ["Victorian"]);
    update(&view, vcx, |v, _, _| {
        assert!(v.smart_form().is_none());
        assert!(!v.state.library.facet_active(FacetKind::Shelf, "Victorian"));
    });
}
