//! The edit details sheet: notes, names, and fields stay in their column.
//!
//! The keyboard and a screen reader in the sheet: the fields say what they hold, the lists
//! and the dialogs say what Return does, and Escape gives the focus back.

use crate::common;

use std::collections::{BTreeMap, HashMap};

use common::*;
use gpui::accesskit::{Node, NodeId, Role};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::state::BookTab;

fn edit_sheet(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx)
}

/// Opens "More details" of the sheet, as a click on its button does: its fields show.
fn open_more(view: &gpui::Entity<ryn_ui::LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| v.toggle_edit_more(window, cx));
    settle(vcx);
}

/// `EditDetails.dc.html`: the sheet opens with "More details" closed, after the
/// description. The voice, the section, the spine, and the identifiers do not show until it
/// opens; then they show under it, in the column of the fields (`EditDetailsMore.dc.html`).
#[test]
fn more_details_is_closed_and_its_fields_show_under_it_when_it_opens() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
    );
    settle(vcx);
    let genres = bounds(vcx, "edit-well Genres");
    let more = bounds(vcx, "edit-more");
    assert!(more.top() > genres.bottom(), "{more:?} under {genres:?}");
    for hidden in [
        "edit-voice-field",
        "edit-section-field",
        "edit-spine",
        "edit-identifiers",
    ] {
        assert!(vcx.debug_bounds(hidden).is_none(), "{hidden} shows");
    }
    open_more(&view, vcx);
    let more = bounds(vcx, "edit-more");
    let cover = bounds(vcx, "change-cover");
    let voice = bounds(vcx, "edit-voice-field");
    let section = bounds(vcx, "edit-section-field");
    let spine = bounds(vcx, "edit-spine");
    let ids = bounds(vcx, "edit-identifiers");
    assert!(voice.top() > more.bottom(), "{voice:?} under {more:?}");
    assert!(
        section.top() > voice.bottom(),
        "{section:?} under {voice:?}"
    );
    assert!(
        spine.top() > section.bottom(),
        "{spine:?} under {section:?}"
    );
    // The spine and the identifiers leave the cover column: side by side, at one top.
    assert!(spine.left() > cover.right(), "{spine:?} right of {cover:?}");
    assert!(ids.left() > spine.right(), "{ids:?} right of {spine:?}");
    assert_eq!(f(ids.top()), f(spine.top()), "{spine:?} {ids:?}");
}

/// Edit details opened from Clean up opens with "More details" open
/// (`HealthEditDetails.dc.html`): a finding can name one of its fields, for example an
/// invalid ISBN or a missing publisher. "Edit details" and "Fetch details" of a finding
/// both do.
#[test]
fn edit_details_from_clean_up_opens_with_more_details_open() {
    for from in [
        ryn_view::health::EditFrom::Plain,
        ryn_view::health::EditFrom::FetchMetadata,
    ] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open(
            &mut cx,
            Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
            Appearance::default(),
            1280.,
            800.,
        );
        update(&view, vcx, |v, _, cx| {
            v.go(ryn_view::state::Screen::Health, cx)
        });
        settle(vcx);
        update(&view, vcx, move |v, window, cx| {
            v.edit_from_health(BookId(1), from, window, cx)
        });
        settle(vcx);
        view.read_with(vcx, |v, _| {
            assert!(v.edit_open(), "{from:?} opens the sheet");
            assert!(v.edit_form().unwrap().more_open, "{from:?}");
        });
        bounds(vcx, "edit-identifiers");
        bounds(vcx, "edit-section-field");
    }
    // Edit details of the book screen still opens with the section closed.
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
    );
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| !v.edit_form().unwrap().more_open));
}

#[test]
fn the_voice_note_without_an_installed_voice_stays_in_the_voice_choice() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.voice = BookVoice {
        automatic: Some("en-GB".into()),
        source: Some(VoiceSource::Spelling),
        chosen: None,
    };
    let (view, vcx) = edit_sheet(&mut cx, fake);
    open_more(&view, vcx);
    let field = bounds(vcx, "edit-voice-field");
    let note = bounds(vcx, "edit-voice-note");
    assert!(note.right() <= field.right(), "{note:?} in {field:?}");
    // In the choice, on one line of 17 px (`.inp.sel .sm`).
    assert_eq!(f(note.size.height), 17., "{note:?}");
    assert!(
        f(note.top()) > f(field.top()) + 17.,
        "under the label: {note:?} in {field:?}"
    );
}

/// `EditDetails.dc.html`: the note "Automatic · from Settings" starts 16 px after the
/// name of the voice: the gap of 8 px of `.inp` and the `margin-left: 8px` of the note.
/// Before, the choice had no gap, and the note started 8 px after the name.
#[test]
fn the_voice_note_starts_16_px_after_the_name_of_the_voice() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.voice = BookVoice {
        automatic: Some("en-GB".into()),
        source: Some(VoiceSource::Spelling),
        chosen: None,
    };
    let (view, vcx) = edit_sheet(&mut cx, fake);
    open_more(&view, vcx);
    let name = bounds(vcx, "edit-voice-name");
    let note = bounds(vcx, "edit-voice-note");
    assert_eq!(f(note.left()) - f(name.right()), 16., "{name:?} {note:?}");
}

#[test]
fn cancel_with_changes_asks_first_and_keep_editing_keeps_them() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
    );
    update(&view, vcx, |v, window, cx| v.cancel_edit(window, cx));
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    update(&view, vcx, |v, _, cx| {
        v.edit_form_mut().unwrap().values.title = "Middlemarch, again".into();
        v.edit_changed(cx);
    });
    update(&view, vcx, |v, window, cx| v.cancel_edit(window, cx));
    assert!(view.read_with(vcx, |v, _| v.edit_open() && v.discard_open()));
    let alert = bounds(vcx, "discard-alert");
    let sheet = bounds(vcx, "edit-sheet");
    assert_eq!(f(alert.size.width), 300.);
    assert!(
        (f(alert.left()) + 150. - f(sheet.left()) - f(sheet.size.width) / 2.).abs() < 0.5,
        "{alert:?} in the middle of {sheet:?}"
    );
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open() && !v.discard_open());
        assert_eq!(v.edit_form().unwrap().values.title, "Middlemarch, again");
    });
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.discard_open()));
    update(&view, vcx, |v, window, cx| v.close_edit(window, cx));
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
}

