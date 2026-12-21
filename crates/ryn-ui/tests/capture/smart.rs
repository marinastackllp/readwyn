//! The sample data of the smart shelf boards: `LibraryFilterSmartShelf`,
//! `LibraryFilterSmartShelfGuest`, `LibraryFilterNoShelves`, `LibrarySmartShelf*`, and the
//! sheet of a shelf by hand, `LibraryShelf*` (the screens `smart-shelf-hand*`).

use ryn_api::*;
use ryn_view::smart::SmartForm;

/// The covers of `LibrarySmartShelf.dc.html`, in their order.
const COVERS: [&str; 6] = [
    "Piranesi",
    "Klara and the Sun",
    "Frankenstein",
    "The Remains of the Day",
    "Persuasion",
    "Station Eleven",
];

pub fn is_filter_screen(screen: &str) -> bool {
    matches!(
        screen,
        "library-filter-smart" | "library-filter-smart-guest" | "library-filter-no-shelves"
    )
}

pub fn is_sheet_screen(screen: &str) -> bool {
    screen.starts_with("smart-shelf")
}

fn rule(field: SmartField, condition: SmartCondition, value: &str) -> SmartRule {
    SmartRule {
        field,
        condition,
        value: value.into(),
    }
}

fn status() -> SmartRule {
    rule(SmartField::Status, SmartCondition::Is, "to-read")
}

fn pages(value: &str) -> SmartRule {
    rule(SmartField::Pages, SmartCondition::IsUnder, value)
}

fn language() -> SmartRule {
    rule(SmartField::Language, SmartCondition::Is, "eng")
}

fn rules(rules: Vec<SmartRule>) -> SmartRules {
    SmartRules {
        matching: SmartMatch::All,
        rules,
    }
}

/// The shelf of `LibrarySmartShelfEdit.dc.html`.
fn short_unread() -> SmartShelf {
    SmartShelf {
        id: "short".into(),
        name: "Short unread books".into(),
        rules: rules(vec![status(), pages("300"), language()]),
        count: 23,
    }
}

pub fn shelves(screen: &str) -> Vec<SmartShelf> {
    // A new shelf of the sheet has the name of the sample.
    let new_shelf = is_sheet_screen(screen)
        && !matches!(
            screen,
            "smart-shelf-edit" | "smart-shelf-delete" | "smart-shelf-newer-rule"
        );
    if screen == "library-filter-no-shelves" || new_shelf {
        return Vec::new();
    }
    let long_weekend = SmartShelf {
        id: "long".into(),
        name: "Long weekend".into(),
        rules: rules(vec![rule(SmartField::Pages, SmartCondition::IsOver, "400")]),
        count: 3,
    };
    // The Filter boards show the seven books of the sample rows.
    let mut short = short_unread();
    if is_filter_screen(screen) {
        short.count = 7;
    }
    vec![long_weekend, short]
}

pub fn form(screen: &str) -> SmartForm {
    match screen {
        "smart-shelf" => SmartForm::with(
            "Short unread books",
            rules(vec![status(), pages("300"), language()]),
        ),
        "smart-shelf-empty" => SmartForm::default(),
        "smart-shelf-incomplete" => {
            SmartForm::with("Short unread books", rules(vec![status(), pages("")]))
        }
        "smart-shelf-no-match" => {
            SmartForm::with("Very short reads", rules(vec![status(), pages("20")]))
        }
        "smart-shelf-name-taken" => {
            SmartForm::with("Victorian", rules(vec![status(), pages("300"), language()]))
        }
        "smart-shelf-rules" => SmartForm::with(
            "Loved long ago",
            rules(vec![
                rule(SmartField::LastRead, SmartCondition::InLastDays, "30"),
                rule(SmartField::Rating, SmartCondition::IsOver, "14"),
                rule(SmartField::Author, SmartCondition::Contains, "Austen"),
                rule(SmartField::DateAdded, SmartCondition::NotInLastDays, "365"),
                rule(SmartField::LastRead, SmartCondition::Never, ""),
                rule(SmartField::Status, SmartCondition::Is, ""),
            ]),
        ),
        // The sheet of a shelf by hand: `LibraryShelfEdit.dc.html` with the name changed,
        // `LibraryShelfNameTaken.dc.html`, and `LibraryShelfDelete.dc.html`.
        "smart-shelf-hand" => hand_shelf("Victorian novels"),
        "smart-shelf-hand-name-taken" => hand_shelf("Book club 2026"),
        "smart-shelf-hand-delete" => SmartForm::of_hand_shelf("Victorian"),
        "smart-shelf-newer-rule" => {
            let mut shelf = short_unread();
            shelf.rules = rules(vec![
                status(),
                rule(SmartField::Other("mood".into()), SmartCondition::Is, "calm"),
            ]);
            SmartForm::of_shelf(&shelf)
        }
        _ => SmartForm::of_shelf(&short_unread()),
    }
}

/// The sheet of the shelf by hand "Victorian" with `name` typed in the Name field.
fn hand_shelf(name: &str) -> SmartForm {
    let mut form = SmartForm::of_hand_shelf("Victorian");
    form.name = name.into();
    form
}

pub fn preview(screen: &str, rows: Vec<BookRow>) -> SmartPreview {
    let count = match screen {
        "smart-shelf-incomplete" => 124,
        "smart-shelf-rules" => 8,
        "smart-shelf-no-match" | "smart-shelf-newer-rule" => 0,
        _ => 23,
    };
    let books = if count == 0 {
        Vec::new()
    } else {
        COVERS
            .iter()
            .filter_map(|title| rows.iter().find(|r| r.title == *title).cloned())
            .collect()
    };
    SmartPreview { count, books }
}

/// The counts of the status tabs of `LibraryFilterSmartShelf.dc.html`.
pub fn filter_tabs() -> Facets {
    Facets {
        total: 7,
        statuses: vec![(ReadingStatus::ToRead, 7)],
        ..Facets::default()
    }
}
