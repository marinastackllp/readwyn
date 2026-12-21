//! Smart shelves: a shelf that fills itself from rules (`docs/library/view.md`, "Smart
//! shelves"). A smart shelf is a name and rules. It holds no list of books: its books are
//! what the rules match when a query runs. So a book joins and leaves by itself, and a date
//! rule changes with the time. This module gives the rules as data, and what a rule means
//! without a library: the fields, their conditions, and whether a rule is complete.
//! `ryn-store` turns rules into SQL.
//!
//! A rule can come from the log or from another Mac, also from a newer app. The fields,
//! the conditions, and the match mode therefore keep any text: a value that this app does
//! not know stays as it is through a save, and the rule matches no book.

use std::fmt;

use serde::de::{self, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{BookRow, Format, Genre, ReadingStatus};

/// The most rules of a smart shelf. The rules of one shelf become one SQL expression, and
/// a real shelf has a few. A smart shelf of the log with more rules matches no book: the
/// log can come from another device.
pub const MAX_SMART_RULES: usize = 32;
/// The longest value of a rule, in bytes: as long as the longest shelf name.
pub const MAX_SMART_VALUE: usize = 4096;
/// The most smart shelves of a library. Each one costs a count in the Filter menu.
pub const MAX_SMART_SHELVES: usize = 500;
/// The covers that the sheet of a smart shelf shows.
pub const SMART_COVERS: usize = 6;
/// The largest number of pages of a rule of pages. A rule with a larger number is not
/// complete (`RuleState::NotComplete`), and it matches no book (`docs/library/view.md`,
/// "Smart shelves").
pub const MAX_RULE_PAGES: i64 = 1_000_000;
/// The largest number of days of a rule: 100 years.
pub const MAX_RULE_DAYS: i64 = 36_500;
/// The value of the rule "Status is No status".
pub const NO_STATUS: &str = "none";

/// Reads any JSON value as text: a value that a newer app stores in another form must
/// not make the whole record unreadable. A list or an object reads as empty text.
fn lenient_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    struct Lenient;

    impl<'de> Visitor<'de> for Lenient {
        type Value = String;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            // Not UI text: an error of serde for developers.
            f.write_str("any value")
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<String, E> {
            Ok(v.to_owned())
        }
        fn visit_bool<E: de::Error>(self, v: bool) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_f64<E: de::Error>(self, v: f64) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_unit<E: de::Error>(self) -> Result<String, E> {
            Ok(String::new())
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<String, A::Error> {
            while seq.next_element::<IgnoredAny>()?.is_some() {}
            Ok(String::new())
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<String, A::Error> {
            while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
            Ok(String::new())
        }
    }

    deserializer.deserialize_any(Lenient)
}

/// An enum of known names that keeps any other name as `Other`, in the log and on the
/// wire.
macro_rules! open_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident = $text:literal,)* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$vdoc])* $variant,)*
            /// A name of a newer app. It stays as it is, and the rule matches no book.
            Other(String),
        }

        impl $name {
            pub fn as_str(&self) -> &str {
                match self {
                    $($name::$variant => $text,)*
                    $name::Other(text) => text,
                }
            }

            fn of(text: String) -> $name {
                match text.as_str() {
                    $($text => $name::$variant,)*
                    _ => $name::Other(text),
                }
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<$name, D::Error> {
                lenient_text(deserializer).map($name::of)
            }
        }
    };
}

open_enum! {
    SmartField {
        Status = "status",
        Pages = "pages",
        Language = "language",
        Author = "author",
        Genre = "genre",
        Rating = "rating",
        LastRead = "last-read",
        DateAdded = "date-added",
        Tag = "tag",
        Shelf = "shelf",
        Series = "series",
        Format = "format",
    }
}

open_enum! {
    SmartCondition {
        Is = "is",
        IsNot = "is-not",
        Contains = "contains",
        IsUnder = "is-under",
        IsOver = "is-over",
        InLastDays = "in-last-days",
        NotInLastDays = "not-in-last-days",
        /// The field has no value: a book that the reader never read, or never rated.
        Never = "never",
    }
}

open_enum! {
    /// Whether a book must match every rule or one rule.
    #[derive(Default)]
    SmartMatch {
        #[default]
        All = "all",
        Any = "any",
    }
}

