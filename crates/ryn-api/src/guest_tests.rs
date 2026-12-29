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
    assert_eq!(
        sorts(NONE),
        [SortKey::DateAdded, SortKey::Title, SortKey::Author]
    );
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

fn all_values(n: u32) -> BookDetail {
    serde_json::from_value(serde_json::json!({
        "row": {
            "id": 1, "title": "Emma", "authors": ["Jane Austen"], "series": null,
            "status": if n == 1 { "currently_reading" } else { "read" },
            "shelves": [], "rating": n, "percent_read": n, "last_read": n, "date_added": 0,
            "languages": [], "formats": [], "cover_path": null,
            "highlights": n, "notes": n, "reviewed": n == 1,
        },
        "identifiers": {}, "genres": [], "tags": [], "files": [], "extra": {},
        "review": format!("Review {n}"), "review_spoilers": n == 1,
        "service_reviews": [{ "service": "s", "name": format!("Name {n}"), "updated": n }],
        "service_progress": [{
            "service": "s", "currently_reading": n == 1, "last_sent": null,
        }],
        "reads": [{ "number": n, "started": n, "finished": null, "outcome": "finished" }],
        "annotations": [{
            "id": format!("a{n}"), "source": "mac", "kind": "highlight", "color": "yellow",
            "text": "Fear.", "chapter_progress": 0.0,
        }],
        "bookmarks": [{
            "id": format!("b{n}"), "position": { "chapter": "one", "offset": n },
            "title": null, "text": "Fear.", "created": 0,
        }],
        "time_spent_seconds": n, "rest_of_book_estimate_seconds": n, "time_left_seconds": n,
        "comic": { "pages": 9, "page": n, "direction": "left-to-right" },
    }))
    .unwrap()
}

#[test]
fn a_copy_keeps_each_value_that_a_guest_does_not_get_and_takes_each_other_one() {
    for bits in 0..8 {
        let sees = GuestSees {
            status: bits & 1 != 0,
            progress: bits & 2 != 0,
            rating: bits & 4 != 0,
        };
        let (known, new) = (all_values(2), all_values(1));
        let answer = sees.detail(new.clone());
        assert_eq!(answer.guest_sees, Some(sees));
        let copy = sees.with_known(answer.clone(), &known);

        let mut wanted = known.clone();
        wanted.guest_sees = Some(sees);
        if sees.status {
            wanted.row.status = new.row.status;
        }
        if sees.progress {
            wanted.row.percent_read = new.row.percent_read;
            wanted.row.last_read = new.row.last_read;
            wanted.bookmarks = new.bookmarks.clone();
            wanted.comic = new.comic;
        }
        if sees.rating {
            wanted.row.rating = new.row.rating;
        }
        assert_eq!(copy, wanted, "{sees:?}");
        assert_eq!(sees.detail(copy), answer, "{sees:?}");
    }
}
