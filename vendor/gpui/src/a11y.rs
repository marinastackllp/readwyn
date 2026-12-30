//! Readwyn: the accessibility tree of a window (READWYN.md, "The change: a tree for
//! screen readers").
//!
//! An element tells a screen reader what it is with [`A11y`]. While an assistive
//! technology is active, the paint of each frame collects these nodes, with a label
//! node for each text element, into an AccessKit tree. The window sends the nodes that
//! changed to the platform adapter. While no assistive technology is active, the paint
//! collects nothing.

use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub use accesskit;
use accesskit::{Action, ActionRequest, Affine, Node, NodeId, Rect, TreeId, TreeInfo, TreeUpdate};
pub use accesskit::{Live, Role, Toggled};
use collections::{FxHashMap, FxHashSet};
use parking_lot::Mutex;
use smallvec::SmallVec;

use crate::{Bounds, FocusHandle, FocusId, GlobalElementId, HitboxId, Pixels, Point, SharedString};

/// The id of the root node: the window.
pub(crate) const ROOT_ID: NodeId = NodeId(0);

/// A numeric value of a slider or a progress bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct A11yNumber {
    /// The value.
    pub value: f64,
    /// The least value.
    pub min: f64,
    /// The greatest value.
    pub max: f64,
    /// The change of one step, if the user can change the value.
    pub step: Option<f64>,
}

/// What an element tells a screen reader: its role, its name, and its state.
#[derive(Clone, Debug, Default)]
pub struct A11y {
    role: Option<Role>,
    label: Option<SharedString>,
    description: Option<SharedString>,
    value: Option<SharedString>,
    placeholder: Option<SharedString>,
    shortcut: Option<SharedString>,
    role_description: Option<SharedString>,
    toggled: Option<Toggled>,
    selected: Option<bool>,
    expanded: Option<bool>,
    disabled: bool,
    hidden: bool,
    modal: bool,
    live: Option<Live>,
    number: Option<A11yNumber>,
    grows_left: bool,
    level: Option<usize>,
    position: Option<(usize, usize)>,
    language: Option<SharedString>,
    table_size: Option<(usize, usize)>,
    table_cell: Option<(usize, Option<usize>)>,
    plain: bool,
    /// A stable id: the node keeps its id from frame to frame wherever it is in the tree.
    key: Option<u64>,
    /// Readwyn: the key of a run of the document that the node stands for: a screen reader
    /// that asks to scroll the node into view reaches that run ([`A11yReach`]).
    reach: Option<u64>,
    /// The button that GPUI made of an element with a click listener.
    auto: bool,
}

impl A11y {
    /// A node of `role`.
    pub fn new(role: Role) -> Self {
        Self {
            role: Some(role),
            ..Self::default()
        }
    }

    /// The button of an element with a click listener and no `a11y`.
    pub(crate) fn auto_button() -> Self {
        Self {
            role: Some(Role::Button),
            auto: true,
            ..Self::default()
        }
    }

    /// A node of `role` with the name `label`.
    pub fn labeled(role: Role, label: impl Into<SharedString>) -> Self {
        Self::new(role).label(label)
    }

    /// The element and everything in it are hidden from a screen reader: decoration, or
    /// a copy of something that the screen reader already has.
    pub fn hidden() -> Self {
        Self {
            hidden: true,
            ..Self::default()
        }
    }

    /// The name. Without a name, a button, a check box, a link, and a menu item take the
    /// text in them as their name.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// More about the element, read after its name.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The value, for example the text of a field or the place of a slider.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The hint of an empty field.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The key that presses the element, for example "⌘K".
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// A name for the role, if the role of the platform says too little ("switch").
    pub fn role_description(mut self, text: impl Into<SharedString>) -> Self {
        self.role_description = Some(text.into());
        self
    }

    /// The state of a check box, a switch, or a toggle button.
    pub fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(if on { Toggled::True } else { Toggled::False });
        self
    }

    /// The state of a check box that is partly on.
    pub fn mixed(mut self) -> Self {
        self.toggled = Some(Toggled::Mixed);
        self
    }

    /// Whether a tab, a row, or an option is selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Whether a menu button or a group is open.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// The element does nothing now.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The element is a dialog that holds the focus until it closes.
    pub fn modal(mut self) -> Self {
        self.modal = true;
        self
    }

    /// A screen reader speaks each change of the text of the element.
    pub fn live(mut self, live: Live) -> Self {
        self.live = Some(live);
        self
    }

    /// The numeric value of a slider or a progress bar.
    pub fn number(mut self, number: A11yNumber) -> Self {
        self.number = Some(number);
        self
    }

    /// The greater values of the slider are at the left: an increment presses ←.
    pub fn grows_left(mut self) -> Self {
        self.grows_left = true;
        self
    }

    /// The level of a heading, from 1.
    pub fn level(mut self, level: usize) -> Self {
        self.level = Some(level);
        self
    }

    /// The place of an item in its list: `index` from 1, of `count`.
    pub fn position(mut self, index: usize, count: usize) -> Self {
        self.position = Some((index, count));
        self
    }

    /// The language of the text in the element (a BCP 47 tag, for example "fr"), if it is
    /// not the language of the element around it. The nodes in the element take it.
    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// The number of rows and columns of a table.
    pub fn table_size(mut self, rows: usize, columns: usize) -> Self {
        self.table_size = Some((rows, columns));
        self
    }

    /// The place of a row (`column` `None`) or a cell in its table, from 0.
    pub fn table_cell(mut self, row: usize, column: Option<usize>) -> Self {
        self.table_cell = Some((row, column));
        self
    }

    /// The element is a part of a document that does nothing when it is pressed: a
    /// heading, a list item, or a cell of a table of a page. It gets no click action.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// A stable id for the node, from `key`: the node keeps its id while the nodes around
    /// it change, for example a part of a page that a page turn moves. Two nodes of a
    /// frame must not have the same key.
    pub fn key(mut self, key: u64) -> Self {
        self.key = Some(key);
        self
    }

    /// Readwyn: a node in a document without runs of its own (an image) stands for the run
    /// of `key`: a screen reader that asks to scroll the node into view reaches that run,
    /// and the element of the document shows it ([`crate::Window::a11y_on_reach`]).
    pub fn reach(mut self, key: u64) -> Self {
        self.reach = Some(key);
        self
    }

    /// The role, if the element is a node.
    pub fn role(&self) -> Option<Role> {
        self.role
    }

    /// True if the element hides itself and everything in it.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    fn node(&self, role: Role) -> Node {
        let mut node = Node::new(role);
        if let Some(label) = &self.label {
            node.set_label(clean(label));
        }
        if let Some(description) = &self.description {
            node.set_description(clean(description));
        }
        if let Some(value) = &self.value {
            node.set_value(clean(value));
        } else if let Some(label) = self.label.as_ref().filter(|_| role == Role::Label) {
            // Readwyn: AT-SPI and AccessKit name a label node from its value
            // (vendor/gpui/READWYN.md).
            node.set_value(clean(label));
        }
        if let Some(placeholder) = &self.placeholder {
            node.set_placeholder(placeholder.to_string());
        }
        if let Some(shortcut) = &self.shortcut {
            node.set_keyboard_shortcut(shortcut.to_string());
        }
        if let Some(text) = &self.role_description {
            node.set_role_description(text.to_string());
        }
        if let Some(toggled) = self.toggled {
            node.set_toggled(toggled);
        }
        if let Some(selected) = self.selected {
            node.set_selected(selected);
        }
        if let Some(expanded) = self.expanded {
            node.set_expanded(expanded);
        }
        if self.disabled {
            node.set_disabled();
        }
        if self.modal {
            node.set_modal();
        }
        if let Some(live) = self.live {
            node.set_live(live);
        }
        if let Some(number) = self.number {
            node.set_numeric_value(number.value);
            node.set_min_numeric_value(number.min);
            node.set_max_numeric_value(number.max);
            if let Some(step) = number.step {
                node.set_numeric_value_step(step);
                if !self.disabled {
                    node.add_action(Action::Increment);
                    node.add_action(Action::Decrement);
                }
            }
        }
        if let Some(level) = self.level {
            node.set_level(level);
        }
        if let Some((index, count)) = self.position {
            // AccessKit counts from 0.
            node.set_position_in_set(index.saturating_sub(1));
            node.set_size_of_set(count);
        }
        if let Some(language) = &self.language {
            node.set_language(language.to_string());
        }
        if let Some((rows, columns)) = self.table_size {
            node.set_row_count(rows);
            node.set_column_count(columns);
        }
        if let Some((row, column)) = self.table_cell {
            node.set_row_index(row);
            if let Some(column) = column {
                node.set_column_index(column);
            }
        }
        if !self.disabled && !self.plain && clickable(role) {
            node.add_action(Action::Click);
        }
        node
    }
}

/// The roles that a click presses.
fn clickable(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::DefaultButton
            | Role::CheckBox
            | Role::Switch
            | Role::RadioButton
            | Role::Link
            | Role::MenuItem
            | Role::MenuItemCheckBox
            | Role::MenuItemRadio
            | Role::Tab
            | Role::ListBoxOption
            | Role::ListItem
            | Role::TreeItem
            | Role::Row
            | Role::Cell
            | Role::GridCell
            | Role::ComboBox
            | Role::Image
            | Role::Figure
            | Role::DisclosureTriangle
    )
}

/// The text without the hair spaces that letter spacing puts between the letters.
pub fn clean(text: &str) -> String {
    text.chars().filter(|c| *c != '\u{200A}').collect()
}

/// The text of one line of a document, for reading by character and by word.
#[derive(Clone, Debug)]
pub struct A11yTextRun {
    /// The text of the line.
    pub text: String,
    /// The x of the start of each character, from the left of the run.
    pub positions: Vec<f32>,
    /// The advance of each character.
    pub widths: Vec<f32>,
    /// The characters of the run that the user selected, if any: the document of the run
    /// gives the selection to the screen reader, from the first selected run to the last.
    pub selected: Option<std::ops::Range<usize>>,
    /// The next run of the document goes on with the same line: a line with a link is a
    /// run before the link, the run of the link, and a run after it.
    pub next_on_line: bool,
    /// A stable id for the run (and for its label on macOS), from `key`: a screen reader
    /// keeps its place in a run that a page turn moves. A run with a key can be the target
    /// of [`A11yReach`]. Two runs of a frame must not have the same key.
    pub key: Option<u64>,
}

impl A11yTextRun {
    /// A run of `text`, where `x_for_index` gives the x of a byte index of the text.
    pub fn new(text: &str, x_for_index: impl Fn(usize) -> Pixels) -> Self {
        let text = clean(text);
        let mut positions = Vec::new();
        let mut widths = Vec::new();
        let indices: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
        for (n, start) in indices.iter().enumerate() {
            let end = indices.get(n + 1).copied().unwrap_or(text.len());
            let x0 = f32::from(x_for_index(*start));
            let x1 = f32::from(x_for_index(end));
            positions.push(x0);
            widths.push((x1 - x0).max(0.));
        }
        Self {
            text,
            positions,
            widths,
            selected: None,
            next_on_line: false,
            key: None,
        }
    }

