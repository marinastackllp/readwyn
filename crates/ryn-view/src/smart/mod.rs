//! The sheet of a smart shelf as view state (`LibrarySmartShelf.dc.html`): the form, what
//! the panel under the rules says, and the answers of the count. The backend evaluates the
//! rules; this module only tells which answer shows. The sheet opens from "New smart shelf"
//! of the Filter menu, or from the pencil of a shelf. A new smart shelf starts without a
//! rule. The texts of the sheet are in `locales/en/smart.ftl` and its boards.

pub mod actions;

use ryn_api::smart::{MAX_SMART_RULES, NO_STATUS, name_taken, rating_words};
use ryn_api::{
    BookRow, FacetKind, Facets, Format, Genre, LibraryId, ReadingStatus, RuleState, SmartCondition,
    SmartField, SmartMatch, SmartPreview, SmartRule, SmartRules, SmartShelf, SmartValue,
};

use crate::asks::Asks;
use crate::library::LibraryState;
use crate::state::{grouped, own_language_name};
use ryn_text::text;

/// The sheet asks `preview_smart_shelf` this long after the last change, off the main
/// thread.
pub const PREVIEW_DELAY: std::time::Duration = std::time::Duration::from_millis(200);

#[derive(Debug, Clone, PartialEq, Default)]
enum Count {
    #[default]
    Waiting,
    Known(SmartPreview),
    Failed,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SmartForm {
    pub id: Option<String>,
    /// The stored name of the shelf by hand that the sheet edits (`LibraryShelfEdit.dc.html`).
    /// The sheet then has only the name: no rules and no panel.
    pub shelf: Option<String>,
    pub name: String,
    pub rules: SmartRules,
    count: Count,
    /// The questions of the count: a later question or answer wins over an earlier one.
    asked: Asks,
    /// The number of the question that the count answers.
    answered: u64,
    /// The number of the sheet ([`LibraryState::open_smart_sheet`]). A reply of a save or a
    /// delete closes only the sheet that asked.
    sheet: u64,
}

/// What [`actions::save_smart_shelf`] sends.
#[derive(Debug, Clone, PartialEq)]
pub struct SmartSaveRequest {
    pub library: LibraryId,
    pub id: Option<String>,
    pub name: String,
    pub rules: SmartRules,
    /// The number of the sheet that asked.
    pub sheet: u64,
}

impl SmartSaveRequest {
    /// True if the save makes a new shelf: the sheet had no stored shelf when it saved.
    pub fn makes_shelf(&self) -> bool {
        self.id.is_none()
    }
}

/// What [`actions::delete_smart_shelf`] sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmartDeleteRequest {
    pub library: LibraryId,
    pub id: String,
    /// The number of the sheet that asked.
    pub sheet: u64,
}

/// What [`actions::rename_shelf`] sends: "Save" of the sheet of a shelf by hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfRenameRequest {
    pub library: LibraryId,
    /// The stored name of the shelf.
    pub shelf: String,
    /// The new name, without the spaces around it.
    pub name: String,
    /// The number of the sheet that asked.
    pub sheet: u64,
}

/// What [`actions::delete_shelf`] sends: "Delete shelf" of a shelf by hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfDeleteRequest {
    pub library: LibraryId,
    /// The stored name of the shelf.
    pub shelf: String,
    /// The number of the sheet that asked.
    pub sheet: u64,
}

/// The alert of "Delete shelf…".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteAlert {
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Panel<'a> {
    pub title: String,
    pub line: Option<String>,
    pub books: &'a [BookRow],
}

impl SmartForm {
    pub fn with(name: &str, rules: SmartRules) -> SmartForm {
        SmartForm {
            name: name.to_owned(),
            rules,
            ..SmartForm::default()
        }
    }

    pub fn of_shelf(shelf: &SmartShelf) -> SmartForm {
        SmartForm {
            id: Some(shelf.id.clone()),
            name: shelf.name.clone(),
            rules: shelf.rules.clone(),
            ..SmartForm::default()
        }
    }

