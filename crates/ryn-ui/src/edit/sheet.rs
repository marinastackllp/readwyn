//! The edit details sheet (`EditDetails.dc.html`): a sheet over the book that changes its stored
//! details by hand. The cover is on the left, one column of fields on the right. The common fields
//! always show; the other fields, the spine, and the identifiers are behind "More details" after
//! the description (`EditDetailsMore.dc.html`). A changed field shows what it was, with Undo.
//! Nothing changes until "Save". "Fetch details" fills the fields and names the source of each
//! value (`EditDetailsFetched.dc.html`). Cancel and Escape with changes ask first
//! (`Alerts.dc.html`).

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use ryn_api::{CoverImage, CoverSource, SpineSource};
use ryn_text::text;
use ryn_view::edit::actions;
use ryn_view::edit::{
    AuthorChoice, AuthorPicked, EditBook, EditForm, EditSave, EditTarget, Field, NewSpine,
    SectionItem, identifier_label, identifier_spoken, language_choices,
};

use super::menus::{named_menu, voice_menu_width};
use crate::input;
use crate::ui::OptionalChild;
use crate::window::prelude::*;

#[path = "sheet_cover.rs"]
mod cover;
#[path = "sheet_names.rs"]
mod names;
#[path = "sheet_spine.rs"]
mod spine;
use names::{Leaving, Names};

actions!(readwyn_edit, [EditDetails, ChooseCover, PasteCover]);

pub const EDIT_CONTEXT: &str = "EditDetails";

