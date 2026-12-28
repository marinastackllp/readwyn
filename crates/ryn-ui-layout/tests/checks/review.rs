use crate::common;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::SyncPreviewReply;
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
    let changed = SyncItem::UpdateHighlight {
        text: QUOTE.into(),
        from: version(long_note("Old:")),
        to: version(long_note("New:")),
        new_words: false,
    };
    let rows = vec![sync_row(1, 1, "Middlemarch", changed)];
    fake.sync = Some(preview(1, SyncDirection::FromDevice, rows));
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
    assert!(f(values.size.height) >= 6. * 20., "{values:?}");
    assert!(content.bottom() >= values.bottom());
}

#[test]
fn a_new_colour_has_its_own_line_under_the_changed_note() {
    let mut fake = review_fake();
    let rows = &mut fake.sync.as_mut().expect("a preview").rows;
    if let SyncItem::UpdateHighlight { from, .. } = &mut rows[0].item {
        from.color = HighlightColor::Blue;
    }
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, fake);
    let content = bounds(vcx, "sync-content 1");
    for (note, colour) in [
        ("sync-kind 1", "sync-kind 1.1"),
        ("sync-content 1", "sync-content 1.1"),
    ] {
        assert_eq!(bounds(vcx, note).left(), bounds(vcx, colour).left());
        assert!(bounds(vcx, colour).top() >= content.bottom(), "{colour}");
    }
    let row = bounds(vcx, "sync-row 1");
    assert!(bounds(vcx, "sync-content 1.1").bottom() <= row.bottom());
}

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

#[test]
fn a_word_that_merging_keeps_is_at_the_body_size() {
    let mut fake = Fake::new(vec![detail(row(
        1,
        "Klara and the Sun",
        &["Kazuo Ishiguro"],
    ))]);
    let kept = SyncItem::TargetOnlyWord {
        word: "perfunctory".into(),
    };
    let rows = vec![sync_row(1, 1, "Klara and the Sun", kept)];
    fake.sync = Some(preview(1, SyncDirection::ToDevice, rows));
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
    let content = bounds(vcx, "sync-content 1");
    let height = f(content.size.height);
    assert!(height >= 20. && height % 20. == 0., "{content:?}");
}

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

#[derive(Default)]
struct TwoWays {
    applied: AtomicBool,
    previews: Mutex<Vec<SyncDirection>>,
}

impl PartialBackend for TwoWays {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(vec![row(1, "Middlemarch", &["George Eliot"])])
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
        let mut counts = sync_counts();
        if self.applied.load(Ordering::SeqCst) {
            counts.from_device = ChangeCount::default();
        }
        Ok(counts)
    }
    fn preview_device_sync(
        &self,
        _: &LibraryId,
        _: &std::path::Path,
        direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        self.previews.lock().unwrap().push(direction);
        let (id, book, title) = match direction {
            SyncDirection::FromDevice => (1, 1, "Middlemarch"),
            SyncDirection::ToDevice => (2, 3, "Persuasion"),
        };
        let rows = vec![sync_row(1, book, title, progress_item())];
        Ok(preview(id, direction, rows))
    }
    fn apply_device_sync(&self, _: &LibraryId, _: u64, _: &SyncChoices) -> ApiResult<SyncReport> {
        self.applied.store(true, Ordering::SeqCst);
        Ok(SyncReport::default())
    }
    fn device_books(&self, _: &LibraryId) -> ApiResult<DeviceContents> {
        Ok(contents())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
}

fn open_review_of_two_ways(
    cx: &mut TestAppContext,
    backend: Arc<TwoWays>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    update(&view, vcx, |v, window, cx| {
        v.review_device_changes(window, cx)
    });
    (view, vcx)
}

fn open_both_directions(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_review(cx, fake);
    update(&view, vcx, |v, _, cx| {
        let rows = vec![sync_row(1, 3, "Persuasion", progress_item())];
        let reply = SyncPreviewReply {
            preview: preview(2, SyncDirection::ToDevice, rows),
            rows: vec![],
            options: DeviceOptions::default(),
        };
        v.state.sync.apply_preview(reply, PathBuf::from(MOUNT));
        cx.notify();
    });
    (view, vcx)
}

