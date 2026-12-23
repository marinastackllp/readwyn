//! A review that is the same in the library and on the service, with a base that has another
//! review or none: a push whose answer was lost, or a paste of the review on the service. The
//! service gives only the start of a long review, so its review never comes into the library.

use ryn_api::ReadingStatus;

use super::*;

const LONG: &str = "What a journey! If following the life across 3 generations of a family sounds \
                    like your cup of tea, you should try this out.";
const CUT: &str = "What a journey! If following the life across 3 generations of a fam";

fn ts(seconds: i64) -> Option<Timestamp> {
    Some(Timestamp::from_seconds(seconds))
}

fn reviewed(text: Option<&str>) -> BookState {
    BookState {
        status: Some(ReadingStatus::Read),
        review: text.map(str::to_owned),
        ..BookState::default()
    }
}

/// The plan of a book with the review `local`, changed at 2000, and the review `on_service`
/// on the service, changed there at `service_at`. The last sync kept the review `base`.
fn plan_of(local: &str, on_service: &str, service_at: i64, base: Option<&str>) -> SyncPlan {
    let remote = RemoteBook {
        remote_id: "50".to_owned(),
        work_id: None,
        review_id: Some("1001".to_owned()),
        isbn13: None,
        title: "A book".to_owned(),
        authors: vec!["An author".to_owned()],
        state: reviewed(Some(on_service)),
        review_cut: on_service == CUT,
        updated_at: ts(service_at),
    };
    plan(
        &reviewed(Some(local)),
        ts(2_000),
        Some(&remote),
        ts(1_500),
        Some(&reviewed(base).shown()),
    )
}

#[test]
fn the_start_of_the_review_never_comes_from_the_service_with_an_older_base() {
    for base in [None, Some("An older review.")] {
        assert_eq!(
            plan_of(LONG, CUT, 3_000, base),
            SyncPlan::default(),
            "{base:?}"
        );
    }
}

#[test]
fn a_whole_review_on_both_sides_is_no_change_with_an_older_base() {
    for base in [None, Some("An older review."), Some(LONG)] {
        for service_at in [1_000, 3_000] {
            assert_eq!(
                plan_of("What a journey!", "What a journey!", service_at, base),
                SyncPlan::default(),
                "{base:?} {service_at}"
            );
        }
    }
}

#[test]
fn a_later_change_of_the_library_goes_to_the_service_with_an_older_base() {
    // The service can have another text after the start that it gives.
    let plan = plan_of(LONG, CUT, 1_000, Some("An older review."));
    assert_eq!(plan.to_service, [ServiceField::Review]);
    assert!(plan.from_service.is_empty());
}