pub fn edit_bindings() -> Vec<KeyBinding> {
    vec![
        crate::keys::binding("cmd-e", EditDetails, None),
        crate::keys::binding("escape", CloseDialog, Some(EDIT_CONTEXT)),
        crate::keys::binding("cmd-o", ChooseCover, Some(EDIT_CONTEXT)),
        crate::keys::binding("cmd-v", PasteCover, Some(EDIT_CONTEXT)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
}

const SHEET_WIDTH: f32 = 840.0;
/// The greatest height of the body with its padding (`max-height: 560px` on
/// `EditDetails.dc.html`). After a fetch, the notice comes over the body, and the body
/// keeps 520 px (`EditDetailsFetched.dc.html`): the sheet grows by the notice, less 40 px.
const BODY_HEIGHT: f32 = 560.0;
const BODY_HEIGHT_FETCHED: f32 = 520.0;
/// The space over and under the sheet (`.scrim` with `padding-top: 32px`).
const SHEET_TOP: f32 = 32.0;
const SHEET_BOTTOM: f32 = 24.0;
const SIDE: f32 = 170.0;
const SPINE_HEIGHT: f32 = 100.0;
/// The width of the label of an identifier row (`.idr span:first-child`).
const ID_LABEL: f32 = 70.0;
const BODY_X: f32 = 24.0;
const COLUMN_GAP: f32 = 28.0;
/// The section menu: 3 px under its choice (`top: 58px` of the field), at most 372 px
/// high.
const SECTION_MENU_GAP: f32 = 3.0;
const SECTION_MENU_HEIGHT: f32 = 372.0;
const MENU_MARGIN: f32 = 8.0;

/// Where the section menu opens for a choice from `top` to `bottom` in a window
/// `window` px high: under the choice (`true`) or over it, and its greatest height. It
/// opens under the choice if 200 px of the menu fit there, or if there is more room
/// under the choice than over it.
fn section_menu_place(top: f32, bottom: f32, window: f32) -> (bool, f32) {
    let below = window - MENU_MARGIN - bottom - SECTION_MENU_GAP;
    let above = top - SECTION_MENU_GAP - MENU_MARGIN;
    let under = below >= SECTION_MENU_HEIGHT.min(200.) || below >= above;
    let room = if under { below } else { above };
    (under, room.clamp(0., SECTION_MENU_HEIGHT))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Text {
    Title,
    Series,
    Number,
    Publisher,
    Published,
    Pages,
    Description,
}

impl Text {
    const ALL: [Text; 7] = [
        Text::Title,
        Text::Series,
        Text::Number,
        Text::Publisher,
        Text::Published,
        Text::Pages,
        Text::Description,
    ];

    fn field(self) -> Field {
        match self {
            Text::Title => Field::Title,
            Text::Series => Field::Series,
            Text::Number => Field::Number,
            Text::Publisher => Field::Publisher,
            Text::Published => Field::Published,
            Text::Pages => Field::Pages,
            Text::Description => Field::Description,
        }
    }
}

pub(crate) struct EditSheet {
    pub form: EditForm,
    texts: Vec<(Text, Entity<TextInput>)>,
    names: Vec<(Names, Entity<TextInput>)>,
    identifiers: Vec<(String, Entity<TextInput>)>,
    focus: FocusHandle,
    cover: Option<Arc<gpui::Image>>,
    spine: Option<Arc<gpui::Image>>,
    /// The item of the section menu under the pointer: the current choice when the menu
    /// opens.
    section_hover: Option<usize>,
    /// The bounds of the section choice in the last frame, to place its menu.
    section_choice: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// The bounds of "Change cover" and "Change spine" in the last frame: their menus open
    /// over them when the window has no room under them.
    cover_button: crate::window::Measured,
    spine_button: crate::window::Measured,
    /// The scroll of the body of the sheet. The description scrolls its caret into view.
    scroll: gpui::ScrollHandle,
    discard: bool,
    discard_focus: FocusHandle,
    /// The chosen item of the open menu of a field (Language, Voice, Section) holds it: the
    /// menu opens with the focus on the chosen item.
    menu_focus: FocusHandle,
    /// The button "More details": the focus goes to it when its section closes.
    more_focus: FocusHandle,
    /// What a screen reader heard last from the sheet, and its count: a change that no
    /// focus says (a name that went into a list or out of it, a new cover, the end of a
    /// fetch). Each text is a live node of its own (`docs/ui/accessibility.md`, "The robots").
    said: Option<(usize, String)>,
    /// The button of the name that the user removed last, while it stays in the tree.
    leaving: Option<Leaving>,
    /// "Change…" of the Details tab opened the sheet for its section menu: Escape on that
    /// menu closes the sheet too (`LibraryWindow::close_section_menu`).
    section_only: bool,
    _subscriptions: Vec<Subscription>,
}

impl EditSheet {
    /// Gives a screen reader `words` through the live status of the sheet.
    fn say(&mut self, words: String) {
        let count = self.said.as_ref().map_or(0, |(count, _)| count + 1);
        self.said = Some((count, words));
    }

    /// Says the new cover of the form: the file chooser closes without a word, and the
    /// cover shows only as a picture.
    fn say_cover(&mut self) {
        if let Some(line) = self.form.cover_line() {
            self.say(line);
        }
    }

    /// Says the new spine of the form.
    fn say_spine(&mut self) {
        if let Some(line) = self.form.spine_line() {
            self.say(line);
        }
    }

    /// Says the name that just went at the end of the list of `field`.
    fn say_added(&mut self, field: Field) {
        let name = self
            .form
            .names(&field)
            .and_then(|list| list.last())
            .cloned();
        if let Some(name) = name {
            self.say(ryn_view::edit::name_added_spoken(&field, &name));
        }
    }

    fn text(&self, text: Text) -> &Entity<TextInput> {
        &self
            .texts
            .iter()
            .find(|(t, _)| *t == text)
            .expect("the sheet makes a field for each `Text`")
            .1
    }

    fn names(&self, names: Names) -> &Entity<TextInput> {
        &self
            .names
            .iter()
            .find(|(n, _)| *n == names)
            .expect("the sheet makes a field for each `Names`")
            .1
    }

    fn typed_author(&self, cx: &App) -> String {
        self.names(Names::Authors).read(cx).text()
    }

    /// True if a field of names holds a name that is not in its list yet.
    fn holds_typed_name(&self, cx: &App) -> bool {
        self.names
            .iter()
            .any(|(_, input)| !input.read(cx).text().trim().is_empty())
    }

    /// Makes the preview of the new cover of the form, if the form has one.
    fn show_new_cover(&mut self) {
        if let Some(Some(image)) = &self.form.cover {
            self.cover = Some(cover_preview(image));
        }
    }

    /// Makes the preview of the new spine of the form, if the form has one.
    fn show_new_spine(&mut self) {
        if let Some(Some(spine)) = &self.form.spine {
            self.spine = Some(spine_preview(spine));
        }
    }
}

fn image_format(extension: &str) -> gpui::ImageFormat {
    match extension {
        "png" => gpui::ImageFormat::Png,
        "gif" => gpui::ImageFormat::Gif,
        _ => gpui::ImageFormat::Jpeg,
    }
}

fn cover_preview(image: &CoverImage) -> Arc<gpui::Image> {
    Arc::new(gpui::Image::from_bytes(
        image_format(&image.extension),
        image.bytes.clone(),
    ))
}

/// The ring of a new cover and of a new spine: `0 0 0 2px var(--panel), 0 0 0 4px
/// var(--accent)` (`EditDetailsFetched.dc.html`, `EditDetailsSpine.dc.html`). GPUI paints
/// a later shadow over an earlier one, CSS the other way round (`docs/ui/gpui.md`, "Stacked
/// shadows"): the accent ring first, then the 2 px gap in `panel` over it.
fn new_image_ring(colors: &theme::Colors) -> Vec<gpui::BoxShadow> {
    theme::shadows(&[
        theme::Shadow::new(0., 0., 0., 4., colors.accent),
        theme::Shadow::new(0., 0., 0., 2., colors.panel),
    ])
}

fn spine_preview(spine: &NewSpine) -> Arc<gpui::Image> {
    Arc::new(gpui::Image::from_bytes(
        image_format(&spine.preview.extension),
        spine.preview.bytes.clone(),
    ))
}

impl LibraryWindow {
    /// The open sheet, for the parts of `render_edit`.
    fn edit_sheet(&self) -> &EditSheet {
        self.edit
            .as_ref()
            .expect("`render_edit` draws its parts only while `edit` is set")
    }

    pub fn edit_open(&self) -> bool {
        self.edit.is_some()
    }

    pub fn discard_open(&self) -> bool {
        self.edit.as_ref().is_some_and(|e| e.discard)
    }

    /// True if a close of the sheet loses work: a changed field, or a typed name that is not
    /// in its list yet.
    pub(crate) fn unsaved_edit(&self, cx: &App) -> bool {
        self.edit
            .as_ref()
            .is_some_and(|edit| edit.form.needs_discard_confirm() || edit.holds_typed_name(cx))
    }

    pub fn edit_form(&self) -> Option<&EditForm> {
        self.edit.as_ref().map(|e| &e.form)
    }

    /// The form of the open sheet, to change in a test or a capture. Call
    /// [`LibraryWindow::edit_changed`] after a change.
    pub fn edit_form_mut(&mut self) -> Option<&mut EditForm> {
        self.edit.as_mut().map(|e| &mut e.form)
    }

    pub fn edit_body_bounds(&self) -> Option<gpui::Bounds<gpui::Pixels>> {
        self.edit.as_ref().map(|edit| edit.scroll.bounds())
    }

    /// Scrolls the body of the sheet to its end, in a test or a capture.
    pub fn scroll_edit_to_end(&self) {
        if let Some(edit) = &self.edit {
            edit.scroll.scroll_to_bottom();
        }
    }

    /// Scrolls the body of the sheet so that its content starts `top` px over the top of the
    /// body, in a capture: a board that shows a field in the middle of "More details"
    /// (`EditDetailsVoice.dc.html`).
    pub fn scroll_edit_to(&self, top: f32) {
        if let Some(edit) = &self.edit {
            edit.scroll.set_offset(gpui::point(px(0.), px(-top)));
        }
    }

    /// Gives the text fields the values of the form after a change through
    /// [`LibraryWindow::edit_form_mut`].
    pub fn edit_changed(&mut self, cx: &mut Context<Self>) {
        self.sync_inputs(cx);
    }

    /// The text field of the sheet named `name`: "title", "series", "number",
    /// "publisher", "published", "pages", "description", "authors", "genres", "tags",
    /// or an identifier scheme.
    pub fn edit_input(&self, name: &str) -> Option<Entity<TextInput>> {
        let edit = self.edit.as_ref()?;
        let text = match name {
            "title" => Some(Text::Title),
            "series" => Some(Text::Series),
            "number" => Some(Text::Number),
            "publisher" => Some(Text::Publisher),
            "published" => Some(Text::Published),
            "pages" => Some(Text::Pages),
            "description" => Some(Text::Description),
            _ => None,
        };
        let names = match name {
            "authors" => Some(Names::Authors),
            "genres" => Some(Names::Genres),
            "tags" => Some(Names::Tags),
            _ => None,
        };
        match (text, names) {
            (Some(text), _) => Some(edit.text(text).clone()),
            (_, Some(names)) => Some(edit.names(names).clone()),
            _ => edit
                .identifiers
                .iter()
                .find(|(s, _)| s == name)
                .map(|(_, input)| input.clone()),
        }
    }

    pub fn open_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // On the library, Cmd+E edits the selected books (`many/sheet.rs`).
        match self.state.edit_target() {
            Some(EditTarget::Many) => self.open_edit_many(cx),
            Some(EditTarget::One(detail)) => self.open_edit_of(&detail, window, cx),
            None => {}
        }
    }

    /// ⌘E in the reader: the reader closes, and the page of its book shows with the sheet
    /// open. The Voices dialog of the reader sends the reader to Edit details
    /// (`docs/ui/accessibility.md`, "The robots"). The sheet opens once the first action of
    /// the page has the focus, so that the focus goes back to the page when the sheet
    /// closes. The page says that the reader closed: otherwise the focus comes back to the
    /// page after the sheet, and nothing says that the reader closed or that listening
    /// stopped. Without the Admin level nothing happens: the sheet needs it.
    pub fn edit_from_reader(&mut self, cx: &mut Context<Self>) {
        if !self.state.is_admin() {
            return;
        }
        let (Some(reader), Some(book)) = (self.reader.clone(), self.state.book.selected) else {
            return;
        };
        self.select_book(book, cx);
        self.book.after_focus = Some(crate::book::screen::AfterFocus::EditDetails);
        self.say_on_page(text!("edit-reader-closed-spoken").to_owned());
        reader.update(cx, |reader, cx| reader.close_book(cx));
        cx.notify();
    }

    /// Opens the edit details sheet for `detail`, over the screen that shows: the book
    /// screen, or Library health, whose fixes edit a book in place
    /// (`HealthEditDetails.dc.html`).
    pub(crate) fn open_edit_of(
        &mut self,
        detail: &BookDetail,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = self.state.edit_form(detail) else {
            return;
        };
        self.desk.menu = None;
        let scroll = gpui::ScrollHandle::new();
        let mut subscriptions = Vec::new();
        let mut texts = Vec::new();
        for text in Text::ALL {
            let value = form.text(&text.field()).unwrap_or_default().to_owned();
            let placeholder = form.placeholder(&text.field());
            // An empty field does not say a placeholder that stands for "no value": "Series
            // entry None." sounds like a field that holds the word
            // (`docs/ui/accessibility.md`, "The robots").
            let spoken_placeholder = form
                .spoken_placeholder(&text.field())
                .map(SharedString::from);
            let input = cx.new(|cx| {
                let mut input = if text == Text::Description {
                    TextInput::multiline(placeholder, cx)
                        .bare()
                        .return_breaks_lines()
                        .reveal_in(scroll.clone())
                } else {
                    TextInput::new(placeholder, cx).bare()
                };
                input.set_text(&value, cx);
                input.set_a11y_placeholder(spoken_placeholder);
                input
            });
            subscriptions.push(
                cx.subscribe(&input, move |this, _, event: &InputEvent, cx| {
                    match event {
                        InputEvent::Changed(value) => {
                            if let Some(edit) = &mut this.edit {
                                edit.form.set_text(&text.field(), value.clone());
                                cx.notify();
                            }
                        }
                        // Return saves, as the default button of the sheet. In the
                        // description, Return starts a new line and Cmd+Return saves.
                        InputEvent::Submitted(_) => {
                            this.save_edit_now(cx);
                        }
                    }
                }),
            );
            texts.push((text, input));
        }
        let mut names = Vec::new();
        for kind in Names::ALL {
            let placeholder = form.placeholder(&kind.field());
            // The field says that Return adds the name, and not saves as in the other
            // fields of the sheet (`docs/ui/accessibility.md`, "The robots").
            let input = cx.new(|cx| {
                let input = TextInput::new(placeholder, cx)
                    .bare()
                    .a11y_description(text!("edit-add-name-hint"));
                if kind == Names::Authors {
                    input.passes_arrows()
                } else {
                    input
                }
            });
            subscriptions.push(
                cx.subscribe(&input, move |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Changed(_) => {
                        if let Some(edit) = &mut this.edit {
                            edit.form.reset_author_choice();
                        }
                        cx.notify();
                    }
                    InputEvent::Submitted(typed) => match kind {
                        Names::Authors => this.pick_author(None, cx),
                        _ => this.add_name(kind, typed.clone(), cx),
                    },
                }),
            );
            names.push((kind, input));
        }
        self.edit = Some(EditSheet {
            form,
            texts,
            names,
            identifiers: Vec::new(),
            focus: cx.focus_handle(),
            cover: None,
            spine: None,
            section_hover: None,
            section_choice: Rc::new(Cell::new(None)),
            cover_button: Rc::new(Cell::new(None)),
            spine_button: Rc::new(Cell::new(None)),
            scroll,
            discard: false,
            discard_focus: cx.focus_handle(),
            menu_focus: cx.focus_handle(),
            more_focus: cx.focus_handle().tab_stop(true),
            said: None,
            leaving: None,
            section_only: false,
            _subscriptions: subscriptions,
        });
        self.sync_identifier_inputs(cx);
        // The sheet opens with the focus on its first field, Title. Without a focus in the
        // sheet, the trap gives it to the first text field: an identifier of the cover
        // column (`docs/ui/accessibility.md`, "The robots").
        if let Some(edit) = &self.edit {
            window.focus(&edit.text(Text::Title).focus_handle(cx));
        }
        self.load_voice(cx);
        cx.notify();
    }

    /// Asks the backend for the voice of the book (it detects it if the book has none
    /// yet) and the voices of its language on this Mac, for the Voice field.
    fn load_voice(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(edit)) = (self.library(), &self.edit) else {
            return;
        };
        let request = edit.form.voice_request(library);
        let asked = request.clone();
        self.call(
            None,
            cx,
            move |backend| actions::load_voice(backend, &request),
            move |view, reply, _| {
                if let Some(edit) = &mut view.edit {
                    edit.form.apply_voice(reply, &asked);
                }
            },
        );
    }

    fn set_voice(&mut self, voice: Option<String>, cx: &mut Context<Self>) {
        if let Some(edit) = &mut self.edit {
            edit.form.set_voice(voice);
        }
        self.desk.menu = None;
        cx.notify();
    }

    /// Opens the section menu, or closes it. The current choice is under the pointer
    /// until the pointer moves over another item.
    fn toggle_section_menu(&mut self, cx: &mut Context<Self>) {
        if let Some(edit) = &mut self.edit {
            edit.section_hover = edit.form.section_menu().iter().position(|item| match item {
                SectionItem::Automatic { chosen, .. } | SectionItem::Genre { chosen, .. } => {
                    *chosen
                }
                _ => false,
            });
        }
        self.toggle_menu(Menu::Section, cx);
    }

    fn set_section(&mut self, genre: Option<ryn_api::Genre>, cx: &mut Context<Self>) {
        if let Some(edit) = &mut self.edit {
            edit.form.set_section(genre);
            // The reader chose: the sheet stays for Save, as after any edit of the sheet.
            edit.section_only = false;
        }
        self.desk.menu = None;
        cx.notify();
    }

    /// "Change…" of "In the 3D library" in the Details tab: opens the edit details sheet
    /// at its end, with the section menu open (`EditDetailsSection.dc.html`). It needs
    /// the Admin level, as the sheet does.
    pub fn change_section(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_edit(window, cx);
        if let Some(edit) = &mut self.edit {
            edit.section_only = true;
        }
        self.show_section_menu(cx);
    }

    /// Escape on the section menu. A menu that "Change…" of the Details tab opened closes
    /// the sheet too, and the focus goes back to "Change…": otherwise Escape closes only
    /// the menu and leaves the focus in a sheet that the reader did not open
    /// (`docs/ui/accessibility.md`, "The robots"). A sheet with changes asks first, as Cancel
    /// does. Else only the menu closes (the window handles `ui::CloseMenu`).
    fn close_section_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.edit.as_ref().is_some_and(|edit| edit.section_only) {
            cx.propagate();
            return;
        }
        self.desk.menu = None;
        self.cancel_edit(window, cx);
        if self.edit.is_none() {
            window.focus(&self.book.section_change_focus);
        }
        cx.notify();
    }

    pub fn show_section_menu(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.edit else { return };
        // The section field is behind "More details".
        edit.form.show_more();
        edit.scroll.scroll_to_bottom();
        self.desk.menu = None;
        self.toggle_section_menu(cx);
    }

    /// Opens the section "More details" of the sheet, or closes it. A closed section takes
    /// its fields out of the Tab order: the focus goes to the button, and a menu of a field
    /// of the section closes, so that no focus stays in a field that the sheet no longer
    /// draws.
    pub fn toggle_edit_more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.edit else { return };
        edit.form.toggle_more();
        if !edit.form.more_open {
            if matches!(
                self.desk.menu,
                Some(
                    Menu::Language
                        | Menu::Voice
                        | Menu::Section
                        | Menu::Spine
                        | Menu::AddIdentifier
                )
            ) {
                self.desk.menu = None;
            }
            window.focus(&edit.more_focus);
        }
        cx.notify();
    }

    /// Opens the section "More details" of the open sheet. Edit details opened from Clean up
    /// opens with it open: a finding can name a field of the section (an invalid ISBN, a
    /// missing publisher or page count; `HealthEditDetails.dc.html`).
    pub fn show_edit_more(&mut self, cx: &mut Context<Self>) {
        if let Some(edit) = &mut self.edit {
            edit.form.show_more();
            cx.notify();
        }
    }

    fn sync_identifier_inputs(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.edit else { return };
        let wanted = edit.form.values.identifiers.clone();
        let mut fields = Vec::new();
        for (scheme, value) in wanted {
            let existing = edit
                .identifiers
                .iter()
                .find(|(s, _)| *s == scheme)
                .map(|(_, input)| input.clone());
            let input =
                match existing {
                    Some(input) => {
                        if input.read(cx).text() != value {
                            input.update(cx, |input, cx| input.set_text(&value, cx));
                        }
                        input
                    }
                    None => {
                        // The placeholder "–" is not spoken: an empty identifier says only
                        // its label.
                        let spoken_placeholder = edit
                            .form
                            .spoken_placeholder(&Field::Identifier(scheme.clone()))
                            .map(SharedString::from);
                        let input = cx.new(|cx| {
                            let mut input = TextInput::new("–", cx).bare();
                            input.set_text(&value, cx);
                            input.set_a11y_placeholder(spoken_placeholder);
                            input
                        });
                        let key = scheme.clone();
                        edit._subscriptions.push(cx.subscribe(
                            &input,
                            move |this, _, event: &InputEvent, cx| match event {
                                InputEvent::Changed(value) => {
                                    if let Some(edit) = &mut this.edit
                                        && edit.form.set_text(
                                            &Field::Identifier(key.clone()),
                                            value.clone(),
                                        )
                                    {
                                        cx.notify();
                                    }
                                }
                                InputEvent::Submitted(_) => {
                                    this.save_edit_now(cx);
                                }
                            },
                        ));
                        input
                    }
                };
            fields.push((scheme, input));
        }
        edit.identifiers = fields;
    }

    fn sync_inputs(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.edit else { return };
        let form = edit.form.clone();
        for (text, input) in &edit.texts {
            let value = form.text(&text.field()).unwrap_or_default().to_owned();
            if input.read(cx).text() != value {
                input.update(cx, |input, cx| input.set_text(&value, cx));
            }
        }
        for (kind, input) in &edit.names {
            let placeholder = form.placeholder(&kind.field());
            input.update(cx, |input, cx| input.set_placeholder(placeholder, cx));
        }
        self.sync_identifier_inputs(cx);
        cx.notify();
    }

    /// Cancel and Escape: with changes, the alert "Discard N changes?" asks first. A typed
    /// name goes into its list before, so that the alert counts it and "Keep editing" keeps it.
    pub fn cancel_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.add_typed_names(cx);
        let Some(edit) = &mut self.edit else { return };
        if !edit.form.needs_discard_confirm() {
            self.close_edit(window, cx);
            return;
        }
        self.desk.menu = None;
        edit.discard = true;
        window.focus(&edit.discard_focus);
        cx.notify();
    }

    pub fn keep_editing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(edit) = &mut self.edit {
            edit.discard = false;
            window.focus(&edit.focus);
            cx.notify();
        }
    }

    pub fn close_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.take().is_some() {
            self.desk.menu = None;
            window.focus(&self.focus.main);
            self.edit_closed(cx);
            cx.notify();
        }
    }

    /// After the sheet closes over Library health, the panel shows the same check and
    /// its findings load again: a fixed book leaves the list. A page that held the sheet
    /// for a book of the library ([`crate::book::held::Held`]) lets go in the same frame,
    /// so that the focus goes from the sheet straight to the book of the library.
    fn edit_closed(&mut self, cx: &mut Context<Self>) {
        if self.state.edit_closed_reloads_health() {
            self.load_health(cx);
        }
        self.leave_held_page(cx);
    }

    pub fn save_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.save_edit_now(cx) {
            window.focus(&self.focus.main);
        }
    }

    /// Saves the changed fields, with each typed name. Returns true if the sheet closed.
    fn save_edit_now(&mut self, cx: &mut Context<Self>) -> bool {
        self.add_typed_names(cx);
        let Some(edit) = &self.edit else {
            return false;
        };
        let save = match edit.form.save() {
            Ok(save) => save,
            Err(help) => {
                self.error(help, cx);
                return false;
            }
        };
        self.edit = None;
        self.desk.menu = None;
        // The focused field went with the sheet: the window takes the focus back.
        self.focus.focus_window = true;
        let request = match save {
            EditSave::Close => {
                self.edit_closed(cx);
                cx.notify();
                return true;
            }
            EditSave::Save(request) => *request,
        };
        self.leave_held_page(cx);
        let count = request.count;
        let default_number = request.default_number.clone();
        self.call(
            Some(text!("edit-saving")),
            cx,
            move |backend| actions::save_edit_now(backend, &request),
            move |view, report, cx| {
                let then = view
                    .state
                    .apply_saved_edit(&report, count, default_number.as_deref());
                if then.refresh {
                    view.refresh(cx);
                }
                if then.load_health {
                    view.load_health(cx);
                }
            },
        );
        true
    }

    fn undo_field(&mut self, field: Field, cx: &mut Context<Self>) {
        if let Some(edit) = &mut self.edit {
            edit.form.undo(&field);
            if field == Field::Cover {
                edit.cover = None;
            }
            if field == Field::Spine {
                edit.spine = None;
            }
        }
        self.sync_inputs(cx);
    }

    /// Chooses the language. The voice goes back to automatic, and the Voice menu lists
    /// the voices of the new language.
    fn set_language(&mut self, language: Option<String>, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.edit else {
            return;
        };
        let request = edit.form.set_language(language);
        self.desk.menu = None;
        let asked = request.clone();
        self.call(
            None,
            cx,
            move |backend| actions::set_language(backend, &request),
            move |view, voices, _| {
                if let Some(edit) = &mut view.edit {
                    edit.form.apply_language_voices(&asked, voices);
                }
            },
        );
        cx.notify();
    }

    fn add_identifier(&mut self, scheme: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.desk.menu = None;
        if let Some(edit) = &mut self.edit {
            edit.form.add_identifier(scheme);
        }
        self.sync_inputs(cx);
        if let Some(input) = self
            .edit
            .as_ref()
            .and_then(|e| e.identifiers.iter().find(|(s, _)| s == scheme))
        {
            window.focus(&input.1.focus_handle(cx));
        }
    }

    /// Takes a new cover for the sheet. It is saved with the other changes. `from` names
    /// the source of a fetched cover.
    pub fn set_cover(
        &mut self,
        cover: Option<CoverImage>,
        from: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(edit) = &mut self.edit else { return };
        edit.cover = cover.as_ref().map(cover_preview);
        edit.form.set_cover(cover, from);
        edit.say_cover();
        cx.notify();
    }

    pub(crate) fn load_cover(
        &mut self,
        source: CoverSource,
        busy: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let (Some(library), Some(edit)) = (self.library(), &self.edit) else {
            return;
        };
        self.desk.menu = None;
        let request = edit.form.cover_request(library, source);
        let from = request.from.clone();
        let asked = EditBook {
            library: request.library.clone(),
            book: request.book,
        };
        self.call(
            busy,
            cx,
            move |backend| actions::load_cover(backend, &request),
            move |view, image, cx| {
                if let Some(edit) = &mut view.edit
                    && edit.form.apply_cover(image, from, &asked)
                {
                    edit.show_new_cover();
                    edit.say_cover();
                    cx.notify();
                }
            },
        );
    }

    /// Takes a new spine image for the sheet, or `None` to remove the spine. It is saved
    /// with the other changes.
    pub fn set_spine(&mut self, spine: Option<NewSpine>, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.edit else { return };
        edit.spine = spine.as_ref().map(spine_preview);
        edit.form.set_spine(spine);
        edit.say_spine();
        cx.notify();
    }

    pub fn load_spine(&mut self, source: SpineSource, cx: &mut Context<Self>) {
        let (Some(library), Some(edit)) = (self.library(), &self.edit) else {
            return;
        };
        self.desk.menu = None;
        let request = edit.form.spine_request(library, source);
        let source = request.source.clone();
        let asked = EditBook {
            library: request.library.clone(),
            book: request.book,
        };
        self.call(
            None,
            cx,
            move |backend| actions::load_spine(backend, &request),
            move |view, preview, cx| {
                if let Some(edit) = &mut view.edit
                    && edit.form.apply_spine(source, preview, &asked)
                {
                    edit.show_new_spine();
                    edit.say_spine();
                    cx.notify();
                }
            },
        );
    }

    /// "Fetch details" of the book screen (the "…" menu, or "Fetch again"): opens the sheet and
    /// fetches into it. Nothing is stored until "Save" (`EditDetailsFetched.dc.html`).
    pub fn fetch_into_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.is_none() {
            self.open_edit(window, cx);
        }
        self.lookup_metadata(cx);
    }

    /// "Fetch details" in the sheet: fills the fields from the metadata sources. It stores nothing.
    fn lookup_metadata(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(edit)) = (self.library(), &self.edit) else {
            return;
        };
        let request = edit.form.metadata_request(library);
        let asked = request.edit_book();
        self.call(
            Some(text!("edit-fetching-metadata")),
            cx,
            move |backend| actions::lookup_metadata(backend, &request),
            move |view, lookup, cx| view.edit_fetched(&lookup, &asked, cx),
        );
    }

    /// Takes the reply of "Fetch metadata" for `book` into the open sheet. A screen reader
    /// hears what the fetch filled: the notice of the sheet shows without a focus, and the
    /// status "Fetching metadata" went away without a word.
    pub fn edit_fetched(
        &mut self,
        lookup: &ryn_api::MetadataLookup,
        asked: &EditBook,
        cx: &mut Context<Self>,
    ) {
        // The answer for another book, or for a book of another library, changes nothing.
        let Some(edit) = &mut self.edit else { return };
        if !edit.form.apply_metadata(lookup, asked) {
            return;
        }
        edit.show_new_cover();
        if let Some(words) = edit.form.fetch_spoken() {
            edit.say(words);
        }
        self.sync_inputs(cx);
    }

    pub(crate) fn render_edit(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let edit = self.edit.as_ref()?;
        let form = &edit.form;
        let colors = &t.colors;
        // The dialog has the title as its name and the book as its description: the two
        // lines of the head are not spoken again.
        // The fetch searches with the title and the authors that the sheet shows.
        let fetch = ui::button("edit-fetch", Kind::Normal)
            .icon(Icon::Fetch)
            .label(text!("edit-fetch-metadata"));
        let head = sheet::head_shell(t)
            .flex_row()
            .items_start()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .a11y_hidden()
                    .child(ui::sm(t).child(crate::fit::fit_text(form.heading.clone(), 1)))
                    .child(sheet::title(text!("edit-title")).text_color(c(colors.ink))),
            )
            .child(
                fetch
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.lookup_metadata(cx))),
            );
        // After "Fetch details": what the fetch filled (`.notice.info`).
        let notice = form.fetch_notice().map(|(title, text)| {
            div().pt(px(14.)).px(px(24.)).child(
                ui::notice_of(t, ui::NoticeKind::Info, Icon::Check, &title, &text)
                    .debug_selector(|| "edit-fetch-notice".into()),
            )
        });
        let fetched = notice.is_some();
        let body = sheet::columns_body(
            "edit-body",
            &edit.scroll,
            self.render_edit_side(t, window, cx),
            self.render_edit_form(t, window, cx),
        )
        .debug_selector(|| "edit-body".into())
        .pt(px(if fetched { 18. } else { 20. }))
        // The body takes the height of its content up to its greatest height, and
        // gives up room only where the window is too low for the sheet.
        .flex_initial()
        .max_h(px(if fetched {
            BODY_HEIGHT_FETCHED
        } else {
            BODY_HEIGHT
        }));
        let (count, note) = form.summary_parts();
        let summary = sheet::summary_with_note(t, count, note);
        let foot =
            sheet::foot(t)
                .child(summary)
                .child(
                    ui::button("edit-cancel", Kind::Normal)
                        .label(text!("edit-cancel"))
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.cancel_edit(window, cx)
                        })),
                )
                .child(
                    ui::button("edit-save", Kind::Primary)
                        .label(form.save_label())
                        .build(t)
                        .debug_selector(|| "edit-save".into())
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.save_edit(window, cx)
                        })),
                );
        let width = sheet::width(window, SHEET_WIDTH);
        let height = sheet::height(window, SHEET_TOP, SHEET_BOTTOM);
        // A change that no focus says: a live node with a new id for each text, so that a
        // screen reader speaks it once (`docs/ui/accessibility.md`, "The robots").
        let said = edit.said.as_ref().map(|(count, words)| {
            div().id(("edit-said", *count)).absolute().size_0().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words.clone())
                    .live(gpui::Live::Polite),
            )
        });
        // The button of the name that the user just removed, without a box ([`Leaving`]).
        let leaving = edit.leaving.as_ref().map(|leaving| {
            div().absolute().size_0().a11y(
                gpui::A11y::labeled(gpui::Role::Button, leaving.label.clone()).key(leaving.key),
            )
        });
        // Orca reads each text of three words or more of a dialog that is not a control
        // when the focus goes into it: the labels and the notes of the fields are not texts
        // of their own, their controls say them. Orca reads the description only if the
        // dialog has no such text, so the name says the book: "Thoreau, Henry David" alone
        // says the author without the title. The description says the keys: Return saves,
        // but adds the name in the fields of the lists; "More details" shows the other
        // fields; and the cover column comes after Save in the Tab order. Without it, the
        // reader goes through the cover column with Shift-Tab to look for Save
        // (`docs/ui/accessibility.md`, "The robots").
        let dialog = sheet::panel(t, "edit-dialog", || "edit-sheet".into(), width)
            .a11y(
                gpui::A11y::labeled(gpui::Role::Dialog, form.dialog_spoken())
                    .modal()
                    .description(text!("edit-dialog-keys")),
            )
            .max_h(px(height))
            .key_context(EDIT_CONTEXT)
            .track_focus(&edit.focus)
            .on_action(
                cx.listener(|this, _: &CloseDialog, window, cx| this.cancel_edit(window, cx)),
            )
            .on_action(cx.listener(|this, _: &ChooseCover, _, cx| this.choose_cover(cx)))
            .on_action(cx.listener(|this, _: &PasteCover, _, cx| this.paste_cover(cx)))
            // The key of the menu of a book (Shift-F10, the Menu key) opens no menu behind
            // the sheet: otherwise it opens the menu of the book under the scrim
            // (`docs/ui/accessibility.md`, "The robots").
            .on_action(|_: &crate::menus::BookMenu, _, _| {})
            .type_style(&crate::theme::ty::BODY)
            .child(head)
            .children(notice)
            .child(body)
            .child(foot)
            .children(said)
            .children(leaving);
        let discard = edit.discard.then(|| self.render_discard(t, cx));
        Some(
            sheet::backdrop(t, "edit-backdrop", SHEET_TOP)
                .child(dialog)
                .children(discard)
                .into_any_element(),
        )
    }

    /// The alert "Discard N changes?" over the sheet (`Alerts.dc.html`) of Escape and "Cancel"
    /// with changes names the changed fields. "Keep editing" is the default; Escape keeps
    /// editing too.
    fn render_discard(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let edit = self.edit_sheet();
        let keep =
            sheet::alert_button(t, "discard-keep", Kind::Primary, text!("edit-keep-editing"))
                .on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.keep_editing(window, cx)),
                );
        let discard =
            sheet::alert_button(t, "discard-changes", Kind::Normal, text!("edit-discard"))
                .on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.close_edit(window, cx)),
                );
        // The sheet's scrim already dims the window: this layer only centres the alert
        // and takes the clicks.
        sheet::alert_over_sheet(
            t,
            sheet::AlertText {
                scrim: "discard-scrim",
                id: "discard-alert",
                title: &edit.form.discard_title(),
                text: &edit.form.discard_text(),
                buttons: vec![keep.into_any_element(), discard.into_any_element()],
            },
            &edit.discard_focus,
        )
        .on_action(cx.listener(|this, _: &CloseDialog, window, cx| this.keep_editing(window, cx)))
        .into_any_element()
    }

    fn render_edit_side(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let edit = self.edit_sheet();
        let form = &edit.form;
        let colors = &t.colors;
        let cover = match (&form.cover, &edit.cover) {
            (Some(Some(_)), Some(image)) => ui::cover_image(t, image.clone(), SIDE),
            (Some(_), _) => ui::cover(t, None, SIDE, false),
            (None, _) => ui::cover(t, form.cover_path.as_ref(), SIDE, false),
        };
        let cover_changed = form.changed(&Field::Cover);
        // The picture of the cover, and the words on a cover without an image, are not
        // spoken: "Change cover" and the Undo of a new cover say the cover.
        let cover = cover::frame()
            .rounded(px(4.))
            .a11y_hidden()
            .child(cover)
            .when(cover_changed, |d| d.shadow(new_image_ring(colors)));
        let open = self.desk.menu == Some(Menu::Cover);
        let change = cover::change_cover(open)
            .build(t)
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, text!("edit-change-cover")).expanded(open),
            )
            .debug_selector(|| "change-cover".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Cover, cx)));
        let menu = open.then(|| {
            let fetch_from = |id: &'static str, label: &'static str| {
                ui::menu_action(
                    SharedString::from(format!("cover-from-{id}")),
                    Icon::Download,
                    label,
                )
                .build(t)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    // The form fills in the typed title and authors.
                    let source = CoverSource::FetchFrom {
                        source: id.to_owned(),
                        query: None,
                    };
                    this.load_cover(source, Some(text!("edit-fetching-cover")), cx)
                }))
            };
            // The menu is named by its button: its heading "Fetch a cover" named it, and the
            // reader took it for a menu of downloads only.
            named_menu(t, "cover-menu", text!("edit-change-cover"))
                .debug_selector(|| "cover-menu".into())
                .min_w(px(260.))
                .child(
                    ui::menu_action("cover-choose", Icon::Image, text!("edit-choose-image"))
                        .kbd("⌘O")
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.choose_cover(cx))),
                )
                .child(
                    ui::menu_action("cover-paste", Icon::Paste, text!("edit-paste-image"))
                        .kbd("⌘V")
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.paste_cover(cx))),
                )
                .child(
                    ui::menu_action("cover-file", Icon::File, text!("edit-cover-from-file"))
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.load_cover(CoverSource::BookFile, None, cx)
                        })),
                )
                .child(ui::menu_rule(t))
                .child(ui::menu_heading(t, text!("edit-fetch-cover")))
                .child(fetch_from(
                    "openlibrary",
                    text!("edit-cover-from-open-library"),
                ))
                .child(fetch_from("google", text!("edit-cover-from-google")))
                .child(ui::menu_rule(t))
                .child(
                    ui::menu_action("cover-remove", Icon::Trash, text!("edit-remove-cover"))
                        .danger()
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.desk.menu = None;
                            this.set_cover(None, None, cx)
                        })),
                )
                .into_any_element()
        });
        let sizes = form.cover_sizes();
        // The column has a gap of 12 px (`EditDetails.dc.html`). Under a new cover with
        // only its line, the gap is 10 px (`EditDetailsFetched.dc.html`). A fetched cover
        // keeps 12 px and shows its sizes 2 px under the line (`CoversFetch.dc.html`).
        let gap = if cover_changed && sizes.is_none() {
            10.
        } else {
            12.
        };
        let mut side = div()
            .w(px(cover::column_width(window, t)))
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(gap))
            .child(cover);
        if let Some(line) = form.cover_line() {
            side = side.child(
                was_row(t)
                    .mt_0()
                    .debug_selector(|| "edit-cover-line".into())
                    // If a word of the line does not fit beside Undo (Tamil "அட்டைப்படம்"),
                    // Undo moves under the line, and the line breaks no word
                    // (`FitText::keeps_words`).
                    .flex_wrap()
                    .child(changed_dot(t))
                    // The line wraps in the narrow cover column (`EditDetailsFetched`). Its
                    // Undo says it.
                    .child(
                        div()
                            .flex_1()
                            .a11y_hidden()
                            .child(crate::fit::fit_text(line, usize::MAX).keeps_words()),
                    )
                    .child(self.undo_button(t, Field::Cover, cx)),
            );
        }
        // "Fetch a cover": both sizes, and a warning for a smaller cover
        // (`CoversFetch.dc.html`, `CoversFetchSmaller.dc.html`).
        if let Some((size, now, warning)) = sizes {
            side = side.child(
                div()
                    .debug_selector(|| "edit-cover-sizes".into())
                    .tnum()
                    .mt(px(2. - gap))
                    .pl(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(ui::sm(t).text_color(c(colors.ink)).child(div().child(
                        gpui::StyledText::new(format!("{size}{now}")).with_highlights([
                            (
                                0..size.len(),
                                gpui::HighlightStyle {
                                    font_weight: Some(FontWeight(600.)),
                                    ..Default::default()
                                },
                            ),
                            (size.len()..size.len() + now.len(), c(colors.ink_2).into()),
                        ]),
                    )))
                    .children(
                        warning.map(|warning| ui::sm(t).text_color(c(colors.warn)).child(warning)),
                    ),
            );
        }
        // The menu opens 6 px under the button, also when the label wraps on two lines, or
        // 6 px over it if the window has no room under it.
        side.child(
            self.anchor_below_or_over(change, menu, 6., &edit.cover_button)
                .w_full(),
        )
    }

    /// The identifiers (`.idr`) in "More details": the label, then the value, which edits
    /// in place, and "Add identifier".
    fn render_edit_identifiers(
        &self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let edit = self.edit_sheet();
        let form = &edit.form;
        let colors = &t.colors;
        let mut ids = div()
            .debug_selector(|| "edit-identifiers".into())
            .flex()
            .flex_col()
            .child(ui::lbl(t, text!("edit-identifiers"), false).mb(px(4.)));
        if edit.identifiers.is_empty() {
            ids = ids.child(ui::sm(t).py(px(7.)).child(text!("edit-identifiers-none")));
        }
        let count = edit.identifiers.len();
        for (index, (scheme, input)) in edit.identifiers.iter().enumerate() {
            let field = Field::Identifier(scheme.clone());
            let changed = form.changed(&field);
            let focus = input.focus_handle(cx);
            let focused = focus.is_focused(window);
            let label = identifier_label(scheme);
            // The field says that it holds an identifier, and its label, not its
            // placeholder "–"; the label beside it is not spoken again.
            let spoken = identifier_spoken(scheme);
            input.update(cx, |input, _| input.set_a11y_label(spoken));
            let row = div()
                .debug_selector(move || format!("edit-identifier {index}"))
                .flex()
                .items_center()
                .gap(px(8.))
                .py(px(7.))
                .border_t_1()
                .border_color(c(colors.line))
                .when(index + 1 == count, |d| d.border_b_1())
                // `.idr` sets only the size: the line is the 20 px of `.win`, and a row is
                // 35 px high with its rule (`HealthEditDetails.dc.html`).
                .tnum()
                .text_size(px(12.5))
                .line_height(px(20.))
                .child(
                    div()
                        .w(px(ID_LABEL))
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .text_color(c(colors.ink_2))
                        .when(changed, |d| d.child(changed_dot(t)))
                        // A long label ("Open Library work") wraps, as the board draws it:
                        // cut, it would read as another label ("Open Library").
                        .child(div().min_w_0().a11y_hidden().child(label)),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .cursor_text()
                        .text_color(c(if changed {
                            colors.accent_ink
                        } else {
                            colors.ink
                        }))
                        .on_mouse_down(MouseButton::Left, move |_, window, _| window.focus(&focus))
                        .child(input.clone())
                        .when(focused, |d| d.child(ui::focus_ring(t, 4.))),
                );
            ids = ids.child(row);
            if changed && let Some((was, _)) = self.was(t, &field, cx) {
                ids = ids.child(was.mt(px(2.)).mb(px(4.)));
            }
        }
        let add_open = self.desk.menu == Some(Menu::AddIdentifier);
        let add =
            ui::button("add-identifier", Kind::Link)
                .size(Size::Small)
                .label(text!("edit-add-identifier"))
                .pressed(add_open)
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_menu(Menu::AddIdentifier, cx)
                }));
        let missing = form.missing_identifiers();
        let add_menu = (add_open && !missing.is_empty()).then(|| {
            let mut menu =
                named_menu(t, "identifier-menu", text!("edit-add-identifier")).w(px(220.));
            for scheme in missing {
                let label = identifier_label(scheme);
                menu = menu.child(
                    ui::menu_action(
                        SharedString::from(format!("add-{scheme}")),
                        Icon::Plus,
                        label,
                    )
                    .build(t)
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, window, cx| {
                            this.add_identifier(scheme, window, cx)
                        },
                    )),
                );
            }
            menu.into_any_element()
        });
        ids = ids.child(
            div()
                .flex()
                .mt(px(6.))
                .ml(px(-6.))
                .child(self.anchor(add, add_menu, 32., false)),
        );
        ids
    }

    /// The column of fields: the common fields, "More details", and while it is open the
    /// other fields, the spine, and the identifiers (`EditDetails.dc.html`,
    /// `EditDetailsMore.dc.html`). A closed section draws none of its fields, so they are
    /// not in the Tab order.
    fn render_edit_form(&self, t: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let common = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(self.text_field(t, Text::Title, text!("edit-label-title"), window, cx))
            .child(self.names_field(t, Names::Authors, window, cx))
            .child(sheet::pair(
                self.text_field(t, Text::Series, text!("edit-label-series"), window, cx),
                self.text_field(t, Text::Number, text!("edit-label-number"), window, cx),
            ))
            .child(sheet::pair(
                self.names_field(t, Names::Genres, window, cx),
                self.names_field(t, Names::Tags, window, cx),
            ))
            .child(self.text_field(
                t,
                Text::Description,
                text!("edit-label-description"),
                window,
                cx,
            ))
            .child(ui::rule(t))
            .child(self.more_button(t, cx));
        if !self.edit_sheet().form.more_open {
            return common;
        }
        common
            .child(sheet::pair(
                self.text_field(
                    t,
                    Text::Publisher,
                    text!("edit-label-publisher"),
                    window,
                    cx,
                ),
                self.text_field(
                    t,
                    Text::Published,
                    text!("edit-label-published"),
                    window,
                    cx,
                ),
            ))
            .child(sheet::pair(
                self.language_field(t, cx),
                self.text_field(t, Text::Pages, text!("edit-label-pages"), window, cx),
            ))
            .child(self.voice_field(t, window, cx))
            .child(self.section_field(t, window, cx))
            // The spine and the identifiers side by side, each at the top of its half.
            .child(
                sheet::pair(
                    self.render_edit_spine(t, cx).mt_0(),
                    self.render_edit_identifiers(t, window, cx),
                )
                .items_start(),
            )
    }

    /// "More details" (`EditDetails.dc.html`): a plain button with the disclosure icon after
    /// the common fields. While closed, it counts the changes of its fields ("More details ·
    /// 2 changes"). A screen reader hears a button that is expanded or collapsed.
    fn more_button(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let edit = self.edit_sheet();
        let form = &edit.form;
        let open = form.more_open;
        let button = ui::button("edit-more", Kind::Ghost)
            .size(Size::Small)
            .icon(if open {
                Icon::DisclosureOpen
            } else {
                Icon::DisclosureClosed
            })
            .icon_px(14.)
            .label(form.more_label())
            .build(t)
            .a11y(gpui::A11y::labeled(gpui::Role::Button, form.more_spoken()).expanded(open))
            .debug_selector(|| "edit-more".into())
            .track_focus(&edit.more_focus)
            .on_click(
                cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_edit_more(window, cx)),
            );
        // The icon lines up with the fields: the button starts its 10 px of padding before
        // the column (`margin-left: -10px` of the board).
        div().flex().ml(px(-10.)).child(button)
    }

    /// The label line of a field (`.lbl`), with its line (`.lbl .was`) at the right: a
    /// change moves no field under it (`EditDetails.dc.html`). With `named`, the control
    /// under the label says the label as its name, and the label is hidden from a screen
    /// reader.
    fn label_line(
        &self,
        t: &Theme,
        label: &str,
        (field, named): (&Field, bool),
        changed: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        // The line takes the room after the label and shrinks first: the old value ends
        // with "…", and the label keeps one line. The added names and a note keep their
        // words: they wrap, and if the room after the label is narrower than their widest
        // word, the line goes under the label (a translation, or a wider font of another
        // system: "சேர்க்கப்பட்டவை:" in Nirmala UI of Windows ran out of the row).
        let was = self.was(t, field, cx);
        let wraps = was.as_ref().is_some_and(|(_, wraps)| *wraps);
        let line = was.map(|(was, wraps)| {
            let was = was.mt_0().flex_1().flex_basis(px(0.)).justify_end();
            if wraps {
                was.min_w(gpui::Length::Auto)
            } else {
                was.overflow_hidden().whitespace_nowrap()
            }
        });
        // The control under the label says the label as its name, so the label is not
        // spoken again (`docs/ui/accessibility.md`, "The robots"). The line keeps its Undo for
        // a screen reader: the label is hidden, not the row.
        let label = ui::lbl(t, label, changed).mb_0().flex_none();
        div()
            .flex()
            .when(wraps, |d| d.flex_wrap())
            .items_center()
            .gap(px(6.))
            .mb(px(6.))
            .min_w_0()
            .child(if named { label.a11y_hidden() } else { label })
            .when_some_child(line)
    }

    /// The line of a field (`.was`): "Added Victorian and Romance", "Was ~~old~~", with
    /// Undo; or the note of an unchanged field. The old value is one line: a long value
    /// ends with "…". The added names and the note wrap at their spaces: the flag is true
    /// for them. A screen reader hears the line from its Undo, and the note from the name of
    /// the field: the texts of the line are not spoken again.
    fn was(&self, t: &Theme, field: &Field, cx: &mut Context<Self>) -> Option<(Div, bool)> {
        let form = &self.edit.as_ref()?.form;
        // Not UI text: a selector of the tests.
        let selector = format!("edit-was {field:?}");
        if let Some(words) = form.added_words(field) {
            // The words wrap to more lines, from the right, when the row has no room for
            // them: each name stays whole. The names are bold.
            let mut names = div()
                .debug_selector(|| "edit-added-names".into())
                .flex_1()
                .flex()
                .flex_wrap()
                .justify_end()
                .items_center()
                .gap_x(px(6.))
                // No `min_w_0`: the line is at least as wide as its widest word
                // (`label_line`).
                // The Undo says the line to a screen reader.
                .a11y_hidden();
            for runs in words {
                names = names.child(div().flex().flex_none().children(runs.into_iter().map(
                    |(run, bold)| {
                        if bold {
                            div()
                                .font_weight(FontWeight(600.))
                                .text_color(c(t.colors.ink))
                                .child(run)
                                .into_any_element()
                        } else {
                            run.into_any_element()
                        }
                    },
                )));
            }
            return Some((
                was_row(t)
                    .debug_selector(move || selector.clone())
                    .child(names)
                    .child(self.undo_button(t, field.clone(), cx)),
                true,
            ));
        }
        if let Some(old) = form.was(field) {
            return Some((
                was_row(t)
                    .debug_selector(move || selector.clone())
                    .child(div().flex_none().a11y_hidden().child(text!("edit-was")))
                    // The old value ends with "…" where its room ends
                    // (`docs/ui/gpui.md`, "Truncation"): `truncate` cut a long
                    // description inside a word, without "…".
                    .child(
                        div()
                            .min_w_0()
                            .a11y_hidden()
                            .line_through()
                            .text_decoration_color(c(t.colors.ink_2))
                            .child(crate::fit::fit_text(old, 1)),
                    )
                    .child(self.undo_button(t, field.clone(), cx)),
                false,
            ));
        }
        // The note wraps at its spaces and keeps its words: "From the word count" in a
        // narrow column ("சொல் எண்ணிக்கையிலிருந்து" in Nirmala UI of Windows ran under the
        // label of Pages).
        form.note(field).map(|note| {
            (
                was_row(t)
                    .a11y_hidden()
                    .child(crate::fit::fit_text(note, NOTE_LINES).keeps_words()),
                true,
            )
        })
    }

    /// Undo (`.was a`). A screen reader hears the field that it undoes and what it takes
    /// back: "Undo" alone does not say its field (`docs/ui/accessibility.md`, "The robots").
    fn undo_button(&self, t: &Theme, field: Field, cx: &mut Context<Self>) -> Stateful<Div> {
        let form = &self.edit_sheet().form;
        let mut a11y = gpui::A11y::labeled(gpui::Role::Button, form.undo_spoken(&field));
        if let Some(back) = form.undo_description(&field) {
            a11y = a11y.description(back);
        }
        div()
            .id(SharedString::from(format!("undo-{field:?}")))
            .a11y(a11y)
            .flex_none()
            .cursor_pointer()
            .font_weight(FontWeight(500.))
            .text_color(c(t.colors.accent_ink))
            .child(text!("edit-undo"))
            .on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.undo_field(field.clone(), cx)),
            )
    }

    /// A labelled text field (`.fld`), with the source of a fetched value at its right.
    fn text_field(
        &self,
        t: &Theme,
        text: Text,
        label: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let edit = self.edit_sheet();
        let field = text.field();
        let changed = edit.form.changed(&field);
        // The field says its label and its note, not its placeholder ("None", "–"): the
        // label over it and the note under it are not spoken again
        // (`docs/ui/accessibility.md`, "The robots"). An empty number in the series says that
        // a save makes it 1.
        let spoken = match edit.form.spoken_note(&field) {
            Some(note) => text!("edit-label-with-note", label = label, note = note),
            None => label.to_owned(),
        };
        edit.text(text)
            .update(cx, |input, _| input.set_a11y_label(spoken));
        let mut boxed = sheet::input_box(t, edit.text(text), changed, window, cx)
            .when(matches!(text, Text::Published | Text::Pages), |d| d.tnum());
        if text == Text::Description {
            // `.inp.area`: `.inp` sets `font: inherit` after `.serif` in `quire.css`, so
            // the description is in the UI face, at the size of the board.
            boxed = boxed
                .items_start()
                .min_h(px(96.))
                .text_size(px(14.5))
                .line_height(px(23.));
        }
        let source = edit.form.source(&field).map(|name| {
            // Not UI text: a selector of the tests.
            let selector = format!("edit-source {field:?}");
            ui::source_tag(t, name).debug_selector(move || selector.clone())
        });
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(self.label_line(t, label, (&field, true), changed, cx))
            .child(boxed.when_some_child(source))
    }

    /// The language: a choice with a caret (`.inp.sel`), and its menu.
    fn language_field(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let edit = self.edit_sheet();
        let form = &edit.form;
        let changed = form.changed(&Field::Language);
        let open = self.desk.menu == Some(Menu::Language);
        let current = form.values.language.clone();
        let (text, named) = form.language_text();
        let ink = if named { t.colors.ink } else { t.colors.ink_2 };
        let label = text!("edit-label-language");
        let spoken = text!("edit-choice-spoken", label = label, value = text.as_str());
        let choice = choice_button(
            ui::inp(t, changed, open)
                .id("edit-language")
                .cursor_pointer()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .a11y_hidden()
                        .text_color(c(ink))
                        .child(text),
                )
                .child(icon(Icon::Caret, 11., c(t.colors.icon))),
            spoken,
            None,
            open,
        )
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Language, cx)));
        let focus = &edit.menu_focus;
        let menu = open.then(|| {
            let none = text!("edit-not-set");
            let mut menu = named_menu(t, "language-menu", label)
                .w(px(220.))
                .max_h(px(320.))
                .overflow_y_scroll()
                .child(
                    choice_item(
                        ui::menu_item(t, "language-none", none, current.is_none()),
                        none,
                        None,
                        current.is_none(),
                        focus,
                    )
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.set_language(None, cx)),
                    ),
                );
            for code in language_choices(current.as_deref()) {
                let chosen = current.as_deref() == Some(code.as_str());
                let owned = code.clone();
                let name = state::language_name(&code);
                menu = menu.child(
                    choice_item(
                        ui::menu_item(
                            t,
                            SharedString::from(format!("language-{code}")),
                            name,
                            chosen,
                        ),
                        name,
                        None,
                        chosen,
                        focus,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.set_language(Some(owned.clone()), cx)
                        },
                    )),
                );
            }
            menu.into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(self.label_line(t, label, (&Field::Language, true), changed, cx))
            .child(self.anchor(choice, menu, 36., false).w_full())
    }

    fn voice_field(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let edit = self.edit_sheet();
        let form = &edit.form;
        let changed = form.changed(&Field::Voice);
        let field_note = form.voice_field_note();
        let open = self.desk.menu == Some(Menu::Voice);
        let voice_note = (!changed).then(|| form.voice_note()).flatten();
        let voice = form.voice_text();
        // The choice says its label, the voice, and where the voice comes from; the line
        // under it is its description.
        let value = match &voice_note {
            Some(note) => text!(
                "edit-voice-spoken",
                voice = voice.as_str(),
                note = note.as_str()
            ),
            None => voice.clone(),
        };
        let label = text!("edit-label-voice");
        let spoken = text!("edit-choice-spoken", label = label, value = value);
        // The note starts 16 px after the name: the gap of 8 px of `.inp` and its own
        // `margin-left: 8px` (`EditDetails.dc.html`).
        let note = voice_note.map(|note| {
            ui::sm(t)
                .debug_selector(|| "edit-voice-note".into())
                .ml(px(16.))
                .flex_1()
                .min_w_0()
                .truncate()
                .a11y_hidden()
                .child(note)
        });
        let choice = choice_button(
            ui::inp(t, changed, open)
                .id("edit-voice")
                .debug_selector(|| "edit-voice-choice".into())
                .cursor_pointer()
                .gap_0()
                .child(
                    div()
                        .debug_selector(|| "edit-voice-name".into())
                        .flex_none()
                        .a11y_hidden()
                        .child(voice),
                )
                .when_some_child(note)
                .child(div().flex_1())
                .child(icon(Icon::Caret, 11., c(t.colors.icon)).ml(px(8.))),
            spoken,
            Some(field_note.as_str()),
            open,
        )
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Voice, cx)));
        let focus = &edit.menu_focus;
        let menu = open.then(|| {
            let choices = form.voice_menu();
            // Its heading "Natural" named it: the name said the kind of the first voices, not
            // what the menu chooses.
            let lines = [&choices.automatic_line, &choices.system_line];
            let mut menu = named_menu(t, "voice-menu", label)
                .debug_selector(|| "voice-menu".into())
                .w(px(voice_menu_width(t, window, lines)))
                .max_h(px(420.))
                .overflow_y_scroll()
                .child(
                    choice_item(
                        ui::menu_row_two_lines(
                            t,
                            "voice-automatic",
                            &choices.automatic,
                            &choices.automatic_line,
                            choices.automatic_chosen,
                        ),
                        &choices.automatic,
                        Some(choices.automatic_line.as_str()),
                        choices.automatic_chosen,
                        focus,
                    )
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_voice(None, cx))),
                );
            if !choices.groups.is_empty() {
                menu = menu.child(ui::menu_rule(t));
            }
            for group in choices.groups {
                menu = menu.child(ui::menu_heading(t, group.title));
                for voice in group.voices {
                    let id = voice.id;
                    // "Heart, American": the accent is a word of the item, not its second
                    // line.
                    let name = text!(
                        "edit-voice-spoken",
                        voice = voice.name.as_str(),
                        note = voice.accent.as_str()
                    );
                    menu = menu.child(
                        choice_item(
                            ui::menu_row_aside(
                                t,
                                SharedString::from(format!("voice-{id}")),
                                &voice.name,
                                &voice.accent,
                                voice.chosen,
                            ),
                            &name,
                            None,
                            voice.chosen,
                            focus,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| this.set_voice(Some(id.clone()), cx),
                        )),
                    );
                }
            }
            let system = choices.system;
            menu = menu.child(ui::menu_rule(t)).child(
                choice_item(
                    ui::menu_row_two_lines(
                        t,
                        "voice-system",
                        text!("edit-system-voice"),
                        &choices.system_line,
                        choices.system_chosen,
                    ),
                    text!("edit-system-voice"),
                    Some(choices.system_line.as_str()),
                    choices.system_chosen,
                    focus,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_voice(Some(system.clone()), cx)
                })),
            );
            menu.into_any_element()
        });
        div()
            .debug_selector(|| "edit-voice-field".into())
            .flex()
            .flex_col()
            .min_w_0()
            .child(self.label_line(t, label, (&Field::Voice, true), changed, cx))
            // The menu ends 24 px over the choice, above the label (`EditDetailsVoice.dc.html`).
            .child(self.anchor_above(choice, menu, 24.).w_full())
            // What the voice does, or that the audiobook plays only in its voice. It stays
            // after a change, so the fields under it do not move. The choice says it as its
            // description.
            .child(was_row(t).a11y_hidden().child(field_note))
    }

    /// The section in the 3D library (`EditDetailsSection.dc.html`): a choice with a
    /// caret, and its menu under it, as wide as the choice: "Automatic", the families
    /// with their genres, and Other.
    fn section_field(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let edit = self.edit_sheet();
        let form = &edit.form;
        let changed = form.changed(&Field::Section);
        let open = self.desk.menu == Some(Menu::Section);
        let section = form.section_text();
        let label = text!("edit-label-section");
        let spoken = text!(
            "edit-choice-spoken",
            label = label,
            value = section.as_str()
        );
        let choice = choice_button(
            ui::inp(t, changed, open)
                .id("edit-section")
                .debug_selector(|| "edit-section-choice".into())
                .cursor_pointer()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .a11y_hidden()
                        .child(section),
                )
                .child(icon(Icon::Caret, 11., c(t.colors.icon))),
            spoken,
            None,
            open,
        )
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_section_menu(cx)));
        let focus = &edit.menu_focus;
        // Until a frame measured the choice, the menu opens under it.
        let viewport = window.viewport_size();
        let (under, height) = match edit.section_choice.get() {
            Some(b) => section_menu_place(
                f32::from(b.top()),
                f32::from(b.bottom()),
                f32::from(viewport.height),
            ),
            None => (true, SECTION_MENU_HEIGHT),
        };
        let menu = open.then(|| {
            // As wide as the column of fields.
            let sheet = (f32::from(viewport.width) - 48.).clamp(0., SHEET_WIDTH);
            let width = sheet - 2. * BODY_X - cover::column_width(window, t) - COLUMN_GAP;
            let mut menu = named_menu(t, "section-menu", label)
                .debug_selector(|| "section-menu".into())
                .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, window, cx| {
                    this.close_section_menu(window, cx)
                }))
                .w(px(width))
                .max_h(px(height))
                .overflow_y_scroll();
            for (index, item) in form.section_menu().into_iter().enumerate() {
                let hovered = edit.section_hover == Some(index);
                let (option, genre) = match item {
                    SectionItem::Rule => {
                        menu = menu.child(ui::menu_rule(t));
                        continue;
                    }
                    SectionItem::Family(name) => {
                        menu = menu.child(ui::menu_heading(t, name));
                        continue;
                    }
                    SectionItem::Automatic { label, chosen } => (
                        choice_item(
                            ui::menu_option(
                                t,
                                "section-automatic",
                                &label,
                                Some(text!("edit-automatic-line")),
                                chosen,
                                hovered,
                            ),
                            &label,
                            Some(text!("edit-automatic-line")),
                            chosen,
                            focus,
                        ),
                        None,
                    ),
                    SectionItem::Genre { genre, chosen } => (
                        choice_item(
                            ui::menu_option(
                                t,
                                SharedString::from(format!("section-{}", genre.id())),
                                genre.label(),
                                None,
                                chosen,
                                hovered,
                            ),
                            genre.label(),
                            None,
                            chosen,
                            focus,
                        ),
                        Some(genre),
                    ),
                };
                // Not UI text: a selector of the tests.
                let selector = format!("section-item {}", genre.map_or("automatic", |g| g.id()));
                menu = menu.child(
                    option
                        .debug_selector(move || selector.clone())
                        .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                            if let Some(edit) = &mut this.edit {
                                if *over {
                                    edit.section_hover = Some(index);
                                } else if edit.section_hover == Some(index) {
                                    edit.section_hover = None;
                                }
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.set_section(genre, cx)
                        })),
                );
            }
            menu.into_any_element()
        });
        div()
            .debug_selector(|| "edit-section-field".into())
            .flex()
            .flex_col()
            .min_w_0()
            .child(self.label_line(t, label, (&Field::Section, true), changed, cx))
            .child({
                let anchored = if under {
                    self.anchor(choice, menu, 32. + SECTION_MENU_GAP, false)
                } else {
                    self.anchor_above(choice, menu, SECTION_MENU_GAP)
                };
                // A new place of the choice places the menu again in the next frame.
                let measured = edit.section_choice.clone();
                anchored
                    .w_full()
                    .on_children_prepainted(move |bounds, window, _| {
                        let now = bounds.first().copied();
                        if measured.replace(now) != now && open {
                            window.on_next_frame(|window, _| window.refresh());
                        }
                    })
            })
    }
}