    fn node(&self, scale: f32) -> Node {
        let mut node = Node::new(Role::TextRun);
        node.set_value(self.text.clone());
        let lengths: Vec<u8> = self
            .text
            .chars()
            .map(|c| u8::try_from(c.len_utf8()).unwrap_or(4))
            .collect();
        let mut word_starts = Vec::new();
        let mut in_word = false;
        for (i, c) in self.text.chars().enumerate() {
            let word = c.is_alphanumeric();
            if word && !in_word {
                word_starts.push(u8::try_from(i).unwrap_or(u8::MAX));
            }
            in_word = word;
        }
        node.set_character_lengths(lengths);
        // A screen reader finds the box of a character from the direction of the run:
        // without one, AccessKit gives no box. A right-to-left run measures each
        // character from the right edge of the run.
        let right_to_left = right_to_left(&self.text);
        let run_width = self
            .positions
            .iter()
            .zip(&self.widths)
            .map(|(x, w)| x + w)
            .fold(0.0_f32, f32::max);
        let positions: Vec<f32> = self
            .positions
            .iter()
            .zip(&self.widths)
            .map(|(x, w)| {
                if right_to_left {
                    run_width - (x + w)
                } else {
                    *x
                }
            })
            .map(|x| x * scale)
            .collect();
        node.set_text_direction(if right_to_left {
            accesskit::TextDirection::RightToLeft
        } else {
            accesskit::TextDirection::LeftToRight
        });
        node.set_character_positions(positions);
        node.set_character_widths(self.widths.iter().map(|w| w * scale).collect::<Vec<_>>());
        node.set_word_starts(word_starts);
        node
    }
}

/// Whether the first strong character of `text` belongs to a right-to-left script
/// (Hebrew, Arabic, Syriac, Thaana, N'Ko, and their presentation forms).
fn right_to_left(text: &str) -> bool {
    for c in text.chars() {
        let code = u32::from(c);
        if matches!(code, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF)
        {
            return true;
        }
        if c.is_alphabetic() {
            return false;
        }
    }
    false
}

/// The state that the platform adapter shares with the window, from any thread.
#[derive(Default)]
pub struct A11yShared {
    /// An assistive technology asked for the tree.
    active: AtomicBool,
    /// The next frame sends the whole tree.
    wants_full: AtomicBool,
    requests: Mutex<Vec<ActionRequest>>,
    /// Wakes the main thread of the window from the thread of the adapter (Linux) or of
    /// UI Automation (Windows): a window without frame requests then still answers.
    waker: Mutex<Option<std::sync::Arc<dyn Fn() + Send + Sync>>>,
}

impl A11yShared {
    /// The waker that `activate` and `request` call.
    pub fn set_waker(&self, waker: std::sync::Arc<dyn Fn() + Send + Sync>) {
        *self.waker.lock() = Some(waker);
    }

    fn wake(&self) {
        let waker = self.waker.lock().clone();
        if let Some(waker) = waker {
            waker();
        }
    }

    /// An assistive technology asked for the tree: collect it from the next frame on.
    pub fn activate(&self) {
        self.active.store(true, Ordering::Release);
        self.wants_full.store(true, Ordering::Release);
        self.wake();
    }

    /// No assistive technology uses the tree any more.
    pub fn deactivate(&self) {
        self.active.store(false, Ordering::Release);
    }

    /// True while an assistive technology uses the tree.
    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }

    /// An assistive technology asks the element of a node to do something.
    pub fn request(&self, request: ActionRequest) {
        self.requests.lock().push(request);
        self.wake();
    }

    pub(crate) fn has_work(&self) -> bool {
        self.wants_full.load(Ordering::Acquire) || !self.requests.lock().is_empty()
    }

    pub(crate) fn take_requests(&self) -> Vec<ActionRequest> {
        std::mem::take(&mut *self.requests.lock())
    }

    pub(crate) fn wants_full(&self) -> bool {
        self.wants_full.load(Ordering::Acquire)
    }

    pub(crate) fn take_wants_full(&self) -> bool {
        self.wants_full.swap(false, Ordering::AcqRel)
    }
}

/// A screen reader reached a run with a key ([`A11yTextRun::key`]): it asked to scroll the
/// run into view (VoiceOver while it reads, `ScrollSubstringTo` of AT-SPI), or it put the
/// caret or the selection of the document in the run. The element of the document can
/// show the run, for example by turning to its page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct A11yReach {
    /// The key of the run.
    pub key: u64,
    /// The character of the run that the screen reader reached: the focus of a new
    /// selection, else 0.
    pub character: usize,
    /// True if the screen reader put the caret or the selection there, false if it asked
    /// to scroll the run into view.
    pub caret: bool,
}

/// What an element does when a screen reader reaches one of the runs with a key of its
/// document ([`crate::Window::a11y_on_reach`]).
pub type A11yReachHandler = std::rc::Rc<dyn Fn(&A11yReach, &mut crate::Window, &mut crate::App)>;

/// How a pushed node ends: [`A11yFrame::pop`] takes it back.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Pushed {
    Nothing,
    Node,
    Hidden,
}

/// Readwyn: the hitbox of a node ([`A11yFrame::set_hitbox`]).
#[derive(Clone, Debug)]
pub(crate) struct NodeHitbox {
    pub(crate) hitbox: HitboxId,
    /// The move from the space of the hitboxes to the space of the node bounds.
    pub(crate) offset: Point<Pixels>,
    /// The hitboxes of the scroll containers around the element, the innermost last.
    pub(crate) scrolls: SmallVec<[HitboxId; 4]>,
}

/// Readwyn: the dialog that holds a deferred element in the tree
/// ([`A11yFrame::deferred_place`]): its index in `A11yFrame::nodes` and its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DeferredPlace {
    index: usize,
    id: NodeId,
}

struct Open {
    index: usize,
    id: NodeId,
    children: u64,
    /// The place of the coordinate space of the children in the window: the sum of the
    /// translations of the nodes above them (`A11yFrame::push_moved`).
    offset: Point<Pixels>,
}

/// How the caret or the selection of a document came in this frame.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Caret {
    /// At the start of the first run.
    First,
    /// From the first selected run to the last.
    Selected,
}

/// The nodes of a part of the tree that a frame gave, kept for the frames after it
/// ([`crate::Window::a11y_cached`]).
pub(crate) struct CachedA11y {
    stamp: u64,
    /// The nodes in the order of the frame: the first nodes are the roots of the part.
    nodes: Vec<(NodeId, Node)>,
    /// The nodes that the parent holds as children.
    roots: Vec<NodeId>,
    /// The runs with a key, and the labels of their lines on macOS: their key.
    keys: FxHashMap<NodeId, u64>,
    /// The run of each key.
    runs: FxHashMap<u64, NodeId>,
    /// The document of the runs.
    document: Option<NodeId>,
}

/// A part of the tree that the frame gives anew and keeps (`A11yFrame::mark`).
pub(crate) struct Built {
    key: u64,
    stamp: u64,
    /// The nodes of the part in `A11yFrame::nodes`.
    nodes: std::ops::Range<usize>,
    /// The children of the parent that the part made.
    children: std::ops::Range<usize>,
    parent: usize,
    document: Option<NodeId>,
}

/// Where a part of the tree starts in a frame ([`A11yFrame::mark`]).
pub(crate) struct Mark {
    start: usize,
    children: usize,
    parent: usize,
}

/// The parts of the tree that the window keeps, by key.
#[derive(Default)]
pub(crate) struct A11yCache {
    parts: FxHashMap<u64, CachedA11y>,
}

impl A11yCache {
    pub(crate) fn clear(&mut self) {
        self.parts.clear();
    }

    /// The count of the nodes of the parts `keys`.
    pub(crate) fn count(&self, keys: &[u64]) -> usize {
        keys.iter()
            .filter_map(|key| self.parts.get(key))
            .map(|part| part.nodes.len())
            .sum()
    }

    /// The key of a run with a key, and the document of the run, from the kept parts.
    fn key_of(&self, id: NodeId) -> Option<(u64, Option<NodeId>)> {
        self.parts
            .values()
            .find_map(|part| part.keys.get(&id).map(|key| (*key, part.document)))
    }
}

/// The nodes that the paint of one frame collects.
#[derive(Default)]
pub(crate) struct A11yFrame {
    pub(crate) collecting: bool,
    nodes: Vec<(NodeId, Node)>,
    stack: Vec<Open>,
    hidden: u32,
    used: FxHashSet<NodeId>,
    pub(crate) bounds: FxHashMap<NodeId, Bounds<Pixels>>,
    /// Readwyn: the hitbox of each element with a hitbox (`Window::a11y_click_point`).
    hitboxes: FxHashMap<NodeId, NodeHitbox>,
    /// Readwyn: the node of each hitbox of a control: an element with a node that takes a
    /// click, a mouse down, or a mouse up.
    control_hitboxes: FxHashMap<HitboxId, NodeId>,
    /// Readwyn: the hitbox of each control of a custom element (not a `div`), with the
    /// node that holds the element, if any (`Window::a11y_control_hitbox`).
    custom_controls: FxHashMap<HitboxId, Option<NodeId>>,
    /// Readwyn: the parent of each node (`A11yFrame::is_inside`).
    parents: FxHashMap<NodeId, NodeId>,
    /// Readwyn: each hitbox whose node has the action Click in the tree: a press of a
    /// screen reader can reach it by itself (`A11yFrame::pressable`).
    pressable_hitboxes: FxHashSet<HitboxId>,
    /// Readwyn: the hitboxes of the scroll containers around the element that paints now,
    /// the innermost last.
    scrolls: SmallVec<[HitboxId; 4]>,
    pub(crate) focus_handles: FxHashMap<NodeId, FocusHandle>,
    focus_nodes: FxHashMap<FocusId, NodeId>,
    pub(crate) grow_left: FxHashSet<NodeId>,
    auto_buttons: FxHashSet<NodeId>,
    /// How the caret of each document of the frame came (`A11yTextRun::selected`).
    carets: FxHashMap<NodeId, Caret>,
    /// The run of each key of the frame.
    runs: FxHashMap<u64, NodeId>,
    /// The places of the caret that an element asked for (`Window::a11y_caret_at`): the
    /// index and the id of the document, the key of the run, and the character.
    caret_at: Vec<(usize, NodeId, u64, usize)>,
    /// The places to read on from (`Window::a11y_reads_on_from`): the index and the id of the
    /// document, and the key of the run.
    reads_on: Vec<(usize, NodeId, u64)>,
    /// The places for the cursor of VoiceOver (`Window::a11y_cursor_goes_to`), as `reads_on`.
    cursor_to: Vec<(usize, NodeId, u64)>,
    /// The last run, if the next run goes on with its line (`A11yTextRun::next_on_line`):
    /// its index in `nodes` and its id.
    line_run: Option<(usize, NodeId)>,
    /// The runs with a key, and the labels of their lines on macOS: their key and their
    /// document.
    keys: FxHashMap<NodeId, (u64, Option<NodeId>)>,
    /// What each document does when a screen reader reaches one of its runs.
    pub(crate) reach: FxHashMap<NodeId, A11yReachHandler>,
    /// The kept parts that this frame gives again, by key.
    kept: Vec<u64>,
    /// The parts that this frame gives anew, to keep.
    built: Vec<Built>,
    scale: f32,
}