#[test]
fn the_line_of_a_book_says_the_kinds_of_its_changes() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake_with_highlight());
    let nodes = tree(vcx);
    let (_, head) = find_with_id(&nodes, Role::CheckBox, "Middlemarch")
        .unwrap_or_else(|| panic!("no Middlemarch in {:?}", names_of(&nodes, Role::CheckBox)));
    assert_eq!(
        name(&nodes, head),
        "Middlemarch, 2 changes: progress, 1 highlight"
    );
}

#[test]
fn a_key_while_the_tabs_turn_shows_the_lines_of_the_tab_first() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_both_directions(&mut cx, sync_fake_with_highlight());
    let to = direction_tab_spoken(SyncDirection::ToDevice, Some(5));
    assert_eq!(focused(vcx), Some((Role::Tab, to)));
    key_in_one_frame(vcx, "left");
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

fn names(vcx: &mut VisualTestContext, ids: &HashSet<NodeId>) -> Vec<String> {
    let nodes = tree(vcx);
    ids.iter()
        .filter_map(|id| nodes.get(id))
        .map(|n| name(&nodes, n))
        .filter(|n| !n.is_empty())
        .collect()
}

#[test]
fn apply_gives_the_focus_to_the_card_and_its_button_after_the_result() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_review_of_two_ways(&mut cx, Arc::default());
    assert_eq!(
        focused_described(vcx).map(|(role, _, _)| role),
        Some(Role::Tab)
    );
    view.update_in(vcx, |v, window, cx| v.apply_sync(window, cx));
    let card = direction_title(SyncDirection::FromDevice).to_owned();
    let now = focused_described(vcx);
    assert_eq!(
        now.as_ref().map(|(role, name, _)| (*role, name.clone())),
        Some((Role::Group, card.clone())),
        "the card of the direction holds the focus while the sync runs: {now:?}"
    );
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
            .is_some_and(|(role, name, description)| *role == Role::Button
                && name == "Review again"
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

#[test]
fn a_turn_of_the_review_replaces_its_lines() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_both_directions(&mut cx, sync_fake_two_books());
    let to = direction_tab_spoken(SyncDirection::ToDevice, Some(5));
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
    let from = direction_tab_spoken(SyncDirection::FromDevice, Some(8));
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

fn described_lines_off_the_cursor(vcx: &mut VisualTestContext) -> Vec<(String, String)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus());
    let lines = line_nodes(vcx);
    lines
        .iter()
        .filter(|id| Some(**id) != focus)
        .filter_map(|id| nodes.get(id))
        .filter_map(|n| n.description().map(|d| (name(&nodes, n), d.to_owned())))
        .collect()
}

#[test]
fn the_tab_of_a_review_says_the_kinds_of_its_changes() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake_with_words());
    assert_eq!(
        description_of_named(vcx, Role::Tab, "Device → Readwyn, 6 changes").as_deref(),
        Some("3 words, 2 changes of the progress, 1 highlight"),
        "the tab says the kinds of its changes"
    );
    assert_eq!(
        description_of_named(vcx, Role::Tab, "Readwyn → Device"),
        None
    );
}

#[test]
fn only_the_line_under_the_cursor_says_its_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake_with_words());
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
    press(vcx, "end");
    let now = focused_full(vcx);
    assert_eq!(
        now.as_ref().and_then(|(_, _, _, d)| d.as_deref()),
        Some("Silas Marner"),
        "a change after a line of another book: {now:?}"
    );
    for _ in 0..3 {
        press(vcx, "up");
    }
    let now = focused_full(vcx);
    assert_eq!(
        now.as_ref().and_then(|(_, _, _, d)| d.as_deref()),
        Some("Middlemarch"),
        "↑ from the head of another book: {now:?}"
    );
    for _ in 0..3 {
        press(vcx, "down");
    }
    let now = focused_full(vcx);
    assert_eq!(now.as_ref().and_then(|(_, _, _, d)| d.as_deref()), None);
    let off = described_lines_off_the_cursor(vcx);
    assert!(off.is_empty(), "lines off the cursor say a book: {off:?}");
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
fn the_options_of_the_review_say_what_on_and_off_do() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake());
    for (option, on, off) in [
        (
            "Keep finished books",
            "On keeps the books that are 100% read in the library finished",
            "Off takes them from the Kobo",
        ),
        (
            "Merge highlights, notes and words",
            "On keeps the highlights, notes and words that only the library has.",
            "Off replaces them, so each book in the library ends up exactly like on the Kobo.",
        ),
    ] {
        let said = description_of_named(vcx, Role::CheckBox, option).unwrap_or_default();
        assert!(said.starts_with(on), "{option} says {said:?}");
        assert!(said.contains(off), "{option} says {said:?}");
    }
}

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