    /// The sheet of the shelf by hand `name`, from its pencil in the Filter menu: "Edit
    /// shelf", with the Name field, "Delete shelf…", "Cancel", and "Save"
    /// (`LibraryShelfEdit.dc.html`). It is the sheet of a smart shelf with only the name.
    pub fn of_hand_shelf(name: &str) -> SmartForm {
        SmartForm {
            shelf: Some(name.to_owned()),
            name: name.to_owned(),
            ..SmartForm::default()
        }
    }

    /// True if the sheet edits a shelf by hand.
    pub fn is_by_hand(&self) -> bool {
        self.shelf.is_some()
    }

    pub fn title(&self) -> &'static str {
        match (&self.shelf, &self.id) {
            (Some(_), _) => text!("smart-title-shelf"),
            (None, Some(_)) => text!("smart-title-edit"),
            (None, None) => text!("smart-title-new"),
        }
    }

    /// The line under the title.
    pub fn sheet_line(&self) -> &'static str {
        if self.is_by_hand() {
            text!("smart-sheet-line-hand")
        } else {
            text!("smart-sheet-line")
        }
    }

    pub fn save_label(&self) -> &'static str {
        match (&self.shelf, &self.id) {
            (None, None) => text!("smart-create"),
            _ => text!("smart-save"),
        }
    }

    /// True if another shelf or a smart shelf has the name, without regard to case and to
    /// the spaces around it. A shelf keeps its own name, also in another case. For a shelf
    /// by hand, a status counts as taken: the core keeps the statuses apart from the
    /// shelves.
    pub fn name_taken(&self, facets: &Facets) -> bool {
        if self.name.trim().is_empty() {
            return false;
        }
        let own = self.shelf.as_deref();
        let shelves = facets
            .shelves
            .iter()
            .map(|v| v.value.as_str())
            .filter(|value| Some(*value) != own);
        let own_id = self.id.as_deref();
        let status = self.is_by_hand() && self.name.trim().parse::<ReadingStatus>().is_ok();
        status || name_taken(&self.name, shelves, &facets.smart_shelves, own_id)
    }

    /// True if "Create shelf" or "Save" works. It stays off with an empty name, with a name
    /// that another shelf has ([`Self::name_taken`]), and for a smart shelf without a rule or
    /// with a rule that is not complete. A rule of a newer app can stay: the reader can
    /// remove it, or rename the shelf and keep it (`LibrarySmartShelfNewerRule.dc.html`). A
    /// shelf that matches no book can be saved: an empty shelf is a good shelf.
    pub fn can_save(&self, facets: &Facets) -> bool {
        !self.name.trim().is_empty()
            && !self.name_taken(facets)
            && (self.is_by_hand() || self.rules.can_save())
    }

    /// The request of "Save" of the sheet of a shelf by hand. `None` for a smart shelf, or
    /// if the form cannot be saved.
    pub fn rename_request(
        &self,
        library: LibraryId,
        facets: &Facets,
    ) -> Option<ShelfRenameRequest> {
        let shelf = self.shelf.clone()?;
        self.can_save(facets).then(|| ShelfRenameRequest {
            library,
            shelf,
            name: self.name.trim().to_owned(),
            sheet: self.sheet,
        })
    }

    /// The request of "Delete shelf" of the sheet of a shelf by hand: the stored shelf, not
    /// the typed name. `None` for a smart shelf.
    pub fn shelf_delete_request(&self, library: LibraryId) -> Option<ShelfDeleteRequest> {
        Some(ShelfDeleteRequest {
            library,
            shelf: self.shelf.clone()?,
            sheet: self.sheet,
        })
    }

    /// The request of "Create shelf" or "Save" of a smart shelf. `None` if the form cannot
    /// be saved, or for a shelf by hand.
    pub fn save_request(&self, library: LibraryId, facets: &Facets) -> Option<SmartSaveRequest> {
        if self.is_by_hand() {
            return None;
        }
        self.can_save(facets).then(|| SmartSaveRequest {
            library,
            id: self.id.clone(),
            name: self.name.clone(),
            rules: self.rules.clone(),
            sheet: self.sheet,
        })
    }

    /// The request of "Delete shelf". `None` for a shelf that is not stored yet.
    pub fn delete_request(&self, library: LibraryId) -> Option<SmartDeleteRequest> {
        Some(SmartDeleteRequest {
            library,
            id: self.id.clone()?,
            sheet: self.sheet,
        })
    }

    /// True if the form can take one more rule: it has fewer than `MAX_SMART_RULES`.
    pub fn can_add_rule(&self) -> bool {
        self.rules.rules.len() < MAX_SMART_RULES
    }

    /// Adds a rule at the end: Status "is", without a value. Returns false, and adds
    /// nothing, if the form has `MAX_SMART_RULES` rules.
    pub fn add_rule(&mut self) -> bool {
        if !self.can_add_rule() {
            return false;
        }
        self.rules.rules.push(SmartRule::new(SmartField::Status));
        true
    }

    /// Removes the rule at `index`. Returns false, and removes nothing, if no rule has
    /// that index.
    pub fn remove_rule(&mut self, index: usize) -> bool {
        if index < self.rules.rules.len() {
            self.rules.rules.remove(index);
            true
        } else {
            false
        }
    }

    /// The title and the words of the alert of "Delete shelf…". The name and the count
    /// come from the stored shelf, else from the form.
    pub fn delete_alert(&self, facets: &Facets) -> DeleteAlert {
        if let Some(stored) = &self.shelf {
            let count = facets
                .shelves
                .iter()
                .find(|v| v.value == *stored)
                .map_or(0, |v| v.count);
            return DeleteAlert {
                title: text!("smart-delete-title", name = stored.as_str()),
                message: text!(
                    "smart-delete-hand-message",
                    count = count,
                    shown = grouped(count.into())
                ),
            };
        }
        let id = self.id.as_deref().unwrap_or_default();
        let shelf = facets.smart_shelves.iter().find(|s| s.id == id);
        let name = shelf.map_or(self.name.as_str(), |s| s.name.as_str());
        let count = shelf.map_or(0, |s| s.count);
        DeleteAlert {
            title: text!("smart-delete-title", name = name),
            message: text!(
                "smart-delete-message",
                count = count,
                shown = grouped(count.into())
            ),
        }
    }

    /// A new field gives the rule its first condition and no value.
    pub fn set_field(&mut self, index: usize, field: SmartField) {
        if let Some(rule) = self.rules.rules.get_mut(index)
            && rule.field != field
        {
            *rule = SmartRule::new(field);
        }
    }

    /// A new condition keeps a value of its kind, and clears a value of another kind.
    pub fn set_condition(&mut self, index: usize, condition: SmartCondition) {
        if let Some(rule) = self.rules.rules.get_mut(index) {
            let kind = rule.value_kind();
            rule.condition = condition;
            if rule.value_kind() != kind {
                rule.value.clear();
            }
        }
    }

    pub fn set_value(&mut self, index: usize, value: &str) {
        if let Some(rule) = self.rules.rules.get_mut(index) {
            rule.value = value.to_owned();
        }
    }

    /// A question of the count, after a change: its number and the rules that count. A
    /// rule that is not complete does not count yet. `None`: no rule counts, so the
    /// sheet asks nothing, and an answer on the way no longer shows.
    pub fn ask(&mut self) -> Option<(u64, SmartRules)> {
        let asked = self.asked.ask();
        let rules = self.rules.counted();
        if rules.is_none() {
            self.count = Count::Waiting;
        }
        rules.map(|rules| (asked, rules))
    }

    pub fn is_current(&self, asked: u64) -> bool {
        self.asked.is_latest(asked)
    }

    pub fn answer(&mut self, asked: u64, answer: Option<SmartPreview>) {
        if self.is_current(asked) {
            self.count = answer.map_or(Count::Failed, Count::Known);
            self.answered = asked;
        }
    }

    /// True while the panel waits for the answer of the last question of the count: its
    /// title is "Counting…" or the count of the rules before. A screen reader does not hear
    /// it: otherwise "Counting…" is said between two digits of a value
    /// (`docs/ui/accessibility.md`, "The robots").
    pub fn waits(&self) -> bool {
        self.rules.counted().is_some() && !self.asked.is_latest(self.answered)
    }

    /// What the panel says now. While a new answer is on the way, it keeps the last one.
    ///
    /// - No rule: no rule is there yet (`LibrarySmartShelfEmpty.dc.html`).
    /// - A rule that is not complete does not count yet: the panel counts the other rules
    ///   and says how many rules are not complete (`LibrarySmartShelfIncomplete.dc.html`). If
    ///   no rule is complete, it says so.
    /// - Before the first answer, it says that it counts. If the backend gives an error, it
    ///   says that the books cannot be counted now.
    /// - No match: no book matches yet (`LibrarySmartShelfNoMatch.dc.html`). If the match is
    ///   "all" and a rule is of a newer app, the second line says that this Mac cannot read
    ///   one of the rules.
    /// - A match: the count, and up to six covers (`SmartPreview::books`).
    pub fn panel(&self) -> Panel<'_> {
        let open = self.rules.not_complete();
        let unfinished = match open {
            0 => None,
            n => Some(text!("smart-panel-not-complete", count = n)),
        };
        let panel = |title: &str, line: &str| Panel {
            title: title.to_owned(),
            line: Some(line.to_owned()),
            books: &[],
        };
        if self.rules.rules.is_empty() {
            return panel(
                text!("smart-panel-no-rules"),
                text!("smart-panel-no-rules-line"),
            );
        }
        if self.rules.counted().is_none() {
            return panel(
                text!("smart-panel-none-complete"),
                text!("smart-panel-none-complete-line"),
            );
        }
        match &self.count {
            Count::Waiting => Panel {
                title: text!("smart-panel-counting").to_owned(),
                line: unfinished,
                books: &[],
            },
            Count::Failed => panel(
                text!("smart-panel-failed"),
                text!("smart-panel-failed-line"),
            ),
            Count::Known(preview) if preview.count == 0 => Panel {
                title: text!("smart-panel-no-match").to_owned(),
                line: unfinished.or_else(|| Some(self.no_match_line().to_owned())),
                books: &[],
            },
            Count::Known(preview) => Panel {
                title: text!(
                    "smart-panel-match",
                    count = preview.count,
                    shown = grouped(u64::from(preview.count))
                ),
                line: unfinished.or_else(|| {
                    self.rules
                        .finishing_leaves()
                        .then(|| text!("smart-panel-finishing-leaves").to_owned())
                }),
                books: &preview.books,
            },
        }
    }

    fn no_match_line(&self) -> &'static str {
        let unknown = self
            .rules
            .rules
            .iter()
            .any(|r| r.state() == RuleState::Unknown);
        if unknown && self.rules.matching == SmartMatch::All {
            text!("smart-no-match-unknown")
        } else {
            text!("smart-no-match")
        }
    }
}

