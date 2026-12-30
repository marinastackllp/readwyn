// Copyright 2022 The AccessKit Authors. All rights reserved.
// Licensed under the Apache License, Version 2.0 (found in
// the LICENSE-APACHE file) or the MIT license (found in
// the LICENSE-MIT file), at your option.

// Derived from Chromium's accessibility abstraction.
// Copyright 2017 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE.chromium file.

use accesskit::{
    Action, ActionData, ActionRequest, Affine, Live, NodeId, Orientation, Point, Rect, Role,
    TextPosition, Toggled, TreeId,
};
use accesskit_consumer::{FilterResult, FullNodeId, NodeRef, Tree, TreeState};
use atspi_common::{
    CoordType, Granularity, Interface, InterfaceSet, Layer, Politeness, RelationType,
    Role as AtspiRole, ScrollType, State, StateSet,
};
use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
    sync::{Arc, RwLock, RwLockReadGuard, Weak},
};

use crate::{
    Action as AtspiAction, DocumentEvent, Error, ObjectEvent, Property, Rect as AtspiRect, Result,
    adapter::Adapter,
    context::{AppContext, Context},
    filters::filter,
    text_attributes::ATTRIBUTE_GETTERS,
    util::*,
};

pub(crate) struct NodeWrapper<'a>(pub(crate) &'a NodeRef<'a>);

