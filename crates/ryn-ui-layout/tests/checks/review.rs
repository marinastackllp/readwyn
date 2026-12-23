//! The sync review sheet: long notes and highlights stay in the content column.
//!
//! The keyboard and a screen reader in the review: a dialog with a name, its two
//! directions as one Tab stop, its rows, and its buttons.

use crate::common;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{Entity, Keystroke, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::{Screen, SyncPreviewReply};
use ryn_view::sync::{direction_tab_spoken, direction_title};

const QUOTE: &str = "If we had a keen vision and feeling of all ordinary human life, it would be like hearing the grass grow and the squirrel’s heart beat, and we should die of that roar which lies on the other side of silence.";

fn long_note(start: &str) -> String {
    format!("{start} {}", "Eliot on attention: we survive by not noticing, and the novel asks what it would cost to notice everything. ".repeat(3))
}

fn review_fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let version = |note: String| HighlightVersion {
        note: Some(note),
        color: HighlightColor::Yellow,
    };
    fake.sync = Some(SyncPreview {
        id: 1,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Libra Colour".into(),
        rows: vec![SyncRow {
            id: 1,
            book: BookId(1),
            book_title: "Middlemarch".into(),
            item: SyncItem::UpdateHighlight {
                text: QUOTE.into(),
                from: version(long_note("Old:")),
                to: version(long_note("New:")),
                new_words: false,
            },
            target_newer: false,
            target_modified: None,
            moves_back: false,
            device_ahead: false,
        }],
        notes: vec![],
        left_out: vec![],
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        notice: None,
    });
    fake
}

#[test]
fn a_long_changed_note_wraps_inside_the_content_column() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, review_fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(
            PathBuf::from("/Volumes/KOBOeReader"),
            SyncDirection::FromDevice,
            window,
            cx,
        )
    });
    let content = bounds(vcx, "sync-content 1");
    let values = bounds(vcx, "sync-values 1");
    for name in ["sync-values 1", "sync-old 1", "sync-new 1"] {
        let part = bounds(vcx, name);
        assert!(
            part.right() <= content.right(),
            "{name} {part:?} in {content:?}"
        );
    }
    // Each note of about 300 characters takes several lines of 20 px.
    assert!(f(values.size.height) >= 6. * 20., "{values:?}");
    assert!(content.bottom() >= values.bottom());
}

/// The content of a change starts where `SyncReview.dc.html` starts it: 38 px in,
/// a checkbox column of 28 px, the kind column of 128 px, and gaps of 10 px.
#[test]
fn the_content_column_starts_where_the_board_starts_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, review_fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(
            PathBuf::from("/Volumes/KOBOeReader"),
            SyncDirection::FromDevice,
            window,
            cx,
        )
    });
    let row = bounds(vcx, "sync-row 1");
    let content = bounds(vcx, "sync-content 1");
    assert_eq!(
        f(content.left()) - f(row.left()),
        38. + 28. + 10. + 128. + 10.,
        "{content:?} in {row:?}"
    );
}

/// `SyncReviewTo.dc.html`: "“perfunctory” stays on the device; merging deletes nothing."
/// is `serif muted` at the body size (13.5 px on lines of 20 px), not at the size of a
/// highlight (14.5 px on lines of 23 px).
#[test]
fn a_word_that_merging_keeps_is_at_the_body_size() {
    let mut fake = Fake::new(vec![detail(row(
        1,
        "Klara and the Sun",
        &["Kazuo Ishiguro"],
    ))]);
    fake.sync = Some(SyncPreview {
        id: 1,
        direction: SyncDirection::ToDevice,
        device_name: "Kobo Libra Colour".into(),
        rows: vec![SyncRow {
            id: 1,
            book: BookId(1),
            book_title: "Klara and the Sun".into(),
            item: SyncItem::TargetOnlyWord {
                word: "perfunctory".into(),
            },
            target_newer: false,
            target_modified: None,
            moves_back: false,
            device_ahead: false,
        }],
        notes: vec![],
        left_out: vec![],
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        notice: None,
    });
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(
            PathBuf::from("/Volumes/KOBOeReader"),
            SyncDirection::ToDevice,
            window,
            cx,
        )
    });
    // Lines of 20 px (13.5/20), not of the 23 px of a highlight; the font of the tests is
    // wider than the font of the app, so the line can wrap.
    let content = bounds(vcx, "sync-content 1");
    let height = f(content.size.height);
    assert!(height >= 20. && height % 20. == 0., "{content:?}");
}

/// The Sync screen with the review of the changes from the device open.
fn open_review_from_library(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_sync_from_library(cx, fake);
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    (view, vcx)
}

/// A backend with a Kobo whose review applies: the fake of `common` refuses Apply.
struct Applying {
    rows: Vec<BookRow>,
}