#[test]
fn the_keys_move_along_the_lines_and_space_ticks_one() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, two_books_fake());
    assert!(
        tab_until(vcx, 6, |role, name| role == Role::CheckBox
            && name.starts_with("Middlemarch")),
        "Tab reaches the lines"
    );
    press(vcx, "down");
    let (role, said) = focused(vcx).expect("a line has the focus");
    assert_eq!(role, Role::CheckBox);
    assert!(said.contains("18% to 22%"), "the change says {said:?}");
    let line = |vcx: &mut VisualTestContext| {
        let node = focused_node(vcx).expect("a line has the focus");
        (node.position_in_set(), node.toggled())
    };
    assert_eq!(line(vcx), (Some(1), Some(Toggled::True)));
    assert!(names_of_role(vcx, Role::Button).contains(&"Apply 3 changes".to_owned()));
    press(vcx, "space");
    assert_eq!(line(vcx), (Some(1), Some(Toggled::False)));
    let buttons = names_of_role(vcx, Role::Button);
    assert!(
        buttons.contains(&"Apply 2 changes".to_owned()),
        "{buttons:?}"
    );
    press(vcx, "down");
    assert_eq!(line(vcx), (Some(2), Some(Toggled::True)), "the next change");
    press(vcx, "pageup");
    assert_eq!(line(vcx), (Some(0), Some(Toggled::Mixed)), "the book");
    press(vcx, "pagedown");
    assert_eq!(line(vcx), (Some(3), Some(Toggled::True)), "the next book");
    press(vcx, "end");
    assert_eq!(line(vcx), (Some(4), Some(Toggled::True)), "the last line");
}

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

#[test]
fn a_change_of_the_review_says_its_field_and_its_values_in_words() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake());
    assert!(
        tab_until(vcx, 6, |role, name| role == Role::CheckBox
            && name.starts_with("Middlemarch")),
        "Tab reaches the lines"
    );
    press(vcx, "down");
    assert_eq!(
        focused(vcx).map(|(_, said)| said).as_deref(),
        Some("Progress, changed: 18% to 22%, about page 196")
    );
}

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

#[test]
fn the_first_turn_of_the_review_moves_the_focus_before_the_read() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review_of_two_ways(&mut cx, Arc::default());
    let from = direction_tab_spoken(SyncDirection::FromDevice, Some(8));
    let to = direction_tab_spoken(SyncDirection::ToDevice, Some(5));
    assert_eq!(focused(vcx), Some((Role::Tab, from)));
    key_in_one_frame(vcx, "right");
    assert_eq!(
        focused(vcx),
        Some((Role::Tab, to.clone())),
        "the frame of the key moves the focus to the tab"
    );
    assert!(
        !shows_words(vcx, "Reading the device"),
        "the toast of the read says nothing"
    );
    settle(vcx);
    let after = review_without_tabs(vcx);
    assert!(says(&after, "Persuasion"), "{after:?}");
    assert!(!says(&after, "Middlemarch"), "{after:?}");
    assert_eq!(focused(vcx), Some((Role::Tab, to)));
}

#[test]
fn a_turn_back_moves_the_focus_first_and_shows_the_kept_lines_after_a_pause() {
    let mut cx = TestAppContext::single();
    let backend = Arc::<TwoWays>::default();
    let (_view, vcx) = open_review_of_two_ways(&mut cx, backend.clone());
    press(vcx, "right");
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    let from = direction_tab_spoken(SyncDirection::FromDevice, Some(8));
    let before = review_without_tabs(vcx);
    assert!(says(&before, "Persuasion"), "{before:?}");

    key_in_one_frame(vcx, "left");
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
    settle(vcx);
    assert_eq!(
        review_without_tabs(vcx),
        before,
        "the lines wait while the screen reader names the tab"
    );

    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::Tab, from)));
    let after = review_without_tabs(vcx);
    assert!(says(&after, "Middlemarch"), "{after:?}");
    assert!(!says(&after, "Persuasion"), "{after:?}");
    assert_eq!(
        *backend.previews.lock().unwrap(),
        [SyncDirection::FromDevice, SyncDirection::ToDevice],
        "a turn back does not read the device again"
    );
}