#[test]
fn a_fetch_shows_its_notice_and_the_source_in_each_fetched_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
    );
    update(&view, vcx, |v, _, cx| {
        let lookup = MetadataLookup {
            sources_used: vec!["openlibrary".into()],
            page_count: Some(904),
            genres: vec!["Victorian".into(), "Romance".into()],
            field_sources: std::collections::BTreeMap::from([
                ("pages".into(), "Open Library".into()),
                ("genres".into(), "Open Library".into()),
            ]),
            ..MetadataLookup::default()
        };
        v.edit_form_mut().unwrap().apply_lookup(&lookup, None);
        v.edit_changed(cx);
    });
    let sheet = bounds(vcx, "edit-sheet");
    let notice = bounds(vcx, "edit-fetch-notice");
    assert!(notice.right() <= sheet.right() && notice.top() >= sheet.top());
    // The fetch changed the page count, a field of "More details": the section opened.
    assert!(view.read_with(vcx, |v, _| v.edit_form().unwrap().more_open));
    let pages = bounds(vcx, "edit-source Pages");
    assert!(pages.right() <= sheet.right(), "{pages:?} in {sheet:?}");
    let genres = bounds(vcx, "edit-well Genres");
    let source = bounds(vcx, "edit-source Genres");
    assert!(source.top() >= genres.top() && source.bottom() <= genres.bottom());
}

#[test]
fn a_long_genre_chip_stays_in_the_genres_well() {
    let mut cx = TestAppContext::single();
    let long = "Fiction / Science Fiction / Action & Adventure";
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.genres = vec!["Classics".into(), long.into()];
    let (_view, vcx) = edit_sheet(&mut cx, Fake::new(vec![detail]));
    let well = bounds(vcx, "edit-well Genres");
    let chip = vcx
        .debug_bounds(Box::leak(format!("chip {long}").into_boxed_str()))
        .expect("the chip is drawn");
    assert!(chip.right() <= well.right(), "{chip:?} in {well:?}");
}

#[test]
fn the_author_menu_opens_under_a_well_of_two_rows() {
    use gpui::Focusable;
    let mut cx = TestAppContext::single();
    let authors = [
        "George Eliot",
        "Rosemary Ashton",
        "Gabrielle Zevin",
        "Kalki Krishnamurthy",
        "Emily St. John Mandel",
        "Charlotte Brontë",
    ];
    let (view, vcx) = edit_sheet(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &authors))]),
    );
    update(&view, vcx, |v, window, cx| {
        let input = v.edit_input("authors").unwrap();
        input.update(cx, |input, cx| input.set_text("Kal", cx));
        window.focus(&input.focus_handle(cx));
    });
    let well = bounds(vcx, "edit-well Authors");
    assert!(f(well.size.height) > 40., "{well:?}");
    let menu = bounds(vcx, "author-menu");
    assert!(menu.top() >= well.bottom(), "{menu:?} under {well:?}");
}

fn focus_field(
    view: &gpui::Entity<ryn_ui::LibraryWindow>,
    vcx: &mut VisualTestContext,
    name: &'static str,
) -> gpui::Entity<ryn_ui::input::TextInput> {
    use gpui::Focusable;
    let input = view.read_with(vcx, |v, _| v.edit_input(name).unwrap());
    let focused = input.clone();
    update(view, vcx, move |_, window, cx| {
        window.focus(&focused.focus_handle(cx))
    });
    input
}

/// The sheet is a tab trap that takes the focus as it opens (`docs/ui/accessibility.md`):
/// the first field of the form, Title, gets it (`EditDetails.dc.html`). Before "More
/// details", the first text field in the order of the paint was the ISBN of the left
/// column.
#[test]
fn the_sheet_opens_with_the_focus_in_the_title() {
    use gpui::Focusable;
    let mut cx = TestAppContext::single();
    // The sample book has an ISBN (`common::detail`).
    let (view, vcx) = edit_sheet(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
    );
    settle(vcx);
    let title = view.read_with(vcx, |v, _| v.edit_input("title").unwrap());
    let focused = vcx.update(|window, cx| title.focus_handle(cx).is_focused(window));
    assert!(focused, "the Title field has the focus");
}

#[test]
fn a_long_title_scrolls_so_the_caret_stays_in_the_field() {
    let mut cx = TestAppContext::single();
    let title = "A very long title of a book, ".repeat(7);
    let (view, vcx) = edit_sheet(
        &mut cx,
        Fake::new(vec![detail(row(1, &title, &["George Eliot"]))]),
    );
    let input = focus_field(&view, vcx, "title");
    // `set_text` puts the caret at the end of the text.
    let text = title.clone();
    update(&view, vcx, move |_, _, cx| {
        input.update(cx, |input, cx| input.set_text(&text, cx))
    });
    let input = view.read_with(vcx, |v, _| v.edit_input("title").unwrap());
    let (field, caret) = input.read_with(vcx, |i, _| (i.text_bounds(), i.caret_bounds()));
    let (field, caret) = (field.unwrap(), caret.unwrap());
    assert!(
        caret.left() >= field.left() && caret.right() <= field.right(),
        "{caret:?} in {field:?}"
    );
    // The start of the line: ⌘← on macOS; Linux and Windows have no such key, and Home
    // takes its place (`ryn_ui::keys`).
    let start_of_line = if cfg!(target_os = "macos") {
        "cmd-left"
    } else {
        "home"
    };
    vcx.simulate_keystrokes(start_of_line);
    settle(vcx);
    let caret = input.read_with(vcx, |i, _| i.caret_bounds()).unwrap();
    assert_eq!(caret.left(), field.left(), "{caret:?} in {field:?}");
}