impl A11yFrame {
    pub(crate) fn begin(&mut self, label: &str, viewport: Bounds<Pixels>, scale: f32) {
        self.clear();
        self.collecting = true;
        self.scale = scale;
        let mut root = Node::new(Role::Window);
        root.set_label(label.to_string());
        root.set_transform(Affine::scale(f64::from(scale)));
        root.set_bounds(rect(viewport));
        self.nodes.push((ROOT_ID, root));
        self.used.insert(ROOT_ID);
        self.stack.push(Open {
            index: 0,
            id: ROOT_ID,
            children: 0,
            offset: Point::default(),
        });
        self.bounds.insert(ROOT_ID, viewport);
    }

    pub(crate) fn clear(&mut self) {
        self.collecting = false;
        self.nodes.clear();
        self.stack.clear();
        self.hidden = 0;
        self.used.clear();
        self.bounds.clear();
        self.hitboxes.clear();
        self.control_hitboxes.clear();
        self.custom_controls.clear();
        self.parents.clear();
        self.pressable_hitboxes.clear();
        self.scrolls.clear();
        self.focus_handles.clear();
        self.focus_nodes.clear();
        self.grow_left.clear();
        self.auto_buttons.clear();
        self.carets.clear();
        self.runs.clear();
        self.caret_at.clear();
        self.reads_on.clear();
        self.cursor_to.clear();
        self.line_run = None;
        self.keys.clear();
        self.reach.clear();
        self.kept.clear();
        self.built.clear();
    }

    /// Paints of deferred elements come after the rest, at the root.
    pub(crate) fn to_root(&mut self) {
        self.stack.truncate(1);
        self.hidden = 0;
    }

    /// Readwyn: the place in the tree of a deferred element that the paint reaches now: the
    /// innermost dialog that holds it, if any. A menu that a control of a dialog opens is a
    /// deferred element: in the dialog, Orca stays in the dialog when the menu closes, and
    /// does not read the name and the text of the dialog again. A dialog in a moved node
    /// gives no place.
    pub(crate) fn deferred_place(&self) -> Option<DeferredPlace> {
        if !self.collecting {
            return None;
        }
        let nodes = &self.nodes;
        let open = self.stack.iter().skip(1).rev().find(|open| {
            nodes
                .get(open.index)
                .is_some_and(|(_, node)| matches!(node.role(), Role::Dialog | Role::AlertDialog))
        })?;
        (open.offset == Point::default()).then_some(DeferredPlace {
            index: open.index,
            id: open.id,
        })
    }

    /// Readwyn: the paint of a deferred element goes on in the dialog of `place`
    /// ([`Self::deferred_place`]), else at the root. A dialog in a part that the frame
    /// keeps (`Window::a11y_cached`) gives the root: the part keeps only its own nodes.
    pub(crate) fn to_place(&mut self, place: Option<DeferredPlace>) {
        self.to_root();
        let Some(place) = place else {
            return;
        };
        if !self.collecting
            || self.stack.is_empty()
            || self
                .built
                .iter()
                .any(|part| part.nodes.contains(&place.index))
        {
            return;
        }
        let Some((id, node)) = self.nodes.get(place.index) else {
            return;
        };
        if *id != place.id {
            return;
        }
        let children = node.children().len() as u64;
        self.stack.push(Open {
            index: place.index,
            id: place.id,
            children,
            offset: Point::default(),
        });
    }

    fn next_id(&mut self, key: Option<&GlobalElementId>, role: Role) -> NodeId {
        self.next_id_of(key, None, None, role)
    }

    /// The id of a new node: from its stable key, else from the key of its element, else
    /// from its focus handle, else from its place under its parent. The node of a focus
    /// handle keeps its id while the nodes before it change (a page turn), so a screen
    /// reader sees the same focused element.
    fn next_id_of(
        &mut self,
        key: Option<&GlobalElementId>,
        stable: Option<u64>,
        focus: Option<FocusId>,
        role: Role,
    ) -> NodeId {
        let Some(parent) = self.stack.last_mut() else {
            return ROOT_ID;
        };
        parent.children += 1;
        let mut hasher = collections::FxHasher::default();
        match (stable, key, focus) {
            (Some(stable), _, _) => {
                stable.hash(&mut hasher);
                (role as u32).hash(&mut hasher);
            }
            (None, Some(key), _) => key.hash(&mut hasher),
            (None, None, Some(focus)) => {
                focus.hash(&mut hasher);
                (role as u32).hash(&mut hasher);
            }
            (None, None, None) => {
                parent.id.0.hash(&mut hasher);
                parent.children.hash(&mut hasher);
                (role as u32).hash(&mut hasher);
            }
        }
        let mut id = NodeId(hasher.finish().max(1));
        let mut salt = 0u64;
        while self.used.contains(&id) {
            salt += 1;
            let mut hasher = collections::FxHasher::default();
            id.0.hash(&mut hasher);
            salt.hash(&mut hasher);
            id = NodeId(hasher.finish().max(1));
        }
        self.used.insert(id);
        id
    }

    /// The place of the coordinate space of the open node in the window.
    fn offset(&self) -> Point<Pixels> {
        self.stack.last().map(|o| o.offset).unwrap_or_default()
    }

    fn attach(&mut self, id: NodeId, node: Node, bounds: Bounds<Pixels>) -> usize {
        let offset = self.offset();
        if let Some(parent) = self.stack.last() {
            let index = parent.index;
            self.nodes[index].1.push_child(id);
            self.parents.insert(id, parent.id);
        }
        self.nodes.push((id, node));
        self.bounds.insert(id, bounds + offset);
        self.nodes.len() - 1
    }

    pub(crate) fn push(
        &mut self,
        a11y: Option<&A11y>,
        key: Option<&GlobalElementId>,
        bounds: Bounds<Pixels>,
        focus: Option<&FocusHandle>,
    ) -> Pushed {
        self.push_moved(a11y, key, bounds, focus, None)
    }

    /// [`Self::push`] of a node whose coordinate space is moved by `by`: its bounds and
    /// the bounds of the nodes in it are relative to `by` (a translation of AccessKit).
    pub(crate) fn push_moved(
        &mut self,
        a11y: Option<&A11y>,
        key: Option<&GlobalElementId>,
        bounds: Bounds<Pixels>,
        focus: Option<&FocusHandle>,
        by: Option<Point<Pixels>>,
    ) -> Pushed {
        if !self.collecting {
            return Pushed::Nothing;
        }
        if self.hidden > 0 || a11y.is_some_and(|a| a.hidden) {
            self.hidden += 1;
            return Pushed::Hidden;
        }
        let role = a11y.and_then(|a| a.role);
        let Some(role) = role.or(focus.map(|_| Role::GenericContainer)) else {
            return Pushed::Nothing;
        };
        let id = self.next_id_of(key, a11y.and_then(|a| a.key), focus.map(|f| f.id), role);
        let mut node = match a11y {
            Some(a11y) => a11y.node(role),
            None => Node::new(role),
        };
        let mut offset = self.offset();
        if let Some(by) = by {
            node.set_transform(Affine::translate((
                f64::from(f32::from(by.x)),
                f64::from(f32::from(by.y)),
            )));
            offset = offset + by;
        }
        node.set_bounds(rect(bounds));
        if a11y.is_some_and(|a| a.auto) {
            self.auto_buttons.insert(id);
        }
        if a11y.is_some_and(|a| a.grows_left) {
            self.grow_left.insert(id);
        }
        if let Some(focus) = focus {
            node.add_action(Action::Focus);
            self.focus_handles.insert(id, focus.clone());
            self.focus_nodes.insert(focus.id, id);
        }
        // Readwyn: a node that stands for a run of its document (`A11y::reach`).
        if let Some(key) = a11y.and_then(|a| a.reach)
            && let Some((_, document)) = self.open_document()
        {
            node.add_action(Action::ScrollIntoView);
            self.keys.insert(id, (key, Some(document)));
        }
        let index = self.attach(id, node, bounds);
        if by.is_some() {
            self.bounds.insert(id, bounds + offset);
        }
        self.stack.push(Open {
            index,
            id,
            children: 0,
            offset,
        });
        Pushed::Node
    }

    /// Readwyn: the open node, which `pushed` pushed, takes the clicks of `hitbox`. A
    /// `control` takes a click, a mouse down, or a mouse up itself.
    pub(crate) fn set_hitbox(&mut self, pushed: &Pushed, hitbox: HitboxId, control: bool) {
        if let (Pushed::Node, Some(open)) = (pushed, self.stack.last()) {
            let node = NodeHitbox {
                hitbox,
                offset: open.offset,
                scrolls: self.scrolls.clone(),
            };
            self.hitboxes.insert(open.id, node);
            if control {
                self.control_hitboxes.insert(hitbox, open.id);
            }
            if self
                .nodes
                .get(open.index)
                .is_some_and(|(_, node)| node.supports_action(Action::Click))
            {
                self.pressable_hitboxes.insert(hitbox);
            }
        }
    }

    /// Readwyn: `hitbox` is a control of a custom element in the open node
    /// (`Window::a11y_control_hitbox`).
    pub(crate) fn set_custom_control(&mut self, hitbox: HitboxId) {
        let within = self.stack.last().map(|open| open.id);
        self.custom_controls.insert(hitbox, within);
    }

    /// Readwyn: if `hitbox` is a control of a custom element, the node that holds the
    /// element, or `Some(None)` if no node holds it (`Self::set_custom_control`).
    pub(crate) fn custom_control(&self, hitbox: HitboxId) -> Option<Option<NodeId>> {
        self.custom_controls.get(&hitbox).copied()
    }

    /// Readwyn: the hitbox of the node `id`.
    pub(crate) fn hitbox(&self, id: NodeId) -> Option<&NodeHitbox> {
        self.hitboxes.get(&id)
    }

    /// Readwyn: the node of `hitbox`, if its element is a control (`Self::set_hitbox`).
    pub(crate) fn control_of(&self, hitbox: HitboxId) -> Option<NodeId> {
        self.control_hitboxes.get(&hitbox).copied()
    }

    /// Readwyn: true if the node of `hitbox` has the action Click in the tree.
    pub(crate) fn pressable(&self, hitbox: HitboxId) -> bool {
        self.pressable_hitboxes.contains(&hitbox)
    }

    /// Readwyn: true if the node `id` is in the node `outer`: a child of it, or a child of
    /// one of its children, and so on.
    pub(crate) fn is_inside(&self, id: NodeId, outer: NodeId) -> bool {
        let mut at = id;
        while let Some(parent) = self.parents.get(&at) {
            if *parent == outer {
                return true;
            }
            at = *parent;
        }
        false
    }

    /// Readwyn: the elements that paint until [`Self::leave_scroll`] are in the scroll
    /// container with `hitbox`.
    pub(crate) fn enter_scroll(&mut self, hitbox: HitboxId) {
        self.scrolls.push(hitbox);
    }

    /// Readwyn: the end of [`Self::enter_scroll`].
    pub(crate) fn leave_scroll(&mut self) {
        self.scrolls.pop();
    }

    /// Readwyn: the id of the node that `pushed` pushed, while it is open.
    pub(crate) fn pushed_id(&self, pushed: &Pushed) -> Option<NodeId> {
        match pushed {
            Pushed::Node => self.stack.last().map(|open| open.id),
            Pushed::Nothing | Pushed::Hidden => None,
        }
    }

    pub(crate) fn pop(&mut self, pushed: Pushed) {
        match pushed {
            Pushed::Nothing => {}
            Pushed::Node => {
                if self.stack.len() > 1 {
                    self.stack.pop();
                }
            }
            Pushed::Hidden => self.hidden = self.hidden.saturating_sub(1),
        }
    }