impl NodeWrapper<'_> {
    pub(crate) fn name(&self) -> Option<String> {
        if self.0.label_comes_from_value() {
            self.0.value()
        } else {
            self.0.label()
        }
    }

    pub(crate) fn description(&self) -> Option<String> {
        self.0.description()
    }

    pub(crate) fn parent_id(&self) -> Option<FullNodeId> {
        self.0.parent_id()
    }

    pub(crate) fn id(&self) -> FullNodeId {
        self.0.id()
    }

    pub(crate) fn cache_node(
        &self,
        adapter_id: usize,
        index_in_parent: i32,
        child_count: i32,
        window_focused: bool,
    ) -> CacheNode {
        let parent = self
            .0
            .filtered_parent(&filter)
            .map_or(NodeIdOrRoot::Root, |node| NodeIdOrRoot::Node(node.id()));
        CacheNode {
            adapter_id,
            id: self.id(),
            parent,
            index_in_parent,
            child_count,
            interfaces: self.interfaces(),
            name: self.name().unwrap_or_default(),
            description: self.description().unwrap_or_default(),
            role: self.role(),
            states: self.state(window_focused),
        }
    }

    fn filtered_child_ids(&self) -> impl DoubleEndedIterator<Item = FullNodeId> {
        self.0.filtered_children(&filter).map(|child| child.id())
    }

    pub(crate) fn role(&self) -> AtspiRole {
        if self.0.has_role_description() {
            return AtspiRole::Extended;
        }

        match self.0.role() {
            Role::Alert => AtspiRole::Notification,
            Role::AlertDialog => AtspiRole::Alert,
            Role::Comment | Role::Suggestion => AtspiRole::Section,
            // TODO: See how to represent ARIA role="application"
            Role::Application => AtspiRole::Embedded,
            Role::Article => AtspiRole::Article,
            Role::Audio => AtspiRole::Audio,
            Role::Banner | Role::Header => AtspiRole::Landmark,
            Role::Blockquote => AtspiRole::BlockQuote,
            Role::Caret => AtspiRole::Unknown,
            Role::Button => {
                if self.0.toggled().is_some() {
                    AtspiRole::ToggleButton
                } else {
                    AtspiRole::Button
                }
            }
            Role::DefaultButton => AtspiRole::Button,
            Role::Canvas => AtspiRole::Canvas,
            Role::Caption => AtspiRole::Caption,
            Role::Cell | Role::GridCell => AtspiRole::TableCell,
            Role::CheckBox => AtspiRole::CheckBox,
            Role::Switch => AtspiRole::ToggleButton,
            Role::ColorWell => AtspiRole::Button,
            Role::ColumnHeader => AtspiRole::ColumnHeader,
            Role::ComboBox | Role::EditableComboBox => AtspiRole::ComboBox,
            Role::Complementary => AtspiRole::Landmark,
            Role::ContentDeletion => AtspiRole::ContentDeletion,
            Role::ContentInsertion => AtspiRole::ContentInsertion,
            Role::ContentInfo | Role::Footer => AtspiRole::Landmark,
            Role::Definition => AtspiRole::DescriptionValue,
            Role::DescriptionList => AtspiRole::DescriptionList,
            Role::Details => AtspiRole::Panel,
            Role::Dialog => AtspiRole::Dialog,
            Role::DisclosureTriangle => AtspiRole::ToggleButton,
            Role::DocCover => AtspiRole::Image,
            Role::DocBackLink | Role::DocBiblioRef | Role::DocGlossRef | Role::DocNoteRef => {
                AtspiRole::Link
            }
            Role::DocBiblioEntry | Role::DocEndnote => AtspiRole::ListItem,
            Role::DocNotice | Role::DocTip => AtspiRole::Comment,
            Role::DocFootnote => AtspiRole::Footnote,
            Role::DocPageBreak => AtspiRole::Separator,
            Role::DocPageFooter => AtspiRole::Footer,
            Role::DocPageHeader => AtspiRole::Header,
            Role::DocAcknowledgements
            | Role::DocAfterword
            | Role::DocAppendix
            | Role::DocBibliography
            | Role::DocChapter
            | Role::DocConclusion
            | Role::DocCredits
            | Role::DocEndnotes
            | Role::DocEpilogue
            | Role::DocErrata
            | Role::DocForeword
            | Role::DocGlossary
            | Role::DocIndex
            | Role::DocIntroduction
            | Role::DocPageList
            | Role::DocPart
            | Role::DocPreface
            | Role::DocPrologue
            | Role::DocToc => AtspiRole::Landmark,
            Role::DocAbstract
            | Role::DocColophon
            | Role::DocCredit
            | Role::DocDedication
            | Role::DocEpigraph
            | Role::DocExample
            | Role::DocPullquote
            | Role::DocQna => AtspiRole::Section,
            Role::DocSubtitle => AtspiRole::Heading,
            Role::Document => AtspiRole::DocumentFrame,
            Role::EmbeddedObject => AtspiRole::Embedded,
            // TODO: Forms which lack an accessible name are no longer
            // exposed as forms. Forms which have accessible
            // names should be exposed as `AtspiRole::Landmark` according to Core AAM.
            Role::Form => AtspiRole::Form,
            Role::Figure | Role::Feed => AtspiRole::Panel,
            Role::GenericContainer | Role::Ruby => AtspiRole::Section,
            Role::GraphicsDocument => AtspiRole::DocumentFrame,
            Role::GraphicsObject => AtspiRole::Panel,
            Role::GraphicsSymbol => AtspiRole::Image,
            Role::Grid => AtspiRole::Table,
            Role::Group => AtspiRole::Panel,
            Role::Heading => AtspiRole::Heading,
            Role::Iframe | Role::IframePresentational => AtspiRole::InternalFrame,
            // TODO: If there are unignored children, then it should be AtspiRole::ImageMap.
            Role::Image => AtspiRole::Image,
            Role::TextRun => AtspiRole::Static,
            Role::Legend => AtspiRole::Label,
            // Layout table objects are treated the same as `Role::GenericContainer`.
            Role::LayoutTable => AtspiRole::Section,
            Role::LayoutTableCell => AtspiRole::Section,
            Role::LayoutTableRow => AtspiRole::Section,
            // TODO: Having a separate accessible object for line breaks
            // is inconsistent with other implementations.
            Role::LineBreak => AtspiRole::Static,
            Role::Link => AtspiRole::Link,
            Role::List => AtspiRole::List,
            Role::ListBox => AtspiRole::ListBox,
            // TODO: Use `AtspiRole::MenuItem' inside a combo box.
            Role::ListBoxOption => AtspiRole::ListItem,
            Role::ListGrid => AtspiRole::Table,
            Role::ListItem => AtspiRole::ListItem,
            // Regular list markers only expose their alternative text, but do not
            // expose their descendants, and the descendants should be ignored. This
            // is because the alternative text depends on the counter style and can
            // be different from the actual (visual) marker text, and hence,
            // inconsistent with the descendants. We treat a list marker as non-text
            // only if it still has non-ignored descendants, which happens only when =>
            // - The list marker itself is ignored but the descendants are not
            // - Or the list marker contains images
            Role::ListMarker => AtspiRole::Static,
            Role::Log => AtspiRole::Log,
            Role::Main => AtspiRole::Landmark,
            Role::Mark => AtspiRole::Static,
            Role::Math => AtspiRole::Math,
            Role::Marquee => AtspiRole::Marquee,
            Role::Menu | Role::MenuListPopup => AtspiRole::Menu,
            Role::MenuBar => AtspiRole::MenuBar,
            Role::MenuItem | Role::MenuListOption => AtspiRole::MenuItem,
            Role::MenuItemCheckBox => AtspiRole::CheckMenuItem,
            Role::MenuItemRadio => AtspiRole::RadioMenuItem,
            Role::Meter => AtspiRole::LevelBar,
            Role::Navigation => AtspiRole::Landmark,
            Role::Note => AtspiRole::Comment,
            Role::Pane | Role::ScrollView => AtspiRole::Panel,
            Role::Paragraph => AtspiRole::Paragraph,
            Role::PdfActionableHighlight => AtspiRole::Button,
            Role::PdfRoot => AtspiRole::DocumentFrame,
            Role::PluginObject => AtspiRole::Embedded,
            Role::ProgressIndicator => AtspiRole::ProgressBar,
            Role::RadioButton => AtspiRole::RadioButton,
            // Readwyn: Orca says the name of a named panel among the ancestors of the focus,
            // and again as the group of a radio button: "Theme panel. Theme. Light". A filler
            // is no ancestor that Orca says, and Orca still takes the group of a radio button
            // from it. A group with a description is a filler too: Orca 46 said no
            // description of a panel among the ancestors either (settings-02 of the replays
            // of run 4), only its name a second time.
            Role::RadioGroup => AtspiRole::Filler,
            Role::Region => AtspiRole::Landmark,
            Role::RootWebArea => AtspiRole::DocumentWeb,
            Role::Row => AtspiRole::TableRow,
            Role::RowGroup => AtspiRole::Panel,
            Role::RowHeader => AtspiRole::RowHeader,
            // TODO: Generally exposed as description on <ruby> (`Role::Ruby`) element, not
            // as its own object in the tree.
            // However, it's possible to make a `Role::RubyAnnotation` element show up in the
            // tree, for example by adding tabindex="0" to the source <rp> or <rt>
            // element or making the source element the target of an aria-owns.
            // Therefore, we need to gracefully handle it if it actually
            // shows up in the tree.
            Role::RubyAnnotation => AtspiRole::Static,
            Role::Section => AtspiRole::Section,
            Role::SectionFooter => AtspiRole::Footer,
            Role::SectionHeader => AtspiRole::Header,
            Role::ScrollBar => AtspiRole::ScrollBar,
            Role::Search => AtspiRole::Landmark,
            Role::Slider => AtspiRole::Slider,
            Role::SpinButton => AtspiRole::SpinButton,
            Role::Splitter => AtspiRole::Separator,
            Role::Label => AtspiRole::Label,
            Role::Status => AtspiRole::StatusBar,
            Role::SvgRoot => AtspiRole::DocumentFrame,
            Role::Tab => AtspiRole::PageTab,
            Role::Table => AtspiRole::Table,
            Role::TabList => AtspiRole::PageTabList,
            Role::TabPanel => AtspiRole::ScrollPane,
            // TODO: This mapping should also be applied to the dfn
            // element.
            Role::Term => AtspiRole::DescriptionTerm,
            Role::TitleBar => AtspiRole::TitleBar,
            Role::TextInput
            | Role::MultilineTextInput
            | Role::SearchInput
            | Role::EmailInput
            | Role::NumberInput
            | Role::PhoneNumberInput
            | Role::UrlInput => AtspiRole::Entry,
            Role::DateInput
            | Role::DateTimeInput
            | Role::WeekInput
            | Role::MonthInput
            | Role::TimeInput => AtspiRole::DateEditor,
            Role::PasswordInput => AtspiRole::PasswordText,
            Role::Abbr | Role::Code | Role::Emphasis | Role::Strong | Role::Time => {
                AtspiRole::Static
            }
            Role::Timer => AtspiRole::Timer,
            Role::Toolbar => AtspiRole::ToolBar,
            Role::Tooltip => AtspiRole::ToolTip,
            Role::Tree => AtspiRole::Tree,
            Role::TreeItem => AtspiRole::TreeItem,
            Role::TreeGrid => AtspiRole::TreeTable,
            Role::Video => AtspiRole::Video,
            // In AT-SPI, elements with `AtspiRole::Frame` are windows with titles and
            // buttons, while those with `AtspiRole::Window` are windows without those
            // elements.
            Role::Window => AtspiRole::Frame,
            Role::WebView => AtspiRole::Panel,
            Role::FigureCaption => AtspiRole::Caption,
            // TODO: Are there special cases to consider?
            Role::Unknown => AtspiRole::Unknown,
            Role::ImeCandidate | Role::Keyboard => AtspiRole::RedundantObject,
            Role::Terminal => AtspiRole::Terminal,
        }
    }

    fn is_focused(&self) -> bool {
        self.0.is_focused()
    }

    pub(crate) fn state(&self, is_window_focused: bool) -> StateSet {
        let state = self.0;
        let atspi_role = self.role();
        let mut atspi_state = StateSet::empty();
        if is_window_focused
            && ((state.parent_id().is_none() && state.role() == Role::Window)
                || (state.is_dialog()
                    && state.tree_state.active_dialog().map(|d| d.id()) == Some(state.id())))
        {
            atspi_state.insert(State::Active);
        }
        if state.is_text_input() && !state.is_read_only() {
            atspi_state.insert(State::Editable);
        }
        // TODO: Focus and selection.
        if state.is_focusable(&filter) {
            atspi_state.insert(State::Focusable);
        }
        let filter_result = filter(self.0);
        if filter_result == FilterResult::Include {
            atspi_state.insert(State::Visible | State::Showing);
        }
        if state.is_required() {
            atspi_state.insert(State::Required);
        }
        if state.is_multiselectable() {
            atspi_state.insert(State::Multiselectable);
        }
        if let Some(orientation) = state.orientation() {
            atspi_state.insert(if orientation == Orientation::Horizontal {
                State::Horizontal
            } else {
                State::Vertical
            });
        }
        if atspi_role != AtspiRole::ToggleButton && state.toggled().is_some() {
            atspi_state.insert(State::Checkable);
        }
        if state.is_busy() {
            atspi_state.insert(State::Busy);
        }
        if state.is_modal() {
            atspi_state.insert(State::Modal);
        }
        // Readwyn: a node that can open and close (a menu button, a section of the contents)
        // says whether it is open. AccessKit 0.21.1 never gave the state, so Orca said neither
        // "expanded" nor "collapsed".
        if let Some(expanded) = state.data().is_expanded() {
            atspi_state.insert(State::Expandable);
            if expanded {
                atspi_state.insert(State::Expanded);
            }
        }
        if let Some(selected) = state.is_selected() {
            if !state.is_disabled() {
                atspi_state.insert(State::Selectable);
            }
            if selected {
                atspi_state.insert(State::Selected);
            }
        }
        if state.is_text_input() {
            atspi_state.insert(State::SelectableText);
            atspi_state.insert(match state.is_multiline() {
                true => State::MultiLine,
                false => State::SingleLine,
            });
        }

        // Special case for indeterminate progressbar.
        if state.role() == Role::ProgressIndicator && state.numeric_value().is_none() {
            atspi_state.insert(State::Indeterminate);
        }

        // Toggled state
        match state.toggled() {
            Some(Toggled::Mixed) => atspi_state.insert(State::Indeterminate),
            Some(Toggled::True) if atspi_role == AtspiRole::ToggleButton => {
                atspi_state.insert(State::Pressed)
            }
            Some(Toggled::True) => atspi_state.insert(State::Checked),
            _ => {}
        }

        if !state.is_disabled() {
            if state.is_read_only_supported() && state.is_read_only() {
                atspi_state.insert(State::ReadOnly);
            } else {
                atspi_state.insert(State::Enabled | State::Sensitive);
            }
        }

        if self.is_focused() {
            atspi_state.insert(State::Focused);
        }

        atspi_state
    }

    fn placeholder(&self) -> Option<&str> {
        self.0.placeholder()
    }

    fn position_in_set(&self) -> Option<String> {
        self.0.position_in_set().map(|p| (p + 1).to_string())
    }

    fn size_of_set(&self) -> Option<String> {
        // Readwyn: the size that the node gives itself first, then the size of its
        // container. An item of a list or a menu with its own place and size gave Orca only
        // its place, and Orca counted the children of the parent: a menu item with a heading
        // before it said "2 of 5" in a menu of 4 items.
        self.0
            .size_of_set()
            .or_else(|| self.0.size_of_set_from_container(&filter))
            .map(|s| s.to_string())
    }

    fn html_id(&self) -> Option<&str> {
        self.0.html_id()
    }

    fn braille_label(&self) -> Option<&str> {
        self.0.braille_label()
    }

    fn braille_role_description(&self) -> Option<&str> {
        self.0.braille_role_description()
    }

    fn attributes(&self) -> HashMap<&'static str, String> {
        let mut attributes = HashMap::new();
        if let Some(placeholder) = self.placeholder() {
            attributes.insert("placeholder-text", placeholder.to_string());
        }
        if let Some(position_in_set) = self.position_in_set() {
            attributes.insert("posinset", position_in_set);
        }
        if let Some(size_of_set) = self.size_of_set() {
            attributes.insert("setsize", size_of_set);
        }
        if let Some(html_id) = self.html_id() {
            attributes.insert("id", html_id.to_string());
        }
        // Readwyn: Orca says the level of a heading from the attribute "level", as
        // browsers give it.
        if self.0.role() == Role::Heading {
            if let Some(level) = self.0.level() {
                attributes.insert("level", level.to_string());
            }
        }
        // Readwyn: Orca says the value of a slider or a progress bar from the attribute
        // "valuetext", as browsers give `aria-valuetext`, and else only its number: a node
        // with a number and the words of its value gives the words ("1.5 lines", not "3").
        if self.current_value().is_some() {
            if let Some(text) = self.0.value() {
                attributes.insert("valuetext", text);
            }
        }
        if let Some(label) = self.braille_label() {
            attributes.insert("braillelabel", label.to_string());
        }
        if let Some(role_description) = self.braille_role_description() {
            attributes.insert("brailleroledescription", role_description.to_string());
        }

        attributes
    }

    fn is_root(&self) -> bool {
        self.0.is_root()
    }

    fn supports_action(&self) -> bool {
        self.0.is_clickable(&filter)
    }

    fn supports_component(&self) -> bool {
        self.0.raw_bounds().is_some() || self.is_root()
    }

    fn supports_document(&self) -> bool {
        matches!(self.0.role(), Role::RootWebArea | Role::PdfRoot)
    }

    fn supports_editable_text(&self) -> bool {
        self.0.is_text_input() && self.0.supports_text_ranges()
    }

    fn supports_hyperlink(&self) -> bool {
        self.0.supports_url()
    }

    fn supports_image(&self) -> bool {
        matches!(
            self.0.role(),
            Role::Canvas | Role::DocCover | Role::GraphicsSymbol | Role::Image | Role::SvgRoot
        )
    }

    fn supports_selection(&self) -> bool {
        self.0.is_container_with_selectable_children()
    }

    fn supports_text(&self) -> bool {
        self.0.supports_text_ranges()
    }

    fn supports_value(&self) -> bool {
        self.current_value().is_some()
    }

    pub(crate) fn interfaces(&self) -> InterfaceSet {
        let mut interfaces = InterfaceSet::new(Interface::Accessible);
        if self.supports_action() {
            interfaces.insert(Interface::Action);
        }
        if self.supports_component() {
            interfaces.insert(Interface::Component);
        }
        if self.supports_document() {
            interfaces.insert(Interface::Document);
        }
        if self.supports_editable_text() {
            interfaces.insert(Interface::EditableText);
        }
        if self.supports_hyperlink() {
            interfaces.insert(Interface::Hyperlink);
        }
        if self.supports_image() {
            interfaces.insert(Interface::Image);
        }
        if self.supports_selection() {
            interfaces.insert(Interface::Selection);
        }
        if self.supports_text() {
            interfaces.insert(Interface::Text);
        }
        if self.supports_value() {
            interfaces.insert(Interface::Value);
        }
        interfaces
    }

    pub(crate) fn live(&self) -> Politeness {
        let live = self.0.live();
        match live {
            Live::Off => Politeness::None,
            Live::Polite => Politeness::Polite,
            Live::Assertive => Politeness::Assertive,
        }
    }

    fn n_actions(&self) -> i32 {
        if self.0.is_clickable(&filter) { 1 } else { 0 }
    }

    fn get_action_name(&self, index: i32) -> String {
        if index != 0 {
            return String::new();
        }
        String::from(if self.0.is_clickable(&filter) {
            "click"
        } else {
            ""
        })
    }

    fn raw_bounds_and_transform(&self) -> (Option<Rect>, Affine) {
        let state = self.0;
        (state.raw_bounds(), state.direct_transform())
    }

    fn extents(&self, window_bounds: &WindowBounds, coord_type: CoordType) -> Option<Rect> {
        let mut bounds = self.0.bounding_box();
        if self.is_root() {
            let window_bounds = window_bounds.inner.with_origin(Point::ZERO);
            if !window_bounds.is_empty() {
                if let Some(bounds) = &mut bounds {
                    bounds.x0 = bounds.x0.min(window_bounds.x1);
                    bounds.y0 = bounds.y0.min(window_bounds.y1);
                    bounds.x1 = bounds.x1.min(window_bounds.x1);
                    bounds.y1 = bounds.y1.min(window_bounds.y1);
                } else {
                    bounds = Some(window_bounds);
                }
            }
        }
        bounds.map(|bounds| {
            let new_origin = window_bounds.accesskit_point_to_atspi_point(
                bounds.origin(),
                self.0.filtered_parent(&filter),
                coord_type,
            );
            bounds.with_origin(new_origin)
        })
    }

    fn document_attributes(&self) -> HashMap<&'static str, String> {
        let mut attributes = HashMap::new();
        if let Some(title) = self.0.label() {
            attributes.insert("Title", title);
        }
        if let Some(uri) = self.0.url() {
            attributes.insert("URI", uri.to_string());
        }

        attributes
    }

    fn document_attribute_value(&self, name: &str) -> Option<String> {
        self.document_attributes()
            .into_iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value)
    }

    fn current_value(&self) -> Option<f64> {
        self.0.numeric_value()
    }

    pub(crate) fn notify_changes(
        &self,
        window_bounds: &WindowBounds,
        adapter: &Adapter,
        old: &NodeWrapper<'_>,
    ) {
        self.notify_state_changes(adapter, old);
        self.notify_property_changes(adapter, old);
        self.notify_bounds_changes(window_bounds, adapter, old);
        self.notify_children_changes(adapter, old);
        self.notify_document_changes(adapter, old);
    }

    fn notify_state_changes(&self, adapter: &Adapter, old: &NodeWrapper<'_>) {
        let old_state = old.state(true);
        let new_state = self.state(true);
        let changed_states = old_state ^ new_state;
        // Readwyn: a node that gains the focus in this update says its open state with the
        // focus. Orca said the change of the state of the button of a menu that closed
        // ("collapsed") and then the button with its state again (other-devices-05 of
        // run 6).
        let gains_focus = self.0.is_focused() && !old.0.is_focused();
        for state in changed_states.iter() {
            if state == State::Focused {
                // This is handled specially in `focus_moved`.
                continue;
            }
            if gains_focus && matches!(state, State::Expanded | State::Expandable) {
                continue;
            }
            adapter.emit_object_event(
                self.id(),
                ObjectEvent::StateChanged(state, new_state.contains(state)),
            );
        }
    }

    fn notify_property_changes(&self, adapter: &Adapter, old: &NodeWrapper<'_>) {
        let name = self.name();
        if name != old.name() {
            let name = name.unwrap_or_default();
            adapter.emit_object_event(
                self.id(),
                ObjectEvent::PropertyChanged(Property::Name(name.clone())),
            );

            let live = self.live();
            if live != Politeness::None {
                adapter.emit_object_event(self.id(), ObjectEvent::Announcement(name, live));
            }
        }
        let description = self.description();
        if description != old.description() {
            adapter.emit_object_event(
                self.id(),
                ObjectEvent::PropertyChanged(Property::Description(
                    description.unwrap_or_default(),
                )),
            );
        }
        let parent_id = self.parent_id();
        if parent_id != old.parent_id() {
            let parent = self
                .0
                .filtered_parent(&filter)
                .map_or(NodeIdOrRoot::Root, |node| NodeIdOrRoot::Node(node.id()));
            adapter.emit_object_event(
                self.id(),
                ObjectEvent::PropertyChanged(Property::Parent(parent)),
            );
        }
        let role = self.role();
        if role != old.role() {
            adapter.emit_object_event(
                self.id(),
                ObjectEvent::PropertyChanged(Property::Role(role)),
            );
        }
        if let Some(value) = self.current_value() {
            if Some(value) != old.current_value() {
                adapter.emit_object_event(
                    self.id(),
                    ObjectEvent::PropertyChanged(Property::Value(value)),
                );
            }
        }
    }

    fn notify_bounds_changes(
        &self,
        window_bounds: &WindowBounds,
        adapter: &Adapter,
        old: &NodeWrapper<'_>,
    ) {
        if self.raw_bounds_and_transform() != old.raw_bounds_and_transform() {
            if let Some(extents) = self.extents(window_bounds, CoordType::Window) {
                adapter.emit_object_event(self.id(), ObjectEvent::BoundsChanged(extents.into()));
            }
        }
    }

    fn notify_document_changes(&self, adapter: &Adapter, old: &NodeWrapper<'_>) {
        if self.supports_document() && old.0.is_busy() && !self.0.is_busy() {
            adapter.emit_document_event(self.id(), DocumentEvent::LoadComplete);
        }
    }

    fn notify_children_changes(&self, adapter: &Adapter, old: &NodeWrapper<'_>) {
        let old_filtered_children = old.filtered_child_ids().collect::<Vec<FullNodeId>>();
        let new_filtered_children = self.filtered_child_ids().collect::<Vec<FullNodeId>>();
        for (index, child) in new_filtered_children.iter().enumerate() {
            if !old_filtered_children.contains(child) {
                adapter.emit_object_event(self.id(), ObjectEvent::ChildAdded(index, *child));
            }
        }
        for child in old_filtered_children.into_iter() {
            if !new_filtered_children.contains(&child) {
                adapter.emit_object_event(self.id(), ObjectEvent::ChildRemoved(child));
            }
        }
    }
}