#[test]
fn the_description_scrolls_its_caret_into_view() {
    let mut cx = TestAppContext::single();
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.description = Some(
        (1..=60)
            .map(|n| format!("Line {n} of the description."))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    let (view, vcx) = edit_sheet(&mut cx, Fake::new(vec![detail]));
    let input = focus_field(&view, vcx, "description");
    vcx.simulate_keystrokes(&shortcut("cmd-up"));
    settle(vcx);
    vcx.simulate_keystrokes(&shortcut("cmd-down"));
    settle(vcx);
    let body = view.read_with(vcx, |v, _| v.edit_body_bounds()).unwrap();
    let caret = input.read_with(vcx, |i, _| i.caret_bounds()).unwrap();
    assert!(
        caret.top() >= body.top() && caret.bottom() <= body.bottom(),
        "{caret:?} in {body:?}"
    );
    vcx.simulate_keystrokes(&shortcut("cmd-up"));
    settle(vcx);
    let caret = input.read_with(vcx, |i, _| i.caret_bounds()).unwrap();
    assert!(
        caret.top() >= body.top() && caret.bottom() <= body.bottom(),
        "{caret:?} in {body:?}"
    );
}

#[test]
fn a_click_in_the_section_menu_chooses_the_genre_and_automatic_clears_it() {
    let mut cx = TestAppContext::single();
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.section = BookSection {
        automatic: Genre::LiteraryFiction,
        chosen: None,
    };
    let (view, vcx) = edit_sheet(&mut cx, Fake::new(vec![detail]));
    open_more(&view, vcx);
    let click = |vcx: &mut VisualTestContext, name: &'static str| {
        let at = bounds(vcx, name).center();
        vcx.simulate_click(at, gpui::Modifiers::none());
        settle(vcx);
    };
    let genres = bounds(vcx, "edit-well Genres");
    let field = bounds(vcx, "edit-section-field");
    assert!(field.top() > genres.bottom(), "{field:?} under {genres:?}");
    update(&view, vcx, |v, _, _| v.scroll_edit_to_end());
    click(vcx, "edit-section-choice");
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.menu),
        Some(ryn_ui::window::Menu::Section)
    );
    click(vcx, "section-item historical-fiction");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, None);
        let form = v.edit_form().unwrap();
        assert_eq!(form.section_text(), "Historical fiction");
        assert_eq!(
            form.edit().unwrap().section,
            Some(Some(Genre::HistoricalFiction))
        );
    });
    click(vcx, "edit-section-choice");
    click(vcx, "section-item automatic");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.edit_form().unwrap().edit().unwrap().section, None);
    });
}

fn spine_png() -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(96, 480, image::Rgba([34, 70, 58, 255]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn spine_preview(origin: SpineOrigin) -> SpinePreview {
    SpinePreview {
        bytes: spine_png(),
        extension: "png".into(),
        width: 96,
        height: 480,
        origin,
    }
}

fn open_spine_menu(view: &gpui::Entity<ryn_ui::LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, _| v.scroll_edit_to_end());
    settle(vcx);
    click_on(vcx, "change-spine");
}

#[test]
fn change_spine_asks_the_backend_for_each_source_and_save_sends_the_new_spine() {
    let mut cx = TestAppContext::single();
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.file_spine = true;
    let mut fake = Fake::new(vec![detail]);
    fake.spine_preview = Some(spine_preview(SpineOrigin::BookFile));
    let (sources, edits) = (fake.spine_sources.clone(), fake.edits.clone());
    let (view, vcx) = edit_sheet(&mut cx, fake);
    open_more(&view, vcx);
    let more = bounds(vcx, "edit-more");
    let spine = bounds(vcx, "edit-spine");
    assert!(spine.top() > more.bottom(), "{spine:?} under {more:?}");
    open_spine_menu(&view, vcx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.menu),
        Some(ryn_ui::window::Menu::Spine)
    );
    for item in ["spine-choose", "spine-paste", "spine-file"] {
        bounds(vcx, item);
    }
    assert!(vcx.debug_bounds("spine-remove").is_none());
    click_on(vcx, "spine-file");
    assert_eq!(*sources.lock().unwrap(), [SpineSource::BookFile]);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, None);
        let form = v.edit_form().unwrap();
        assert_eq!(form.spine_line().as_deref(), Some("New spine"));
        assert_eq!(
            form.edit().unwrap().spine,
            Some(Some(SpineSource::BookFile))
        );
    });
    bounds(vcx, "edit-spine-line");
    let png = spine_png();
    vcx.update(|_, cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_image(&gpui::Image::from_bytes(
            gpui::ImageFormat::Png,
            png.clone(),
        )))
    });
    open_spine_menu(&view, vcx);
    click_on(vcx, "spine-paste");
    assert_eq!(
        sources.lock().unwrap().last(),
        Some(&SpineSource::Pasted(png))
    );
    update(&view, vcx, |v, _, cx| {
        v.load_spine(SpineSource::File("/images/spine.png".into()), cx)
    });
    settle(vcx);
    assert_eq!(
        sources.lock().unwrap().last(),
        Some(&SpineSource::File("/images/spine.png".into()))
    );
    open_spine_menu(&view, vcx);
    click_on(vcx, "spine-remove");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.edit_form().unwrap().edit().unwrap().spine, None);
    });
    open_spine_menu(&view, vcx);
    click_on(vcx, "spine-file");
    click_on(vcx, "edit-save");
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].1.spine, Some(Some(SpineSource::BookFile)));
}

#[test]
fn remove_spine_of_a_stored_spine_sends_no_spine_and_the_file_item_needs_a_file_spine() {
    let mut cx = TestAppContext::single();
    let dir = std::env::temp_dir().join(format!("ryn-ui-layout-spine-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let thumb = dir.join("1.png");
    std::fs::write(&thumb, spine_png()).unwrap();
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.spine = Some(SpineInfo {
        thumb_path: thumb.clone(),
        origin: SpineOrigin::Chosen,
        width: 96,
        height: 480,
    });
    let fake = Fake::new(vec![detail]);
    let edits = fake.edits.clone();
    let (view, vcx) = edit_sheet(&mut cx, fake);
    open_more(&view, vcx);
    open_spine_menu(&view, vcx);
    assert!(vcx.debug_bounds("spine-file").is_none());
    click_on(vcx, "spine-remove");
    view.read_with(vcx, |v, _| {
        let form = v.edit_form().unwrap();
        assert_eq!(form.spine_line().as_deref(), Some("No spine image"));
    });
    click_on(vcx, "edit-save");
    assert_eq!(edits.lock().unwrap()[0].1.spine, Some(None));
}

/// The voice menu opens over the voice choice with a gap of 6 px, and covers the label
/// "Voice" (`EditDetailsVoice.dc.html`: the menu ends at y 588, the choice starts at
/// y 594).
#[test]
fn the_voice_menu_ends_6_px_over_the_voice_choice() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.voice = BookVoice {
        automatic: Some("en-GB".into()),
        source: Some(VoiceSource::Spelling),
        chosen: None,
    };
    let (view, vcx) = edit_sheet(&mut cx, fake);
    open_more(&view, vcx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(ryn_ui::window::Menu::Voice, cx)
    });
    settle(vcx);
    let choice = bounds(vcx, "edit-voice-choice");
    let menu = bounds(vcx, "voice-menu");
    assert_eq!(
        f(choice.top()) - f(menu.bottom()),
        6.,
        "{menu:?} over {choice:?}"
    );
}