    /// What the open node does when a screen reader reaches one of the runs with a key in
    /// it (the document of a page).
    pub(crate) fn on_reach(&mut self, handler: A11yReachHandler) {
        if !self.collecting || self.hidden > 0 {
            return;
        }
        if let Some(open) = self.stack.last() {
            self.reach.insert(open.id, handler);
        }
    }

    /// A text element: a label node with the text, unless the text is hidden.
    pub(crate) fn text(&mut self, text: &str, bounds: Bounds<Pixels>) {
        if !self.collecting || self.hidden > 0 {
            return;
        }
        let text = clean(text);
        if text.trim().is_empty() {
            return;
        }
        let id = self.next_id(None, Role::Label);
        let mut node = Node::new(Role::Label);
        node.set_value(text);
        node.set_bounds(rect(bounds));
        self.attach(id, node, bounds);
    }

    /// The document that holds the open node, if any: its index in `nodes` and its id. A text
    /// field is a document too: it gives the caret and the selection of its run.
    fn open_document(&self) -> Option<(usize, NodeId)> {
        let nodes = &self.nodes;
        self.stack.iter().rev().find_map(|open| {
            nodes
                .get(open.index)
                .filter(|(_, node)| {
                    matches!(
                        node.role(),
                        Role::Document
                            | Role::TextInput
                            | Role::MultilineTextInput
                            | Role::SearchInput
                    )
                })
                .map(|_| (open.index, open.id))
        })
    }

    /// One line of a document that a screen reader reads by line, word, and character.
    pub(crate) fn text_run(&mut self, run: &A11yTextRun, bounds: Bounds<Pixels>) {
        if !self.collecting || self.hidden > 0 || run.text.is_empty() {
            return;
        }
        let id = self.next_id_of(None, run.key, None, Role::TextRun);
        // The positions of a run are relative to its own bounds, in the units of the
        // root transform.
        let mut node = run.node(1.0);
        node.set_bounds(rect(bounds));
        // The runs of one line name each other: a screen reader reads them as one line.
        // Not on macOS: there each run is in a label of its own, and AccessKit follows the
        // line out of the label into the run of another label when VoiceOver asks a label
        // for its lines (`accessibilityRangeForLine:`), and panics in
        // `relative_index_path`. VoiceOver reads the labels one by one anyway.
        if let Some((index, previous)) = self.line_run.take() {
            node.set_previous_on_line(previous);
            if let Some((_, previous)) = self.nodes.get_mut(index) {
                previous.set_next_on_line(id);
            }
        }
        // A document gives the selection of its runs to the screen reader, from the first
        // selected run to the last. A document without a selection has its caret at the
        // run that names it, else at the start of its first line: a screen reader reads
        // on from the caret (Say All of Orca). The document can hold the run through
        // other nodes: a heading, a list item, a cell of a table, a passage in another
        // language, or a part of the page.
        let document = self.open_document();
        if let Some((index, document)) = document {
            let at = |character_index| accesskit::TextPosition {
                node: id,
                character_index,
            };
            let came = self.carets.get(&document).copied();
            let (selection, now) = match (&run.selected, came) {
                (Some(range), Some(Caret::Selected)) => {
                    let old = self.nodes.get(index).and_then(|(_, d)| d.text_selection());
                    let anchor = old.map_or(at(range.start), |old| old.anchor);
                    (
                        Some(accesskit::TextSelection {
                            anchor,
                            focus: at(range.end),
                        }),
                        Caret::Selected,
                    )
                }
                (Some(range), _) => (
                    Some(accesskit::TextSelection {
                        anchor: at(range.start),
                        focus: at(range.end),
                    }),
                    Caret::Selected,
                ),
                (None, None) => (
                    Some(accesskit::TextSelection {
                        anchor: at(0),
                        focus: at(0),
                    }),
                    Caret::First,
                ),
                (None, Some(came)) => (None, came),
            };
            self.carets.insert(document, now);
            if let Some(selection) = selection
                && let Some((_, document)) = self.nodes.get_mut(index)
            {
                document.set_text_selection(selection);
            }
        }
        if run.key.is_some() {
            node.add_action(Action::ScrollIntoView);
        }
        // Readwyn: each node between the document and the run (a heading, a link, a list,
        // a table and its cells, a formula) takes the key of its first run with a key, and
        // the action to scroll into view. The rotor of VoiceOver moves its cursor to such
        // a node and asks to scroll it into view: the element of the document then shows
        // the run. The document itself does not take the action.
        if let (Some(key), Some((_, document))) = (run.key, document) {
            let inner = self
                .stack
                .iter()
                .rposition(|open| open.id == document)
                .map_or(&[][..], |at| &self.stack[at + 1..]);
            for open in inner {
                if self.keys.contains_key(&open.id) {
                    continue;
                }
                self.keys.insert(open.id, (key, Some(document)));
                if let Some((_, node)) = self.nodes.get_mut(open.index) {
                    node.add_action(Action::ScrollIntoView);
                }
            }
        }
        // A text field is no group: AccessKit gives VoiceOver its text from its runs, and
        // its runs stay its children.
        let in_field = document.is_some_and(|(index, _)| {
            self.nodes.get(index).is_some_and(|(_, node)| {
                matches!(
                    node.role(),
                    Role::TextInput | Role::MultilineTextInput | Role::SearchInput
                )
            })
        });
        if cfg!(target_os = "macos") && !in_field {
            // VoiceOver reads the children of a group, and AccessKit hides the text runs:
            // on macOS each line of a document is a label with its run. The document still
            // finds its runs through the labels. Readwyn: also a line in a cell of a table.
            // The document is web content for VoiceOver, which reads a cell by its
            // children: a cell with its text as its name and no label said "Day blank".
            let label = self.next_id_of(None, run.key, None, Role::Label);
            let mut line = Node::new(Role::Label);
            line.set_bounds(rect(bounds));
            if let Some(key) = run.key {
                // VoiceOver scrolls each line that it reads into view.
                line.add_action(Action::ScrollIntoView);
                self.keys.insert(label, (key, document.map(|d| d.1)));
            }
            let index = self.attach(label, line, bounds);
            if let Some((_, line)) = self.nodes.get_mut(index) {
                line.push_child(id);
            }
            self.nodes.push((id, node));
            self.bounds.insert(id, bounds + self.offset());
        } else {
            self.attach(id, node, bounds);
        }
        if let Some(key) = run.key {
            self.keys.insert(id, (key, document.map(|d| d.1)));
            self.runs.insert(key, id);
        }
        if run.next_on_line && !cfg!(target_os = "macos") {
            self.line_run = Some((self.nodes.len() - 1, id));
        }
    }

    /// Puts the caret of the open document at `character` of the run of `key`, unless a run
    /// of the document is selected. The run can be in a kept part.
    pub(crate) fn caret_at(&mut self, key: u64, character: usize) {
        if !self.collecting || self.hidden > 0 {
            return;
        }
        if let Some((index, document)) = self.open_document() {
            self.caret_at.push((index, document, key, character));
        }
    }

    /// Gives the open document the run of `key` as the place where a screen reader reads on.
    pub(crate) fn reads_on_from(&mut self, key: u64) {
        if !self.collecting || self.hidden > 0 {
            return;
        }
        if let Some((index, document)) = self.open_document() {
            self.reads_on.push((index, document, key));
        }
    }

    /// Gives the open document the node of `key` as the place for the cursor of VoiceOver.
    pub(crate) fn cursor_goes_to(&mut self, key: u64) {
        if !self.collecting || self.hidden > 0 {
            return;
        }
        if let Some((index, document)) = self.open_document() {
            self.cursor_to.push((index, document, key));
        }
    }

    /// Where a part of the tree that the frame gives anew starts.
    pub(crate) fn mark(&self) -> Option<Mark> {
        let parent = self.stack.last()?;
        Some(Mark {
            start: self.nodes.len(),
            children: self.nodes.get(parent.index)?.1.children().len(),
            parent: parent.index,
        })
    }

    /// Keeps the part of the tree from `mark` to now at the end of the frame, as `key`
    /// with `stamp`.
    pub(crate) fn built(&mut self, mark: Mark, key: u64, stamp: u64) {
        self.line_run = None;
        let document = self.open_document().map(|d| d.1);
        let children = self
            .nodes
            .get(mark.parent)
            .map_or(mark.children, |(_, p)| p.children().len());
        self.built.push(Built {
            key,
            stamp,
            nodes: mark.start..self.nodes.len(),
            children: mark.children..children,
            parent: mark.parent,
            document,
        });
    }

    /// Gives again the part `key` that an earlier frame kept, if it has `stamp` and its
    /// ids are free. It returns false if the frame must give the part anew.
    pub(crate) fn give_kept(&mut self, cache: &A11yCache, key: u64, stamp: u64) -> bool {
        let Some(part) = cache.parts.get(&key).filter(|p| p.stamp == stamp) else {
            return false;
        };
        if !self.collecting || self.hidden > 0 {
            return true;
        }
        if part.nodes.iter().any(|(id, _)| self.used.contains(id)) {
            return false;
        }
        let Some(parent) = self.stack.last_mut() else {
            return false;
        };
        parent.children += part.roots.len() as u64;
        let index = parent.index;
        if let Some((_, node)) = self.nodes.get_mut(index) {
            for root in &part.roots {
                node.push_child(*root);
            }
        }
        self.used.extend(part.nodes.iter().map(|(id, _)| *id));
        self.line_run = None;
        self.kept.push(key);
        true
    }

    pub(crate) fn node_of_focus(&self, focus: Option<FocusId>) -> NodeId {
        focus
            .and_then(|focus| self.focus_nodes.get(&focus).copied())
            .unwrap_or(ROOT_ID)
    }

    /// The key of a run with a key (or of the label of its line), and the handler of its
    /// document.
    pub(crate) fn reach_of(
        &self,
        id: NodeId,
        cache: &A11yCache,
    ) -> Option<(u64, A11yReachHandler)> {
        let (key, document) = self.keys.get(&id).copied().or_else(|| cache.key_of(id))?;
        let handler = self.reach.get(&document?)?.clone();
        Some((key, handler))
    }