#[test]
fn a_line_of_the_review_of_a_sync_holds_no_text_of_its_own() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_review(&mut cx, sync_fake());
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

fn texts_of_the_review(change: impl FnOnce(&mut SyncPreview)) -> String {
    read_texts(&tree_of_the_review(change), "").join("\n")
}

fn tree_of_the_review(change: impl FnOnce(&mut SyncPreview)) -> HashMap<NodeId, Node> {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake();
    change(fake.sync.as_mut().unwrap());
    let (_view, vcx) = open_review(&mut cx, fake);
    tree(vcx)
}

#[test]
fn a_review_shows_each_note_of_the_sync_and_leaves_none_of_them_out() {
    let notes = [
        ryn_text::text!("core-sync-highlight-too-long").to_owned(),
        ryn_text::text!("core-sync-tolino-no-book", count = 3),
        ryn_text::text!("core-sync-tolino-no-place", count = 1),
    ];
    let texts = texts_of_the_review(|preview| {
        preview.rows.clear();
        preview.notes = notes.to_vec();
    });
    for note in &notes {
        assert!(texts.contains(note), "no {note:?} in {texts}");
    }
    let left_out = ryn_text::text!("sync-review-left-out");
    assert!(!texts.contains(left_out), "{texts}");
}

#[test]
fn a_review_names_a_part_that_the_sync_leaves_out_in_the_group_left_out() {
    let reason = ryn_text::text!("core-sync-highlights-not-written");
    let nodes = tree_of_the_review(|preview| {
        preview.left_out_rows = vec![LeftOutRow {
            kind: LeftOutKind::AllHighlights,
            device_path: None,
            book: None,
            book_title: String::new(),
            text: None,
            reason: reason.into(),
        }];
    });
    let title = ryn_text::text!("sync-review-left-out");
    let group = nodes
        .values()
        .map(|parent| {
            let children = parent.children().iter().filter_map(|id| nodes.get(id));
            let texts = children.filter_map(|n| n.value().or(n.label()));
            let group = texts.skip_while(|text| *text != title);
            group.take(4).collect::<Vec<_>>()
        })
        .find(|group| !group.is_empty())
        .expect("the group");
    let after = ryn_text::text!("sync-review-dont-sync");
    assert_eq!(group, [title, after, "Highlights", reason]);
}

#[test]
fn a_review_that_only_finds_places_says_so_and_can_be_applied() {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake();
    fake.counts = Some(SyncCounts::default());
    let preview = fake.sync.as_mut().unwrap();
    preview.rows.clear();
    preview.placed_highlights = 3;
    let (view, vcx) = open_review(&mut cx, fake);
    let nodes = tree(vcx);
    let texts = read_texts(&nodes, "").join("\n");
    let agree = ryn_text::text!("sync-review-nothing-change-device-app-agree");
    assert!(!texts.contains(agree), "{texts}");
    let (_, apply) = find_with_id(&nodes, Role::Button, "Apply").expect("the button Apply");
    assert!(!apply.is_disabled());
    assert!(texts.contains("Finds the place of 3 highlights"), "{texts}");

    update(&view, vcx, |v, window, cx| v.close_sync(window, cx));
    let nodes = tree(vcx);
    let button = with_role(&nodes, Role::Button)
        .into_iter()
        .filter(|(node, _)| {
            let said = node.description().unwrap_or_default();
            said.starts_with("Finds the place of 3 highlights. Bring")
        })
        .count();
    assert_eq!(button, 1, "the card of the direction says it");
}

#[test]
fn a_review_without_a_change_says_that_both_sides_agree() {
    let texts = texts_of_the_review(|preview| preview.rows.clear());
    let agree = ryn_text::text!("sync-review-nothing-change-device-app-agree");
    assert!(texts.contains(agree), "{texts}");
}