/// The body of the sheet is at most 560 px high with its padding (`EditDetails.dc.html`).
/// After a fetch, the notice comes over the body, and the body keeps 520 px
/// (`EditDetailsFetched.dc.html`, `max-height: 520px`): the sheet grows by the notice
/// and its space of 14 px, less 40 px. Before, the sheet kept its height and the form
/// lost the whole height of the notice.
#[test]
fn the_notice_of_a_fetch_makes_the_sheet_taller_and_the_body_keeps_520_px() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
        Appearance::default(),
        1280.,
        900.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    // With the section open, the form is longer than the body before and after the fetch.
    open_more(&view, vcx);
    let before = bounds(vcx, "edit-sheet");
    let body = bounds(vcx, "edit-body");
    assert_eq!(f(body.size.height), 560., "{body:?}");
    update(&view, vcx, |v, _, cx| {
        let lookup = MetadataLookup {
            sources_used: vec!["openlibrary".into()],
            page_count: Some(904),
            field_sources: std::collections::BTreeMap::from([(
                "pages".into(),
                "Open Library".into(),
            )]),
            ..MetadataLookup::default()
        };
        v.edit_form_mut().unwrap().apply_lookup(&lookup, None);
        v.edit_changed(cx);
    });
    settle(vcx);
    let after = bounds(vcx, "edit-sheet");
    let body = bounds(vcx, "edit-body");
    let notice = bounds(vcx, "edit-fetch-notice");
    assert_eq!(f(body.size.height), 520., "{body:?}");
    assert_eq!(
        f(after.size.height) - f(before.size.height),
        14. + f(notice.size.height) - 40.,
        "{before:?} {after:?} {notice:?}"
    );
}

/// A row of the identifiers (`.idr`) has the 20 px line of `.win`: the row sets only
/// `font-size: 12.5px`. With its padding of 7 px and its top rule, a row is 35 px high,
/// and the last row has a bottom rule too (`HealthEditDetails.dc.html`: rules 35 px apart
/// before "More details"). In the Linux captures of 2026-12-02 the rows had the 17 px line
/// of `.sm` and were 32 px high.
#[test]
fn an_identifier_row_has_the_line_of_the_window() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.identifiers
        .insert("goodreads".into(), "35031085".into());
    let (view, vcx) = edit_sheet(&mut cx, Fake::new(vec![book]));
    open_more(&view, vcx);
    let first = bounds(vcx, "edit-identifier 0");
    let last = bounds(vcx, "edit-identifier 1");
    assert_eq!(f(first.size.height), 35., "{first:?}");
    assert_eq!(f(last.size.height), 36., "{last:?}");
    assert_eq!(f(last.top()), f(first.bottom()), "{first:?} {last:?}");
}

fn new_cover(origin: CoverOrigin) -> CoverImage {
    CoverImage {
        bytes: Vec::new(),
        extension: "jpg".into(),
        width: 882,
        height: 1200,
        origin,
        replaces: Some(CoverSize {
            width: 320,
            height: 500,
        }),
    }
}

fn set_new_cover(
    view: &gpui::Entity<ryn_ui::LibraryWindow>,
    vcx: &mut VisualTestContext,
    origin: CoverOrigin,
) {
    update(view, vcx, |v, _, cx| {
        v.edit_form_mut()
            .unwrap()
            .set_cover(Some(new_cover(origin)), Some("Open Library".into()));
        v.edit_changed(cx);
    });
    settle(vcx);
}

/// A fetched cover shows its sizes under the line of the new cover: the column keeps its
/// gap of 12 px, and the line and the sizes stand 2 px apart (`CoversFetch.dc.html`,
/// `CoversFetchSmaller.dc.html`). Another new cover has only the line, and the column has
/// a gap of 10 px (`EditDetailsFetched.dc.html`). In the Linux captures of 2026-12-02 the
/// column of a fetched cover had the gap of 10 px, and "Identifiers" stood 9 px high.
#[test]
fn the_column_of_a_fetched_cover_keeps_its_gap_of_12_px() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
    );
    set_new_cover(&view, vcx, CoverOrigin::Fetched("openlibrary".into()));
    let line = bounds(vcx, "edit-cover-line");
    let sizes = bounds(vcx, "edit-cover-sizes");
    let change = bounds(vcx, "change-cover");
    assert_eq!(f(sizes.top()) - f(line.bottom()), 2., "{line:?} {sizes:?}");
    assert_eq!(
        f(change.top()) - f(sizes.bottom()),
        12.,
        "{sizes:?} {change:?}"
    );

    set_new_cover(&view, vcx, CoverOrigin::Chosen);
    let line = bounds(vcx, "edit-cover-line");
    let change = bounds(vcx, "change-cover");
    assert_eq!(
        f(change.top()) - f(line.bottom()),
        10.,
        "{line:?} {change:?}"
    );
}

/// `EditDetails.dc.html`: the line "Was … Undo" of a changed field shows at the right of
/// the label line of the field, so a change moves no field under it. Before, the line
/// came under the field at the first key, and the fields below jumped down by a line.
#[test]
fn a_change_moves_no_field_and_its_was_line_is_on_the_label_line() {
    use ryn_api::edit_form::EditField;
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
    );
    settle(vcx);
    let before = bounds(vcx, "edit-well Authors");
    update(&view, vcx, |v, _, cx| {
        let title = "Middlemarch (Norton Critical Edition), a study of provincial life".repeat(2);
        v.edit_form_mut()
            .unwrap()
            .set_text(&EditField::Title, title);
        v.edit_changed(cx);
    });
    settle(vcx);
    let after = bounds(vcx, "edit-well Authors");
    assert_eq!(before, after, "the Authors field stays where it was");

    let was = bounds(vcx, "edit-was Title");
    let input = view.read_with(vcx, |v, _| v.edit_input("title").unwrap());
    let field = input.read_with(vcx, |i, _| i.text_bounds()).unwrap();
    assert!(
        was.bottom() <= field.top(),
        "the line is on the label line, over the field: {was:?} {field:?}"
    );
    assert!(
        f(was.right()) <= f(after.right()) + 0.5,
        "the line ends at the right edge of the column: {was:?} {after:?}"
    );
    assert_eq!(f(was.size.height), 16., "one line: {was:?}");
}

/// The sheet Edit details of Middlemarch, with the tree for screen readers.
fn open_sheet_from_page(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_page(cx, middlemarch_on_shelves());
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    settle(vcx);
    (view, vcx)
}

/// ⌘E in the reader closes the reader and opens Edit details of the book: the Voices dialog
/// of the reader sends the reader there. The page says that the reader closed.
#[test]
fn the_edit_key_in_the_reader_opens_edit_details_and_says_that_the_reader_closed() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(
        &mut cx,
        middlemarch_on_shelves(),
        book,
        chapter,
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    press(vcx, &shortcut("cmd-e"));
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_none()),
        "the reader closed"
    );
    assert!(
        view.read_with(vcx, |v, _| v.edit_open()),
        "Edit details opened"
    );
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Dialog)
            .iter()
            .any(|(_, n)| n.starts_with("Edit details")),
        "the dialog Edit details"
    );
    let heard = said(vcx);
    assert!(
        heard
            .iter()
            .any(|s| s == ryn_text::text!("edit-reader-closed-spoken")),
        "{heard:?}"
    );
}