#[derive(Clone)]
pub struct PlatformNode {
    context: Weak<Context>,
    adapter_id: usize,
    id: FullNodeId,
}

impl PlatformNode {
    pub(crate) fn new(context: &Arc<Context>, adapter_id: usize, id: FullNodeId) -> Self {
        Self {
            context: Arc::downgrade(context),
            adapter_id,
            id,
        }
    }

    fn from_adapter_root(adapter_id_and_context: &(usize, Arc<Context>)) -> Self {
        let (adapter_id, context) = adapter_id_and_context;
        Self::new(context, *adapter_id, context.read_tree().state().root_id())
    }

    fn upgrade_context(&self) -> Result<Arc<Context>> {
        if let Some(context) = self.context.upgrade() {
            Ok(context)
        } else {
            Err(Error::Defunct)
        }
    }

    fn with_tree_state<F, T>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&TreeState) -> Result<T>,
    {
        let context = self.upgrade_context()?;
        let tree = context.read_tree();
        f(tree.state())
    }

    fn with_tree_and_context<F, T>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&Tree, &Context) -> Result<T>,
    {
        let context = self.upgrade_context()?;
        let tree = context.read_tree();
        f(&tree, &context)
    }

    fn resolve_with_context<F, T>(&self, f: F) -> Result<T>
    where
        for<'a> F: FnOnce(NodeRef<'a>, &'a Tree, &Context) -> Result<T>,
    {
        self.with_tree_and_context(|tree, context| {
            if let Some(node) = tree.state().node_by_id(self.id) {
                f(node, tree, context)
            } else {
                Err(Error::Defunct)
            }
        })
    }

    fn resolve_for_selection_with_context<F, T>(&self, f: F) -> Result<T>
    where
        for<'a> F: FnOnce(NodeRef<'a>, &'a Tree, &Context) -> Result<T>,
    {
        self.resolve_with_context(|node, tree, context| {
            let wrapper = NodeWrapper(&node);
            if wrapper.supports_selection() {
                f(node, tree, context)
            } else {
                Err(Error::UnsupportedInterface)
            }
        })
    }

    fn resolve_for_text_with_context<F, T>(&self, f: F) -> Result<T>
    where
        for<'a> F: FnOnce(NodeRef<'a>, &'a Tree, &Context) -> Result<T>,
    {
        self.resolve_with_context(|node, tree, context| {
            let wrapper = NodeWrapper(&node);
            if wrapper.supports_text() {
                f(node, tree, context)
            } else {
                Err(Error::UnsupportedInterface)
            }
        })
    }

    fn resolve<F, T>(&self, f: F) -> Result<T>
    where
        for<'a> F: FnOnce(NodeRef<'a>) -> Result<T>,
    {
        self.resolve_with_context(|node, _, _| f(node))
    }

    fn resolve_for_selection<F, T>(&self, f: F) -> Result<T>
    where
        for<'a> F: FnOnce(NodeRef<'a>) -> Result<T>,
    {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            if wrapper.supports_selection() {
                f(node)
            } else {
                Err(Error::UnsupportedInterface)
            }
        })
    }

    fn resolve_for_text<F, T>(&self, f: F) -> Result<T>
    where
        for<'a> F: FnOnce(NodeRef<'a>) -> Result<T>,
    {
        self.resolve_for_text_with_context(|node, _, _| f(node))
    }

    fn do_action_internal<F>(&self, target: FullNodeId, f: F) -> Result<()>
    where
        F: FnOnce(&TreeState, &Context, NodeId, TreeId) -> ActionRequest,
    {
        let context = self.upgrade_context()?;
        let tree = context.read_tree();
        if let Some((target_node, target_tree)) = tree.state().locate_node(target) {
            let request = f(tree.state(), &context, target_node, target_tree);
            drop(tree);
            context.do_action(request);
            Ok(())
        } else {
            Err(Error::Defunct)
        }
    }

    pub fn name(&self) -> Result<String> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.name().unwrap_or_default())
        })
    }

    pub fn description(&self) -> Result<String> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.description().unwrap_or_default())
        })
    }

    pub fn relative(&self, id: FullNodeId) -> Self {
        Self {
            context: self.context.clone(),
            adapter_id: self.adapter_id,
            id,
        }
    }

    pub fn root(&self) -> Result<PlatformRoot> {
        let context = self.upgrade_context()?;
        Ok(PlatformRoot::new(&context.app_context))
    }

    pub fn toolkit_name(&self) -> Result<String> {
        self.with_tree_state(|state| Ok(state.toolkit_name().to_string()))
    }

    pub fn toolkit_version(&self) -> Result<String> {
        self.with_tree_state(|state| Ok(state.toolkit_version().unwrap_or_default().to_string()))
    }

    pub fn parent(&self) -> Result<NodeIdOrRoot> {
        self.resolve(|node| {
            let parent = node
                .filtered_parent(&filter)
                .map_or(NodeIdOrRoot::Root, |node| NodeIdOrRoot::Node(node.id()));
            Ok(parent)
        })
    }

    pub fn child_count(&self) -> Result<i32> {
        self.resolve(|node| {
            i32::try_from(node.filtered_children(&filter).count())
                .map_err(|_| Error::TooManyChildren)
        })
    }

    pub fn adapter_id(&self) -> usize {
        self.adapter_id
    }

    pub fn id(&self) -> FullNodeId {
        self.id
    }

    pub fn accessible_id(&self) -> Result<String> {
        self.resolve(|node| {
            if let Some(author_id) = node.author_id() {
                Ok(author_id.to_string())
            } else {
                Ok(String::new())
            }
        })
    }

    pub fn child_at_index(&self, index: usize) -> Result<Option<FullNodeId>> {
        self.resolve(|node| {
            let child = node
                .filtered_children(&filter)
                .nth(index)
                .map(|child| child.id());
            Ok(child)
        })
    }

    pub fn map_children<T, I>(&self, f: impl Fn(FullNodeId) -> I) -> Result<T>
    where
        T: FromIterator<I>,
    {
        self.resolve(|node| {
            let children = node
                .filtered_children(&filter)
                .map(|child| child.id())
                .map(f)
                .collect();
            Ok(children)
        })
    }

    pub fn index_in_parent(&self) -> Result<i32> {
        self.resolve_with_context(|node, _tree, context| {
            if node.filtered_parent(&filter).is_some() {
                i32::try_from(node.preceding_filtered_siblings(&filter).count())
                    .map_err(|_| Error::IndexOutOfRange)
            } else {
                let index = context
                    .read_app_context()
                    .adapter_index(self.adapter_id)
                    .map_err(|_| Error::Defunct)?;
                i32::try_from(index).map_err(|_| Error::IndexOutOfRange)
            }
        })
    }

    pub fn cache_node(&self) -> Result<CacheNode> {
        self.resolve_with_context(|node, tree, context| {
            let index_in_parent = if node.filtered_parent(&filter).is_some() {
                i32::try_from(node.preceding_filtered_siblings(&filter).count())
                    .map_err(|_| Error::IndexOutOfRange)?
            } else {
                let index = context
                    .read_app_context()
                    .adapter_index(self.adapter_id)
                    .map_err(|_| Error::Defunct)?;
                i32::try_from(index).map_err(|_| Error::IndexOutOfRange)?
            };
            let child_count = i32::try_from(node.filtered_children(&filter).count())
                .map_err(|_| Error::TooManyChildren)?;
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.cache_node(
                self.adapter_id,
                index_in_parent,
                child_count,
                tree.state().focus_id().is_some(),
            ))
        })
    }

    pub fn relation_set<T>(
        &self,
        f: impl Fn(FullNodeId) -> T,
    ) -> Result<HashMap<RelationType, Vec<T>>> {
        self.resolve(|node| {
            let mut relations = HashMap::new();
            let controls: Vec<_> = node
                .controls()
                .filter(|controlled| filter(controlled) == FilterResult::Include)
                .map(|controlled| controlled.id())
                .map(&f)
                .collect();
            if !controls.is_empty() {
                relations.insert(RelationType::ControllerFor, controls);
            }
            // Readwyn: a radio button is a member of the radio buttons of its group, as a
            // toolkit gives it. Without the relation, Orca said the name of the group again
            // at each arrow key in the group.
            if node.role() == Role::RadioButton {
                let mut group = node.filtered_parent(&filter);
                while let Some(parent) = group {
                    if parent.role() == Role::RadioGroup {
                        break;
                    }
                    group = parent.filtered_parent(&filter);
                }
                if let Some(group) = group {
                    let mut members = Vec::new();
                    radio_buttons_of(&group, &mut members);
                    // Readwyn: Orca 46 counts the place of a radio button in its members
                    // sorted by their index in the parent from the last to the first, and not
                    // in the order of the relation: "Stay where I am", the second of 2, said
                    // "1 of 2". Orca says no place for a radio button that is not among its
                    // own members. So the button is among them only if all of them have the
                    // same index in their parents: the sort then keeps the order of the tree.
                    let same_index = members.windows(2).all(|pair| pair[0].1 == pair[1].1);
                    let own = node.id();
                    let targets: Vec<T> = members
                        .into_iter()
                        .filter(|(member, _)| same_index || *member != own)
                        .map(|(member, _)| f(member))
                        .collect();
                    if !targets.is_empty() {
                        relations.insert(RelationType::MemberOf, targets);
                    }
                }
            }
            Ok(relations)
        })
    }

    pub fn role(&self) -> Result<AtspiRole> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.role())
        })
    }

    pub fn localized_role_name(&self) -> Result<String> {
        self.resolve(|node| Ok(node.role_description().unwrap_or_default().to_string()))
    }

    pub fn state(&self) -> StateSet {
        self.resolve_with_context(|node, tree, _| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.state(tree.state().focus_id().is_some()))
        })
        .unwrap_or(State::Defunct.into())
    }

    pub fn attributes(&self) -> Result<HashMap<&'static str, String>> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.attributes())
        })
    }

    pub fn supports_action(&self) -> Result<bool> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.supports_action())
        })
    }

    pub fn supports_component(&self) -> Result<bool> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.supports_component())
        })
    }

    pub fn supports_document(&self) -> Result<bool> {
        self.resolve(|node| Ok(NodeWrapper(&node).supports_document()))
    }

    pub fn document_attributes(&self) -> Result<HashMap<&'static str, String>> {
        self.resolve(|node| Ok(NodeWrapper(&node).document_attributes()))
    }

    pub fn document_attribute_value(&self, name: &str) -> Result<String> {
        self.resolve(|node| {
            Ok(NodeWrapper(&node)
                .document_attribute_value(name)
                .unwrap_or_default())
        })
    }

    pub fn supports_editable_text(&self) -> Result<bool> {
        self.resolve(|node| Ok(NodeWrapper(&node).supports_editable_text()))
    }

    pub fn supports_hyperlink(&self) -> Result<bool> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.supports_hyperlink())
        })
    }

    pub fn supports_image(&self) -> Result<bool> {
        self.resolve(|node| Ok(NodeWrapper(&node).supports_image()))
    }

    pub fn supports_selection(&self) -> Result<bool> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.supports_selection())
        })
    }

    pub fn supports_text(&self) -> Result<bool> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.supports_text())
        })
    }

    pub fn supports_value(&self) -> Result<bool> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.supports_value())
        })
    }

    pub fn interfaces(&self) -> Result<InterfaceSet> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.interfaces())
        })
    }

    pub fn n_actions(&self) -> Result<i32> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.n_actions())
        })
    }

    pub fn action_name(&self, index: i32) -> Result<String> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.get_action_name(index))
        })
    }

    pub fn actions(&self) -> Result<Vec<AtspiAction>> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            let n_actions = wrapper.n_actions() as usize;
            let mut actions = Vec::with_capacity(n_actions);
            for i in 0..n_actions {
                actions.push(AtspiAction {
                    localized_name: wrapper.get_action_name(i as i32),
                    description: "".into(),
                    key_binding: "".into(),
                });
            }
            Ok(actions)
        })
    }

    pub fn do_action(&self, index: i32) -> Result<bool> {
        if index != 0 {
            return Ok(false);
        }
        self.do_action_internal(self.id, |_, _, target_node, target_tree| ActionRequest {
            action: Action::Click,
            target_tree,
            target_node,
            data: None,
        })?;
        Ok(true)
    }

    pub fn contains(&self, x: i32, y: i32, coord_type: CoordType) -> Result<bool> {
        self.resolve_with_context(|node, _, context| {
            let window_bounds = context.read_root_window_bounds();
            let wrapper = NodeWrapper(&node);
            if let Some(extents) = wrapper.extents(&window_bounds, coord_type) {
                Ok(extents.contains(Point::new(x.into(), y.into())))
            } else {
                Ok(false)
            }
        })
    }

    pub fn accessible_at_point(
        &self,
        x: i32,
        y: i32,
        coord_type: CoordType,
    ) -> Result<Option<FullNodeId>> {
        self.resolve_with_context(|node, _, context| {
            let window_bounds = context.read_root_window_bounds();
            let point = window_bounds.atspi_point_to_accesskit_point(
                Point::new(x.into(), y.into()),
                Some(node),
                coord_type,
            );
            let point = node.transform().inverse() * point;
            Ok(node.node_at_point(point, &filter).map(|node| node.id()))
        })
    }

    pub fn extents(&self, coord_type: CoordType) -> Result<AtspiRect> {
        self.resolve_with_context(|node, _, context| {
            let window_bounds = context.read_root_window_bounds();
            let wrapper = NodeWrapper(&node);
            Ok(wrapper
                .extents(&window_bounds, coord_type)
                .map_or(AtspiRect::INVALID, AtspiRect::from))
        })
    }

    pub fn layer(&self) -> Result<Layer> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            if wrapper.role() == AtspiRole::Window {
                Ok(Layer::Window)
            } else {
                Ok(Layer::Widget)
            }
        })
    }

    pub fn grab_focus(&self) -> Result<bool> {
        self.do_action_internal(self.id, |_, _, target_node, target_tree| ActionRequest {
            action: Action::Focus,
            target_tree,
            target_node,
            data: None,
        })?;
        Ok(true)
    }

    pub fn scroll_to(&self, scroll_type: ScrollType) -> Result<bool> {
        self.do_action_internal(self.id, |_, _, target_node, target_tree| ActionRequest {
            action: Action::ScrollIntoView,
            target_tree,
            target_node,
            data: atspi_scroll_type_to_scroll_hint(scroll_type).map(ActionData::ScrollHint),
        })?;
        Ok(true)
    }

    pub fn scroll_to_point(&self, coord_type: CoordType, x: i32, y: i32) -> Result<bool> {
        self.resolve_with_context(|node, tree, context| {
            let window_bounds = context.read_root_window_bounds();
            let point = window_bounds.atspi_point_to_accesskit_point(
                Point::new(x.into(), y.into()),
                node.filtered_parent(&filter),
                coord_type,
            );
            let (target_node, target_tree) =
                tree.state().locate_node(self.id).ok_or(Error::Defunct)?;
            context.do_action(ActionRequest {
                action: Action::ScrollToPoint,
                target_tree,
                target_node,
                data: Some(ActionData::ScrollToPoint(point)),
            });
            Ok(())
        })?;
        Ok(true)
    }

    pub fn set_text_contents(&self, value: &str) -> Result<bool> {
        self.resolve_with_context(|node, tree, context| {
            if node.is_read_only() {
                return Ok(false);
            }
            let (target_node, target_tree) =
                tree.state().locate_node(self.id).ok_or(Error::Defunct)?;
            context.do_action(ActionRequest {
                action: Action::SetValue,
                target_tree,
                target_node,
                data: Some(ActionData::Value(value.into())),
            });
            Ok(true)
        })
    }

    pub fn n_anchors(&self) -> Result<i32> {
        self.resolve(|node| if node.url().is_some() { Ok(1) } else { Ok(0) })
    }

    pub fn hyperlink_start_index(&self) -> Result<i32> {
        self.resolve(|_| {
            // TODO: Support rich text
            Ok(-1)
        })
    }

    pub fn hyperlink_end_index(&self) -> Result<i32> {
        self.resolve(|_| {
            // TODO: Support rich text
            Ok(-1)
        })
    }

    pub fn hyperlink_object(&self, index: i32) -> Result<Option<FullNodeId>> {
        self.resolve(|_| {
            if index == 0 {
                Ok(Some(self.id))
            } else {
                Ok(None)
            }
        })
    }

    pub fn uri(&self, index: i32) -> Result<String> {
        self.resolve(|node| {
            if index == 0 {
                Ok(node.url().map(|s| s.to_string()).unwrap_or_default())
            } else {
                Ok(String::new())
            }
        })
    }

    pub fn hyperlink_is_valid(&self) -> Result<bool> {
        self.resolve(|node| Ok(node.url().is_some()))
    }

    pub fn image_description(&self) -> Result<String> {
        self.description()
    }

    pub fn image_extents(&self, coord_type: CoordType) -> Result<AtspiRect> {
        self.extents(coord_type)
    }

    pub fn image_position(&self, coord_type: CoordType) -> Result<(i32, i32)> {
        let extents = self.image_extents(coord_type)?;
        Ok((extents.x, extents.y))
    }

    pub fn image_size(&self) -> Result<(i32, i32)> {
        let extents = self.image_extents(CoordType::Window)?;
        Ok((extents.width, extents.height))
    }

    pub fn n_selected_children(&self) -> Result<i32> {
        self.resolve_for_selection(|node| {
            node.items(filter)
                .filter(|item| item.is_selected() == Some(true))
                .count()
                .try_into()
                .map_err(|_| Error::TooManyChildren)
        })
    }

    pub fn selected_child(&self, selected_child_index: usize) -> Result<Option<FullNodeId>> {
        self.resolve_for_selection(|node| {
            Ok(node
                .items(filter)
                .filter(|item| item.is_selected() == Some(true))
                .nth(selected_child_index)
                .map(|node| node.id()))
        })
    }

    pub fn select_child(&self, child_index: usize) -> Result<bool> {
        self.resolve_for_selection_with_context(|node, tree, context| {
            if let Some(child) = node.filtered_children(filter).nth(child_index) {
                if let Some(true) = child.is_selected() {
                    Ok(true)
                } else if child.is_selectable() && child.is_clickable(&filter) {
                    let (target_node, target_tree) =
                        tree.state().locate_node(child.id()).ok_or(Error::Defunct)?;
                    context.do_action(ActionRequest {
                        action: Action::Click,
                        target_tree,
                        target_node,
                        data: None,
                    });
                    Ok(true)
                } else {
                    Ok(false)
                }
            } else {
                Err(Error::Defunct)
            }
        })
    }

    pub fn deselect_selected_child(&self, selected_child_index: usize) -> Result<bool> {
        self.resolve_for_selection_with_context(|node, tree, context| {
            if let Some(child) = node
                .items(filter)
                .filter(|c| c.is_selected() == Some(true))
                .nth(selected_child_index)
            {
                if child.is_clickable(&filter) {
                    let (target_node, target_tree) =
                        tree.state().locate_node(child.id()).ok_or(Error::Defunct)?;
                    context.do_action(ActionRequest {
                        action: Action::Click,
                        target_tree,
                        target_node,
                        data: None,
                    });
                    Ok(true)
                } else {
                    Ok(false)
                }
            } else {
                Err(Error::Defunct)
            }
        })
    }

    pub fn is_child_selected(&self, child_index: usize) -> Result<bool> {
        self.resolve_for_selection(|node| {
            node.filtered_children(filter)
                .nth(child_index)
                .map(|child| child.is_item_like() && child.is_selected() == Some(true))
                .ok_or(Error::Defunct)
        })
    }

    pub fn select_all(&self) -> Result<bool> {
        // We don't support selecting all children at once.
        Ok(false)
    }

    pub fn clear_selection(&self) -> Result<bool> {
        // We don't support deselecting all children at once.
        Ok(false)
    }

    pub fn deselect_child(&self, child_index: usize) -> Result<bool> {
        self.resolve_for_selection_with_context(|node, tree, context| {
            if let Some(child) = node.filtered_children(filter).nth(child_index) {
                if let Some(false) = child.is_selected() {
                    Ok(true)
                } else if child.is_selectable() && child.is_clickable(&filter) {
                    let (target_node, target_tree) =
                        tree.state().locate_node(child.id()).ok_or(Error::Defunct)?;
                    context.do_action(ActionRequest {
                        action: Action::Click,
                        target_tree,
                        target_node,
                        data: None,
                    });
                    Ok(true)
                } else {
                    Ok(false)
                }
            } else {
                Err(Error::Defunct)
            }
        })
    }

    // Readwyn: the text calls that Orca makes at each move of the caret (the count, the
    // caret, a line or a character, a text, the attributes, the selection) take their
    // offsets from the index of the text runs (src/text_index.rs), not from a walk of
    // the whole document. Without an index, they take the walk.
    pub fn character_count(&self) -> Result<i32> {
        self.resolve_for_text_with_context(|node, _, context| {
            let count = match context.text_index(&node) {
                Some(index) => index.len(),
                None => node.document_range().end().to_global_usv_index(),
            };
            atspi_offset(count)
        })
    }

    pub fn caret_offset(&self) -> Result<i32> {
        self.resolve_for_text_with_context(|node, _, context| {
            let Some(selection) = node.raw_text_selection() else {
                return Ok(-1);
            };
            // Readwyn: `flow_to` of a document names the run where a screen reader reads on.
            let focus = match node.data().flow_to() {
                [run] => TextPosition {
                    node: *run,
                    character_index: 0,
                },
                _ => selection.focus,
            };
            let indexed = context.text_index(&node).and_then(|index| {
                let place = index.place_of(focus)?;
                index.offset(node.tree_state, place)
            });
            match indexed {
                Some(offset) => atspi_offset(offset),
                None => node.text_selection_focus().map_or(Ok(-1), |focus| {
                    focus
                        .to_global_usv_index()
                        .try_into()
                        .map_err(|_| Error::TooManyCharacters)
                }),
            }
        })
    }

    pub fn string_at_offset(
        &self,
        offset: i32,
        granularity: Granularity,
    ) -> Result<(String, i32, i32)> {
        self.resolve_for_text_with_context(|node, _, context| {
            if let Some(index) = context.text_index(&node) {
                let at = usize::try_from(offset)
                    .ok()
                    .filter(|at| *at <= index.len())
                    .ok_or(Error::IndexOutOfRange)?;
                if let Some((text, start, end)) =
                    index.string_at_offset(node.tree_state, at, granularity)
                {
                    return Ok((text, atspi_offset(start)?, atspi_offset(end)?));
                }
            }
            let range = text_range_from_offset(&node, offset, granularity)?;
            let text = range.text();
            let start = range
                .start()
                .to_global_usv_index()
                .try_into()
                .map_err(|_| Error::TooManyCharacters)?;
            let end = range
                .end()
                .to_global_usv_index()
                .try_into()
                .map_err(|_| Error::TooManyCharacters)?;

            Ok((text, start, end))
        })
    }

    pub fn text(&self, start_offset: i32, end_offset: i32) -> Result<String> {
        self.resolve_for_text_with_context(|node, _, context| {
            if let Some(index) = context.text_index(&node) {
                let in_text = |offset: i32| {
                    usize::try_from(offset)
                        .ok()
                        .filter(|offset| *offset <= index.len())
                };
                let start = in_text(start_offset).ok_or(Error::IndexOutOfRange)?;
                let end = match end_offset {
                    -1 => None,
                    end => Some(in_text(end).ok_or(Error::IndexOutOfRange)?),
                };
                if let Some(text) = index.text(node.tree_state, start, end) {
                    return Ok(text);
                }
            }
            let range = text_range_from_offsets(&node, start_offset, end_offset)
                .ok_or(Error::IndexOutOfRange)?;
            Ok(range.text())
        })
    }

    pub fn set_caret_offset(&self, offset: i32) -> Result<bool> {
        self.resolve_for_text_with_context(|node, tree, context| {
            let offset = text_position_from_offset(&node, offset).ok_or(Error::IndexOutOfRange)?;
            let (target_node, target_tree) =
                tree.state().locate_node(node.id()).ok_or(Error::Defunct)?;
            context.do_action(ActionRequest {
                action: Action::SetTextSelection,
                target_tree,
                target_node,
                data: Some(ActionData::SetTextSelection(
                    offset.to_degenerate_range().to_text_selection(),
                )),
            });
            Ok(true)
        })
    }

    pub fn text_attribute_value(&self, offset: i32, attribute_name: &str) -> Result<String> {
        self.resolve_for_text_with_context(|node, _, context| {
            let indexed = context
                .text_index(&node)
                .and_then(|index| index.run_at(node.tree_state, usize::try_from(offset).ok()?));
            let run = match indexed {
                Some(run) => run,
                None => *text_position_from_offset(&node, offset)
                    .ok_or(Error::IndexOutOfRange)?
                    .inner_node(),
            };
            Ok(ATTRIBUTE_GETTERS
                .get(attribute_name)
                .and_then(|getter| (*getter)(&run))
                .unwrap_or_default())
        })
    }

    pub fn text_attributes(
        &self,
        offset: i32,
    ) -> Result<(HashMap<&'static str, String>, i32, i32)> {
        self.text_attribute_run(offset, false)
    }

    pub fn default_text_attributes(&self) -> Result<HashMap<&'static str, String>> {
        self.resolve_for_text(|node| {
            let mut result = HashMap::with_capacity(ATTRIBUTE_GETTERS.len());
            for (name, getter) in ATTRIBUTE_GETTERS.entries() {
                if let Some(value) = (*getter)(&node) {
                    result.insert(*name, value);
                }
            }
            Ok(result)
        })
    }

    pub fn character_extents(&self, offset: i32, coord_type: CoordType) -> Result<AtspiRect> {
        self.resolve_for_text_with_context(|node, _, context| {
            let range = text_range_from_offset(&node, offset, Granularity::Char)?;
            if let Some(bounds) = range.bounding_boxes().first() {
                let window_bounds = context.read_root_window_bounds();
                let new_origin = window_bounds.accesskit_point_to_atspi_point(
                    bounds.origin(),
                    Some(node),
                    coord_type,
                );
                Ok(bounds.with_origin(new_origin).into())
            } else {
                Ok(AtspiRect::INVALID)
            }
        })
    }

    pub fn offset_at_point(&self, x: i32, y: i32, coord_type: CoordType) -> Result<i32> {
        self.resolve_for_text_with_context(|node, _, context| {
            let window_bounds = context.read_root_window_bounds();
            let point = window_bounds.atspi_point_to_accesskit_point(
                Point::new(x.into(), y.into()),
                Some(node),
                coord_type,
            );
            let point = node.transform().inverse() * point;
            node.text_position_at_point(point)
                .to_global_usv_index()
                .try_into()
                .map_err(|_| Error::TooManyCharacters)
        })
    }

    pub fn n_selections(&self) -> Result<i32> {
        self.resolve_for_text(|node| {
            match node.text_selection().filter(|range| !range.is_degenerate()) {
                Some(_) => Ok(1),
                None => Ok(0),
            }
        })
    }

    pub fn selection(&self, selection_num: i32) -> Result<(i32, i32)> {
        if selection_num != 0 {
            return Ok((-1, -1));
        }

        self.resolve_for_text_with_context(|node, _, context| {
            let indexed = context.text_index(&node).and_then(|index| {
                let selection = node.raw_text_selection()?;
                let anchor = index.offset(node.tree_state, index.place_of(selection.anchor)?)?;
                let focus = index.offset(node.tree_state, index.place_of(selection.focus)?)?;
                Some((anchor.min(focus), anchor.max(focus)))
            });
            if let Some((start, end)) = indexed {
                if start == end {
                    return Ok((-1, -1));
                }
                return Ok((atspi_offset(start)?, atspi_offset(end)?));
            }
            node.text_selection()
                .filter(|range| !range.is_degenerate())
                .map_or(Ok((-1, -1)), |range| {
                    let start = range
                        .start()
                        .to_global_usv_index()
                        .try_into()
                        .map_err(|_| Error::TooManyCharacters)?;
                    let end = range
                        .end()
                        .to_global_usv_index()
                        .try_into()
                        .map_err(|_| Error::TooManyCharacters)?;

                    Ok((start, end))
                })
        })
    }

    pub fn add_selection(&self, start_offset: i32, end_offset: i32) -> Result<bool> {
        // We only support one selection.
        self.set_selection(0, start_offset, end_offset)
    }

    pub fn remove_selection(&self, selection_num: i32) -> Result<bool> {
        if selection_num != 0 {
            return Ok(false);
        }

        self.resolve_for_text_with_context(|node, tree, context| {
            // Simply collapse the selection to the position of the caret if a caret is
            // visible, otherwise set the selection to 0.
            let selection_end = node
                .text_selection_focus()
                .unwrap_or_else(|| node.document_range().start());
            let (target_node, target_tree) =
                tree.state().locate_node(node.id()).ok_or(Error::Defunct)?;
            context.do_action(ActionRequest {
                action: Action::SetTextSelection,
                target_tree,
                target_node,
                data: Some(ActionData::SetTextSelection(
                    selection_end.to_degenerate_range().to_text_selection(),
                )),
            });
            Ok(true)
        })
    }

    pub fn set_selection(
        &self,
        selection_num: i32,
        start_offset: i32,
        end_offset: i32,
    ) -> Result<bool> {
        if selection_num != 0 {
            return Ok(false);
        }

        self.resolve_for_text_with_context(|node, tree, context| {
            let range = text_range_from_offsets(&node, start_offset, end_offset)
                .ok_or(Error::IndexOutOfRange)?;
            let (target_node, target_tree) =
                tree.state().locate_node(node.id()).ok_or(Error::Defunct)?;
            context.do_action(ActionRequest {
                action: Action::SetTextSelection,
                target_tree,
                target_node,
                data: Some(ActionData::SetTextSelection(range.to_text_selection())),
            });
            Ok(true)
        })
    }

    pub fn range_extents(
        &self,
        start_offset: i32,
        end_offset: i32,
        coord_type: CoordType,
    ) -> Result<AtspiRect> {
        self.resolve_for_text_with_context(|node, _, context| {
            if let Some(rect) = text_range_bounds_from_offsets(&node, start_offset, end_offset) {
                let window_bounds = context.read_root_window_bounds();
                let new_origin = window_bounds.accesskit_point_to_atspi_point(
                    rect.origin(),
                    Some(node),
                    coord_type,
                );
                Ok(rect.with_origin(new_origin).into())
            } else {
                Ok(AtspiRect::INVALID)
            }
        })
    }

    pub fn text_attribute_run(
        &self,
        offset: i32,
        include_defaults: bool,
    ) -> Result<(HashMap<&'static str, String>, i32, i32)> {
        self.resolve_for_text_with_context(|node, _, context| {
            let indexed = context
                .text_index(&node)
                .and_then(|index| index.format_run(node.tree_state, usize::try_from(offset).ok()?));
            let (run, start, end) = match indexed {
                Some(found) => found,
                None => {
                    let pos =
                        text_position_from_offset(&node, offset).ok_or(Error::IndexOutOfRange)?;
                    let start = if pos.is_format_start() {
                        pos
                    } else {
                        pos.backward_to_format_start()
                    };
                    let end = pos.forward_to_format_end();
                    (
                        *pos.inner_node(),
                        start.to_global_usv_index(),
                        end.to_global_usv_index(),
                    )
                }
            };
            let mut result = HashMap::with_capacity(ATTRIBUTE_GETTERS.len());
            for (name, getter) in ATTRIBUTE_GETTERS.entries() {
                if let Some(value) = (*getter)(&run) {
                    if !include_defaults {
                        if let Some(default) = (*getter)(&node) {
                            if value == default {
                                continue;
                            }
                        }
                    }
                    result.insert(*name, value);
                }
            }
            Ok((result, atspi_offset(start)?, atspi_offset(end)?))
        })
    }

    pub fn scroll_substring_to(
        &self,
        start_offset: i32,
        end_offset: i32,
        scroll_type: ScrollType,
    ) -> Result<bool> {
        self.resolve_for_text_with_context(|node, tree, context| {
            if let Some(range) = text_range_from_offsets(&node, start_offset, end_offset) {
                let position = if matches!(
                    scroll_type,
                    ScrollType::BottomRight | ScrollType::BottomEdge | ScrollType::RightEdge
                ) {
                    range.end()
                } else {
                    range.start()
                };
                let (target_node, target_tree) = tree
                    .state()
                    .locate_node(position.inner_node().id())
                    .ok_or(Error::Defunct)?;
                context.do_action(ActionRequest {
                    action: Action::ScrollIntoView,
                    target_tree,
                    target_node,
                    data: atspi_scroll_type_to_scroll_hint(scroll_type).map(ActionData::ScrollHint),
                });
                Ok(true)
            } else {
                Ok(false)
            }
        })
    }

    pub fn scroll_substring_to_point(
        &self,
        start_offset: i32,
        end_offset: i32,
        coord_type: CoordType,
        x: i32,
        y: i32,
    ) -> Result<bool> {
        self.resolve_for_text_with_context(|node, tree, context| {
            let window_bounds = context.read_root_window_bounds();
            let target_point = window_bounds.atspi_point_to_accesskit_point(
                Point::new(x.into(), y.into()),
                Some(node),
                coord_type,
            );

            if let Some(rect) = text_range_bounds_from_offsets(&node, start_offset, end_offset) {
                let point = Point::new(target_point.x - rect.x0, target_point.y - rect.y0);
                let (target_node, target_tree) =
                    tree.state().locate_node(node.id()).ok_or(Error::Defunct)?;
                context.do_action(ActionRequest {
                    action: Action::ScrollToPoint,
                    target_tree,
                    target_node,
                    data: Some(ActionData::ScrollToPoint(point)),
                });
                return Ok(true);
            }
            Ok(false)
        })
    }

    pub fn minimum_value(&self) -> Result<f64> {
        self.resolve(|node| Ok(node.min_numeric_value().unwrap_or(f64::MIN)))
    }

    pub fn maximum_value(&self) -> Result<f64> {
        self.resolve(|node| Ok(node.max_numeric_value().unwrap_or(f64::MAX)))
    }

    pub fn minimum_increment(&self) -> Result<f64> {
        self.resolve(|node| Ok(node.numeric_value_step().unwrap_or(0.0)))
    }

    pub fn current_value(&self) -> Result<f64> {
        self.resolve(|node| {
            let wrapper = NodeWrapper(&node);
            Ok(wrapper.current_value().unwrap_or(0.0))
        })
    }

    pub fn set_current_value(&self, value: f64) -> Result<()> {
        self.do_action_internal(self.id, |_, _, target_node, target_tree| ActionRequest {
            action: Action::SetValue,
            target_tree,
            target_node,
            data: Some(ActionData::NumericValue(value)),
        })
    }
}

