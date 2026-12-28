use super::sync_exchange_and_pull_tests::{FakeService, credentials, rated_on_both_sides};
use super::*;
use ryn_store::ServiceBase;

fn long() -> String {
    "A long review. ".repeat(30).trim().to_owned()
}

fn same_review_on_both_sides(base: Option<&str>) -> (Candidate, RemoteBook) {
    let (mut candidate, mut remote) = rated_on_both_sides(6, 6);
    candidate.local.review = Some(long());
    remote.state.review = Some(long()[..300].to_owned());
    remote.review_cut = true;
    remote.updated_at = Some(Timestamp(300));
    let mut state = candidate.local.shown();
    state.review = base.map(str::to_owned);
    candidate.base = Some(ServiceBase::new("", state));
    (candidate, remote)
}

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

fn plan_one(candidate: Candidate, remote: &RemoteBook) -> Planned<'_> {
    plan_books(
        &FakeService::default(),
        &credentials(),
        vec![candidate],
        std::slice::from_ref(remote),
        &Known::default(),
        &mut Vec::new(),
    )
    .remove(0)
}

fn base_with_the_review_left_out(edited: &str) -> ServiceBase {
    let (mut candidate, remote) = same_review_on_both_sides(Some(&long()));
    candidate.local.review = Some(edited.to_owned());
    candidate.local.rating = Some(8);
    candidate.changed_at = Some(Timestamp(400));
    let planned = plan_one(candidate, &remote);
    assert!(planned.plan.to_service.contains(&ServiceField::Review));
    let change = planned.change.clone().expect("a change");
    let chosen = change.only(&[ServiceField::Rating], &[]).unwrap();
    let service: Arc<dyn SyncService> = Arc::new(FakeService::default());
    let mut report = ServiceSyncReport::default();
    let mut outcomes = exchange(
        &service,
        &credentials(),
        vec![planned],
        &[chosen],
        &mut report,
    );
    ServiceBase::new("", outcomes.remove(0).base.expect("a base"))
}

fn next_change(review: &str, base: ServiceBase) -> Option<ServiceChange> {
    let (mut candidate, mut remote) = same_review_on_both_sides(None);
    candidate.local.review = Some(review.to_owned());
    candidate.local.rating = Some(8);
    candidate.changed_at = Some(Timestamp(500));
    candidate.base = Some(base);
    remote.state.rating = Some(8);
    plan_one(candidate, &remote).change
}

fn edits() -> [String; 2] {
    [
        format!("{} And a new end.", long()),
        format!("New. {}", long()),
    ]
}

#[test]
fn a_review_that_stays_out_of_the_push_shows_again() {
    for edited in edits() {
        let change = next_change(&edited, base_with_the_review_left_out(&edited));
        let fields = change
            .expect("a change")
            .fields(ServiceDirection::ToService);
        assert_eq!(fields, [ServiceField::Review], "{edited}");
    }
}

#[test]
fn an_edit_that_stayed_out_and_is_taken_back_is_no_change() {
    for edited in edits() {
        let change = next_change(&long(), base_with_the_review_left_out(&edited));
        assert_eq!(change, None, "{edited}");
    }
}

#[test]
fn only_an_edit_of_the_start_of_a_long_review_cuts_the_review_of_the_service() {
    let change = |library: &str, before: &str| {
        let (mut candidate, remote) = same_review_on_both_sides(Some(before));
        candidate.local.review = Some(library.to_owned());
        candidate.local.rating = Some(8);
        candidate.changed_at = Some(Timestamp(400));
        plan_one(candidate, &remote).change.expect("a change")
    };
    let review = (ServiceDirection::ToService, ServiceField::Review);
    let whole = long();
    let start = &whole[..300];
    let edited = change(&start.replacen('A', "One", 1), start);
    assert!(edited.cuts_review);
    assert!(edited.unpicked.contains(&review));
    let with_the_whole = change(&format!("{whole} And a new end."), &whole);
    assert!(!with_the_whole.cuts_review);
    assert!(!with_the_whole.unpicked.contains(&review));
    let only_the_rating = change(start, start);
    assert!(!only_the_rating.cuts_review);
}
