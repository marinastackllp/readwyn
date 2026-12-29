use ryn_api::health::MatchStrength;

use super::tests::row;
use super::*;

fn book(id: u64) -> DuplicateBook {
    DuplicateBook {
        row: row(id, "Emma"),
        size: 1000,
    }
}

fn health(groups: Vec<Vec<DuplicateBook>>) -> HealthState {
    HealthState {
        health: Some(LibraryHealth {
            duplicate_count: groups.len() as u32,
            duplicates: groups
                .into_iter()
                .map(|books| DuplicateGroup {
                    strength: MatchStrength::SameEdition,
                    reason: "ISBN 9780141439587".into(),
                    books,
                })
                .collect(),
            ..LibraryHealth::default()
        }),
        ..HealthState::default()
    }
}

#[test]
fn a_duplicate_group_with_fewer_than_two_books_opens_no_merge_sheet() {
    let mut state = health(vec![Vec::new(), vec![book(1)], vec![book(2), book(3)]]);
    assert!(!state.open_duplicate_merge(0));
    assert!(!state.open_duplicate_merge(1));
    assert_eq!(state.sheet, None);
    assert!(state.open_duplicate_merge(2));
    let Some(HealthSheet::Merge(sheet)) = &state.sheet else {
        panic!("the group of 2 books opens the merge sheet");
    };
    assert_eq!(sheet.keep, BookId(2));
}