/// True if the reply of a save or a delete of the sheet `sheet` closes the open sheet
/// `open`: it is the sheet that asked.
pub fn answers_sheet(open: Option<&SmartForm>, sheet: u64) -> bool {
    open.is_some_and(|form| form.sheet == sheet)
}

// The number of a sheet, and the filter after a save or a delete of a smart shelf.
impl LibraryState {
    /// Numbers the sheet of `form` as it opens.
    pub fn open_smart_sheet(&mut self, mut form: SmartForm) -> SmartForm {
        self.smart_sheets += 1;
        form.sheet = self.smart_sheets;
        form
    }

    /// A new shelf shows at once: the filter chooses it, and the status tab "All" shows
    /// its books of every status. `made` is true if the sheet made a new shelf.
    pub fn apply_save_smart_shelf(&mut self, saved: &SmartShelf, made: bool) {
        if made {
            self.toggle_facet(FacetKind::SmartShelf, &saved.id);
            self.set_status_tab(None);
        }
    }

    /// A deleted shelf leaves the filter.
    pub fn apply_delete_smart_shelf(&mut self, removed: &str) {
        if self.facet_active(FacetKind::SmartShelf, removed) {
            self.toggle_facet(FacetKind::SmartShelf, removed);
        }
    }

    /// A renamed shelf by hand stays chosen under its new name.
    pub fn apply_rename_shelf(&mut self, shelf: &str, name: &str) {
        if shelf != name && self.facet_active(FacetKind::Shelf, shelf) {
            self.toggle_facet(FacetKind::Shelf, shelf);
            if !self.facet_active(FacetKind::Shelf, name) {
                self.toggle_facet(FacetKind::Shelf, name);
            }
        }
    }