impl ryn_api::PartialBackend for Applying {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(self.rows.clone())
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(vec![kobo()])
    }
    fn sync_counts(&self, _: &LibraryId, _: &std::path::Path) -> ApiResult<SyncCounts> {
        Ok(sync_counts())
    }
    fn preview_device_sync(
        &self,
        _: &LibraryId,
        _: &std::path::Path,
        direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        Ok(preview(
            1,
            direction,
            vec![sync_row(1, 1, "Middlemarch", progress_item())],
        ))
    }
    fn apply_device_sync(&self, _: &LibraryId, _: u64, _: &SyncChoices) -> ApiResult<SyncReport> {
        Ok(SyncReport::default())
    }
    fn device_books(&self, _: &LibraryId) -> ApiResult<DeviceContents> {
        Ok(contents())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
}

/// The review of the Sync screen, first from the device, then to the device: the review
/// from the device is kept. The focus is on the tab "Readwyn → Device".
fn open_both_directions(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_review_from_library(cx, sync_fake_with_highlight());
    update(&view, vcx, |v, _, cx| {
        let reply = SyncPreviewReply {
            preview: preview(
                2,
                SyncDirection::ToDevice,
                vec![sync_row(4, 3, "Persuasion", progress_item())],
            ),
            rows: vec![],
            options: DeviceOptions::default(),
        };
        v.state.sync.apply_preview(reply, PathBuf::from(MOUNT));
        cx.notify();
    });
    (view, vcx)
}

/// Return on "Review changes" opens the review, and Escape gives the focus back to "Review
/// changes". With the focus on "Eject device", the reader heard the long line of the
/// device, and a second Return ejected the device.
#[test]
fn escape_in_the_review_of_review_changes_gives_the_focus_back_to_it() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library_with_kobo(&mut cx, sync_fake_with_highlight());
    assert!(
        press_until(vcx, "shift-tab", 12, |role, name| role == Role::Button
            && name == "Review changes"),
        "shift-Tab reaches Review changes"
    );
    press(vcx, "enter");
    let now = focused(vcx);
    assert_eq!(
        now.as_ref().map(|(role, _)| *role),
        Some(Role::Tab),
        "the review has the focus: {now:?}"
    );
    press(vcx, "escape");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Review changes".to_owned()))
    );
}

/// After Apply in the review of "Review changes", the button of the applied direction takes
/// the focus when the result comes, and says that it is up to date. "Eject device" said
/// only the long line of the device and no result.
#[test]
fn apply_in_the_review_of_review_changes_gives_the_focus_to_the_applied_direction() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend: Arc<dyn Backend> = Arc::new(Applying {
        rows: vec![row(1, "Middlemarch", &["George Eliot"])],
    });
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    update(&view, vcx, |v, window, cx| {
        v.review_device_changes(window, cx)
    });
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Tab));
    update(&view, vcx, |v, window, cx| v.apply_sync(window, cx));
    settle(vcx);
    let node = focused_node(vcx).expect("a node has the focus");
    let nodes = tree(vcx);
    assert_eq!(
        (node.role(), name(&nodes, &node)),
        (Role::Button, "Review again".to_owned())
    );
    assert!(
        node.description()
            .is_some_and(|d| d.starts_with("Up to date")),
        "{:?}",
        node.description()
    );
}

/// The line of a book says the kinds of its changes, not only "A Little Life, 17 changes".
#[test]
fn the_line_of_a_book_says_the_kinds_of_its_changes() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review_from_library(&mut cx, sync_fake_with_highlight());
    let nodes = tree(vcx);
    let (_, head) = find_with_id(&nodes, Role::CheckBox, "Middlemarch")
        .unwrap_or_else(|| panic!("no Middlemarch in {:?}", names_of(&nodes, Role::CheckBox)));
    assert_eq!(
        name(&nodes, head),
        "Middlemarch, 2 changes: progress, 1 highlight"
    );
}

/// A change says its book only when the cursor comes to it from another book: right after
/// the head of the same book, a book with one change was heard twice.
#[test]
fn a_change_says_its_book_only_when_the_cursor_comes_from_another_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review_from_library(&mut cx, sync_fake_with_highlight());
    assert!(
        press_until(vcx, "tab", 6, |role, name| role == Role::CheckBox
            && name.starts_with("Middlemarch")),
        "Tab reaches the lines"
    );
    press(vcx, "down");
    let change = focused_node(vcx).expect("a change has the focus");
    assert_eq!(change.description(), None, "Down from the head of its book");
    press(vcx, "down");
    let change = focused_node(vcx).expect("a change has the focus");
    assert_eq!(change.description(), None, "Down from a change of its book");
    press(vcx, "down");
    assert!(
        focused(vcx).is_some_and(|(_, name)| name.starts_with("Silas Marner")),
        "the head of the next book"
    );
    press(vcx, "up");
    let change = focused_node(vcx).expect("a change has the focus");
    assert_eq!(
        change.description(),
        Some("Middlemarch"),
        "Up from the head of another book"
    );
}