impl PartialEq for PlatformNode {
    fn eq(&self, other: &Self) -> bool {
        self.adapter_id == other.adapter_id && self.id == other.id
    }
}

impl Eq for PlatformNode {}

impl Hash for PlatformNode {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.adapter_id.hash(state);
        self.id.hash(state);
    }
}

#[derive(Clone)]
pub struct PlatformRoot {
    app_context: Weak<RwLock<AppContext>>,
}

impl PlatformRoot {
    pub fn new(app_context: &Arc<RwLock<AppContext>>) -> Self {
        Self {
            app_context: Arc::downgrade(app_context),
        }
    }

    fn resolve_app_context<F, T>(&self, f: F) -> Result<T>
    where
        for<'a> F: FnOnce(RwLockReadGuard<'a, AppContext>) -> Result<T>,
    {
        let app_context = match self.app_context.upgrade() {
            Some(context) => context,
            None => return Err(Error::Defunct),
        };
        let app_context = app_context.read().unwrap();
        f(app_context)
    }

    pub fn name(&self) -> Result<String> {
        self.resolve_app_context(|context| Ok(context.name.clone().unwrap_or_default()))
    }

    pub fn description(&self) -> Result<String> {
        Ok(String::new())
    }

    pub fn child_count(&self) -> Result<i32> {
        self.resolve_app_context(|context| {
            i32::try_from(context.adapters.len()).map_err(|_| Error::TooManyChildren)
        })
    }

    pub fn interfaces(&self) -> InterfaceSet {
        InterfaceSet::new(Interface::Accessible | Interface::Application)
    }

    pub fn role(&self) -> AtspiRole {
        AtspiRole::Application
    }

    pub fn index_in_parent(&self) -> i32 {
        -1
    }

    pub fn state(&self) -> StateSet {
        StateSet::empty()
    }

    pub fn child_at_index(&self, index: usize) -> Result<Option<PlatformNode>> {
        self.resolve_app_context(|context| {
            let child = context
                .adapters
                .get(index)
                .map(PlatformNode::from_adapter_root);
            Ok(child)
        })
    }

    pub fn child_id_at_index(&self, index: usize) -> Result<Option<(usize, FullNodeId)>> {
        self.resolve_app_context(|context| {
            let child = context
                .adapters
                .get(index)
                .map(|(adapter_id, context)| (*adapter_id, context.read_tree().state().root_id()));
            Ok(child)
        })
    }

    pub fn map_children<T, I>(&self, f: impl Fn(PlatformNode) -> I) -> Result<T>
    where
        T: FromIterator<I>,
    {
        self.resolve_app_context(|context| {
            let children = context
                .adapters
                .iter()
                .map(PlatformNode::from_adapter_root)
                .map(f)
                .collect();
            Ok(children)
        })
    }

    pub fn map_child_ids<T, I>(&self, f: impl Fn((usize, FullNodeId)) -> I) -> Result<T>
    where
        T: FromIterator<I>,
    {
        self.resolve_app_context(|context| {
            let children = context
                .adapters
                .iter()
                .map(|(adapter_id, context)| (*adapter_id, context.read_tree().state().root_id()))
                .map(f)
                .collect();
            Ok(children)
        })
    }

    pub fn toolkit_name(&self) -> Result<String> {
        self.resolve_app_context(|context| Ok(context.toolkit_name.clone().unwrap_or_default()))
    }

    pub fn toolkit_version(&self) -> Result<String> {
        self.resolve_app_context(|context| Ok(context.toolkit_version.clone().unwrap_or_default()))
    }

    pub fn id(&self) -> Result<i32> {
        self.resolve_app_context(|context| Ok(context.id.unwrap_or(-1)))
    }

    pub fn set_id(&mut self, id: i32) -> Result<()> {
        let app_context = match self.app_context.upgrade() {
            Some(context) => context,
            None => return Err(Error::Defunct),
        };
        let mut app_context = app_context.write().unwrap();
        app_context.id = Some(id);
        Ok(())
    }

    pub fn map_descendants<T, I>(&self, f: impl Fn(PlatformNode, usize, usize) -> I) -> Result<T>
    where
        T: FromIterator<I>,
    {
        fn collect_descendants<I>(
            node: NodeRef<'_>,
            index_in_parent: usize,
            adapter_id: usize,
            context: &Arc<Context>,
            f: &impl Fn(PlatformNode, usize, usize) -> I,
            results: &mut Vec<I>,
        ) {
            let children: Vec<_> = node.filtered_children(&filter).collect();
            let platform_node = PlatformNode::new(context, adapter_id, node.id());
            results.push(f(platform_node, index_in_parent, children.len()));
            for (child_index, child) in children.into_iter().enumerate() {
                collect_descendants(child, child_index, adapter_id, context, f, results);
            }
        }

        self.resolve_app_context(|context| {
            let mut results = Vec::new();

            for (adapter_slot, (adapter_id, adapter_context)) in context.adapters.iter().enumerate()
            {
                let tree = adapter_context.read_tree();
                let state = tree.state();
                let root = state.root();

                collect_descendants(
                    root,
                    adapter_slot,
                    *adapter_id,
                    adapter_context,
                    &f,
                    &mut results,
                );
            }

            Ok(results.into_iter().collect())
        })
    }

    pub fn map_descendant_cache_nodes<T, I>(&self, f: impl Fn(CacheNode) -> I) -> Result<T>
    where
        T: FromIterator<I>,
    {
        fn collect_descendants<I>(
            node: NodeRef<'_>,
            index_in_parent: i32,
            adapter_id: usize,
            window_focused: bool,
            f: &impl Fn(CacheNode) -> I,
            results: &mut Vec<Result<I>>,
        ) {
            let children: Vec<_> = node.filtered_children(&filter).collect();
            let child_count = match i32::try_from(children.len()) {
                Ok(count) => count,
                Err(_) => {
                    results.push(Err(Error::TooManyChildren));
                    return;
                }
            };
            let wrapper = NodeWrapper(&node);
            let cache_node =
                wrapper.cache_node(adapter_id, index_in_parent, child_count, window_focused);
            results.push(Ok(f(cache_node)));
            for (child_index, child) in children.into_iter().enumerate() {
                let child_index = match i32::try_from(child_index) {
                    Ok(index) => index,
                    Err(_) => {
                        results.push(Err(Error::IndexOutOfRange));
                        return;
                    }
                };
                collect_descendants(child, child_index, adapter_id, window_focused, f, results);
            }
        }

        self.resolve_app_context(|context| {
            let mut results = Vec::new();

            for (adapter_slot, (adapter_id, adapter_context)) in context.adapters.iter().enumerate()
            {
                let tree = adapter_context.read_tree();
                let state = tree.state();
                let root = state.root();
                let index_in_parent =
                    i32::try_from(adapter_slot).map_err(|_| Error::IndexOutOfRange)?;
                let window_focused = state.focus_id().is_some();

                collect_descendants(
                    root,
                    index_in_parent,
                    *adapter_id,
                    window_focused,
                    &f,
                    &mut results,
                );
            }

            results.into_iter().collect()
        })
    }
}

