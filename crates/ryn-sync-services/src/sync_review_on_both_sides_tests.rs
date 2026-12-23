//! A long review that is the same in the library and on the service, which gives only its
//! start: a sync does not cut the review of the library, and the base keeps the whole review
//! (`docs/library/sync-services.md`, "The base").

use super::sync_exchange_and_pull_tests::{FakeService, credentials, rated_on_both_sides};
use super::*;
use ryn_store::ServiceBase;

/// A review of 450 characters.
fn long() -> String {
    "A long review. ".repeat(30).trim().to_owned()
}

/// A book with the same long review and the same rating on both sides. The library changed
/// at 200, and the service at 300. The last sync kept the review `base`.
fn same_review_on_both_sides(base: Option<&str>) -> (Candidate, RemoteBook) {
    let (mut candidate, mut remote) = rated_on_both_sides(6, 6);
    candidate.local.review = Some(long());
    remote.state.review = Some(long()[..300].to_owned());
    remote.updated_at = Some(Timestamp(300));
    let mut state = candidate.local.shown();
    state.review = base.map(str::to_owned);
    candidate.base = Some(ServiceBase::new("", state));
    (candidate, remote)
}

/// Syncs the book with each change that starts with a tick.
fn sync(fake: &Arc<FakeService>, candidate: Candidate, remote: &RemoteBook) -> Outcome {
    let service: Arc<dyn SyncService> = fake.clone();
    let mut errors = Vec::new();
    let mut outcomes = exchange_all(
        &service,
        &credentials(),
        vec![candidate],
        std::slice::from_ref(remote),
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(outcomes.len(), 1);
    outcomes.remove(0)
}

#[test]
fn a_sync_with_an_older_base_keeps_the_whole_review_of_the_library() {
    for base in [None, Some("A short review.")] {
        let fake = Arc::new(FakeService::default());
        let (candidate, remote) = same_review_on_both_sides(base);
        let outcome = sync(&fake, candidate, &remote);
        let pulled = outcome.pull.map(|(state, _)| state.review);
        assert_eq!(pulled, None, "the sync took the start of the review");
        assert!(outcome.done.is_none());
    }
}

#[test]
fn the_base_keeps_the_whole_review_so_the_next_sync_has_no_change() {
    let whole = long();
    for base in [None, Some("A short review."), Some(whole.as_str())] {
        let fake = Arc::new(FakeService::default());
        let (candidate, remote) = same_review_on_both_sides(base);
        let first = sync(&fake, candidate, &remote);
        let kept = first.base.expect("a base");
        assert_eq!(kept.review.as_deref(), Some(whole.as_str()), "{base:?}");

        let (mut candidate, remote) = same_review_on_both_sides(base);
        candidate.base = Some(ServiceBase::new("", kept));
        let second = sync(&fake, candidate, &remote);
        assert!(second.done.is_none(), "{:?}", second.done);
        assert!(!second.pushed);
    }
}

#[test]
fn a_review_that_stays_out_of_the_push_shows_again() {
    // The library changed the review after its start, and the user ticks only the rating.
    let fake = Arc::new(FakeService::default());
    let service: Arc<dyn SyncService> = fake.clone();
    let (mut candidate, remote) = same_review_on_both_sides(Some(&long()));
    let changed = format!("{} And a new end.", long());
    candidate.local.review = Some(changed.clone());
    candidate.local.rating = Some(8);
    let remote = [remote];
    let plan = |candidate: Candidate| {
        plan_books(
            service.as_ref(),
            &credentials(),
            vec![candidate],
            &remote,
            &HashMap::new(),
            &mut Vec::new(),
        )
    };
    let planned = plan(candidate);
    let change = planned[0].change.clone().expect("a change");
    let chosen = change.only(&[ServiceField::Rating], &[]).unwrap();
    let mut report = ServiceSyncReport::default();
    let mut outcomes = exchange(&service, &credentials(), planned, &[chosen], &mut report);
    let kept = outcomes.remove(0).base.expect("a base");

    let (mut candidate, _) = same_review_on_both_sides(None);
    candidate.local.review = Some(changed);
    candidate.local.rating = Some(8);
    candidate.base = Some(ServiceBase::new("", kept));
    let planned = plan(candidate);
    assert!(planned[0].plan.to_service.contains(&ServiceField::Review));
}