/// ← turns the tabs back to the kept review, and its lines follow `TURN_PAUSE` later. A key
/// while the tabs turn shows the lines of the tab first: otherwise a fast Tab goes into the
/// lines of the other direction, and the focus falls back to the tab when the lines change.
#[test]
fn a_key_while_the_tabs_turn_shows_the_lines_of_the_tab_first() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_both_directions(&mut cx);
    let to = ryn_view::sync::direction_tab_spoken(SyncDirection::ToDevice, Some(5));
    assert_eq!(focused(vcx), Some((Role::Tab, to)));
    key_in_one_frame(vcx, "left");
    // Three Tabs before the pause ends: the merge option, "Keep finished books", and the
    // lines. No timer runs in these frames.
    for _ in 0..3 {
        key_in_one_frame(vcx, "tab");
    }
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(role, name)| *role == Role::CheckBox && name.starts_with("Middlemarch")),
        "the focus is on {now:?}"
    );
}

/// The ids of the list of the lines of the open review and of every node in it.
fn line_nodes(vcx: &mut VisualTestContext) -> HashSet<NodeId> {
    let nodes = tree(vcx);
    let mut dialog = HashSet::new();
    if let Some((id, _)) = nodes.iter().find(|(_, n)| n.role() == Role::Dialog) {
        collect_subtree(&nodes, *id, &mut dialog);
    }
    let mut lines = HashSet::new();
    if let Some(list) = dialog
        .iter()
        .find(|id| nodes.get(id).is_some_and(|n| n.role() == Role::List))
    {
        collect_subtree(&nodes, *list, &mut lines);
    }
    lines
}

/// The names of the nodes of `ids`, for the messages of the tests.
fn names(vcx: &mut VisualTestContext, ids: &HashSet<NodeId>) -> Vec<String> {
    let nodes = tree(vcx);
    ids.iter()
        .filter_map(|id| nodes.get(id))
        .map(|n| name(&nodes, n))
        .filter(|n| !n.is_empty())
        .collect()
}

/// As the sheet closes, the card of the direction takes the focus while the sync runs, and
/// its button takes it from the card only after a frame that shows the result. When the
/// button took the focus at once, Orca said "Review 4 changes push button", the count from
/// before the sync, then its new name and the result as changes of the focus, the result
/// twice. Orca 46 says no panel "Device → Readwyn" among the ancestors of a focus whose
/// control before is gone with its sheet.
#[test]
fn apply_gives_the_focus_to_the_card_and_its_button_after_the_result() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend: Arc<dyn Backend> = Arc::new(Applying {
        rows: vec![row(1, "Middlemarch", &["George Eliot"])],
    });
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    update(&view, vcx, |v, window, cx| {
        v.review_device_changes(window, cx)
    });
    assert_eq!(
        focused_described(vcx).map(|(role, _, _)| role),
        Some(Role::Tab)
    );
    // The frame of Apply: the sheet closes, and the sync has not answered yet.
    view.update_in(vcx, |v, window, cx| v.apply_sync(window, cx));
    let card = ryn_view::sync::direction_title(SyncDirection::FromDevice).to_owned();
    let now = focused_described(vcx);
    assert_eq!(
        now.as_ref().map(|(role, name, _)| (*role, name.clone())),
        Some((Role::Group, card.clone())),
        "the card of the direction holds the focus while the sync runs: {now:?}"
    );
    // Each task of the sync and its frame, one by one.
    let mut seen = Vec::new();
    for _ in 0..1000 {
        let more = vcx.executor().tick();
        let focus = focused_described(vcx);
        let nodes = tree(vcx);
        let shown = nodes.values().any(|n| {
            n.role() == Role::Button && n.description().is_some_and(|d| d.starts_with("Up to date"))
        });
        seen.push((focus, shown));
        if !more {
            break;
        }
    }
    settle(vcx);
    let last = focused_described(vcx);
    assert!(
        last.as_ref()
            .is_some_and(|(role, _, description)| *role == Role::Button
                && description
                    .as_deref()
                    .is_some_and(|d| d.starts_with("Up to date"))),
        "the button of the card says the result: {last:?}"
    );
    let on_button = seen.iter().position(|(focus, _)| {
        focus
            .as_ref()
            .is_some_and(|(role, _, _)| *role == Role::Button)
    });
    let Some(on_button) = on_button else {
        panic!("the button never took the focus: {seen:?}");
    };
    for (focus, _) in &seen[on_button..] {
        if let Some((Role::Button, _, description)) = focus {
            assert!(
                description
                    .as_deref()
                    .is_some_and(|d| d.starts_with("Up to date")),
                "the button had the focus with its count from before the sync: {seen:?}"
            );
        }
    }
    assert!(
        seen[..on_button].iter().any(|(focus, shown)| *shown
            && focus
                .as_ref()
                .is_some_and(|(role, name, _)| *role == Role::Group && *name == card)),
        "a frame shows the result while the card holds the focus: {seen:?}"
    );
}