impl PartialEq for PlatformRoot {
    fn eq(&self, other: &Self) -> bool {
        self.app_context.ptr_eq(&other.app_context)
    }
}

impl Hash for PlatformRoot {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.app_context.as_ptr().hash(state);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeIdOrRoot {
    Node(FullNodeId),
    Root,
}

pub struct CacheNode {
    pub adapter_id: usize,
    pub id: FullNodeId,
    pub parent: NodeIdOrRoot,
    pub index_in_parent: i32,
    pub child_count: i32,
    pub interfaces: InterfaceSet,
    pub name: String,
    pub description: String,
    pub role: AtspiRole,
    pub states: StateSet,
}

/// Readwyn: the radio buttons in `group`, in the order of the tree, without the radio
/// buttons of a group inside it, each with its index in its parent.
fn radio_buttons_of(group: &NodeRef<'_>, out: &mut Vec<(FullNodeId, usize)>) {
    for child in group.filtered_children(&filter) {
        match child.role() {
            Role::RadioButton => out.push((
                child.id(),
                child.preceding_filtered_siblings(&filter).count(),
            )),
            Role::RadioGroup => {}
            _ => radio_buttons_of(&child, out),
        }
    }
}

/// Readwyn: an offset of the index of the text runs as AT-SPI gives it.
fn atspi_offset(offset: usize) -> Result<i32> {
    offset.try_into().map_err(|_| Error::TooManyCharacters)
}

// Readwyn: the tests of the changes that the patch makes (READWYN.md).
#[cfg(test)]
mod readwyn_tests {
    use crate::{
        Adapter, AdapterCallback, AppContext, CacheEvent, Event, InterfaceSet, ObjectEvent,
        RelationType, Role as AtspiRole, State, WindowBounds,
    };
    use accesskit::{
        ActionHandler, ActionRequest, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate,
    };
    use accesskit_consumer::FullNodeId;
    use std::sync::{Arc, Mutex};

