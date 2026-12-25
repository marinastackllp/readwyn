use crate::{SmartCondition, SmartMatch, SmartRule, SmartRules};

use super::*;

const NONE: GuestSees = GuestSees {
    status: false,
    progress: false,
    rating: false,
};

fn shelf(id: &str, fields: &[SmartField]) -> SmartShelf {
    SmartShelf {
        id: id.into(),
        rules: SmartRules {
            matching: SmartMatch::All,
            rules: fields
                .iter()
                .map(|field| SmartRule {
                    field: field.clone(),
                    condition: SmartCondition::Is,
                    value: String::new(),
                })
                .collect(),
        },
        ..SmartShelf::default()
    }
}

fn smart(ids: &[&str], shelf: Option<&str>) -> Filter {
    Filter {
        shelf: shelf.map(str::to_owned),
        smart_shelves: ids.iter().map(|id| (*id).to_owned()).collect(),
        ..Filter::default()
    }
}

#[test]
fn sec_an_order_that_tells_a_hidden_value_becomes_the_date_added() {
    assert_eq!(GuestSees::default(), NONE);
    let sorts = |sees: GuestSees| -> Vec<SortKey> {
        SortKey::ALL
            .into_iter()
            .filter(|k| sees.sorts(*k))
            .collect()
    };
    let hidden = |sees: GuestSees| -> Vec<SortKey> {
        SortKey::ALL
            .into_iter()
            .filter(|k| !sees.sorts(*k))
            .collect()
    };
    assert_eq!(hidden(GuestSees::ALL), []);
    assert_eq!(sorts(NONE).len(), 3);
    for key in hidden(NONE) {
        assert_eq!(NONE.sort_of(key), SortKey::DateAdded);
    }
    let status = GuestSees {
        status: true,
        ..NONE
    };
    assert_eq!(sorts(status), sorts(NONE));
    let no_status = GuestSees {
        status: false,
        ..GuestSees::ALL
    };
    assert_eq!(hidden(no_status), [SortKey::LastRead]);
}

#[test]
fn sec_a_filter_on_a_hidden_value_matches_no_book() {
    let shelves = [
        shelf("status", &[SmartField::Author, SmartField::Status]),
        shelf("author", &[SmartField::Author]),
    ];
    let ids = |filter: &Filter| NONE.filter(filter, &shelves).map(|f| f.smart_shelves);
    assert_eq!(ids(&smart(&["status"], None)), None);
    assert_eq!(ids(&smart(&["gone"], None)), None);
    assert_eq!(
        ids(&smart(&["status", "author"], None)).unwrap(),
        ["author"]
    );
    assert_eq!(ids(&smart(&["status"], Some("Travel"))).unwrap().len(), 0);
    let all = GuestSees::ALL.filter(&smart(&["status"], None), &shelves);
    assert_eq!(all.unwrap().smart_shelves, ["status"]);
    let marked = Filter {
        highlighted: true,
        ..Filter::default()
    };
    assert_eq!(GuestSees::ALL.filter(&marked, &[]), None);
}