impl Default for SmartField {
    fn default() -> SmartField {
        SmartField::Other(String::new())
    }
}

impl Default for SmartCondition {
    fn default() -> SmartCondition {
        SmartCondition::Other(String::new())
    }
}

impl SmartField {
    /// The fields in the order of the menu of a rule.
    pub const ALL: [SmartField; 12] = [
        SmartField::Status,
        SmartField::Pages,
        SmartField::Language,
        SmartField::Author,
        SmartField::Genre,
        SmartField::Rating,
        SmartField::LastRead,
        SmartField::DateAdded,
        SmartField::Tag,
        SmartField::Shelf,
        SmartField::Series,
        SmartField::Format,
    ];

    pub fn label(&self) -> &str {
        match self {
            SmartField::Status => ryn_text::text!("smart-field-status"),
            SmartField::Pages => ryn_text::text!("smart-field-pages"),
            SmartField::Language => ryn_text::text!("smart-field-language"),
            SmartField::Author => ryn_text::text!("smart-field-author"),
            SmartField::Genre => ryn_text::text!("smart-field-genre"),
            SmartField::Rating => ryn_text::text!("smart-field-rating"),
            SmartField::LastRead => ryn_text::text!("smart-field-last-read"),
            SmartField::DateAdded => ryn_text::text!("smart-field-date-added"),
            SmartField::Tag => ryn_text::text!("smart-field-tag"),
            SmartField::Shelf => ryn_text::text!("smart-field-shelf"),
            SmartField::Series => ryn_text::text!("smart-field-series"),
            SmartField::Format => ryn_text::text!("smart-field-format"),
            SmartField::Other(name) => name,
        }
    }

    /// The conditions of the field, in the order of the menu of a rule. The first is the
    /// condition of a new rule.
    pub fn conditions(&self) -> &'static [SmartCondition] {
        use SmartCondition::*;
        match self {
            SmartField::Status
            | SmartField::Language
            | SmartField::Genre
            | SmartField::Shelf
            | SmartField::Format => &[Is, IsNot],
            SmartField::Pages => &[IsUnder, IsOver],
            SmartField::Author | SmartField::Tag | SmartField::Series => &[Is, IsNot, Contains],
            SmartField::Rating => &[Is, IsOver, IsUnder, Never],
            SmartField::LastRead => &[InLastDays, NotInLastDays, Never],
            SmartField::DateAdded => &[InLastDays, NotInLastDays],
            SmartField::Other(_) => &[],
        }
    }
}

impl SmartCondition {
    /// The words of the condition for `field`.
    pub fn label(&self, field: &SmartField) -> &str {
        match self {
            SmartCondition::Is => ryn_text::text!("smart-condition-is"),
            SmartCondition::IsNot => ryn_text::text!("smart-condition-is-not"),
            SmartCondition::Contains => ryn_text::text!("smart-condition-contains"),
            SmartCondition::IsUnder => ryn_text::text!("smart-condition-is-under"),
            SmartCondition::IsOver => ryn_text::text!("smart-condition-is-over"),
            SmartCondition::InLastDays => ryn_text::text!("smart-condition-in-last-days"),
            SmartCondition::NotInLastDays => ryn_text::text!("smart-condition-not-in-last-days"),
            SmartCondition::Never if *field == SmartField::Rating => {
                ryn_text::text!("smart-condition-not-rated")
            }
            SmartCondition::Never => ryn_text::text!("smart-condition-never"),
            SmartCondition::Other(name) => name,
        }
    }
}