    /// The nodes of the frame, and the kept parts that it gives again (`A11ySent::update`).
    /// The parts that the frame gave anew go to `cache`, and the parts that it did not
    /// give leave it.
    pub(crate) fn take_nodes(&mut self, cache: &mut A11yCache) -> (Vec<(NodeId, Node)>, Vec<u64>) {
        self.collecting = false;
        self.stack.clear();
        let mut nodes = std::mem::take(&mut self.nodes);
        crate::a11y_names::finish(&mut nodes, &self.auto_buttons);
        let built = std::mem::take(&mut self.built);
        let kept = std::mem::take(&mut self.kept);
        let mut fresh: Vec<u64> = Vec::with_capacity(built.len());
        for part in &built {
            let roots: Vec<NodeId> = nodes
                .get(part.parent)
                .and_then(|(_, p)| p.children().get(part.children.clone()))
                .map(<[NodeId]>::to_vec)
                .unwrap_or_default();
            let Some(slice) = nodes.get(part.nodes.clone()) else {
                continue;
            };
            let part_nodes = slice.to_vec();
            let keys: FxHashMap<NodeId, u64> = part_nodes
                .iter()
                .filter_map(|(id, _)| self.keys.get(id).map(|(key, _)| (*id, *key)))
                .collect();
            let runs = part_nodes
                .iter()
                .filter(|(_, node)| node.role() == Role::TextRun)
                .filter_map(|(id, _)| keys.get(id).map(|key| (*key, *id)))
                .collect();
            cache.parts.insert(
                part.key,
                CachedA11y {
                    stamp: part.stamp,
                    nodes: part_nodes,
                    roots,
                    keys,
                    runs,
                    document: part.document,
                },
            );
            fresh.push(part.key);
        }
        cache
            .parts
            .retain(|key, _| kept.contains(key) || fresh.contains(key));
        // The caret goes to the run of its key, in the frame or in a part that it keeps.
        let runs = &self.runs;
        let run_of = |key: u64| {
            let kept = || cache.parts.values().find_map(|p| p.runs.get(&key).copied());
            runs.get(&key).copied().or_else(kept)
        };
        for (index, document, key) in std::mem::take(&mut self.reads_on) {
            if self.carets.get(&document) == Some(&Caret::Selected) {
                continue;
            }
            if let (Some(run), Some((_, node))) = (run_of(key), nodes.get_mut(index)) {
                node.set_flow_to(vec![run]);
            }
        }
        for (index, document, key) in std::mem::take(&mut self.cursor_to) {
            if self.carets.get(&document) == Some(&Caret::Selected) {
                continue;
            }
            // A picture has a key but no run. The last node with the key is the inner one.
            let of_key = |id: &NodeId| self.keys.get(id).is_some_and(|(of, _)| *of == key);
            let node_of = || nodes.iter().rev().map(|(id, _)| *id).find(of_key);
            let to = run_of(key).or_else(node_of);
            if let (Some(to), Some((_, node))) = (to, nodes.get_mut(index)) {
                node.set_details(vec![to]);
            }
        }
        for (index, document, key, character) in std::mem::take(&mut self.caret_at) {
            if self.carets.get(&document) == Some(&Caret::Selected) {
                continue;
            }
            let (Some(run), Some((_, node))) = (run_of(key), nodes.get_mut(index)) else {
                continue;
            };
            let at = accesskit::TextPosition {
                node: run,
                character_index: character,
            };
            node.set_text_selection(accesskit::TextSelection {
                anchor: at,
                focus: at,
            });
        }
        (nodes, kept)
    }

    #[allow(dead_code)]
    pub(crate) fn scale(&self) -> f32 {
        self.scale
    }
}

fn rect(bounds: Bounds<Pixels>) -> Rect {
    let x0 = f64::from(f32::from(bounds.origin.x));
    let y0 = f64::from(f32::from(bounds.origin.y));
    Rect {
        x0,
        y0,
        x1: x0 + f64::from(f32::from(bounds.size.width)),
        y1: y0 + f64::from(f32::from(bounds.size.height)),
    }
}

/// Readwyn: how long the nodes of a closed menu of a dialog stay in the tree of the adapter
/// after the focus left them ([`A11ySent::update_at`]). Orca 46 handled the focus event of
/// the control 90 ms after the frame in which the menu closed, and a busy queue of events
/// makes it later.
pub(crate) const A11Y_LINGER: std::time::Duration = std::time::Duration::from_millis(1500);

/// Readwyn: the nodes of a closed menu of a dialog that stay in the tree of the adapter
/// after the focus left them. Orca 46 takes a focus that is gone as no focus: it then says
/// every ancestor of the new focus, the dialog with its name and its text too, as if the
/// focus came from outside the dialog (the speech check `dialog-menu-outside-dialog`).
/// While the item of the menu is still in the dialog, Orca finds the dialog as the common
/// ancestor and says only the control.
struct Linger {
    /// The node of the frame that holds `top` in the tree of the adapter: the dialog.
    parent: NodeId,
    /// The topmost node of the closed part, the last child of `parent` for the adapter.
    top: NodeId,
    /// The nodes of the closed part, `top` too.
    ids: FxHashSet<NodeId>,
    until: std::time::Instant,
}

/// What the window last sent to the adapter, to send only the changes.
#[derive(Default)]
pub(crate) struct A11ySent {
    /// The nodes of the last frame, without the nodes of `linger`.
    nodes: FxHashMap<NodeId, Node>,
    focus: Option<NodeId>,
    started: bool,
    linger: Option<Linger>,
    /// A linger started with the last update: the window draws again when it ends.
    lingered: bool,
}

impl A11ySent {
    /// [`Self::update_at`] at the time of the system clock.
    #[cfg(test)]
    pub(crate) fn update(
        &mut self,
        nodes: Vec<(NodeId, Node)>,
        kept: &[u64],
        cache: &A11yCache,
        focus: NodeId,
        full: bool,
    ) -> Option<TreeUpdate> {
        self.update_at(nodes, kept, cache, focus, full, std::time::Instant::now())
    }

    /// The update for the nodes of a frame and the parts of `cache` that it gives again
    /// (`kept`), or `None` if nothing changed. A kept part is the same as before: the
    /// update compares none of its nodes.
    ///
    /// Readwyn: if the focus leaves a node that the frame no longer has, and that node is
    /// in a menu inside a node of the frame other than the root (a menu of a dialog), the
    /// closed menu stays in that node for the adapter until [`A11Y_LINGER`] after `now`
    /// ([`Linger`]). It leaves earlier if the frame gives one of its nodes again, if its
    /// parent leaves, or with a full update.
    pub(crate) fn update_at(
        &mut self,
        nodes: Vec<(NodeId, Node)>,
        kept: &[u64],
        cache: &A11yCache,
        focus: NodeId,
        full: bool,
        now: std::time::Instant,
    ) -> Option<TreeUpdate> {
        let full = full || !self.started;
        let mut changed = Vec::new();
        let mut next = FxHashMap::default();
        for key in kept {
            let Some(part) = cache.parts.get(key) else {
                continue;
            };
            for (id, node) in &part.nodes {
                let old = self.nodes.remove(id);
                if full || old.is_none() {
                    changed.push((*id, node.clone()));
                }
                next.insert(*id, old.unwrap_or_else(|| node.clone()));
            }
        }
        for (id, node) in nodes {
            if full || self.nodes.get(&id) != Some(&node) {
                changed.push((id, node.clone()));
            }
            next.insert(id, node);
        }
        // The kept nodes left `self.nodes` above: the search of a closed menu needs the
        // whole last frame.
        let mut last = std::mem::take(&mut self.nodes);
        for (id, node) in &next {
            last.entry(*id).or_insert_with(|| node.clone());
        }
        let mut linger = self.linger.take();
        if let Some(old) = &linger {
            let ends = full
                || now >= old.until
                || !next.contains_key(&old.parent)
                || old.ids.iter().any(|id| next.contains_key(id));
            if ends {
                send_parent(&mut changed, &next, old.parent, None, true);
                linger = None;
            }
        }
        if !full
            && let Some(old_focus) = self.focus
            && old_focus != focus
            && !next.contains_key(&old_focus)
            && let Some(new) = closed_menu(&last, &next, old_focus, now)
        {
            if let Some(old) = linger.take() {
                send_parent(&mut changed, &next, old.parent, None, true);
            }
            send_parent(&mut changed, &next, new.parent, Some(new.top), true);
            linger = Some(new);
            self.lingered = true;
        } else if let Some(old) = &linger {
            // The parent that changed keeps the closed menu as its last child.
            send_parent(&mut changed, &next, old.parent, Some(old.top), false);
        }
        self.linger = linger;
        let focus_changed = self.focus != Some(focus);
        self.nodes = next;
        self.focus = Some(focus);
        if !full && changed.is_empty() && !focus_changed {
            return None;
        }
        self.started = true;
        Some(TreeUpdate {
            nodes: changed,
            tree: full.then(|| TreeInfo::new(ROOT_ID)),
            tree_id: TreeId::ROOT,
            focus,
        })
    }

    /// Readwyn: true once after an update that kept a closed menu in the tree ([`Linger`]):
    /// the window then draws again when it ends ([`A11Y_LINGER`]).
    pub(crate) fn take_lingered(&mut self) -> bool {
        std::mem::take(&mut self.lingered)
    }

    /// Readwyn: the node that holds a closed menu for the adapter, and the nodes of that
    /// menu ([`Linger`]), if any.
    pub(crate) fn lingering(&self) -> Option<(NodeId, Vec<NodeId>)> {
        let linger = self.linger.as_ref()?;
        let mut ids: Vec<NodeId> = linger.ids.iter().copied().collect();
        ids.sort_by_key(|id| id.0);
        Some((linger.parent, ids))
    }

    pub(crate) fn nodes(&self) -> Vec<(NodeId, Node)> {
        let mut nodes: Vec<(NodeId, Node)> = self
            .nodes
            .iter()
            .map(|(id, node)| (*id, node.clone()))
            .collect();
        nodes.sort_by_key(|(id, _)| (*id != ROOT_ID, id.0));
        nodes
    }

    pub(crate) fn focus(&self) -> Option<NodeId> {
        self.focus
    }
}

/// Readwyn: the closed menu that holds `focus`, a node of the last frame (`last`) that the
/// next frame (`next`) does not have: the topmost node of that closed part and the node of
/// `next` that held it. `None` if no menu holds the focus in the closed part, if that part
/// was at the root, or if `next` gives one of its nodes again.
fn closed_menu(
    last: &FxHashMap<NodeId, Node>,
    next: &FxHashMap<NodeId, Node>,
    focus: NodeId,
    now: std::time::Instant,
) -> Option<Linger> {
    let mut parents: FxHashMap<NodeId, NodeId> = FxHashMap::default();
    for (id, node) in last {
        for child in node.children() {
            if !next.contains_key(child) {
                parents.insert(*child, *id);
            }
        }
    }
    let is_menu = |id: &NodeId| last.get(id).is_some_and(|node| node.role() == Role::Menu);
    let mut top = focus;
    let mut menu = is_menu(&top);
    let mut parent = None;
    for _ in 0..last.len() {
        let up = *parents.get(&top)?;
        if next.contains_key(&up) {
            parent = Some(up);
            break;
        }
        top = up;
        menu |= is_menu(&top);
    }
    let parent = parent?;
    if !menu || parent == ROOT_ID {
        return None;
    }
    let mut ids = FxHashSet::default();
    let mut open = vec![top];
    while let Some(id) = open.pop() {
        if next.contains_key(&id) {
            return None;
        }
        if !ids.insert(id) {
            continue;
        }
        if let Some(node) = last.get(&id) {
            open.extend(node.children().iter().copied());
        }
    }
    Some(Linger {
        parent,
        top,
        ids,
        until: now + A11Y_LINGER,
    })
}

/// Readwyn: sends `parent` as the next frame has it, with `top` as its last child if
/// given (a closed menu, [`Linger`]). If `always` is false, it changes only a `parent`
/// that the update already sends.
fn send_parent(
    changed: &mut Vec<(NodeId, Node)>,
    next: &FxHashMap<NodeId, Node>,
    parent: NodeId,
    top: Option<NodeId>,
    always: bool,
) {
    let Some(base) = next.get(&parent) else {
        return;
    };
    let mut node = base.clone();
    if let Some(top) = top
        && !node.children().contains(&top)
    {
        node.push_child(top);
    }
    match changed.iter().position(|(id, _)| *id == parent) {
        Some(at) => changed[at].1 = node,
        None if always => changed.push((parent, node)),
        None => {}
    }
}

