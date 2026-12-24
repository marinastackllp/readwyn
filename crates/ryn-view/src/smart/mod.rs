pub mod actions;

use ryn_api::smart::{MAX_SMART_RULES, NO_STATUS, name_taken, rating_words, shelf_name};
use ryn_api::{
    BookRow, FacetKind, Facets, Format, Genre, LibraryId, ReadingStatus, RuleState, SmartCondition,
    SmartField, SmartMatch, SmartPreview, SmartRule, SmartRules, SmartShelf, SmartValue,
};

use crate::asks::Asks;
use crate::library::LibraryState;
use crate::state::{grouped, own_language_name};
use ryn_text::text;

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
    pub shelf: Option<String>,
    pub name: String,
    pub rules: SmartRules,
    count: Count,
    asked: Asks,
    answered: u64,
    sheet: u64,
    saving: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question {
    sheet: u64,
    asked: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SmartSaveRequest {
    pub library: LibraryId,
    pub id: Option<String>,
    pub name: String,
    pub rules: SmartRules,
    pub sheet: u64,
}

impl SmartSaveRequest {
    pub fn makes_shelf(&self) -> bool {
        self.id.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmartDeleteRequest {
    pub library: LibraryId,
    pub id: String,
    pub sheet: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfRenameRequest {
    pub library: LibraryId,
    pub shelf: String,
    pub name: String,
    pub sheet: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfDeleteRequest {
    pub library: LibraryId,
    pub shelf: String,
    pub sheet: u64,
}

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

    pub fn of_hand_shelf(name: &str) -> SmartForm {
        SmartForm {
            shelf: Some(name.to_owned()),
            name: name.to_owned(),
            ..SmartForm::default()
        }
    }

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

    /// The library cleans the name of a shelf by hand, and only trims the name of a smart shelf.
    fn stored_name(&self) -> Option<String> {
        if self.is_by_hand() {
            return shelf_name(&self.name);
        }
        let name = self.name.trim();
        (!name.is_empty()).then(|| name.to_owned())
    }

    /// For a shelf by hand, a status counts as taken: the core keeps the statuses apart from the
    /// shelves.
    pub fn name_taken(&self, facets: &Facets) -> bool {
        let Some(name) = self.stored_name() else {
            return false;
        };
        let own = self.shelf.as_deref();
        let shelves = facets
            .shelves
            .iter()
            .map(|v| v.value.as_str())
            .filter(|value| Some(*value) != own);
        let own_id = self.id.as_deref();
        let status = self.is_by_hand() && name.parse::<ReadingStatus>().is_ok();
        status || name_taken(&name, shelves, &facets.smart_shelves, own_id)
    }

    pub fn can_save(&self, facets: &Facets) -> bool {
        !self.saving
            && self.stored_name().is_some()
            && !self.name_taken(facets)
            && (self.is_by_hand() || self.rules.can_save())
    }

    pub fn rename_request(
        &mut self,
        library: LibraryId,
        facets: &Facets,
    ) -> Option<ShelfRenameRequest> {
        let shelf = self.shelf.clone()?;
        let name = self.stored_name()?;
        if !self.can_save(facets) {
            return None;
        }
        self.saving = true;
        Some(ShelfRenameRequest {
            library,
            shelf,
            name,
            sheet: self.sheet,
        })
    }

    pub fn shelf_delete_request(&self, library: LibraryId) -> Option<ShelfDeleteRequest> {
        Some(ShelfDeleteRequest {
            library,
            shelf: self.shelf.clone()?,
            sheet: self.sheet,
        })
    }

    pub fn save_failed(&mut self) {
        self.saving = false;
    }

    pub fn save_request(
        &mut self,
        library: LibraryId,
        facets: &Facets,
    ) -> Option<SmartSaveRequest> {
        if self.is_by_hand() || !self.can_save(facets) {
            return None;
        }
        self.saving = true;
        Some(SmartSaveRequest {
            library,
            id: self.id.clone(),
            name: self.name.clone(),
            rules: self.rules.clone(),
            sheet: self.sheet,
        })
    }

    pub fn delete_request(&self, library: LibraryId) -> Option<SmartDeleteRequest> {
        Some(SmartDeleteRequest {
            library,
            id: self.id.clone()?,
            sheet: self.sheet,
        })
    }

    pub fn can_add_rule(&self) -> bool {
        self.rules.rules.len() < MAX_SMART_RULES
    }

    pub fn add_rule(&mut self) -> bool {
        if !self.can_add_rule() {
            return false;
        }
        self.rules.rules.push(SmartRule::new(SmartField::Status));
        true
    }

    pub fn remove_rule(&mut self, index: usize) -> bool {
        if index < self.rules.rules.len() {
            self.rules.rules.remove(index);
            true
        } else {
            false
        }
    }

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

    pub fn set_field(&mut self, index: usize, field: SmartField) {
        if let Some(rule) = self.rules.rules.get_mut(index)
            && rule.field != field
        {
            *rule = SmartRule::new(field);
        }
    }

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

    /// The question gets a number also if no rule counts: an answer on the way must no longer show.
    pub fn ask(&mut self) -> Option<(Question, SmartRules)> {
        let question = Question {
            sheet: self.sheet,
            asked: self.asked.ask(),
        };
        let rules = self.rules.counted();
        if rules.is_none() {
            self.count = Count::Waiting;
        }
        rules.map(|rules| (question, rules))
    }

    pub fn is_current(&self, question: Question) -> bool {
        self.sheet == question.sheet && self.asked.is_latest(question.asked)
    }

    pub fn answer(&mut self, question: Question, answer: Option<SmartPreview>) {
        if self.is_current(question) {
            self.count = answer.map_or(Count::Failed, Count::Known);
            self.answered = question.asked;
        }
    }

    /// A screen reader must not hear a panel that waits: otherwise it says "Counting…" between two
    /// digits of a value.
    pub fn waits(&self) -> bool {
        self.rules.counted().is_some() && !self.asked.is_latest(self.answered)
    }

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

pub fn answers_sheet(open: Option<&SmartForm>, sheet: u64) -> bool {
    open.is_some_and(|form| form.sheet == sheet)
}

impl LibraryState {
    pub fn open_smart_sheet(&mut self, mut form: SmartForm) -> SmartForm {
        self.smart_sheets += 1;
        form.sheet = self.smart_sheets;
        form
    }

    pub fn apply_save_smart_shelf(&mut self, saved: &SmartShelf, made: bool) {
        if made {
            self.toggle_facet(FacetKind::SmartShelf, &saved.id);
            self.set_status_tab(None);
        }
    }

    pub fn apply_delete_smart_shelf(&mut self, removed: &str) {
        if self.facet_active(FacetKind::SmartShelf, removed) {
            self.toggle_facet(FacetKind::SmartShelf, removed);
        }
    }

    pub fn apply_rename_shelf(&mut self, shelf: &str, name: &str) {
        if shelf != name && self.facet_active(FacetKind::Shelf, shelf) {
            self.toggle_facet(FacetKind::Shelf, shelf);
            if !self.facet_active(FacetKind::Shelf, name) {
                self.toggle_facet(FacetKind::Shelf, name);
            }
        }
    }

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

pub fn unit(rule: &SmartRule) -> Option<String> {
    let plural = 2;
    (rule.value_kind() == Some(SmartValue::Days)).then(|| {
        text!(
            "smart-rule-days-unit",
            count = rule.number().unwrap_or(plural)
        )
    })
}

/// No smart shelves: a smart shelf cannot stand in the rules of another.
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
        // A rule can hold a quarter star too (`SmartRule::number`): `chosen_label` gives its words.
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