impl SmartMatch {
    pub fn label(&self) -> &str {
        match self {
            SmartMatch::All => "all",
            SmartMatch::Any => "any",
            SmartMatch::Other(name) => name,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartValue {
    /// The rule has no value, for example "Last read never".
    Nothing,
    Choice,
    /// Words that the reader types.
    Words,
    /// A number of pages.
    Number,
    Days,
}

/// Whether a rule can count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleState {
    /// The rule says what it matches.
    Complete,
    /// The rule has no value yet, or a value that is out of range: an empty value, a value
    /// longer than [`MAX_SMART_VALUE`], or a number of pages or days outside its range. It
    /// does not count yet, and it matches no book.
    NotComplete,
    /// A newer app made the rule: a status, a rating, a genre, or a format that this app
    /// does not know, or a condition that does not belong to its field. It matches no book.
    Unknown,
}

/// One rule of a smart shelf. Its value is text in every case: a number of pages or days,
/// a rating in quarter stars in steps of a half star (`crate::rating`), a status ([`ReadingStatus::as_str`] or [`NO_STATUS`]), a genre
/// ([`Genre::id`]), a language code, a format extension, a shelf name, or words.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct SmartRule {
    #[serde(default)]
    pub field: SmartField,
    #[serde(default)]
    pub condition: SmartCondition,
    #[serde(default, deserialize_with = "lenient_text")]
    pub value: String,
}

impl SmartRule {
    /// A new rule of `field`: its first condition, without a value.
    pub fn new(field: SmartField) -> SmartRule {
        let condition = field.conditions().first().cloned().unwrap_or_default();
        SmartRule {
            field,
            condition,
            value: String::new(),
        }
    }

    /// What the value of the rule is, or `None` if the condition does not belong to the
    /// field.
    pub fn value_kind(&self) -> Option<SmartValue> {
        if !self.field.conditions().contains(&self.condition) {
            return None;
        }
        Some(match (&self.field, &self.condition) {
            (_, SmartCondition::Never) => SmartValue::Nothing,
            (_, SmartCondition::InLastDays | SmartCondition::NotInLastDays) => SmartValue::Days,
            (SmartField::Pages, _) => SmartValue::Number,
            (SmartField::Author | SmartField::Tag | SmartField::Series, _) => SmartValue::Words,
            _ => SmartValue::Choice,
        })
    }

    /// The whole number of the value of a rule of pages, days, or a rating, inside its
    /// range. A rating counts quarter stars, 1 to 20, as every rating of the library does
    /// (`crate::rating`). The menu offers the half stars, 2 to 20; a rule of the command line
    /// or of another app can hold a quarter, and the rule then shows it as "3¾ stars"
    /// ([`rating_words`]). Another value is a rule of a newer app ([`RuleState::Unknown`]).
    pub fn number(&self) -> Option<i64> {
        let number: i64 = self.value.trim().parse().ok()?;
        let range = match (&self.field, self.value_kind()?) {
            (SmartField::Rating, SmartValue::Choice) => 1..=i64::from(crate::rating::MAX),
            (_, SmartValue::Number) => 0..=MAX_RULE_PAGES,
            (_, SmartValue::Days) => 1..=MAX_RULE_DAYS,
            _ => return None,
        };
        range.contains(&number).then_some(number)
    }

    /// The status of a rule of the status: `None` is [`NO_STATUS`]. The outer `None` is a
    /// value that this app does not know.
    pub fn status(&self) -> Option<Option<ReadingStatus>> {
        if self.value == NO_STATUS {
            return Some(None);
        }
        ReadingStatus::ALL
            .into_iter()
            .find(|s| s.as_str() == self.value)
            .map(Some)
    }

    pub fn state(&self) -> RuleState {
        let Some(kind) = self.value_kind() else {
            return RuleState::Unknown;
        };
        let blank = self.value.trim().is_empty();
        if self.value.len() > MAX_SMART_VALUE {
            return RuleState::NotComplete;
        }
        let known = match kind {
            SmartValue::Nothing => return RuleState::Complete,
            _ if blank => return RuleState::NotComplete,
            SmartValue::Number | SmartValue::Days => {
                return match self.number() {
                    Some(_) => RuleState::Complete,
                    None => RuleState::NotComplete,
                };
            }
            SmartValue::Words => true,
            SmartValue::Choice => match self.field {
                SmartField::Status => self.status().is_some(),
                SmartField::Rating => self.number().is_some(),
                SmartField::Genre => Genre::ALL.iter().any(|g| g.id() == self.value),
                SmartField::Format => Format::ALL.iter().any(|f| f.extension() == self.value),
                _ => true,
            },
        };
        if known {
            RuleState::Complete
        } else {
            RuleState::Unknown
        }
    }