/// The lines of each direction are other nodes: the turn replaces the list. When ← back to
/// the kept review changed each line of the other direction in place, about 250 lines with
/// a new role and a new state, Orca said the three Tabs after it seconds late, or not at
/// all.
#[test]
fn a_turn_of_the_review_replaces_its_lines() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_review_from_library(&mut cx, sync_fake_two_books());
    // The review to the device, with a line of the same row id and the same book place as
    // a line of the review from the device: the review from the device is kept.
    update(&view, vcx, |v, _, cx| {
        let reply = SyncPreviewReply {
            preview: preview(
                2,
                SyncDirection::ToDevice,
                vec![sync_row(1, 3, "Persuasion", progress_item())],
            ),
            rows: vec![],
            options: DeviceOptions::default(),
        };
        v.state.sync.apply_preview(reply, PathBuf::from(MOUNT));
        cx.notify();
    });
    let to = ryn_view::sync::direction_tab_spoken(SyncDirection::ToDevice, Some(5));
    assert_eq!(
        focused_described(vcx).map(|(role, name, _)| (role, name)),
        Some((Role::Tab, to))
    );
    let before = line_nodes(vcx);
    assert!(
        names(vcx, &before).iter().any(|n| n.contains("Persuasion")),
        "{:?}",
        names(vcx, &before)
    );
    press(vcx, "left");
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    let from = ryn_view::sync::direction_tab_spoken(SyncDirection::FromDevice, Some(8));
    assert_eq!(
        focused_described(vcx).map(|(role, name, _)| (role, name)),
        Some((Role::Tab, from))
    );
    let after = line_nodes(vcx);
    assert!(
        names(vcx, &after).iter().any(|n| n.contains("Middlemarch")),
        "{:?}",
        names(vcx, &after)
    );
    let kept: Vec<String> = {
        let both: HashSet<NodeId> = before.intersection(&after).copied().collect();
        names(vcx, &both)
    };
    assert!(
        before.is_disjoint(&after),
        "the turn changed lines in place: {kept:?}"
    );
}

/// The lines of the open review that say a description, other than the focused line: the
/// name and the description of each.
fn described_lines_off_the_cursor(vcx: &mut VisualTestContext) -> Vec<(String, String)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus());
    let mut dialog = HashSet::new();
    if let Some((id, _)) = nodes.iter().find(|(_, n)| n.role() == Role::Dialog) {
        collect_subtree(&nodes, *id, &mut dialog);
    }
    let mut lines = HashSet::new();
    if let Some(list) = dialog
        .iter()
        .find(|id| nodes.get(id).is_some_and(|n| n.role() == Role::List))
    {
        collect_subtree(&nodes, *list, &mut lines);
    }
    lines
        .iter()
        .filter(|id| Some(**id) != focus)
        .filter_map(|id| nodes.get(id))
        .filter_map(|n| n.description().map(|d| (name(&nodes, n), d.to_owned())))
        .collect()
}

/// The Sync screen with the review of the changes from the device open.
fn open_focused_review(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_sync_focused(cx);
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    (view, vcx)
}

/// The tab of the review says the kinds of all the changes of its review, the most frequent
/// first: the reader learns whether the sync brings words without a walk through the books
/// one by one.
#[test]
fn the_tab_of_a_review_says_the_kinds_of_its_changes() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_focused_review(&mut cx);
    assert_eq!(
        description_of_named(vcx, Role::Tab, "Device → Readwyn, 6 changes").as_deref(),
        Some("3 words, 2 changes of the progress, 1 highlight"),
        "the tab says the kinds of its changes"
    );
    // The other direction never showed: its tab has no kinds yet.
    assert_eq!(
        description_of_named(vcx, Role::Tab, "Readwyn → Device"),
        None
    );
}

/// Only the line under the cursor says its book, and only if the cursor came to it from
/// another book. When the line that the cursor left took its book back as its description,
/// Orca said the title between two lines, and ↓ on the last line made the line say its book
/// again.
#[test]
fn only_the_line_under_the_cursor_says_its_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_focused_review(&mut cx);
    assert!(
        press_to(vcx, "tab", 6, Role::CheckBox, "Middlemarch"),
        "Tab reaches the lines: {:?}",
        focused_full(vcx)
    );
    for _ in 0..2 {
        press(vcx, "down");
        let now = focused_full(vcx);
        assert_eq!(
            now.as_ref().and_then(|(_, _, _, d)| d.as_deref()),
            None,
            "a change after a line of its book: {now:?}"
        );
        let off = described_lines_off_the_cursor(vcx);
        assert!(off.is_empty(), "lines off the cursor say a book: {off:?}");
    }
    // End goes from Middlemarch to the last change of Silas Marner: another book.
    press(vcx, "end");
    let now = focused_full(vcx);
    assert_eq!(
        now.as_ref().and_then(|(_, _, _, d)| d.as_deref()),
        Some("Silas Marner"),
        "a change after a line of another book: {now:?}"
    );
    press(vcx, "up");
    press(vcx, "down");
    let now = focused_full(vcx);
    assert_eq!(now.as_ref().and_then(|(_, _, _, d)| d.as_deref()), None);
    let off = described_lines_off_the_cursor(vcx);
    assert!(off.is_empty(), "lines off the cursor say a book: {off:?}");
    // ↓ on the last line: the cursor stays, and the line does not say its book again.
    press(vcx, "down");
    let again = focused_full(vcx);
    assert_eq!(
        again.as_ref().map(|(id, _, _, _)| *id),
        now.as_ref().map(|(id, _, _, _)| *id)
    );
    assert_eq!(
        again.as_ref().and_then(|(_, _, _, d)| d.as_deref()),
        None,
        "↓ on the last line: {again:?}"
    );
}