/// The same for ⌘E on a book of the library: Escape in Edit details gives the focus
/// straight back to the book.
#[test]
fn escape_in_edit_details_of_a_book_of_the_library_never_gives_the_focus_to_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch_on_shelves());
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches the book");
    press(vcx, &shortcut("cmd-e"));
    settle(vcx);
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.edit_open()),
        "the sheet is open"
    );
    let action = first_action(vcx).expect("the first action of the held page");
    vcx.update(|window, _| window.a11y_take_focus_moves());
    press(vcx, "escape");
    settle(vcx);
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    assert!(
        !moves.contains(&action),
        "the focus went to the first action of the page: {moves:?}"
    );
    let book = focused(vcx);
    assert!(
        book.as_ref().is_some_and(
            |(r, n)| *r == Role::Button && n.starts_with("Middlemarch, by George Eliot")
        ),
        "{book:?}"
    );
}

/// The field of an identifier says that it holds an identifier, not only its scheme.
#[test]
fn the_field_of_an_identifier_says_that_it_is_an_identifier() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet_from_page(&mut cx);
    open_more(&view, vcx);
    let nodes = tree(vcx);
    let fields: Vec<String> = with_role(&nodes, Role::TextInput)
        .into_iter()
        .map(|(n, _)| n.label().unwrap_or_default().to_owned())
        .collect();
    assert!(fields.iter().any(|f| f == "Identifier, ISBN"), "{fields:?}");
}

/// Return in Add author adds the name and does not save, and the field says so. The dialog
/// says that the cover column comes after Save.
#[test]
fn the_fields_of_the_lists_and_the_dialog_say_what_return_does() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet_from_page(&mut cx);
    let nodes = tree(vcx);
    for label in ["Add author", "Add genre", "Add tag"] {
        let field = nodes
            .values()
            .find(|n| n.role() == Role::TextInput && n.label() == Some(label))
            .unwrap_or_else(|| panic!("the field {label}"));
        assert_eq!(
            field.description(),
            Some(ryn_text::text!("edit-add-name-hint")),
            "{label}"
        );
    }
    let dialog = nodes
        .values()
        .find(|n| n.role() == Role::Dialog)
        .expect("the dialog");
    let hint = dialog.description().unwrap_or_default();
    assert!(!hint.contains("Save is the last button"), "{hint:?}");
    // The fields of the lists say their own rule (edit-add-name-hint), so the dialog does
    // not repeat it.
    assert!(!hint.contains("Add author"), "{hint:?}");
    assert!(hint.contains("cover"), "{hint:?}");
}

/// Tab out of Add author with a typed name puts the name into the list, and the name is
/// said.
#[test]
fn tab_out_of_add_author_adds_the_typed_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet_from_page(&mut cx);
    assert!(tab_to(vcx, "Add author", 30), "Tab reaches Add author");
    update(&view, vcx, |v, _, cx| {
        let input = v.edit_input("authors").expect("the field Add author");
        input.update(cx, |input, cx| input.set_text("Mira", cx));
    });
    press(vcx, "tab");
    settle(vcx);
    let authors = view.read_with(vcx, |v, _| {
        v.edit_form()
            .and_then(|f| f.names(&ryn_view::edit::Field::Authors))
            .map(<[String]>::to_vec)
            .unwrap_or_default()
    });
    assert!(authors.iter().any(|a| a == "Mira"), "{authors:?}");
    let heard = said(vcx);
    assert!(
        heard.iter().any(|s| s == "Added Mira to the authors"),
        "{heard:?}"
    );
    let now = focused(vcx);
    assert!(
        now.as_ref().is_some_and(|(_, n)| n != "Add author"),
        "the focus moved on: {now:?}"
    );
}

fn open_middlemarch_library(
    cx: &mut TestAppContext,
) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, middlemarch(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The sheet of Middlemarch, with the tree for screen readers.
fn open_sheet(cx: &mut TestAppContext) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_middlemarch_library(cx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    settle(vcx);
    (view, vcx)
}

/// Presses `key` until the focused node passes `wanted`, at most `most` times. False if
/// it never does.
fn key_until(
    vcx: &mut VisualTestContext,
    key: &str,
    wanted: impl Fn(Role, &str) -> bool,
    most: usize,
) -> bool {
    for _ in 0..most {
        if focused(vcx).is_some_and(|(r, n)| wanted(r, &n)) {
            return true;
        }
        press(vcx, key);
    }
    focused(vcx).is_some_and(|(r, n)| wanted(r, &n))
}

/// The dialog of the sheet.
fn dialog_of_sheet_ref(nodes: &HashMap<NodeId, Node>) -> (NodeId, &Node) {
    nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog)
        .map(|(id, n)| (*id, n))
        .expect("the sheet is a dialog")
}

/// The nodes of `role` in the dialog, with their names.
fn in_dialog(nodes: &HashMap<NodeId, Node>, roles: &[Role]) -> Vec<(Node, String)> {
    let (id, _) = dialog_of_sheet_ref(nodes);
    subtree(nodes, id)
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| roles.contains(&n.role()))
        .map(|n| (n.clone(), name(nodes, n)))
        .collect()
}

/// The sheet opens with the focus on Title, not on the ISBN of the cover column.
#[test]
fn the_sheet_opens_with_the_focus_on_the_title() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet(&mut cx);
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Title".to_owned())),
        "the first field of the sheet"
    );
}

/// Each field says its label and its note, not its placeholder ("None", "–"). Otherwise
/// Series, Number in series, Publisher, and Published sound the same.
#[test]
fn each_field_says_its_label_and_not_its_placeholder() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    open_more(&view, vcx);
    let nodes = tree(vcx);
    let fields: Vec<String> = in_dialog(&nodes, &[Role::TextInput, Role::MultilineTextInput])
        .into_iter()
        .map(|(node, _)| node.label().unwrap_or_default().to_owned())
        .collect();
    for label in [
        "Title",
        "Series",
        // An empty number says what a save makes of it.
        "Number in series (1 if you leave it empty)",
        "Publisher",
        "Published",
        "Pages (From the word count)",
        "Description",
        "Identifier, ISBN",
        "Add author",
        // The book has a genre: the field shows no placeholder, and was a silent tab stop.
        "Add genre",
        "Add tag",
    ] {
        assert!(fields.iter().any(|f| f == label), "{label} in {fields:?}");
    }
    assert!(
        !fields.iter().any(|f| f == "None" || f == "–"),
        "a field named by its placeholder: {fields:?}"
    );
}