    /// True if a book that the reader finished fails this rule of the status.
    fn fails_when_read(&self) -> bool {
        if self.field != SmartField::Status || self.state() != RuleState::Complete {
            return false;
        }
        let read = self.status() == Some(Some(ReadingStatus::Read));
        match self.condition {
            SmartCondition::Is => !read,
            SmartCondition::IsNot => read,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct SmartRules {
    #[serde(default)]
    pub matching: SmartMatch,
    #[serde(default)]
    pub rules: Vec<SmartRule>,
}

impl SmartRules {
    /// The rules that count while the reader edits: a rule that is not complete does not
    /// count yet. `None`: no rule counts.
    pub fn counted(&self) -> Option<SmartRules> {
        let rules: Vec<SmartRule> = self
            .rules
            .iter()
            .filter(|r| r.state() != RuleState::NotComplete)
            .cloned()
            .collect();
        (!rules.is_empty()).then(|| SmartRules {
            matching: self.matching.clone(),
            rules,
        })
    }

    pub fn not_complete(&self) -> usize {
        self.rules
            .iter()
            .filter(|r| r.state() == RuleState::NotComplete)
            .count()
    }

    /// True if a shelf can keep these rules: it has a rule, and each rule is complete. A
    /// rule of a newer app can stay.
    pub fn can_save(&self) -> bool {
        !self.rules.is_empty() && self.rules.len() <= MAX_SMART_RULES && self.not_complete() == 0
    }

    /// True if a book of the shelf leaves it when the reader finishes it: "Finish one, and
    /// it leaves this shelf." The sheet shows that line only if it is true. With "all", one
    /// rule of the status that a finished book fails is enough. With "any", every rule must
    /// fail for a finished book. A rule of pages or language gives no line.
    pub fn finishing_leaves(&self) -> bool {
        match self.matching {
            SmartMatch::All => self.rules.iter().any(SmartRule::fails_when_read),
            SmartMatch::Any => {
                !self.rules.is_empty() && self.rules.iter().all(SmartRule::fails_when_read)
            }
            SmartMatch::Other(_) => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SmartShelf {
    /// The ID of the shelf: [`crate::Filter::smart_shelves`] chooses it by this ID. A
    /// rename keeps it.
    pub id: String,
    pub name: String,
    pub rules: SmartRules,
    /// The books that match the rules now.
    #[serde(default)]
    pub count: u32,
}

/// What rules match now, for the sheet of a smart shelf.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SmartPreview {
    pub count: u32,
    /// At most [`SMART_COVERS`] of them: the books with a cover first, the newest first.
    pub books: Vec<BookRow>,
}

/// The form of a shelf name that decides whether two names are the same: without the
/// spaces around it and without case.
pub fn name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// True if `name` is the name of a shelf of `shelves` or of a smart shelf of
/// `smart_shelves`, other than the smart shelf `own`, without regard to case and to the
/// spaces around it ([`name_key`]). A name belongs to one shelf: a smart shelf cannot take
/// the name of another smart shelf or of a shelf by hand. A shelf keeps its own name, also
/// in another case. The sheet says so under the field and keeps "Create shelf" off
/// (`LibrarySmartShelfNameTaken.dc.html`), and the core checks it again.
pub fn name_taken<'a>(
    name: &str,
    shelves: impl IntoIterator<Item = &'a str>,
    smart_shelves: &[SmartShelf],
    own: Option<&str>,
) -> bool {
    let key = name_key(name);
    shelves.into_iter().any(|shelf| name_key(shelf) == key)
        || smart_shelves
            .iter()
            .any(|s| Some(s.id.as_str()) != own && name_key(&s.name) == key)
}

/// The words of a rating of `quarters` (quarter stars), for the menu of a rule: "3 stars",
/// "3½ stars", "3¾ stars". A rating with a part of a star is a message of its own, whose
/// plural counts the whole stars: French writes "1½ étoile", Polish "4½ gwiazdki".
pub fn rating_words(quarters: i64) -> String {
    let per_star = i64::from(crate::rating::QUARTERS);
    let whole = quarters / per_star;
    let part = match quarters % per_star {
        0 => {
            return ryn_text::text!(
                "smart-rating-stars",
                stars = whole.to_string(),
                count = whole
            );
        }
        1 => "¼",
        2 => "½",
        _ => "¾",
    };
    let stars = if whole == 0 {
        part.to_owned()
    } else {
        format!("{whole}{part}")
    };
    ryn_text::text!("smart-rating-stars-half", stars = stars, whole = whole)
}

#[cfg(test)]
#[path = "smart_tests.rs"]
mod tests;