/// A change says its field, then its kind in words, not "Add Progress: 1%".
#[test]
fn a_change_says_its_field_then_its_kind_in_words() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_focused_review(&mut cx);
    assert!(press_to(vcx, "tab", 6, Role::CheckBox, "Middlemarch"));
    press(vcx, "down");
    let said = focused_full(vcx)
        .map(|(_, _, said, _)| said)
        .unwrap_or_default();
    assert_eq!(said, "Progress, new: 1%");
    press(vcx, "down");
    let said = focused_full(vcx)
        .map(|(_, _, said, _)| said)
        .unwrap_or_default();
    assert_eq!(said, "Word, new: ineffable");
}

/// The Sync screen with the review of the changes from the device open.
fn open_review(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_sync(cx, fake);
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    (view, vcx)
}

/// A Kobo with a review of two books: Middlemarch with two changes, then Silas Marner with
/// one.
fn two_books_fake() -> Fake {
    let mut fake = sync_fake();
    let mut silas = middlemarch_progress(3);
    silas.book = BookId(2);
    silas.book_title = "Silas Marner".into();
    if let Some(preview) = fake.sync.as_mut() {
        preview.rows.push(silas);
    }
    fake
}

/// `SyncReview.dc.html`: a change of a value is 32 px high: a line of 20 px with 6 px over
/// and under it. The boxes of the values do not make the line higher.
#[test]
fn a_change_of_a_value_is_32_px_high() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, two_books_fake());
    let row = bounds(vcx, "sync-row 3");
    assert_eq!(f(row.size.height), 32., "{row:?}");
}

#[test]
fn the_review_is_a_dialog_with_its_title_and_its_device() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake());
    let nodes = tree(vcx);
    let dialog = nodes
        .values()
        .find(|n| n.role() == Role::Dialog)
        .expect("the review is a dialog");
    assert_eq!(dialog.label(), Some("Review the sync"));
    assert!(
        dialog
            .description()
            .is_some_and(|d| d.contains("Kobo Clara 2E")),
        "{:?}",
        dialog.description()
    );
}

/// The two directions of the review are one Tab stop, and the review opens with the focus
/// on the chosen direction. Tab leaves the tabs for the options.
#[test]
fn the_review_opens_on_its_direction_and_the_directions_are_one_tab_stop() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake());
    let from = direction_title(SyncDirection::FromDevice);
    let (role, said) = focused(vcx).expect("the review has the focus");
    assert_eq!(role, Role::Tab, "the focus is on {said:?}");
    assert_eq!(said, format!("{from}, 8 changes"));
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus());
    let chosen = focus
        .and_then(|f| nodes.get(&f))
        .and_then(|n| n.is_selected());
    assert_eq!(chosen, Some(true), "the focused tab is the chosen one");
    press(vcx, "tab");
    let next = focused(vcx);
    assert!(
        next.as_ref().is_some_and(|(role, _)| *role != Role::Tab),
        "Tab goes past the other direction: {next:?}"
    );
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Tab, format!("{from}, 8 changes")))
    );
}

#[test]
fn an_arrow_key_on_the_directions_asks_for_the_other_direction() {
    let mut cx = TestAppContext::single();
    let fake = sync_fake();
    let calls = fake.call_order.clone();
    let (_view, vcx) = open_review(&mut cx, fake);
    calls.lock().unwrap().clear();
    press(vcx, "right");
    let asked = calls.lock().unwrap().clone();
    assert!(
        asked.contains(&"list_books"),
        "→ asks for no review: {asked:?}"
    );
}

/// "Keep finished books" and the merge option of the review each say what they do, as on
/// the Sync screen.
#[test]
fn the_options_of_the_review_say_what_they_do() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake());
    let nodes = tree(vcx);
    let boxes = names_of(&nodes, Role::CheckBox);
    let (_, keep) = find_with_id(&nodes, Role::CheckBox, "Keep finished books")
        .unwrap_or_else(|| panic!("no Keep finished books in {boxes:?}"));
    let said = keep.description().unwrap_or_default();
    assert!(
        said.contains("100% read"),
        "Keep finished books says {said:?}"
    );
    let (_, merge) = find_with_id(&nodes, Role::CheckBox, "Merge highlights")
        .unwrap_or_else(|| panic!("no merge option in {boxes:?}"));
    let said = merge.description().unwrap_or_default();
    assert!(said.contains("replaces"), "the merge option says {said:?}");
}

