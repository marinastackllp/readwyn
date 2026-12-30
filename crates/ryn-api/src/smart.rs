//! A rule can come from the log or from another Mac, also from a newer app. So the fields, the
//! conditions, and the match mode keep any text: an unknown value stays as it is through a save,
//! and the rule matches no book.

use std::fmt;

use ryn_parse::clean::clean_text;
use serde::de::{self, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{BookRow, Format, Genre, ReadingStatus};

/// The rules of one shelf become one SQL expression. The log can come from another device: a smart
/// shelf with more rules matches no book.
pub const MAX_SMART_RULES: usize = 32;
/// The longest value of a rule, in bytes: as long as the longest shelf name.
pub const MAX_SMART_VALUE: usize = 4096;
/// The most smart shelves of a library. Each one costs a count in the Filter menu.
pub const MAX_SMART_SHELVES: usize = 500;
pub const SMART_COVERS: usize = 6;
/// A rule with a larger number of pages is not complete, and it matches no book.
pub const MAX_RULE_PAGES: i64 = 1_000_000;
/// The largest number of days of a rule: 100 years.
pub const MAX_RULE_DAYS: i64 = 36_500;
pub const NO_STATUS: &str = "none";

/// A value that a newer app stores in another form must not make the whole record unreadable.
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

macro_rules! open_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident = $text:literal,)* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$vdoc])* $variant,)*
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
        Never = "never",
    }
}

open_enum! {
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
            SmartMatch::All => ryn_text::text!("smart-match-all"),
            SmartMatch::Any => ryn_text::text!("smart-match-any"),
            SmartMatch::Other(name) => name,
        }
    }

    /// Only for the screen: see [`SmartRule::shown_value`].
    pub fn shown(&self) -> SmartMatch {
        match self {
            SmartMatch::Other(name) => SmartMatch::Other(clean_text(name)),
            known => known.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartValue {
    Nothing,
    Choice,
    Words,
    Number,
    Days,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleState {
    Complete,
    NotComplete,
    Unknown,
}

/// The value is text: a rating counts quarter stars, a status is [`ReadingStatus::as_str`] or
/// [`NO_STATUS`], a genre is [`Genre::id`], a format is its extension.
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
    pub fn new(field: SmartField) -> SmartRule {
        let condition = field.conditions().first().cloned().unwrap_or_default();
        SmartRule {
            field,
            condition,
            value: String::new(),
        }
    }

    /// Only for the screen. The rule keeps the value of its record: a clean value can match other
    /// books.
    pub fn shown_value(&self) -> String {
        clean_text(&self.value)
    }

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

    /// The outer `None` is a value that this app does not know. `Some(None)` is [`NO_STATUS`].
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

    pub fn can_save(&self) -> bool {
        !self.rules.is_empty() && self.rules.len() <= MAX_SMART_RULES && self.not_complete() == 0
    }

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
    pub id: String,
    pub name: String,
    pub rules: SmartRules,
    #[serde(default)]
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SmartPreview {
    pub count: u32,
    pub books: Vec<BookRow>,
}

pub fn name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// NFC: macOS gives some input in NFD, and the same name must be one shelf.
pub fn shelf_name(name: &str) -> Option<String> {
    use unicode_normalization::UnicodeNormalization;
    ryn_parse::clean::clean_value(name).map(|name| name.nfc().collect())
}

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

/// A rating with a part of a star is a message of its own, whose plural counts the whole stars:
/// French writes "1½ étoile", Polish "4½ gwiazdki".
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