/// The dialog says its title and its book, and the controls say the labels and the notes of
/// the fields. Otherwise Orca reads each loose text of three words or more as the dialog
/// opens ("Number in series Made from the cover From the word count …").
#[test]
fn the_dialog_says_its_title_and_its_book_and_no_loose_texts() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet(&mut cx);
    let nodes = tree(vcx);
    let (id, node) = dialog_of_sheet_ref(&nodes);
    // The name says the book. The description says where Save is, what Return does in the
    // fields that add a name, and where Tab goes after Save.
    assert_eq!(
        node.label(),
        Some("Edit details of Middlemarch, by George Eliot")
    );
    assert_eq!(
        node.description(),
        Some(ryn_text::text!("edit-dialog-keys"))
    );
    // The text of a field is the field's own (on macOS a line of a field is a label).
    let in_fields: Vec<NodeId> = subtree(&nodes, id)
        .iter()
        .filter(|c| {
            nodes
                .get(c)
                .is_some_and(|n| matches!(n.role(), Role::TextInput | Role::MultilineTextInput))
        })
        .flat_map(|c| subtree(&nodes, *c))
        .collect();
    let loose: Vec<String> = subtree(&nodes, id)
        .iter()
        .filter(|c| !in_fields.contains(c))
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == Role::Label)
        .filter_map(|n| n.label().or(n.value()))
        .filter(|words| words.split_whitespace().count() >= 3)
        .map(str::to_owned)
        .collect();
    assert!(loose.is_empty(), "loose texts: {loose:?}");
}

#[test]
fn an_undo_says_its_field_and_what_it_takes_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.edit_form_mut().unwrap().values.title = "Middlemarch, again".into();
        v.edit_changed(cx);
    });
    settle(vcx);
    let nodes = tree(vcx);
    let undos: Vec<(Node, String)> = in_dialog(&nodes, &[Role::Button])
        .into_iter()
        .filter(|(_, n)| n.starts_with("Undo"))
        .collect();
    assert_eq!(undos.len(), 1, "{undos:?}");
    let (node, label) = &undos[0];
    assert_eq!(label, "Undo the change of the title");
    assert_eq!(node.description(), Some("Was Middlemarch"));
}

/// The button of an author chip says that it removes the author ("Unknown push button"
/// alone says nothing of it). The removal is spoken, and the focus does not fall with the
/// button.
#[test]
fn the_button_of_a_name_says_that_it_removes_it_and_the_removal_is_spoken() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet(&mut cx);
    assert!(
        key_until(
            vcx,
            "tab",
            |r, n| r == Role::Button && n == "Remove George Eliot",
            40
        ),
        "Tab reaches the button of the author"
    );
    press(vcx, "enter");
    assert!(
        said(vcx)
            .iter()
            .any(|s| s == "Removed George Eliot from the authors"),
        "{:?}",
        said(vcx)
    );
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Add author".to_owned())),
        "the focus goes to the field of the authors"
    );
}

/// An author or a tag added with Return is spoken: the chip itself shows without a word.
#[test]
fn a_name_added_to_a_list_is_spoken() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet(&mut cx);
    assert!(
        key_until(
            vcx,
            "tab",
            |r, n| r == Role::TextInput && n == "Add tag",
            40
        ),
        "Tab reaches the field of the tags"
    );
    vcx.simulate_input("poetry");
    settle(vcx);
    press(vcx, "enter");
    assert!(
        said(vcx).iter().any(|s| s == "Added poetry to the tags"),
        "{:?}",
        said(vcx)
    );
}

/// A field with a menu says its label, its value, and whether its menu is open.
#[test]
fn a_field_with_a_menu_says_its_label_and_its_value() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    open_more(&view, vcx);
    let nodes = tree(vcx);
    let buttons: Vec<String> = in_dialog(&nodes, &[Role::Button])
        .into_iter()
        .map(|(_, n)| n)
        .collect();
    assert!(
        buttons.iter().any(|b| b == "Language: English"),
        "{buttons:?}"
    );
    assert!(
        buttons.iter().any(|b| b.starts_with("Voice: ")),
        "{buttons:?}"
    );
    assert!(
        buttons
            .iter()
            .any(|b| b.starts_with("Section in the 3D library: ")),
        "{buttons:?}"
    );
}

/// A menu of a field opens with the focus on its chosen item, which says that it is chosen.
#[test]
fn a_menu_of_a_field_opens_on_its_chosen_item() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    open_more(&view, vcx);
    assert!(
        key_until(
            vcx,
            "tab",
            |r, n| r == Role::Button && n == "Language: English",
            40
        ),
        "Tab reaches Language"
    );
    press(vcx, "enter");
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let item = nodes.get(&focus).expect("the focused item");
    assert_eq!(item.role(), Role::MenuItemRadio, "{:?}", focused(vcx));
    assert_eq!(item.label(), Some("English"));
    assert_eq!(item.toggled(), Some(gpui::accesskit::Toggled::True));
}

/// The end of Fetch metadata is spoken: the notice of the sheet shows without a focus.
#[test]
fn the_end_of_a_fetch_is_spoken() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| {
        let lookup = MetadataLookup {
            sources_used: vec!["openlibrary".into()],
            page_count: Some(904),
            field_sources: BTreeMap::from([("pages".into(), "Open Library".into())]),
            ..MetadataLookup::default()
        };
        let asked = ryn_view::edit::EditBook {
            library: LibraryId("home".into()),
            book: BookId(1),
        };
        v.edit_fetched(&lookup, &asked, cx);
    });
    settle(vcx);
    let said = said(vcx);
    assert!(
        said.iter()
            .any(|s| s.starts_with("Fetched from Open Library.")),
        "{said:?}"
    );
}

/// After the file chooser closes, the new cover is spoken.
#[test]
fn a_new_cover_is_spoken_and_its_undo_says_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| v.set_cover(None, None, cx));
    settle(vcx);
    assert!(said(vcx).iter().any(|s| s == "No cover"), "{:?}", said(vcx));
    let nodes = tree(vcx);
    let undo = in_dialog(&nodes, &[Role::Button])
        .into_iter()
        .find(|(_, n)| n == "Undo the change of the cover")
        .expect("the Undo of the cover");
    assert_eq!(undo.0.description(), Some("No cover"));
}