/// The lines are one Tab stop, a list: Tab goes from the options to the line under the
/// cursor, then to Cancel. With a Tab stop for each book and each change, Apply was 245
/// changes away, and the speech fell behind the Tabs.
#[test]
fn the_lines_of_the_review_are_one_tab_stop_between_the_options_and_cancel() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake());
    let mut stops = Vec::new();
    for _ in 0..4 {
        press(vcx, "tab");
        stops.push(focused(vcx));
    }
    let line = stops[2].clone();
    assert!(
        line.as_ref()
            .is_some_and(|(role, name)| *role == Role::CheckBox
                && name.starts_with("Middlemarch, 2 changes")),
        "the third stop is the line of the book: {stops:?}"
    );
    assert_eq!(
        stops[3],
        Some((Role::Button, "Cancel".to_owned())),
        "{stops:?}"
    );
    press(vcx, "shift-tab");
    let node = focused_node(vcx).expect("the line has the focus");
    assert_eq!(node.toggled(), Some(Toggled::True));
    assert_eq!(node.size_of_set(), Some(3));
    let nodes = tree(vcx);
    let list = nodes
        .values()
        .find(|n| n.role() == Role::List)
        .expect("the lines are a list");
    assert_eq!(list.label(), Some("Changes"));
}

/// The arrow keys move the cursor of the lines, and Space ticks the line under it. A change
/// says its kind, what changes, and its state.
#[test]
fn the_arrow_keys_move_along_the_lines_and_space_ticks_one() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_review(&mut cx, sync_fake());
    assert!(
        tab_until(vcx, 6, |role, name| role == Role::CheckBox
            && name.starts_with("Middlemarch")),
        "Tab reaches the lines"
    );
    press(vcx, "down");
    let (role, said) = focused(vcx).expect("a line has the focus");
    assert_eq!(role, Role::CheckBox);
    assert!(said.contains("18% to 22%"), "the change says {said:?}");
    assert_eq!(
        focused_node(vcx).and_then(|n| n.position_in_set()),
        Some(1),
        "the second line of three"
    );
    press(vcx, "space");
    assert_eq!(
        focused_node(vcx).and_then(|n| n.toggled()),
        Some(Toggled::False)
    );
    let ticked = view.read_with(vcx, |v, _| {
        v.state.sync.dialog.as_ref().map(|d| d.selected_count())
    });
    assert_eq!(ticked, Some(1));
    press(vcx, "up");
    let book = focused_node(vcx).expect("the book has the focus");
    assert_eq!(book.toggled(), Some(Toggled::Mixed));
    press(vcx, "end");
    assert_eq!(focused_node(vcx).and_then(|n| n.position_in_set()), Some(2));
}

/// The focus stays on the button until the sheet opens: a review that moved the focus to
/// its sheet before the device was read, and then did not open, left the focus on nothing.
#[test]
fn a_review_that_does_not_open_leaves_the_focus_on_its_button() {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake();
    fake.sync = None;
    let (_view, vcx) = open_sync(&mut cx, fake);
    assert!(
        tab_until(vcx, 40, |role, name| role == Role::Button
            && name.starts_with("Review 8 changes")),
        "Tab reaches Review 8 changes"
    );
    press(vcx, "enter");
    let now = focused(vcx);
    assert!(
        now.as_ref().is_some_and(
            |(role, name)| *role == Role::Button && name.starts_with("Review 8 changes")
        ),
        "the focus is on {now:?}"
    );
}

/// After Escape or Apply, the focus does not fall to the window: Escape gives it back to
/// the button that opened the review.
#[test]
fn escape_gives_the_focus_back_to_the_button_of_the_review() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sync(&mut cx, sync_fake());
    assert!(
        tab_until(vcx, 40, |role, name| role == Role::Button
            && name.starts_with("Review 8 changes")),
        "Tab reaches Review 8 changes"
    );
    press(vcx, "enter");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Tab));
    press(vcx, "escape");
    let back = focused(vcx);
    assert!(
        back.as_ref().is_some_and(
            |(role, name)| *role == Role::Button && name.starts_with("Review 8 changes")
        ),
        "the focus is on {back:?}"
    );
}

/// Page Down goes to the next book, and Page Up back to the book before, so that the reader
/// does not go through 245 changes one arrow press at a time.
#[test]
fn page_down_and_page_up_move_from_book_to_book_in_the_review() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, two_books_fake());
    assert!(
        tab_until(vcx, 6, |role, name| role == Role::CheckBox
            && name.starts_with("Middlemarch")),
        "Tab reaches the lines"
    );
    press(vcx, "pagedown");
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(role, name)| *role == Role::CheckBox && name.starts_with("Silas Marner")),
        "Page Down goes to the next book: {now:?}"
    );
    press(vcx, "pageup");
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(role, name)| *role == Role::CheckBox && name.starts_with("Middlemarch")),
        "Page Up goes back to the book before: {now:?}"
    );
}