/// The thread-safe link of an adapter to its window.
pub type A11yLink = Arc<A11yShared>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{point, px, size};
    use accesskit::TextDirection;

    fn bounds() -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(0.)), size(px(10.), px(10.)))
    }

    #[test]
    fn a_frame_without_an_assistive_technology_collects_nothing() {
        let mut frame = A11yFrame::default();
        let pushed = frame.push(Some(&A11y::new(Role::Button)), None, bounds(), None);
        assert!(matches!(pushed, Pushed::Nothing));
        frame.text("Read", bounds());
        assert!(frame.take_nodes(&mut A11yCache::default()).0.is_empty());
    }

    #[test]
    fn a_button_holds_its_text_and_a_hidden_part_holds_nothing() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 2.0);
        let button = frame.push(Some(&A11y::new(Role::Button)), None, bounds(), None);
        frame.text("Re\u{200A}ad", bounds());
        frame.pop(button);
        let hidden = frame.push(Some(&A11y::hidden()), None, bounds(), None);
        frame.text("Decoration", bounds());
        let inner = frame.push(Some(&A11y::new(Role::Button)), None, bounds(), None);
        frame.pop(inner);
        frame.pop(hidden);
        frame.text("After", bounds());
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        assert_eq!(nodes.len(), 4);
        assert_eq!(nodes[0].1.children().len(), 2);
        assert_eq!(nodes[1].1.role(), Role::Button);
        assert_eq!(nodes[2].1.value(), Some("Read"));
        assert_eq!(nodes[3].1.value(), Some("After"));
    }

    /// AT-SPI names a node of the role Label from its value, not from its label. A label
    /// node made with only a label gives the same text as its value, so that a screen
    /// reader reads it; a label node with its own value keeps that value.
    #[test]
    fn a_label_gives_its_text_as_its_value() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let label = frame.push(
            Some(&A11y::labeled(Role::Label, "Fonts")),
            None,
            bounds(),
            None,
        );
        frame.pop(label);
        let valued = frame.push(
            Some(&A11y::labeled(Role::Label, "Size").value("12 points")),
            None,
            bounds(),
            None,
        );
        frame.pop(valued);
        let button = frame.push(
            Some(&A11y::labeled(Role::Button, "Open")),
            None,
            bounds(),
            None,
        );
        frame.pop(button);
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        assert_eq!(nodes[1].1.value(), Some("Fonts"));
        assert_eq!(nodes[2].1.value(), Some("12 points"));
        assert_eq!(nodes[3].1.value(), None);
    }

    /// The parent of each node of a frame.
    fn parents(nodes: &[(NodeId, Node)]) -> FxHashMap<NodeId, NodeId> {
        let mut parents = FxHashMap::default();
        for (id, node) in nodes {
            for child in node.children() {
                parents.insert(*child, *id);
            }
        }
        parents
    }

    /// A menu that a control of a dialog opens paints after the rest of the frame (a
    /// deferred element). It is a node of the dialog, not of the root: Orca stays in the
    /// dialog when the menu closes, and does not read the dialog again (finding-08 step 22
    /// of run 7). A deferred element outside a dialog stays at the root.
    #[test]
    fn a_deferred_menu_of_a_dialog_is_in_the_dialog() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let toolbar = frame.push(Some(&A11y::new(Role::Toolbar)), None, bounds(), None);
        let outside = frame.deferred_place();
        frame.pop(toolbar);
        let dialog = frame.push(
            Some(&A11y::labeled(Role::Dialog, "New smart shelf")),
            None,
            bounds(),
            None,
        );
        let group = frame.push(Some(&A11y::new(Role::Group)), None, bounds(), None);
        let button = frame.push(
            Some(&A11y::labeled(Role::Button, "Rule 1, field: Status")),
            None,
            bounds(),
            None,
        );
        let inside = frame.deferred_place();
        frame.pop(button);
        frame.pop(group);
        frame.pop(dialog);
        assert!(outside.is_none());
        assert!(inside.is_some());
        // The deferred paints, after the rest of the frame.
        frame.to_place(inside);
        let menu = frame.push(
            Some(&A11y::labeled(Role::Menu, "Fields")),
            None,
            bounds(),
            None,
        );
        frame.text("Pages", bounds());
        frame.pop(menu);
        frame.to_place(outside);
        let sort = frame.push(
            Some(&A11y::labeled(Role::Menu, "Sort")),
            None,
            bounds(),
            None,
        );
        frame.pop(sort);
        frame.to_root();
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let parents = parents(&nodes);
        let id_of = |role: Role, label: &str| {
            nodes
                .iter()
                .find(|(_, n)| n.role() == role && n.label() == Some(label))
                .map(|(id, _)| *id)
        };
        let dialog = id_of(Role::Dialog, "New smart shelf");
        let fields = id_of(Role::Menu, "Fields").and_then(|id| parents.get(&id).copied());
        assert!(dialog.is_some());
        assert_eq!(fields, dialog, "the menu of the dialog is in the dialog");
        let sort = id_of(Role::Menu, "Sort").and_then(|id| parents.get(&id).copied());
        assert_eq!(
            sort,
            Some(ROOT_ID),
            "a menu outside a dialog is at the root"
        );
        // The ids of the frame stay unique.
        let mut ids: Vec<NodeId> = nodes.iter().map(|(id, _)| *id).collect();
        ids.sort_by_key(|id| id.0);
        ids.dedup();
        assert_eq!(ids.len(), nodes.len());
    }

    /// A dialog in a part that the frame keeps (`Window::a11y_cached`) puts its deferred
    /// element at the root: the kept part holds only the nodes that it made itself.
    #[test]
    fn a_deferred_element_of_a_kept_dialog_is_at_the_root() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let mark = frame.mark().unwrap_or_else(|| panic!("an open node"));
        let dialog = frame.push(
            Some(&A11y::labeled(Role::Dialog, "Kept").key(5)),
            None,
            bounds(),
            None,
        );
        let place = frame.deferred_place();
        frame.pop(dialog);
        frame.built(mark, 5, 1);
        assert!(place.is_some());
        frame.to_place(place);
        let menu = frame.push(
            Some(&A11y::labeled(Role::Menu, "Later")),
            None,
            bounds(),
            None,
        );
        frame.pop(menu);
        frame.to_root();
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let parents = parents(&nodes);
        let menu = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Menu)
            .map(|(id, _)| *id);
        assert_eq!(menu.and_then(|id| parents.get(&id).copied()), Some(ROOT_ID));
    }

    /// A frame of a dialog with a field button, and the menu of the field with its two
    /// items if `menu`. The ids: 1 the dialog, 2 the button, 3 the menu, 4 and 5 the items.
    fn dialog_frame(menu: bool, at_root: bool) -> Vec<(NodeId, Node)> {
        let mut root = Node::new(Role::Window);
        let mut dialog = Node::new(Role::Dialog);
        dialog.set_label("New smart shelf");
        dialog.push_child(NodeId(2));
        let mut button = Node::new(Role::Button);
        button.set_label("Rule 1, field: Status");
        root.push_child(NodeId(1));
        let mut nodes = Vec::new();
        if menu {
            if at_root {
                root.push_child(NodeId(3));
            } else {
                dialog.push_child(NodeId(3));
            }
            let mut list = Node::new(Role::Menu);
            list.set_children(vec![NodeId(4), NodeId(5)]);
            let mut status = Node::new(Role::MenuItemRadio);
            status.set_label("Status");
            let mut pages = Node::new(Role::MenuItemRadio);
            pages.set_label("Pages");
            nodes.push((NodeId(3), list));
            nodes.push((NodeId(4), status));
            nodes.push((NodeId(5), pages));
        }
        let mut out = vec![(ROOT_ID, root), (NodeId(1), dialog), (NodeId(2), button)];
        out.extend(nodes);
        out
    }

    /// dialog-menu-outside-dialog of the replays r12: when the field menu of a rule closed,
    /// its item that had the focus left the tree in the same update. Orca 46 took the gone
    /// item as no focus, and said "Readwyn" and "New smart shelf dialog" with its text
    /// before the button. The closed menu stays in the dialog for the adapter until the
    /// time of `A11Y_LINGER` is over; the next update after it sends the dialog without it.
    #[test]
    fn a_closed_menu_of_a_dialog_stays_in_the_dialog_after_the_focus_left_it() {
        let cache = A11yCache::default();
        let start = std::time::Instant::now();
        let mut sent = A11ySent::default();
        let _ = sent.update_at(
            dialog_frame(true, false),
            &[],
            &cache,
            NodeId(5),
            false,
            start,
        );
        let closed = sent.update_at(
            dialog_frame(false, false),
            &[],
            &cache,
            NodeId(2),
            false,
            start,
        );
        let closed = closed.unwrap_or_else(|| panic!("an update"));
        assert_eq!(closed.focus, NodeId(2));
        let dialog = closed
            .nodes
            .iter()
            .find(|(id, _)| *id == NodeId(1))
            .map(|(_, node)| node.children().to_vec());
        assert_eq!(
            dialog,
            Some(vec![NodeId(2), NodeId(3)]),
            "the closed menu stays the last child of the dialog"
        );
        assert_eq!(
            sent.lingering(),
            Some((NodeId(1), vec![NodeId(3), NodeId(4), NodeId(5)]))
        );
        assert!(sent.take_lingered());
        assert!(!sent.take_lingered());
        // The frame tree of the window does not show the closed menu.
        assert!(sent.nodes().iter().all(|(id, _)| *id != NodeId(3)));
        // A frame in the time of the linger sends nothing.
        assert!(
            sent.update_at(
                dialog_frame(false, false),
                &[],
                &cache,
                NodeId(2),
                false,
                start + A11Y_LINGER / 2,
            )
            .is_none()
        );
        // After it, the dialog goes without the menu.
        let later = sent.update_at(
            dialog_frame(false, false),
            &[],
            &cache,
            NodeId(2),
            false,
            start + A11Y_LINGER,
        );
        let dialog = later
            .and_then(|u| u.nodes.into_iter().find(|(id, _)| *id == NodeId(1)))
            .map(|(_, node)| node.children().to_vec());
        assert_eq!(dialog, Some(vec![NodeId(2)]));
        assert!(sent.lingering().is_none());
    }

    /// A menu that opens again in the time of the linger takes the place of the closed
    /// one, and a menu at the root does not stay: Orca says the frame there anyway.
    #[test]
    fn a_closed_menu_leaves_when_it_opens_again_and_a_root_menu_does_not_stay() {
        let cache = A11yCache::default();
        let start = std::time::Instant::now();
        let mut sent = A11ySent::default();
        let _ = sent.update_at(
            dialog_frame(true, false),
            &[],
            &cache,
            NodeId(5),
            false,
            start,
        );
        let _ = sent.update_at(
            dialog_frame(false, false),
            &[],
            &cache,
            NodeId(2),
            false,
            start,
        );
        assert!(sent.lingering().is_some());
        let again = sent.update_at(
            dialog_frame(true, false),
            &[],
            &cache,
            NodeId(4),
            false,
            start,
        );
        assert!(sent.lingering().is_none());
        let dialog = again
            .and_then(|u| u.nodes.into_iter().find(|(id, _)| *id == NodeId(1)))
            .map(|(_, node)| node.children().to_vec());
        assert_eq!(dialog, Some(vec![NodeId(2), NodeId(3)]));

        let mut sent = A11ySent::default();
        let _ = sent.update_at(
            dialog_frame(true, true),
            &[],
            &cache,
            NodeId(5),
            false,
            start,
        );
        let _ = sent.update_at(
            dialog_frame(false, true),
            &[],
            &cache,
            NodeId(2),
            false,
            start,
        );
        assert!(sent.lingering().is_none());
        assert!(!sent.take_lingered());
    }

    #[test]
    fn the_second_update_sends_only_what_changed() {
        let mut sent = A11ySent::default();
        let frame = |label: &str| {
            let mut frame = A11yFrame::default();
            frame.begin("Readwyn", bounds(), 1.0);
            frame.text("Same", bounds());
            frame.text(label, bounds());
            frame.take_nodes(&mut A11yCache::default()).0
        };
        let first = sent.update(frame("One"), &[], &A11yCache::default(), ROOT_ID, false);
        assert_eq!(first.as_ref().map(|u| u.nodes.len()), Some(3));
        assert!(first.is_some_and(|u| u.tree.is_some()));
        assert!(
            sent.update(frame("One"), &[], &A11yCache::default(), ROOT_ID, false)
                .is_none()
        );
        let third = sent.update(frame("Two"), &[], &A11yCache::default(), ROOT_ID, false);
        assert_eq!(third.map(|u| u.nodes.len()), Some(1));
    }

    /// A screen reader gets the box of a character from the run, its direction, and the
    /// place of each character; without a direction it gets no box (Orca's flat review
    /// then sees only the name of the page). A run of a right-to-left script measures
    /// each character from the right edge.
    #[test]
    fn a_text_run_has_its_direction_its_words_and_the_places_of_its_characters() {
        // Hebrew: two letters of two bytes each, 40 px wide; the first letter is at the
        // right edge.
        let cases = [
            (
                "ab cd",
                TextDirection::LeftToRight,
                vec![0.0, 10.0, 20.0, 30.0, 40.0],
                vec![10.0; 5],
                vec![0, 3],
            ),
            (
                "שם",
                TextDirection::RightToLeft,
                vec![20.0, 0.0],
                vec![20.0; 2],
                vec![0],
            ),
        ];
        for (text, direction, positions, widths, words) in cases {
            let mut frame = A11yFrame::default();
            frame.begin("Readwyn", bounds(), 1.0);
            let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
            frame.text_run(
                &A11yTextRun::new(text, |i| px(10.0 * i as f32)),
                Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(10.0 * text.len() as f32), px(20.)),
                ),
            );
            frame.pop(page);
            let nodes = frame.take_nodes(&mut A11yCache::default()).0;
            let (_, run) = nodes
                .iter()
                .find(|(_, n)| n.role() == Role::TextRun)
                .expect("the run of the text");
            assert_eq!(run.text_direction(), Some(direction), "{text}");
            assert_eq!(run.character_positions(), Some(&positions[..]), "{text}");
            assert_eq!(run.character_widths(), Some(&widths[..]), "{text}");
            assert_eq!(run.word_starts(), &words[..], "{text}");
        }
    }

    /// A line with a link in it is three runs: the link holds the run of its text. The
    /// runs of one line name each other, so that a screen reader reads them as one line.
    #[test]
    fn the_runs_of_one_line_name_each_other() {
        let run = |text: &str, next_on_line: bool| A11yTextRun {
            next_on_line,
            ..A11yTextRun::new(text, |i| px(i as f32))
        };
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
        frame.text_run(&run("Go to ", true), bounds());
        let link = frame.push(
            Some(&A11y::labeled(Role::Link, "the lamp")),
            None,
            bounds(),
            None,
        );
        frame.text_run(&run("the lamp", true), bounds());
        frame.pop(link);
        frame.text_run(&run(" now. ", false), bounds());
        frame.text_run(&run("Next line", false), bounds());
        frame.pop(page);
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let runs: Vec<(NodeId, &Node)> = nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::TextRun)
            .map(|(id, n)| (*id, n))
            .collect();
        assert_eq!(runs.len(), 4);
        let links = |i: usize| (runs[i].1.previous_on_line(), runs[i].1.next_on_line());
        if cfg!(target_os = "macos") {
            // Each run is a label of its own on macOS: the runs name no other run.
            assert!((0..4).all(|i| links(i) == (None, None)));
            return;
        }
        assert_eq!(links(0), (None, Some(runs[1].0)));
        assert_eq!(links(1), (Some(runs[0].0), Some(runs[2].0)));
        assert_eq!(links(2), (Some(runs[1].0), None));
        assert_eq!(links(3), (None, None));
    }

    #[test]
    fn a_document_has_its_caret_at_the_start_of_its_first_line() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
        frame.text_run(&A11yTextRun::new("One", |i| px(i as f32)), bounds());
        frame.text_run(&A11yTextRun::new("Two", |i| px(i as f32)), bounds());
        frame.pop(page);
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let (document, runs): (Vec<_>, Vec<_>) = nodes
            .iter()
            .filter(|(_, n)| matches!(n.role(), Role::Document | Role::TextRun))
            .partition(|(_, n)| n.role() == Role::Document);
        let first = runs.first().map(|(id, _)| *id);
        let caret = document
            .first()
            .and_then(|(_, n)| n.text_selection())
            .copied();
        assert_eq!(
            caret.map(|s| (
                s.anchor.node,
                s.anchor.character_index,
                s.focus.character_index
            )),
            first.map(|id| (id, 0, 0))
        );
    }

    /// The node of a focus handle keeps its id when the nodes before it change: a screen
    /// reader then sees the same focused element.
    #[test]
    fn the_node_of_a_focus_handle_keeps_its_id() {
        let handles: Arc<crate::window::FocusMap> = Arc::default();
        let focus = FocusHandle::new(&handles);
        let page = A11y::new(Role::Document);
        let id_after = |before: usize| {
            let mut frame = A11yFrame::default();
            frame.begin("Readwyn", bounds(), 1.0);
            let group = frame.push(Some(&A11y::new(Role::Group)), None, bounds(), None);
            for _ in 0..before {
                let other = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
                frame.pop(other);
            }
            let pushed = frame.push(Some(&page), None, bounds(), Some(&focus));
            frame.pop(pushed);
            frame.pop(group);
            frame.node_of_focus(Some(focus.id))
        };
        assert_eq!(id_after(0), id_after(2));
    }

    /// A run inside a heading of a document still gives the document its caret, and a
    /// node takes the language of its `A11y`.
    #[test]
    fn a_run_in_a_heading_of_a_document_gives_the_document_its_caret() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let page = frame.push(
            Some(&A11y::new(Role::Document).language("en")),
            None,
            bounds(),
            None,
        );
        let heading = frame.push(
            Some(&A11y::labeled(Role::Heading, "One").level(1).language("fr")),
            None,
            bounds(),
            None,
        );
        frame.text_run(&A11yTextRun::new("One", |i| px(i as f32)), bounds());
        frame.pop(heading);
        frame.pop(page);
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let document = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Document)
            .map(|(_, n)| n);
        let run = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::TextRun)
            .map(|(id, _)| *id);
        let caret = document.and_then(|d| d.text_selection()).copied();
        assert_eq!(caret.map(|c| c.anchor.node), run);
        assert_eq!(document.and_then(|d| d.language()), Some("en"));
        let heading = nodes.iter().find(|(_, n)| n.role() == Role::Heading);
        assert_eq!(heading.and_then(|(_, n)| n.language()), Some("fr"));
        assert_eq!(heading.and_then(|(_, n)| n.level()), Some(1));
    }

    /// A line in a cell of a table is a line as elsewhere: on macOS a label with its run,
    /// and the cell has no name. VoiceOver reads a cell of web content by its children.
    /// The cell takes the key of its run, so that VoiceOver can scroll it into view.
    #[test]
    fn a_line_in_a_cell_is_a_line_of_the_cell() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
        let cell = frame.push(Some(&A11y::new(Role::Cell)), None, bounds(), None);
        frame.text_run(&keyed("Monday", 4), bounds());
        frame.pop(cell);
        frame.pop(page);
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let (cell_id, cell) = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Cell)
            .map(|(id, n)| (*id, n.clone()))
            .unwrap_or_else(|| panic!("a cell"));
        let children: Vec<Role> = cell
            .children()
            .iter()
            .filter_map(|c| nodes.iter().find(|(id, _)| id == c))
            .map(|(_, n)| n.role())
            .collect();
        if cfg!(target_os = "macos") {
            assert_eq!(children, [Role::Label]);
        } else {
            assert_eq!(children, [Role::TextRun]);
        }
        assert_eq!(cell.label(), None);
        assert!(cell.supports_action(Action::ScrollIntoView));
        assert_eq!(frame.keys.get(&cell_id).map(|k| k.0), Some(4));
    }

    /// VoiceOver reads the children of a group and AccessKit hides the text runs, so on
    /// macOS each line of a document is a label with its run.
    #[test]
    fn a_line_of_a_document_is_a_label_on_macos() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
        frame.text_run(&A11yTextRun::new("One", |i| px(i as f32)), bounds());
        frame.pop(page);
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let document = nodes.iter().find(|(_, n)| n.role() == Role::Document);
        let roles: Vec<Role> = document
            .map(|(_, d)| d.children().to_vec())
            .unwrap_or_default()
            .iter()
            .filter_map(|id| nodes.iter().find(|(n, _)| n == id))
            .map(|(_, n)| n.role())
            .collect();
        let expected = if cfg!(target_os = "macos") {
            Role::Label
        } else {
            Role::TextRun
        };
        assert_eq!(roles, [expected]);
    }

    /// A text field is no group: its run is its child on each system, also on macOS.
    #[test]
    fn a_run_of_a_text_field_is_its_child() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let field = frame.push(Some(&A11y::new(Role::SearchInput)), None, bounds(), None);
        frame.text_run(&A11yTextRun::new("dune", |i| px(i as f32)), bounds());
        frame.pop(field);
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let field = nodes.iter().find(|(_, n)| n.role() == Role::SearchInput);
        let roles: Vec<Role> = field
            .map(|(_, f)| f.children().to_vec())
            .unwrap_or_default()
            .iter()
            .filter_map(|id| nodes.iter().find(|(n, _)| n == id))
            .map(|(_, n)| n.role())
            .collect();
        assert_eq!(roles, [Role::TextRun]);
    }

    fn keyed(text: &str, key: u64) -> A11yTextRun {
        A11yTextRun {
            key: Some(key),
            ..A11yTextRun::new(text, |i| px(i as f32))
        }
    }

    /// The ids of the runs of `nodes` with the text `text`, and of their parents.
    fn ids_of(nodes: &[(NodeId, Node)], text: &str) -> Vec<NodeId> {
        let run = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::TextRun && n.value() == Some(text))
            .map(|(id, _)| *id);
        let parent = nodes
            .iter()
            .find(|(_, n)| run.is_some_and(|r| n.children().contains(&r)))
            .map(|(id, _)| *id);
        run.into_iter().chain(parent).collect()
    }

    /// A run with a key keeps its id (and the label of its line on macOS) when the nodes
    /// before it and its parent change: a page turn moves a line from the next page to
    /// the page that shows, and the screen reader stays on it.
    #[test]
    fn a_run_with_a_key_keeps_its_id_when_the_nodes_around_it_change() {
        let frame_with = |before: usize, heading: bool| {
            let mut frame = A11yFrame::default();
            frame.begin("Readwyn", bounds(), 1.0);
            let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
            for n in 0..before {
                frame.text_run(
                    &A11yTextRun::new(&format!("Line {n}"), |i| px(i as f32)),
                    bounds(),
                );
            }
            let around = heading.then(|| {
                frame.push(
                    Some(&A11y::labeled(Role::Heading, "The lamp")),
                    None,
                    bounds(),
                    None,
                )
            });
            frame.text_run(&keyed("The lamp", 7), bounds());
            if let Some(around) = around {
                frame.pop(around);
            }
            frame.pop(page);
            ids_of(&frame.take_nodes(&mut A11yCache::default()).0, "The lamp")
        };
        let first = frame_with(0, false);
        assert_eq!(first.len(), 2);
        let run_and_line = |ids: Vec<NodeId>| {
            if cfg!(target_os = "macos") {
                ids
            } else {
                ids.into_iter().take(1).collect()
            }
        };
        assert_eq!(run_and_line(frame_with(3, true)), run_and_line(first));
    }

    /// The caret goes to the run of a key, also in a kept part, in place of the start of the
    /// first run: the caret of a document of a whole chapter stays on its page while a
    /// screen reader reads on. A selection still wins.
    #[test]
    fn the_caret_goes_to_the_run_of_its_key() {
        let mut cache = A11yCache::default();
        let mut caret_of = |caret: u64, selected: bool| {
            let mut frame = A11yFrame::default();
            frame.begin("Readwyn", bounds(), 1.0);
            let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
            frame.text_run(&keyed("Page one", 1), bounds());
            if !frame.give_kept(&cache, 50, 1) {
                let mark = frame.mark().unwrap_or_else(|| panic!("an open node"));
                frame.text_run(&keyed("Page two", 2), bounds());
                frame.built(mark, 50, 1);
            }
            let mut last = keyed("Page three", 3);
            last.selected = selected.then_some(0..4);
            frame.text_run(&last, bounds());
            frame.caret_at(caret, 3);
            frame.pop(page);
            let nodes = frame.take_nodes(&mut cache).0;
            let mut all = nodes.clone();
            all.extend(cache.parts.values().flat_map(|p| p.nodes.clone()));
            let caret = nodes
                .iter()
                .find(|(_, n)| n.role() == Role::Document)
                .and_then(|(_, n)| n.text_selection())
                .copied()?;
            let text = |id: NodeId| {
                all.iter()
                    .find(|(n, _)| *n == id)
                    .and_then(|(_, n)| n.value().map(str::to_owned))
            };
            Some((
                text(caret.anchor.node)?,
                caret.anchor.character_index,
                caret.focus.character_index,
            ))
        };
        assert_eq!(caret_of(3, false), Some(("Page three".to_owned(), 3, 3)));
        // The second frame keeps the part of the second page.
        assert_eq!(caret_of(2, false), Some(("Page two".to_owned(), 3, 3)));
        assert_eq!(caret_of(2, true), Some(("Page three".to_owned(), 0, 4)));
    }

    /// The document names the run of a key as the place to read on from, also in a kept part,
    /// and its caret stays. With a selection, the caret is the end of the selection.
    #[test]
    fn the_place_to_read_on_from_moves_no_caret() {
        let mut cache = A11yCache::default();
        for selected in [false, false, true] {
            let mut frame = A11yFrame::default();
            frame.begin("Readwyn", bounds(), 1.0);
            let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
            let mut first = keyed("Page one", 1);
            first.selected = selected.then_some(0..3);
            frame.text_run(&first, bounds());
            if !frame.give_kept(&cache, 50, 1) {
                let mark = frame.mark().unwrap_or_else(|| panic!("an open node"));
                frame.text_run(&keyed("Page two", 2), bounds());
                frame.built(mark, 50, 1);
            }
            frame.caret_at(1, 3);
            frame.reads_on_from(2);
            frame.pop(page);
            let nodes = frame.take_nodes(&mut cache).0;
            let mut all = nodes.clone();
            all.extend(cache.parts.values().flat_map(|p| p.nodes.clone()));
            let run = |text: &str| {
                all.iter()
                    .find(|(_, n)| n.value() == Some(text))
                    .map(|(id, _)| *id)
            };
            let (_, document) = nodes
                .iter()
                .find(|(_, n)| n.role() == Role::Document)
                .unwrap_or_else(|| panic!("the document"));
            let reads_on_from = run("Page two").filter(|_| !selected);
            assert_eq!(document.flow_to().first().copied(), reads_on_from);
            let caret = document.text_selection().map(|s| s.focus);
            assert_eq!(
                caret.map(|c| (Some(c.node), c.character_index)),
                Some((run("Page one"), 3))
            );
        }
    }

    /// The document asks for the cursor of VoiceOver with `details`: no adapter reads another
    /// meaning from it.
    #[test]
    fn the_place_for_the_cursor_is_the_node_of_its_key() {
        let asked = |key: u64, selected: bool| {
            let mut frame = A11yFrame::default();
            frame.begin("Readwyn", bounds(), 1.0);
            let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
            let mut one = keyed("Page one", 1);
            one.selected = selected.then_some(0..3);
            frame.text_run(&one, bounds());
            frame.text_run(&keyed("Page two", 2), bounds());
            let picture = A11y::labeled(Role::Image, "A picture").reach(3);
            let picture = frame.push(Some(&picture), None, bounds(), None);
            frame.pop(picture);
            frame.cursor_goes_to(key);
            frame.pop(page);
            let nodes = frame.take_nodes(&mut A11yCache::default()).0;
            let document = nodes.iter().find(|(_, n)| n.role() == Role::Document);
            let to = document.and_then(|(_, n)| n.details().first().copied())?;
            let (_, node) = nodes.iter().find(|(id, _)| *id == to)?;
            node.value().or(node.label()).map(str::to_owned)
        };
        assert_eq!(asked(2, false).as_deref(), Some("Page two"));
        assert_eq!(asked(3, false).as_deref(), Some("A picture"));
        assert_eq!(asked(4, false), None);
        assert_eq!(asked(2, true), None, "a selection keeps the focus");
    }

    /// A moved node has the translation, and the nodes in it keep the bounds relative to
    /// it; the window knows their place in the window, for a click of the screen reader.
    #[test]
    fn a_moved_node_has_a_translation() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let by = point(px(500.), px(20.));
        let part = frame.push_moved(
            Some(&A11y::new(Role::GenericContainer).key(9)),
            None,
            bounds(),
            None,
            Some(by),
        );
        frame.text_run(&keyed("Moved", 4), bounds());
        frame.pop(part);
        let window_bounds = frame.bounds.clone();
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let container = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::GenericContainer)
            .map(|(_, n)| n);
        assert_eq!(
            container.and_then(|c| c.transform()).copied(),
            Some(Affine::translate((500.0, 20.0)))
        );
        let run = ids_of(&nodes, "Moved")[0];
        let node = nodes.iter().find(|(id, _)| *id == run).map(|(_, n)| n);
        assert_eq!(node.and_then(|n| n.bounds()), Some(rect(bounds())));
        assert_eq!(window_bounds.get(&run), Some(&(bounds() + by)));
    }

    /// A part that a frame keeps is given again by the next frame without a new build, and
    /// the update of the adapter then sends nothing for it. The window still finds the key
    /// of a run in it.
    #[test]
    fn a_kept_part_is_given_again_and_sends_nothing() {
        let mut cache = A11yCache::default();
        let mut sent = A11ySent::default();
        let mut builds = 0;
        let mut frame_with = |stamp: u64, cache: &mut A11yCache, builds: &mut usize| {
            let mut frame = A11yFrame::default();
            frame.begin("Readwyn", bounds(), 1.0);
            let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
            frame.text_run(&keyed("Shows", 1), bounds());
            if !frame.give_kept(cache, 77, stamp) {
                *builds += 1;
                let mark = frame.mark().unwrap_or_else(|| panic!("an open node"));
                let part = frame.push_moved(
                    Some(&A11y::new(Role::GenericContainer).key(77)),
                    None,
                    bounds(),
                    None,
                    Some(point(px(900.), px(0.))),
                );
                frame.text_run(&keyed("Next page", 2), bounds());
                frame.pop(part);
                frame.built(mark, 77, stamp);
            }
            frame.text_run(&keyed("After", 3), bounds());
            frame.pop(page);
            let (nodes, kept) = frame.take_nodes(cache);
            (nodes, kept, frame)
        };
        let (nodes, kept, _) = frame_with(1, &mut cache, &mut builds);
        let first = sent.update(nodes, &kept, &cache, ROOT_ID, false);
        let count = first.map(|u| u.nodes.len()).unwrap_or_default();
        let (nodes, kept, frame) = frame_with(1, &mut cache, &mut builds);
        assert_eq!(kept, vec![77]);
        assert!(sent.update(nodes, &kept, &cache, ROOT_ID, false).is_none());
        assert_eq!(builds, 1);
        assert_eq!(sent.nodes().len(), count);
        let next_page = sent
            .nodes()
            .iter()
            .find(|(_, n)| n.role() == Role::TextRun && n.value() == Some("Next page"))
            .map(|(id, _)| *id);
        assert!(next_page.is_some_and(|id| cache.key_of(id).map(|k| k.0) == Some(2)));
        // The document holds the part between the runs around it.
        let document = sent
            .nodes()
            .into_iter()
            .find(|(_, n)| n.role() == Role::Document);
        assert_eq!(document.map(|(_, d)| d.children().len()), Some(3));
        drop(frame);
        // A new stamp builds the part anew.
        let (nodes, kept, _) = frame_with(2, &mut cache, &mut builds);
        assert!(kept.is_empty());
        assert_eq!(builds, 2);
        let _ = sent.update(nodes, &kept, &cache, ROOT_ID, false);
    }

    #[test]
    fn a_document_gives_the_selection_from_its_first_selected_run_to_its_last() {
        let mut frame = A11yFrame::default();
        frame.begin("Readwyn", bounds(), 1.0);
        let page = frame.push(Some(&A11y::new(Role::Document)), None, bounds(), None);
        let mut run = |text: &str, selected: Option<std::ops::Range<usize>>| {
            let mut run = A11yTextRun::new(text, |i| px(i as f32));
            run.selected = selected;
            frame.text_run(&run, bounds());
        };
        run("One", None);
        run("Two", Some(1..3));
        run("Six", Some(0..2));
        frame.pop(page);
        let nodes = frame.take_nodes(&mut A11yCache::default()).0;
        let runs: Vec<NodeId> = nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::TextRun)
            .map(|(id, _)| *id)
            .collect();
        let selection = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Document)
            .and_then(|(_, n)| n.text_selection())
            .copied();
        let ends = selection.map(|s| {
            (
                (s.anchor.node, s.anchor.character_index),
                (s.focus.node, s.focus.character_index),
            )
        });
        assert_eq!(ends, Some(((runs[1], 1), (runs[2], 2))));
    }
}

/// Readwyn: the focus ring of a control that has the focus from the keyboard, unless the
/// control has its own focus style (`InteractiveElement::focus_visible`). The window
/// paints the ring last, around the edge of the control, at `offset` from it.
#[derive(Clone, Copy, Debug)]
pub struct FocusRing {
    /// The colour of the ring.
    pub color: crate::Hsla,
    /// The width of the ring.
    pub width: Pixels,
    /// The gap between the edge of the control and the ring.
    pub offset: Pixels,
}

impl crate::Global for FocusRing {}