/// After "Save 2 changes" (a series and its number), the message counts the same 2 changes.
#[test]
fn the_message_after_a_save_says_the_count_of_save() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| {
        let form = v.edit_form_mut().unwrap();
        form.values.series = "Eliot's novels".into();
        form.values.number = "2".into();
        v.edit_changed(cx);
    });
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        in_dialog(&nodes, &[Role::Button])
            .iter()
            .any(|(_, n)| n == "Save 2 changes"),
        "the button Save"
    );
    update(&view, vcx, |v, window, cx| v.save_edit(window, cx));
    settle(vcx);
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(message.as_deref(), Some("Saved 2 changes."));
}

/// Tab goes from the last field to Cancel, then to Save with its count.
#[test]
fn tab_reaches_cancel_and_then_save() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet(&mut cx);
    assert!(
        key_until(vcx, "tab", |r, n| r == Role::Button && n == "Cancel", 60),
        "Tab reaches Cancel"
    );
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Save".to_owned())));
}

/// After Escape closes the sheet, the focus goes back to the page of the book that the
/// sheet edits, not to the window.
#[test]
fn escape_gives_the_focus_back_to_the_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch_library(&mut cx);
    assert!(
        key_until(vcx, "tab", |_, n| n.starts_with("Middlemarch"), 60),
        "Tab reaches Middlemarch"
    );
    press(vcx, &shortcut("cmd-e"));
    // The page loads its book, its first action takes the focus, then the sheet opens.
    settle(vcx);
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::TextInput, "Title".to_owned())));
    press(vcx, "escape");
    settle(vcx);
    let back = focused(vcx);
    assert!(
        back.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.contains("Middlemarch")),
        "{back:?}"
    );
}

#[test]
fn a_save_gives_the_focus_back_to_the_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch_library(&mut cx);
    assert!(
        key_until(vcx, "tab", |_, n| n.starts_with("Middlemarch"), 60),
        "Tab reaches Middlemarch"
    );
    press(vcx, &shortcut("cmd-e"));
    settle(vcx);
    settle(vcx);
    vcx.simulate_input(", again");
    settle(vcx);
    // Return in a field saves, as the default button of the sheet.
    press(vcx, "enter");
    settle(vcx);
    let back = focused(vcx);
    assert!(
        back.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.contains("Middlemarch")),
        "{back:?}"
    );
}

/// Shift-F10 on an author chip in the sheet does not open the menu of the book behind the
/// sheet ("menu Read privately Ctrl+Alt+R."). The sheet keeps the focus.
#[test]
fn the_key_of_the_menu_of_a_book_opens_nothing_behind_the_sheet() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet(&mut cx);
    press(vcx, "shift-f10");
    let nodes = tree(vcx);
    assert!(
        !nodes.values().any(|n| n.role() == Role::Menu),
        "a menu opened behind the sheet"
    );
    assert_eq!(focused(vcx), Some((Role::TextInput, "Title".to_owned())));
}

/// The button of a name says its list and its place in it, so the first Tab after Title
/// names the list of the authors and how many names it holds.
#[test]
fn the_button_of_a_name_says_its_list_and_its_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.edit_form_mut()
            .unwrap()
            .values
            .authors
            .push("Mary Ann Evans".into());
        v.edit_changed(cx);
    });
    settle(vcx);
    assert!(
        key_until(
            vcx,
            "tab",
            |r, n| r == Role::Button && n == "Remove George Eliot",
            40
        ),
        "Tab reaches the button of the author"
    );
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let button = nodes.get(&focus).expect("the focused button");
    assert_eq!(button.description(), Some("Author 1 of 2"));
}

/// When Space removes an author, the node of the focused button stays in the dialog in the
/// frame where the focus moves. Otherwise Orca cannot compare the new focus with the old
/// one, and it reads the window and the dialog again ("Readwyn", "Edit details dialog …")
/// before the field of the authors.
#[test]
fn the_button_of_a_removed_name_stays_in_the_tree_as_the_focus_moves() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet(&mut cx);
    assert!(
        key_until(
            vcx,
            "tab",
            |r, n| r == Role::Button && n == "Remove George Eliot",
            40
        ),
        "Tab reaches the button of the author"
    );
    let button = vcx
        .update(|window, _| window.a11y_focus())
        .expect("the focused button");
    press(vcx, "enter");
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Add author".to_owned())),
        "the focus goes to the field of the authors"
    );
    let nodes = tree(vcx);
    let (id, _) = dialog_of_sheet_ref(&nodes);
    assert!(
        subtree(&nodes, id).contains(&button),
        "the node of the removed button is gone in the frame of the new focus"
    );
    let node = nodes.get(&button).expect("the node of the removed button");
    assert_eq!(node.label(), Some("Remove George Eliot"));
}

/// The name of the number in the series keeps its note while the reader types, because the
/// note is true for each value. Otherwise Orca says the new name "Number in series" after
/// the first digit.
#[test]
fn a_typed_number_in_the_series_keeps_its_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| {
        let form = v.edit_form_mut().unwrap();
        form.values.series = "Eliot's novels".into();
        form.values.number = "2".into();
        v.edit_changed(cx);
    });
    settle(vcx);
    let nodes = tree(vcx);
    let fields: Vec<String> = in_dialog(&nodes, &[Role::TextInput])
        .into_iter()
        .map(|(node, _)| node.label().unwrap_or_default().to_owned())
        .collect();
    assert!(
        fields
            .iter()
            .any(|f| f == "Number in series (1 if you leave it empty)"),
        "{fields:?}"
    );
}

/// Tab goes from "Section in the 3D library" straight to "Change spine", the next control
/// of "More details", with no silent stop between them.
#[test]
fn tab_goes_from_the_section_to_change_spine() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    open_more(&view, vcx);
    assert!(
        key_until(
            vcx,
            "tab",
            |r, n| r == Role::Button && n.starts_with("Section in the 3D library: "),
            40
        ),
        "Tab reaches the section"
    );
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Change spine".to_owned()))
    );
}

/// "More details" is a Tab stop after the description. While it is closed, its fields are
/// not in the Tab order: Tab goes on to Cancel. Return opens it, the button says that it
/// is expanded and keeps the focus, and Tab goes into its first field.
#[test]
fn tab_reaches_more_details_and_its_fields_only_while_it_is_open() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet(&mut cx);
    assert!(
        key_until(
            vcx,
            "tab",
            |r, n| r == Role::Button && n == "More details",
            40
        ),
        "Tab reaches More details"
    );
    assert_eq!(focused_node(vcx).and_then(|n| n.is_expanded()), Some(false));
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Cancel".to_owned())),
        "the fields of the closed section are not in the Tab order"
    );
    press(vcx, "shift-tab");
    press(vcx, "enter");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "More details".to_owned()))
    );
    assert_eq!(focused_node(vcx).and_then(|n| n.is_expanded()), Some(true));
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Publisher".to_owned()))
    );
}

