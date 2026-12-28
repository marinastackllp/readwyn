use super::sync_same_work_tests::{FakeService, credentials, edition_b_in_the_library};
use super::*;

fn rated(status: Option<ReadingStatus>, status_stays: bool) -> Candidate {
    Candidate {
        local: BookState {
            status,
            rating: Some(8),
            ..BookState::default()
        },
        status_stays,
        ..edition_b_in_the_library()
    }
}

fn planned(service: &FakeService, candidate: Candidate) -> Vec<Planned<'static>> {
    plan_books(
        service,
        &credentials(),
        vec![candidate],
        &[],
        &Known::default(),
        &mut Vec::new(),
    )
}

#[test]
fn the_review_and_the_sync_give_a_rated_book_without_a_status_the_status_read() {
    for candidate in [
        rated(None, false),
        rated(Some(ReadingStatus::DidNotFinish), true),
    ] {
        let before = candidate.local.status;
        let fake = Arc::new(FakeService::new(Some("200"), &[]));
        let planned = planned(&fake, candidate);
        let change = planned[0].change.clone().unwrap();
        let picked = change.picked().unwrap();
        let sent = picked.to_service.as_ref().unwrap();
        assert_eq!(sent.after.status, Some(ReadingStatus::Read), "{before:?}");
        assert_eq!(sent.after.rating, Some(8));
        assert_eq!(sent.after.read_at, None);

        let service: Arc<dyn SyncService> = fake.clone();
        let mut report = ServiceSyncReport::default();
        let outcomes = exchange(&service, &credentials(), planned, &[picked], &mut report);
        assert_eq!(
            *fake.pushed.lock().unwrap(),
            [("200".to_owned(), Some(ReadingStatus::Read))]
        );
        assert!(outcomes[0].complete, "{before:?}");
        assert!(outcomes[0].pull.is_none(), "{before:?}");
        assert_eq!(
            outcomes[0].base.as_ref().unwrap().status,
            Some(ReadingStatus::Read)
        );
    }
}

#[test]
fn a_book_with_only_an_earlier_read_gets_no_status_and_does_not_go_to_the_service() {
    let candidate = Candidate {
        remote_id: Some("200".to_owned()),
        local: BookState {
            read_at: Some(Timestamp(86_400_000)),
            ..BookState::default()
        },
        ..edition_b_in_the_library()
    };
    let planned = planned(&FakeService::new(None, &[]), candidate);
    assert_eq!(planned[0].change, None);
}

#[test]
fn a_book_that_left_the_service_keeps_a_status_that_the_account_cannot_have() {
    let there = rated(None, false).local;
    let candidate = Candidate {
        remote_id: Some("200".to_owned()),
        last_synced: Some(Timestamp(150)),
        base: Some(ServiceBase::new("", there.shown())),
        ..rated(Some(ReadingStatus::DidNotFinish), true)
    };
    let planned = planned(&FakeService::new(None, &[]), candidate);
    let change = planned[0].change.clone().unwrap();
    assert!(change.removed);
    let from = change.fields(ServiceDirection::FromService);
    assert_eq!(from, [ServiceField::Rating]);
}

#[test]
fn a_rated_book_that_left_the_service_shows_no_status_that_the_library_does_not_have() {
    let there = rated(None, false).local;
    let candidate = Candidate {
        remote_id: Some("200".to_owned()),
        last_synced: Some(Timestamp(150)),
        base: Some(ServiceBase::new("", there.shown())),
        ..rated(None, false)
    };
    let fake = FakeService::new(None, &[]);
    let planned = planned(&fake, candidate);
    let change = planned[0].change.clone().unwrap();
    assert!(change.removed);
    assert_eq!(
        change.fields(ServiceDirection::ToService),
        [ServiceField::Status, ServiceField::Rating]
    );
    let from = change.fields(ServiceDirection::FromService);
    assert_eq!(from, [ServiceField::Rating]);
    let ticked = change.only(&[], &from).unwrap();
    let (accepted, changed) = accepted(
        planned[0].change.as_ref(),
        Some(&ticked),
        ServiceDirection::FromService,
    );
    assert_eq!((accepted, changed), (from, Vec::new()));
}