    struct NoOpActionHandler;
    impl ActionHandler for NoOpActionHandler {
        fn do_action(&mut self, _request: ActionRequest) {}
    }

    struct NoOpCallback;
    impl AdapterCallback for NoOpCallback {
        fn register_interfaces(&self, _: &Adapter, _: FullNodeId, _: InterfaceSet) {}
        fn unregister_interfaces(&self, _: &Adapter, _: FullNodeId, _: InterfaceSet) {}
        fn emit_event(&self, _: &Adapter, _: Event) {}
    }

    /// The attributes of the only child of a window that holds `child`.
    fn attributes_of(child: Node) -> std::collections::HashMap<&'static str, String> {
        let (adapter, child) = adapter_of(child);
        adapter
            .platform_node(child)
            .attributes()
            .expect("the attributes")
    }

    /// An adapter of a window that holds only `child`, and the id of that child.
    fn adapter_of(child: Node) -> (Adapter, FullNodeId) {
        let mut window = Node::new(Role::Window);
        window.set_children(vec![NodeId(1)]);
        let app_context = AppContext::new(None);
        let adapter = Adapter::new(
            &app_context,
            NoOpCallback,
            TreeUpdate {
                nodes: vec![(NodeId(0), window), (NodeId(1), child)],
                tree: Some(TreeInfo::new(NodeId(0))),
                tree_id: TreeId::ROOT,
                focus: NodeId(0),
            },
            false,
            WindowBounds::default(),
            NoOpActionHandler,
        );
        let root = adapter.platform_node(adapter.root_id());
        let child = root
            .child_at_index(0)
            .expect("the window")
            .expect("its child");
        (adapter, child)
    }

    /// The level of a heading: Orca reads it from the object attribute "level", as a
    /// browser gives it (READWYN.md, "The change: the level of a heading").
    #[test]
    fn a_heading_gives_its_level_as_an_attribute() {
        let heading = |level: Option<usize>| {
            let mut heading = Node::new(Role::Heading);
            heading.set_label("The Lens");
            if let Some(level) = level {
                heading.set_level(level);
            }
            heading
        };
        let second = attributes_of(heading(Some(2)));
        assert_eq!(second.get("level").map(String::as_str), Some("2"), "{second:?}");
        let plain = attributes_of(heading(None));
        assert!(!plain.contains_key("level"), "{plain:?}");
    }

    /// reading-09 and notes-05 (run 4): no transcript said "expanded" or "collapsed". A node
    /// that can open and close is expandable, and expanded while it is open.
    #[test]
    fn a_node_that_opens_says_whether_it_is_open() {
        let button = |expanded: Option<bool>| {
            let mut button = Node::new(Role::Button);
            button.set_label("More actions");
            if let Some(expanded) = expanded {
                button.set_expanded(expanded);
            }
            button
        };
        let state_of = |node: Node| {
            let (adapter, child) = adapter_of(node);
            adapter.platform_node(child).state()
        };
        let closed = state_of(button(Some(false)));
        assert!(closed.contains(State::Expandable), "{closed:?}");
        assert!(!closed.contains(State::Expanded), "{closed:?}");
        let open = state_of(button(Some(true)));
        assert!(open.contains(State::Expandable), "{open:?}");
        assert!(open.contains(State::Expanded), "{open:?}");
        let plain = state_of(button(None));
        assert!(!plain.contains(State::Expandable), "{plain:?}");
    }

