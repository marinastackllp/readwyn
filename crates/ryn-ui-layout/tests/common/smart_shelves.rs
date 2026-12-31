use super::*;

pub fn short_reads() -> SmartShelf {
    SmartShelf {
        id: "a".into(),
        name: "Short unread books".into(),
        rules: SmartRules {
            matching: SmartMatch::All,
            rules: vec![SmartRule {
                field: SmartField::Status,
                condition: SmartCondition::Is,
                value: "to-read".into(),
            }],
        },
        count: 23,
    }
}