/// A change of the review says its change in words, and its book after its state, not "Add
/// · Progress: None to 0% · ~p. 1".
#[test]
fn a_change_of_the_review_says_its_book_and_its_values_in_words() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake());
    assert!(
        tab_until(vcx, 6, |role, name| role == Role::CheckBox
            && name.starts_with("Middlemarch")),
        "Tab reaches the lines"
    );
    press(vcx, "down");
    let node = focused_node(vcx).expect("a change has the focus");
    let nodes = tree(vcx);
    let said = name(&nodes, &node);
    assert_eq!(said, "Progress, changed: 18% to 22%, about page 196");
    // Down from the head of Middlemarch stays in its book, so the line does not say the
    // book again. Another test of this file checks the book after a move from another book.
    assert_eq!(node.description(), None);
}

/// A Kobo with 8 changes from the device and 5 to it. Its review from the device has the
/// changes of Middlemarch.
fn middlemarch_review_fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    let count = |changes, books| ChangeCount { changes, books };
    fake.counts = Some(SyncCounts {
        from_device: count(8, 3),
        to_device: count(5, 4),
    });
    fake.sync = Some(preview(
        1,
        SyncDirection::FromDevice,
        vec![
            progress_row(1, 1, "Middlemarch"),
            progress_row(2, 1, "Middlemarch"),
        ],
    ));
    fake
}

/// The review of the Sync screen, first from the device, then to the device: the review
/// from the device is kept. The focus is on the tab "Readwyn → Device".
fn open_both_directions_of(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
    });
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    // The fake reads every direction as the review from the device: the review to the
    // device comes as the reply of its read.
    update(&view, vcx, |v, _, cx| {
        let reply = SyncPreviewReply {
            preview: preview(
                2,
                SyncDirection::ToDevice,
                vec![progress_row(3, 2, "Persuasion")],
            ),
            rows: vec![],
            options: DeviceOptions::default(),
        };
        v.state.sync.apply_preview(reply, PathBuf::from(MOUNT));
        cx.notify();
    });
    (view, vcx)
}

/// The role and the name of each node of the review in the order of the tree, without
/// its tabs and the nodes in them: what a screen reader gets besides the tabs.
fn review_without_tabs(vcx: &mut VisualTestContext) -> Vec<(Role, String)> {
    let nodes = tree(vcx);
    let Some(dialog) = nodes.values().find(|n| n.role() == Role::Dialog) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut stack: Vec<NodeId> = dialog.children().iter().rev().copied().collect();
    while let Some(id) = stack.pop() {
        let Some(node) = nodes.get(&id) else {
            continue;
        };
        if node.role() == Role::Tab {
            continue;
        }
        out.push((node.role(), name(&nodes, node)));
        stack.extend(node.children().iter().rev().copied());
    }
    out
}

fn says(review: &[(Role, String)], title: &str) -> bool {
    review.iter().any(|(_, said)| said.contains(title))
}

/// ← from "Readwyn → Device" back to "Device → Readwyn", a review that showed before: the
/// frame of the key moves the focus to the tab and changes nothing else of the review. The
/// lines follow in the next frame, without a read of the device. When the focus moved in
/// the same update of the tree as the 245 lines of that review, Orca 46 named the tab only
/// after the events of every line, 3.6 seconds after the key.
#[test]
fn the_focus_moves_to_a_kept_tab_in_a_frame_without_its_lines() {
    let mut cx = TestAppContext::single();
    let fake = middlemarch_review_fake();
    let calls = fake.call_order.clone();
    let (_view, vcx) = open_both_directions_of(&mut cx, fake);
    let from = direction_tab_spoken(SyncDirection::FromDevice, Some(8));
    let to = direction_tab_spoken(SyncDirection::ToDevice, Some(5));
    assert_eq!(focused(vcx), Some((Role::Tab, to)));
    let before = review_without_tabs(vcx);
    assert!(says(&before, "Persuasion"), "{before:?}");
    assert!(!says(&before, "Middlemarch"), "{before:?}");
    calls.lock().unwrap().clear();

    // One frame: the key, and the draw at the end of its update.
    vcx.update(|window, cx| {
        window.dispatch_keystroke(Keystroke::parse("left").expect("a key"), cx);
    });
    assert_eq!(
        focused(vcx),
        Some((Role::Tab, from.clone())),
        "the frame of the key moves the focus to the tab"
    );
    assert_eq!(
        review_without_tabs(vcx),
        before,
        "the frame of the move of the focus changes nothing of the review but its tabs"
    );

    // The next frame: the lines of the kept review.
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::Tab, from)));
    let after = review_without_tabs(vcx);
    assert!(says(&after, "Middlemarch"), "{after:?}");
    assert!(!says(&after, "Persuasion"), "{after:?}");
    let asked = calls.lock().unwrap().clone();
    assert!(
        !asked.contains(&"list_books"),
        "← read the device again: {asked:?}"
    );
}

/// A Kobo whose review from the device has two changes of Middlemarch.
fn two_changes_fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        firmware: Some("4.41.23145".into()),
        key: Some("kobo:1".into()),
        free_bytes: Some(11_200_000_000),
        book_count: Some(34),
        ..Default::default()
    }];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    let count = |changes, books| ChangeCount { changes, books };
    fake.counts = Some(SyncCounts {
        from_device: count(2, 1),
        to_device: count(0, 0),
    });
    fake.sync = Some(SyncPreview {
        id: 1,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![
            progress_row(1, 1, "Middlemarch"),
            progress_row(2, 1, "Middlemarch"),
        ],
        notes: vec![],
        left_out: vec![],
        left_out_rows: vec![],
        unread_highlights: vec![],
        notice: None,
    });
    fake
}