    /// settings-09 (run 4), Step 8, and settings-02 (replays of run 4), Step 2: Orca said
    /// the name of a group of choices twice, as a panel among the ancestors and as the
    /// group of the radio button ("Theme panel. Theme. Light"). A group is a filler, which
    /// Orca does not say as an ancestor, also with a description: Orca said none of a
    /// panel either.
    #[test]
    fn a_radio_group_is_a_filler() {
        let role_of = |node: Node| {
            let (adapter, child) = adapter_of(node);
            adapter.platform_node(child).role().expect("the role")
        };
        let mut plain = Node::new(Role::RadioGroup);
        plain.set_label("When an e-reader connects");
        assert_eq!(role_of(plain), AtspiRole::Filler);
        let mut described = Node::new(Role::RadioGroup);
        described.set_label("Theme");
        described.set_description("The colours of the windows.");
        assert_eq!(role_of(described), AtspiRole::Filler);
    }

    /// Orca said a bare step number for a slider ("3", not "1.5 lines"): a node with a
    /// number and the words of its value gives the words as "valuetext".
    #[test]
    fn a_slider_gives_the_words_of_its_value() {
        let mut slider = Node::new(Role::Slider);
        slider.set_label("Line spacing");
        slider.set_numeric_value(3.0);
        slider.set_value("1.5 lines");
        let attributes = attributes_of(slider);
        assert_eq!(
            attributes.get("valuetext").map(String::as_str),
            Some("1.5 lines")
        );
    }

    /// Orca reads Say All by sentence. AccessKit has no sentences: a sentence is the line
    /// that holds the offset, so that Say All reads line by line, not nothing.
    #[test]
    fn a_sentence_of_a_text_is_its_line() {
        let text = "Call me Ishmael. Some years ago";
        let mut document = Node::new(Role::Document);
        document.set_children(vec![NodeId(2)]);
        let mut run = Node::new(Role::TextRun);
        run.set_value(text);
        run.set_character_lengths(vec![1; text.len()]);
        run.set_word_starts(vec![0, 5, 8, 17, 22, 28]);
        let mut window = Node::new(Role::Window);
        window.set_children(vec![NodeId(1)]);
        let app_context = AppContext::new(None);
        let adapter = Adapter::new(
            &app_context,
            NoOpCallback,
            TreeUpdate {
                nodes: vec![(NodeId(0), window), (NodeId(1), document), (NodeId(2), run)],
                tree: Some(TreeInfo::new(NodeId(0))),
                tree_id: TreeId::ROOT,
                focus: NodeId(0),
            },
            false,
            WindowBounds::default(),
            NoOpActionHandler,
        );
        let root = adapter.platform_node(adapter.root_id());
        let document = root
            .child_at_index(0)
            .expect("the window")
            .expect("its document");
        let said = adapter
            .platform_node(document)
            .string_at_offset(20, atspi_common::Granularity::Sentence)
            .expect("a sentence");
        assert_eq!(said, (text.to_owned(), 0, text.len() as i32));
    }

    /// A text field has a value without a number: its text is not a "valuetext".
    #[test]
    fn a_text_field_gives_no_valuetext() {
        let mut field = Node::new(Role::TextInput);
        field.set_value("Walden");
        assert!(!attributes_of(field).contains_key("valuetext"));
    }

    /// An item that gives its own place and size gives both: the size came only from a
    /// container, and Orca then counted the children of the parent ("2 of 5" in a menu of
    /// 4 items after its heading).
    #[test]
    fn an_item_with_its_own_size_gives_its_set_size() {
        let mut item = Node::new(Role::MenuItem);
        item.set_label("Create library…");
        item.set_position_in_set(1);
        item.set_size_of_set(4);
        let attributes = attributes_of(item);
        assert_eq!(attributes.get("posinset").map(String::as_str), Some("2"));
        assert_eq!(attributes.get("setsize").map(String::as_str), Some("4"));
    }

    /// A callback that keeps the events of the adapter.
    struct Recorder(Arc<Mutex<Vec<Event>>>);
    impl AdapterCallback for Recorder {
        fn register_interfaces(&self, _: &Adapter, _: FullNodeId, _: InterfaceSet) {}
        fn unregister_interfaces(&self, _: &Adapter, _: FullNodeId, _: InterfaceSet) {}
        fn emit_event(&self, _: &Adapter, event: Event) {
            self.0.lock().unwrap().push(event);
        }
    }

    /// An adapter of a window with the nodes `nodes` after the window, and its events.
    fn recorded(nodes: Vec<(NodeId, Node)>) -> (Adapter, Arc<Mutex<Vec<Event>>>) {
        let mut window = Node::new(Role::Window);
        window.set_children(vec![NodeId(1)]);
        let mut all = vec![(NodeId(0), window)];
        all.extend(nodes);
        let events = Arc::new(Mutex::new(Vec::new()));
        let app_context = AppContext::new(None);
        let adapter = Adapter::new(
            &app_context,
            Recorder(events.clone()),
            TreeUpdate {
                nodes: all,
                tree: Some(TreeInfo::new(NodeId(0))),
                tree_id: TreeId::ROOT,
                focus: NodeId(0),
            },
            false,
            WindowBounds::default(),
            NoOpActionHandler,
        );
        (adapter, events)
    }

    fn changed(nodes: Vec<(NodeId, Node)>) -> TreeUpdate {
        TreeUpdate {
            nodes,
            tree: None,
            tree_id: TreeId::ROOT,
            focus: NodeId(0),
        }
    }

    fn with_children(role: Role, children: &[u64]) -> Node {
        let mut node = Node::new(role);
        node.set_children(children.iter().map(|c| NodeId(*c)).collect::<Vec<_>>());
        node
    }

    /// The first child of the window, and the children of that child.
    fn first_child(adapter: &Adapter) -> (FullNodeId, Vec<FullNodeId>) {
        let root = adapter.platform_node(adapter.root_id());
        let child = root
            .child_at_index(0)
            .expect("the window")
            .expect("its child");
        let node = adapter.platform_node(child);
        let mut children = Vec::new();
        while let Some(id) = node.child_at_index(children.len()).expect("the child") {
            children.push(id);
        }
        (child, children)
    }

    /// details-05 (run 3), Step 13: a field that was empty had no run of text and no Text.
    /// After the robot typed in it, Orca said only "Series entry.": a screen reader keeps the
    /// interfaces from the cache event of the node. A node whose interfaces change is added
    /// to the cache again.
    #[test]
    fn a_field_that_gets_its_first_text_is_added_again_to_the_cache() {
        let (mut adapter, events) = recorded(vec![(NodeId(1), Node::new(Role::TextInput))]);
        let (field, _) = first_child(&adapter);
        events.lock().unwrap().clear();
        let mut run = Node::new(Role::TextRun);
        run.set_value("D");
        run.set_character_lengths(vec![1]);
        adapter.update(changed(vec![
            (NodeId(1), with_children(Role::TextInput, &[2])),
            (NodeId(2), run),
        ]));
        assert!(
            adapter
                .platform_node(field)
                .supports_text()
                .expect("the field"),
            "the field has Text"
        );
        let added = events
            .lock()
            .unwrap()
            .iter()
            .any(|e| matches!(e, Event::Cache(CacheEvent::Added(id)) if *id == field));
        assert!(added, "{:?}", events.lock().unwrap());
    }