/// A section that closes while the focus is in one of its fields gives the focus to its
/// button: the field is no longer drawn.
#[test]
fn closing_more_details_gives_the_focus_from_its_field_to_its_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    open_more(&view, vcx);
    focus_field(&view, vcx, "publisher");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Publisher".to_owned()))
    );
    open_more(&view, vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "More details".to_owned()))
    );
    assert_eq!(focused_node(vcx).and_then(|n| n.is_expanded()), Some(false));
}

/// While "More details" is closed, its button counts the changes of its fields, on the
/// screen ("More details · 1 change") and for a screen reader ("More details, 1 change").
#[test]
fn closed_more_details_says_the_changes_of_its_fields() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| {
        let form = v.edit_form_mut().unwrap();
        form.values.title = "Middlemarch, again".into();
        form.values.published = "1871".into();
        v.edit_changed(cx);
    });
    settle(vcx);
    let nodes = tree(vcx);
    let button = labeled(&nodes, Role::Button, "More details, 1 change")
        .expect("the button counts the hidden change");
    assert_eq!(button.is_expanded(), Some(false));
    let label = view.read_with(vcx, |v, _| v.edit_form().unwrap().more_label());
    assert_eq!(label, "More details · 1 change");
    open_more(&view, vcx);
    let nodes = tree(vcx);
    let button = labeled(&nodes, Role::Button, "More details").expect("the open button");
    assert_eq!(button.is_expanded(), Some(true));
}

/// An empty field says no placeholder that stands for "no value" ("None", "–", "No
/// description"): "Series entry None." sounds like a field that holds the word "None". A
/// placeholder that says what to type stays.
#[test]
fn an_empty_field_says_no_placeholder_of_no_value() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sheet(&mut cx);
    let nodes = tree(vcx);
    let fields = in_dialog(&nodes, &[Role::TextInput, Role::MultilineTextInput]);
    let series = fields
        .iter()
        .find(|(node, _)| node.label() == Some("Series"))
        .expect("the field Series");
    assert_eq!(series.0.placeholder(), None);
    let placeholders: Vec<&str> = fields
        .iter()
        .filter_map(|(node, _)| node.placeholder())
        .collect();
    for sample in ["None", "–", "No description"] {
        assert!(!placeholders.contains(&sample), "{placeholders:?}");
    }
    assert!(placeholders.contains(&"Add tag"), "{placeholders:?}");
}

/// Each menu of the sheet says the field or the button that opens it, not the heading of
/// its first part: "Fetch a cover menu" sounds like a menu of downloads only, and "Natural
/// menu" names no Voice menu.
#[test]
fn each_menu_of_the_sheet_says_its_field_or_its_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    open_more(&view, vcx);
    for (menu, name) in [
        (Menu::Cover, "Change cover"),
        (Menu::Spine, "Change spine"),
        (Menu::AddIdentifier, "Add identifier"),
        (Menu::Language, "Language"),
        (Menu::Voice, "Voice"),
        (Menu::Section, "Section in the 3D library"),
    ] {
        update(&view, vcx, move |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
        let nodes = tree(vcx);
        let menus: Vec<Option<String>> = nodes
            .values()
            .filter(|n| n.role() == Role::Menu)
            .map(|n| n.label().map(str::to_owned))
            .collect();
        assert_eq!(menus, vec![Some(name.to_owned())], "{menu:?}");
        update(&view, vcx, move |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
    }
}

/// When a save gives a series without a number the number 1, the message says that number.
#[test]
fn the_message_after_a_save_says_the_number_that_the_series_gets() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.edit_form_mut().unwrap().values.series = "Eliot's novels".into();
        v.edit_changed(cx);
    });
    settle(vcx);
    update(&view, vcx, |v, window, cx| v.save_edit(window, cx));
    settle(vcx);
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(
        message.as_deref(),
        Some("Saved 1 change. The number in the series is 1.")
    );
}

/// The text of the chip of an author is no text of its own for a screen reader: the button
/// of the chip says the name ("Remove Thoreau, Henry David"). Orca reads a loose text of
/// three words or more in place of the description of a dialog.
#[test]
fn the_text_of_a_chip_is_not_a_loose_text_of_the_dialog() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.edit_form_mut()
            .unwrap()
            .values
            .authors
            .push("Thoreau, Henry David".into());
        v.edit_changed(cx);
    });
    settle(vcx);
    let nodes = tree(vcx);
    let labels: Vec<String> = in_dialog(&nodes, &[Role::Label])
        .into_iter()
        .map(|(_, words)| words)
        .collect();
    assert!(
        !labels.iter().any(|l| l == "Thoreau, Henry David"),
        "the chip is a loose text: {labels:?}"
    );
    assert!(
        in_dialog(&nodes, &[Role::Button])
            .iter()
            .any(|(_, n)| n == "Remove Thoreau, Henry David"),
        "the button of the chip says the name"
    );
}

/// The menu of a book offers "Edit details… ⌘E", but ⌘E on a book of the library did
/// nothing: it opens the sheet of that book.
#[test]
fn command_e_on_a_book_of_the_library_edits_it() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_victorian_library(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60));
    press(vcx, &shortcut("cmd-e"));
    // The page loads its book, its first action takes the focus, then the sheet opens.
    settle(vcx);
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        nodes.values().any(|n| n.role() == Role::Dialog),
        "the sheet Edit details"
    );
}

/// The description of Edit details does not say the rule of Return in Add author, Add
/// genre, and Add tag: each of these fields says it as it takes the focus.
#[test]
fn the_dialog_leaves_the_rule_of_the_add_fields_to_the_fields() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page_on(
        &mut cx,
        Fake::new(vec![middlemarch_with_genres()]),
        BookTab::Overview,
    );
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    settle(vcx);
    let nodes = tree(vcx);
    let dialog = nodes
        .values()
        .find(|n| n.role() == Role::Dialog)
        .expect("the dialog");
    let hint = dialog.description().unwrap_or_default();
    assert!(hint.starts_with("Return in a field saves."), "{hint:?}");
    assert!(!hint.contains("Add author"), "{hint:?}");
    assert!(hint.contains("After Save"), "{hint:?}");
    let field = nodes
        .values()
        .find(|n| n.role() == Role::TextInput && n.label() == Some("Add tag"))
        .expect("the field Add tag");
    assert_eq!(
        field.description(),
        Some(ryn_text::text!("edit-add-name-hint"))
    );
}