/// A field that opens a menu (Language, Voice, Section) for a screen reader: a button that
/// says its label and its value, `spoken` ("Language: English"), with `more` as its
/// description, and whether its menu is open. The texts in it are hidden: the button says
/// them.
fn choice_button(
    button: Stateful<Div>,
    spoken: String,
    more: Option<&str>,
    open: bool,
) -> Stateful<Div> {
    let mut a11y = gpui::A11y::labeled(gpui::Role::Button, spoken).expanded(open);
    if let Some(more) = more {
        a11y = a11y.description(more.to_owned());
    }
    button.a11y(a11y)
}

/// An item of the menu of a field for a screen reader: its name, its second line, and its
/// state. Each item is a radio menu item, on if chosen: a plain menu item for the others
/// says no role and no state. The chosen item holds `focus`, so that the menu opens with
/// the focus on it (`docs/ui/accessibility.md`, "The robots").
fn choice_item(
    item: Stateful<Div>,
    name: &str,
    line: Option<&str>,
    chosen: bool,
    focus: &FocusHandle,
) -> Stateful<Div> {
    let mut a11y = gpui::A11y::labeled(gpui::Role::MenuItemRadio, name.to_owned()).toggled(chosen);
    if let Some(line) = line {
        a11y = a11y.description(line.to_owned());
    }
    let item = item.a11y(a11y);
    if chosen {
        item.track_focus(focus)
    } else {
        item
    }
}

/// The most lines of the note of an unchanged field (`LibraryWindow::was`).
const NOTE_LINES: usize = 2;

/// The line under a field (`.was`): 12/16 in `ink-2`, 6 px under the field.
pub(crate) fn was_row(t: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .mt(px(6.))
        .min_w_0()
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight(400.))
        .text_color(c(t.colors.ink_2))
}

/// The dot of a changed value (`.cd`): 6 px in `accent`.
fn changed_dot(t: &Theme) -> Div {
    div()
        .flex_none()
        .size(px(6.))
        .rounded_full()
        .bg(c(t.colors.accent))
}

#[cfg(test)]
#[path = "sheet_tests.rs"]
mod tests;