    fn selection_changes(events: &Mutex<Vec<Event>>) -> usize {
        events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Event::Object {
                        event: ObjectEvent::SelectionChanged,
                        ..
                    }
                )
            })
            .count()
    }

    /// details-10 (run 3), Step 5: a tab list that appeared with its selected tab sent
    /// selection-changed, and Orca moved its focus to the tab ("Overview page tab."). A new
    /// list sends no change of its selection; a list that stays still does.
    #[test]
    fn a_tab_list_that_appears_sends_no_change_of_its_selection() {
        let (mut adapter, events) = recorded(vec![(NodeId(1), Node::new(Role::Button))]);
        events.lock().unwrap().clear();
        let tab = |selected: bool| {
            let mut tab = Node::new(Role::Tab);
            tab.set_selected(selected);
            tab
        };
        adapter.update(changed(vec![
            (NodeId(0), with_children(Role::Window, &[1, 2])),
            (NodeId(2), with_children(Role::TabList, &[3, 4])),
            (NodeId(3), tab(true)),
            (NodeId(4), tab(false)),
        ]));
        assert_eq!(
            selection_changes(&events),
            0,
            "{:?}",
            events.lock().unwrap()
        );
        adapter.update(changed(vec![
            (NodeId(3), tab(false)),
            (NodeId(4), tab(true)),
        ]));
        assert_eq!(
            selection_changes(&events),
            1,
            "{:?}",
            events.lock().unwrap()
        );
    }

    /// Orca said the name of a group of choices again at each arrow key in it: a radio
    /// button is a member of the radio buttons of its group, also through a row between
    /// them, and not of the buttons of a group inside it. settings-09 (run 4), Step 10: Orca
    /// counts the place from the last sibling to the first ("1 of 2" for the second of 2),
    /// so a radio button whose members are siblings is not among its own members, and Orca
    /// says no place.
    #[test]
    fn a_radio_button_is_a_member_of_the_buttons_of_its_group() {
        let mut group = with_children(Role::RadioGroup, &[2, 3, 5]);
        group.set_label("Theme");
        let radio = |label: &str| {
            let mut radio = Node::new(Role::RadioButton);
            radio.set_label(label);
            radio
        };
        let mut inner = with_children(Role::RadioGroup, &[6]);
        inner.set_label("Accent");
        let (adapter, _) = recorded(vec![
            (NodeId(1), group),
            (NodeId(2), radio("Light")),
            (NodeId(3), with_children(Role::GenericContainer, &[4])),
            (NodeId(4), radio("Dark")),
            (NodeId(5), inner),
            (NodeId(6), radio("Blue")),
        ]);
        let (_, members) = first_child(&adapter);
        let (light, dark) = (members[0], members[1]);
        let relations = adapter
            .platform_node(dark)
            .relation_set(|id| id)
            .expect("the relations");
        assert_eq!(relations.get(&RelationType::MemberOf), Some(&vec![light]));
        let relations = adapter
            .platform_node(light)
            .relation_set(|id| id)
            .expect("the relations");
        assert_eq!(relations.get(&RelationType::MemberOf), Some(&vec![dark]));
        let window = adapter
            .platform_node(adapter.root_id())
            .relation_set(|id| id)
            .expect("the relations of the window");
        assert!(!window.contains_key(&RelationType::MemberOf));
    }

    /// A radio button that is the first child of its own row has the same index in its
    /// parent as the others: Orca's sort keeps the order of the relation, so the button is
    /// among its members in the order of the tree, and Orca says the right place.
    #[test]
    fn radio_buttons_in_rows_of_their_own_are_members_of_themselves_too() {
        let mut group = with_children(Role::RadioGroup, &[2, 4]);
        group.set_label("Style");
        let row = |label: &str, child: u64| {
            let mut row = with_children(Role::Group, &[child]);
            row.set_label(label);
            row
        };
        let radio = |label: &str| {
            let mut radio = Node::new(Role::RadioButton);
            radio.set_label(label);
            radio
        };
        let (adapter, _) = recorded(vec![
            (NodeId(1), group),
            (NodeId(2), row("Classic row", 3)),
            (NodeId(3), radio("Classic")),
            (NodeId(4), row("Modern row", 5)),
            (NodeId(5), radio("Modern")),
        ]);
        let (_, rows) = first_child(&adapter);
        let first_of = |row: FullNodeId| {
            adapter
                .platform_node(row)
                .child_at_index(0)
                .expect("the row")
                .expect("its radio button")
        };
        let (classic, modern) = (first_of(rows[0]), first_of(rows[1]));
        let relations = adapter
            .platform_node(modern)
            .relation_set(|id| id)
            .expect("the relations");
        assert_eq!(
            relations.get(&RelationType::MemberOf),
            Some(&vec![classic, modern])
        );
    }

    /// The characters of `text` as a text run counts them: a letter with its combining
    /// marks is one character.
    fn character_lengths(text: &str) -> Vec<u8> {
        let mut lengths: Vec<u8> = Vec::new();
        for c in text.chars() {
            let length = c.len_utf8() as u8;
            match lengths.last_mut() {
                Some(last) if ('\u{300}'..='\u{36f}').contains(&c) => *last += length,
                _ => lengths.push(length),
            }
        }
        lengths
    }

    fn text_run(text: &str) -> Node {
        let mut run = Node::new(Role::TextRun);
        run.set_value(text);
        run.set_character_lengths(character_lengths(text));
        run
    }

    fn caret(node: u64, character_index: usize) -> accesskit::TextPosition {
        accesskit::TextPosition {
            node: NodeId(node),
            character_index,
        }
    }

    /// A page of three lines in five runs: two runs in a paragraph, one run outside a
    /// paragraph with a letter and its combining accent (one character, two scalar
    /// values), and two runs in a paragraph with a whale of four bytes and a bold last
    /// run with the text `last`. The caret is at `at`.
    fn page(at: accesskit::TextPosition, last: &str) -> TreeUpdate {
        let mut window = Node::new(Role::Window);
        window.set_children(vec![NodeId(1)]);
        let mut document = Node::new(Role::Document);
        document.set_children(vec![NodeId(2), NodeId(5), NodeId(6)]);
        document.set_text_selection(accesskit::TextSelection {
            anchor: at,
            focus: at,
        });
        let mut first = Node::new(Role::Paragraph);
        first.set_children(vec![NodeId(3), NodeId(4)]);
        let mut call = text_run("Call me ");
        call.set_next_on_line(NodeId(4));
        let mut ishmael = text_run("Ishmael. ");
        ishmael.set_previous_on_line(NodeId(3));
        let years = text_run("Some years ago\u{301}\u{2014}never mind ");
        let mut second = Node::new(Role::Paragraph);
        second.set_children(vec![NodeId(7), NodeId(8)]);
        let mut how = text_run("how long \u{1f40b} ");
        how.set_next_on_line(NodeId(8));
        let mut end = text_run(last);
        end.set_previous_on_line(NodeId(7));
        end.set_font_weight(700.0);
        TreeUpdate {
            nodes: vec![
                (NodeId(0), window),
                (NodeId(1), document),
                (NodeId(2), first),
                (NodeId(3), call),
                (NodeId(4), ishmael),
                (NodeId(5), years),
                (NodeId(6), second),
                (NodeId(7), how),
                (NodeId(8), end),
            ],
            tree: Some(TreeInfo::new(NodeId(0))),
            tree_id: TreeId::ROOT,
            focus: NodeId(0),
        }
    }

    /// An adapter of `update`, and the id of the document of its window.
    fn adapter_of_page(update: TreeUpdate) -> (Adapter, FullNodeId) {
        let app_context = AppContext::new(None);
        let adapter = Adapter::new(
            &app_context,
            NoOpCallback,
            update,
            false,
            WindowBounds::default(),
            NoOpActionHandler,
        );
        let root = adapter.platform_node(adapter.root_id());
        let document = root
            .child_at_index(0)
            .expect("the window")
            .expect("its document");
        (adapter, document)
    }

    /// The nodes of `update` with the ids `ids`, as an update of a tree that has them.
    fn only(update: TreeUpdate, ids: &[u64]) -> TreeUpdate {
        TreeUpdate {
            nodes: update
                .nodes
                .into_iter()
                .filter(|(id, _)| ids.contains(&id.0))
                .collect(),
            tree: None,
            tree_id: TreeId::ROOT,
            focus: NodeId(0),
        }
    }

    /// reading-03 (run 4): each text call walked the 652,061 characters of Walden, and
    /// Orca spoke the line of a later caret. The calls of a move of the caret share one
    /// index of the text runs, and each gives what the walk of AccessKit gives.
    #[test]
    fn the_text_calls_share_one_index_and_give_what_the_walk_gives() {
        let update = page(caret(5, 3), "precisely");
        let tree = accesskit_consumer::Tree::new(update.clone(), false);
        let walked = tree
            .state()
            .node_by_tree_local_id(NodeId(1), TreeId::ROOT)
            .expect("the document");
        let length = walked.document_range().text().chars().count() as i32;
        assert_eq!(length, 64);
        let (adapter, document) = adapter_of_page(update);
        let indexed = adapter.platform_node(document);
        let builds = crate::text_index::builds();

        assert_eq!(indexed.character_count().expect("a count"), length);
        assert_eq!(indexed.caret_offset().expect("a caret"), 20);
        for granularity in [
            atspi_common::Granularity::Char,
            atspi_common::Granularity::Line,
            atspi_common::Granularity::Sentence,
        ] {
            for offset in 0..=length {
                let range = crate::util::text_range_from_offset(&walked, offset, granularity)
                    .expect("a range");
                let walk = (
                    range.text(),
                    range.start().to_global_usv_index() as i32,
                    range.end().to_global_usv_index() as i32,
                );
                assert_eq!(
                    indexed
                        .string_at_offset(offset, granularity)
                        .expect("a string"),
                    walk,
                    "{granularity:?} at {offset}"
                );
            }
        }
        for start in [0, 3, 8, 17, 30, 31, 44, length] {
            for end in [-1, 0, 5, 17, 30, 31, 55, length] {
                let walk = crate::util::text_range_from_offsets(&walked, start, end)
                    .expect("a range")
                    .text();
                assert_eq!(
                    indexed.text(start, end).expect("a text"),
                    walk,
                    "{start} to {end}"
                );
            }
        }
        for offset in 0..=length {
            let position =
                crate::util::text_position_from_offset(&walked, offset).expect("a position");
            let start = if position.is_format_start() {
                position
            } else {
                position.backward_to_format_start()
            };
            let end = position.forward_to_format_end();
            let (attributes, from, to) = indexed
                .text_attribute_run(offset, false)
                .expect("the attributes");
            assert_eq!(
                (from, to),
                (
                    start.to_global_usv_index() as i32,
                    end.to_global_usv_index() as i32
                ),
                "attributes at {offset}"
            );
            assert_eq!(
                attributes.get("weight").map(String::as_str),
                (offset >= 55).then_some("700"),
                "weight at {offset}"
            );
        }
        assert!(indexed.text(length + 1, -1).is_err());
        assert!(
            indexed
                .string_at_offset(-1, atspi_common::Granularity::Line)
                .is_err()
        );

        assert_eq!(crate::text_index::builds() - builds, 1);
    }

    /// A move of the caret keeps the index of the text runs; a change of a text drops it.
    #[test]
    fn a_move_of_the_caret_keeps_the_index_and_a_new_text_drops_it() {
        let (mut adapter, document) = adapter_of_page(page(caret(5, 3), "precisely"));
        let builds = crate::text_index::builds();
        assert_eq!(
            adapter
                .platform_node(document)
                .caret_offset()
                .expect("a caret"),
            20
        );

        adapter.update(only(page(caret(7, 2), "precisely"), &[1]));
        assert_eq!(
            adapter
                .platform_node(document)
                .caret_offset()
                .expect("a caret"),
            46
        );
        assert_eq!(crate::text_index::builds() - builds, 1);

        adapter.update(only(page(caret(7, 2), "precisely."), &[8]));
        assert_eq!(
            adapter
                .platform_node(document)
                .string_at_offset(64, atspi_common::Granularity::Line)
                .expect("a line"),
            ("how long \u{1f40b} precisely.".to_owned(), 44, 65)
        );
        assert_eq!(crate::text_index::builds() - builds, 2);
    }

    /// After → in the reader, the caret stays on the old page: Orca says one character for a
    /// move of the caret after this key. Say All of Orca asks for the caret and reads on from
    /// there, so the answer is the first line of the page that shows, and no event tells it.
    #[test]
    fn orca_reads_on_from_the_page_that_shows_and_hears_no_move_of_the_caret() {
        let at = |reads_on_from: Option<u64>| {
            let mut update = page(caret(3, 2), "precisely");
            if let Some(run) = reads_on_from {
                update.nodes[1].1.set_flow_to(vec![NodeId(run)]);
            }
            update
        };
        let (mut adapter, events) = recorded(at(None).nodes[1..].to_vec());
        adapter.update_window_focus_state(true);
        let (document, _) = first_child(&adapter);
        let mut offset_after = |update: TreeUpdate| {
            let focus = NodeId(1);
            adapter.update(TreeUpdate {
                focus,
                ..only(update, &[1])
            });
            adapter
                .platform_node(document)
                .caret_offset()
                .expect("a caret")
        };
        assert_eq!(offset_after(at(None)), 2);
        events.lock().unwrap().clear();
        assert_eq!(
            offset_after(at(Some(7))),
            44,
            "the first character of the run"
        );
        let moves = events
            .lock()
            .unwrap()
            .iter()
            .filter(|event| {
                matches!(
                    event,
                    Event::Object {
                        event: ObjectEvent::CaretMoved(_),
                        ..
                    }
                )
            })
            .count();
        assert_eq!(moves, 0, "no move of the caret for Orca");
        assert_eq!(offset_after(at(None)), 2);
    }

    /// The focus events of each node in the order of the adapter: the node and whether it
    /// gained the focus.
    fn focus_events(events: &Mutex<Vec<Event>>) -> Vec<(FullNodeId, bool)> {
        events
            .lock()
            .unwrap()
            .iter()
            .filter_map(|e| match e {
                Event::Object {
                    target: crate::NodeIdOrRoot::Node(id),
                    event: ObjectEvent::StateChanged(State::Focused, on),
                } => Some((*id, *on)),
                _ => None,
            })
            .collect()
    }

    /// An update that moves the focus to `focus` and changes `nodes`.
    fn focus_on(focus: u64, nodes: Vec<(NodeId, Node)>) -> TreeUpdate {
        TreeUpdate {
            nodes,
            tree: None,
            tree_id: TreeId::ROOT,
            focus: NodeId(focus),
        }
    }

    /// listening-03 (run 6), Step 28: the gain of the focus of the new tab came before the
    /// loss of the old tab, and Orca skipped the gain for the later loss: Left from Details
    /// to Review said nothing. The old node loses the focus first.
    #[test]
    fn the_old_node_loses_the_focus_before_the_new_node_gains_it() {
        let tab = |label: &str| {
            let mut tab = Node::new(Role::Tab);
            tab.set_label(label);
            tab
        };
        let (mut adapter, events) = recorded(vec![
            (NodeId(1), with_children(Role::TabList, &[2, 3])),
            (NodeId(2), tab("Review")),
            (NodeId(3), tab("Details")),
        ]);
        adapter.update_window_focus_state(true);
        adapter.update(focus_on(3, vec![]));
        let (_, tabs) = first_child(&adapter);
        let (review, details) = (tabs[0], tabs[1]);
        events.lock().unwrap().clear();
        adapter.update(focus_on(2, vec![]));
        assert_eq!(
            focus_events(&events),
            vec![(details, false), (review, true)]
        );
    }

    /// other-devices-05 (run 6), Step 10: as a menu closed, its button got the focus back
    /// and closed in the same update. Orca said the change of the state, "collapsed", and
    /// then the button with "collapsed" again. A node that gains the focus sends no change
    /// of its open state: the focus says it. A node that keeps the focus still sends it.
    #[test]
    fn a_button_that_gets_the_focus_as_it_closes_sends_no_change_of_its_open_state() {
        let button = |expanded: bool| {
            let mut button = Node::new(Role::Button);
            button.set_label("My library, 21 books");
            button.set_expanded(expanded);
            button
        };
        let mut item = Node::new(Role::MenuItem);
        item.set_label("Use the libraries on this computer");
        let (mut adapter, events) = recorded(vec![
            (NodeId(1), with_children(Role::Group, &[2, 3])),
            (NodeId(2), button(true)),
            (NodeId(3), item),
        ]);
        adapter.update_window_focus_state(true);
        adapter.update(focus_on(3, vec![]));
        let (_, children) = first_child(&adapter);
        let button_id = children[0];
        let open_changes = |events: &Mutex<Vec<Event>>| {
            events
                .lock()
                .unwrap()
                .iter()
                .filter(|e| {
                    matches!(
                        e,
                        Event::Object {
                            target: crate::NodeIdOrRoot::Node(id),
                            event: ObjectEvent::StateChanged(State::Expanded, _),
                        } if *id == button_id
                    )
                })
                .count()
        };
        events.lock().unwrap().clear();
        adapter.update(focus_on(2, vec![(NodeId(2), button(false))]));
        assert_eq!(open_changes(&events), 0, "{:?}", events.lock().unwrap());
        assert!(
            focus_events(&events).contains(&(button_id, true)),
            "{:?}",
            events.lock().unwrap()
        );
        events.lock().unwrap().clear();
        adapter.update(focus_on(2, vec![(NodeId(2), button(true))]));
        assert_eq!(open_changes(&events), 1, "{:?}", events.lock().unwrap());
    }
}