    /// A deleted shelf by hand leaves the filter.
    pub fn apply_delete_shelf(&mut self, removed: &str) {
        if self.facet_active(FacetKind::Shelf, removed) {
            self.toggle_facet(FacetKind::Shelf, removed);
        }
    }
}

pub fn placeholder(rule: &SmartRule) -> &'static str {
    match (&rule.field, rule.value_kind()) {
        (_, Some(SmartValue::Days)) => text!("smart-placeholder-days"),
        (_, Some(SmartValue::Number)) => text!("smart-placeholder-pages"),
        (SmartField::Status, _) => text!("smart-placeholder-status"),
        (SmartField::Language, _) => text!("smart-placeholder-language"),
        (SmartField::Genre, _) => text!("smart-placeholder-genre"),
        (SmartField::Rating, _) => text!("smart-placeholder-rating"),
        (SmartField::Shelf, _) => text!("smart-placeholder-shelf"),
        (SmartField::Format, _) => text!("smart-placeholder-format"),
        (SmartField::Author, _) => text!("smart-placeholder-author"),
        (SmartField::Tag, _) => text!("smart-placeholder-tag"),
        (SmartField::Series, _) => text!("smart-placeholder-series"),
        _ => "",
    }
}

/// The choices of the value of `rule`, each with its stored value and its words. A shelf
/// rule offers the shelves by hand: a smart shelf cannot stand in the rules of another.
pub fn choices(rule: &SmartRule, facets: &Facets) -> Vec<(String, String)> {
    let pair = |value: &str, label: &str| (value.to_owned(), label.to_owned());
    match rule.field {
        SmartField::Status => {
            let mut list: Vec<(String, String)> = ReadingStatus::ALL
                .iter()
                .map(|s| pair(s.as_str(), s.label()))
                .collect();
            list.push(pair(NO_STATUS, text!("smart-no-status")));
            list
        }
        SmartField::Language => facets
            .languages
            .iter()
            .map(|v| pair(&v.value, own_language_name(&v.value)))
            .collect(),
        SmartField::Genre => Genre::ALL.iter().map(|g| pair(g.id(), g.label())).collect(),
        // Quarter stars, in steps of a half star. A rule can hold a quarter too
        // (`SmartRule::number`): `chosen_label` gives its words.
        SmartField::Rating => (1..=10)
            .map(|half| half * 2)
            .map(|quarters| (quarters.to_string(), rating_words(quarters)))
            .collect(),
        SmartField::Shelf => facets
            .shelves
            .iter()
            .map(|v| pair(&v.value, &v.value))
            .collect(),
        SmartField::Format => Format::ALL
            .iter()
            .map(|f| (f.extension().to_owned(), f.to_string()))
            .collect(),
        _ => Vec::new(),
    }
}

/// The words of the chosen value of `rule`, or `None` without a value. A value that is no
/// choice now (a shelf that went) shows as it is.
pub fn chosen_label(rule: &SmartRule, facets: &Facets) -> Option<String> {
    if rule.value.is_empty() {
        return None;
    }
    let list = choices(rule, facets);
    let found = list.into_iter().find(|(value, _)| *value == rule.value);
    let other = || match (&rule.field, rule.number()) {
        (SmartField::Rating, Some(quarters)) => rating_words(quarters),
        _ => rule.value.clone(),
    };
    Some(found.map_or_else(other, |(_, label)| label))
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mod_shelf_by_hand_tests.rs"]
mod shelf_by_hand_tests;