/// A line of the review holds no text of its own. At each move of the focus in the review,
/// Orca sorts every text of the dialog by its place. With the drawn kind, values, and hints
/// of 245 lines as texts, about 600, which each line already says as its name, Orca said
/// the tab and the line that Tab reached more than 2 seconds late.
#[test]
fn a_line_of_the_review_of_a_sync_holds_no_text_of_its_own() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        two_changes_fake(),
        Appearance::default(),
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
    });
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    let nodes = tree(vcx);
    let lines_name = ryn_text::text!("sync-review-lines");
    let (list, _) = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::List && n.label() == Some(lines_name))
        .expect("the list of the lines of the review");
    let lines: Vec<&Node> = inside(&nodes, *list)
        .iter()
        .filter_map(|id| nodes.get(id))
        .filter(|n| matches!(n.role(), Role::CheckBox | Role::ListItem))
        .collect();
    assert!(
        lines.len() >= 3,
        "the line of the book and its two changes: {}",
        lines.len()
    );
    let texts: Vec<String> = inside(&nodes, *list)
        .iter()
        .filter_map(|id| nodes.get(id))
        .filter(|n| n.role() == Role::Label)
        .map(|n| name(&nodes, n))
        .collect();
    assert!(
        texts.is_empty(),
        "the lines hold texts that their names say: {texts:?}"
    );
    assert!(
        lines.iter().all(|n| n.label().is_some()),
        "each line says its words as its name"
    );
}

/// The Sync screen with the review of the changes from the device open.
fn open_two_books_review(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_two_books_with_review(cx);
    update(&view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    (view, vcx)
}

/// True if a node of the tree has `words` in its name or its value.
fn tree_says(vcx: &mut VisualTestContext, words: &str) -> bool {
    tree(vcx).values().any(|n| {
        n.label().is_some_and(|l| l.contains(words)) || n.value().is_some_and(|v| v.contains(words))
    })
}

/// Escape on the review of a sync closes the review, and the Sync screen stays.
#[test]
fn escape_on_the_review_of_a_sync_stays_on_the_sync_screen() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books_review(&mut cx);
    assert!(view.read_with(vcx, |v, _| v.state.sync.dialog.is_some()));
    press(vcx, "escape");
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.sync.dialog.is_none()));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Sync);
}

/// The first → to "Readwyn → Device", which never showed, reads the device. The tab takes
/// the focus in the frame of the key, and the toast says nothing while the tabs wait for
/// the read: otherwise Orca says only the toast "Reading the device…".
#[test]
fn the_first_turn_of_the_review_moves_the_focus_before_the_read() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_books_review(&mut cx);
    let from = ryn_view::sync::direction_tab_spoken(SyncDirection::FromDevice, Some(8));
    let to = ryn_view::sync::direction_tab_spoken(SyncDirection::ToDevice, Some(5));
    assert_eq!(focused(vcx), Some((Role::Tab, from)));
    key_in_one_frame(vcx, "right");
    assert_eq!(
        focused(vcx),
        Some((Role::Tab, to)),
        "the frame of the key moves the focus to the tab"
    );
    assert!(
        !tree_says(vcx, "Reading the device"),
        "the toast of the read says nothing"
    );
}

/// ← back to a kept review moves the focus to its tab, and its lines follow after a pause:
/// when the 245 lines followed in the very next frame, Orca named the tab late, or not at
/// all.
#[test]
fn the_lines_of_a_kept_review_follow_its_tab_after_a_pause() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books_review(&mut cx);
    // The fake reads every direction as the review from the device: the review to the
    // device comes as the reply of its read.
    update(&view, vcx, |v, _, cx| {
        let reply = ryn_view::state::SyncPreviewReply {
            preview: preview(
                2,
                SyncDirection::ToDevice,
                vec![progress_row(3, 2, "Persuasion")],
            ),
            rows: vec![],
            options: DeviceOptions::default(),
        };
        v.state.sync.apply_preview(reply, PathBuf::from(MOUNT));
        cx.notify();
    });
    let before = review_without_tabs(vcx);
    assert!(
        before.iter().any(|(_, n)| n.contains("Persuasion")),
        "{before:?}"
    );
    key_in_one_frame(vcx, "left");
    settle(vcx);
    let from = ryn_view::sync::direction_tab_spoken(SyncDirection::FromDevice, Some(8));
    assert_eq!(focused(vcx), Some((Role::Tab, from)));
    assert_eq!(
        review_without_tabs(vcx),
        before,
        "the lines wait while the screen reader names the tab"
    );
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    let after = review_without_tabs(vcx);
    assert!(
        after.iter().any(|(_, n)| n.contains("Middlemarch")),
        "{after:?}"
    );
}
