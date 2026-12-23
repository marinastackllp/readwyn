use ryn_api::ReadingStatus;

use super::*;

fn ts(seconds: i64) -> Option<Timestamp> {
    Some(Timestamp::from_seconds(seconds))
}

fn remote(state: BookState, updated_at: Option<Timestamp>) -> RemoteBook {
    RemoteBook {
        remote_id: "50".to_owned(),
        work_id: None,
        review_id: Some("1001".to_owned()),
        isbn13: None,
        title: "A book".to_owned(),
        authors: vec!["An author".to_owned()],
        state,
        review_cut: false,
        updated_at,
    }
}

fn reading(percent: Option<f32>) -> BookState {
    BookState {
        status: Some(ReadingStatus::CurrentlyReading),
        shelves: vec!["owned".to_owned()],
        rating: None,
        review: None,
        review_spoilers: false,
        percent_read: percent,
        started_at: ts(1_000),
        read_at: None,
    }
}

fn shelf(name: &str) -> ServiceField {
    ServiceField::Shelf(name.to_owned())
}

fn to(fields: &[ServiceField]) -> SyncPlan {
    SyncPlan {
        to_service: fields.to_vec(),
        from_service: Vec::new(),
    }
}

fn from(fields: &[ServiceField]) -> SyncPlan {
    SyncPlan {
        to_service: Vec::new(),
        from_service: fields.to_vec(),
    }
}

#[test]
fn no_remote_and_empty_local_does_nothing() {
    let local = BookState {
        percent_read: Some(10.0),
        ..BookState::default()
    };
    assert_eq!(plan(&local, ts(5), None, None, None), SyncPlan::default());
    assert_eq!(plan(&local, ts(5), None, ts(1), None), SyncPlan::default());
}

#[test]
fn no_remote_pushes_status_shelf_rating_or_review() {
    let cases = [
        (
            BookState {
                status: Some(ReadingStatus::ToRead),
                ..BookState::default()
            },
            ServiceField::Status,
        ),
        (
            BookState {
                shelves: vec!["owned".to_owned()],
                ..BookState::default()
            },
            shelf("owned"),
        ),
        (
            BookState {
                rating: Some(8),
                ..BookState::default()
            },
            ServiceField::Rating,
        ),
        (
            BookState {
                review: Some("Good.".to_owned()),
                ..BookState::default()
            },
            ServiceField::Review,
        ),
    ];
    for (local, field) in cases {
        let expected = to(&[field]);
        assert_eq!(plan(&local, ts(5), None, None, None), expected, "{local:?}");
        assert_eq!(plan(&local, None, None, ts(9), None), expected, "{local:?}");
    }
}

#[test]
fn first_sync_fills_empty_local_fields_from_remote() {
    let local = BookState {
        status: None,
        shelves: vec!["owned".to_owned()],
        rating: Some(6),
        review: None,
        review_spoilers: false,
        percent_read: Some(40.0),
        started_at: None,
        read_at: None,
    };
    let remote_state = BookState {
        status: Some(ReadingStatus::Read),
        shelves: vec!["favorites".to_owned(), "owned".to_owned()],
        rating: Some(8),
        review: Some("அருமை".to_owned()),
        review_spoilers: false,
        percent_read: None,
        started_at: ts(100),
        read_at: ts(200),
    };
    let result = plan(
        &local,
        ts(5),
        Some(&remote(remote_state, ts(7))),
        None,
        None,
    );
    assert_eq!(
        result,
        SyncPlan {
            to_service: vec![ServiceField::Rating],
            from_service: vec![
                ServiceField::Status,
                shelf("favorites"),
                ServiceField::Review,
                ServiceField::DateRead,
            ],
        }
    );
}

#[test]
fn first_sync_pushes_local_only_data() {
    let local = BookState {
        status: Some(ReadingStatus::Read),
        shelves: vec!["owned".to_owned()],
        rating: Some(10),
        review: Some("Great.".to_owned()),
        review_spoilers: false,
        percent_read: None,
        started_at: ts(100),
        read_at: ts(200),
    };
    let remote_state = BookState {
        status: Some(ReadingStatus::Read),
        ..BookState::default()
    };
    let result = plan(
        &local,
        ts(5),
        Some(&remote(remote_state, ts(7))),
        None,
        None,
    );
    assert_eq!(
        result,
        to(&[
            shelf("owned"),
            ServiceField::Rating,
            ServiceField::Review,
            ServiceField::DateRead,
        ])
    );
}

#[test]
fn first_sync_with_equal_states_does_nothing() {
    let local = reading(None);
    let result = plan(
        &local,
        ts(5),
        Some(&remote(local.clone(), ts(7))),
        None,
        None,
    );
    assert_eq!(result, SyncPlan::default());
}

#[test]
fn first_sync_sends_each_shelf_to_the_side_without_it() {
    let local = BookState {
        shelves: vec!["owned".to_owned(), "tamil".to_owned()],
        ..reading(None)
    };
    let remote_state = BookState {
        shelves: vec!["favorites".to_owned(), "owned".to_owned()],
        ..reading(None)
    };
    let result = plan(
        &local,
        ts(5),
        Some(&remote(remote_state, ts(7))),
        None,
        None,
    );
    assert_eq!(
        result,
        SyncPlan {
            to_service: vec![shelf("tamil")],
            from_service: vec![shelf("favorites")],
        }
    );
}

#[test]
fn first_sync_takes_the_spoiler_flag_with_the_remote_review() {
    let local = reading(None);
    let remote_state = BookState {
        review: Some("The twist is…".to_owned()),
        review_spoilers: true,
        ..reading(None)
    };
    let result = plan(
        &local,
        ts(5),
        Some(&remote(remote_state, ts(7))),
        None,
        None,
    );
    assert_eq!(
        result,
        from(&[ServiceField::Review, ServiceField::Spoilers])
    );
}

#[test]
fn a_different_spoiler_flag_alone_pushes() {
    let local = BookState {
        review: Some("Good.".to_owned()),
        review_spoilers: true,
        ..reading(None)
    };
    let remote_state = BookState {
        review_spoilers: false,
        ..local.clone()
    };
    let result = plan(
        &local,
        ts(5),
        Some(&remote(remote_state, ts(7))),
        None,
        None,
    );
    assert_eq!(result, to(&[ServiceField::Spoilers]));
}

#[test]
fn without_a_base_only_local_change_pushes() {
    let local = reading(Some(30.0));
    let remote_state = BookState {
        status: Some(ReadingStatus::ToRead),
        ..BookState::default()
    };
    let result = plan(
        &local,
        ts(20),
        Some(&remote(remote_state, ts(5))),
        ts(10),
        None,
    );
    assert_eq!(result, to(&[ServiceField::Status, shelf("owned")]));
}

#[test]
fn without_a_base_only_remote_change_pulls() {
    let local = reading(Some(30.0));
    let remote_state = BookState {
        status: Some(ReadingStatus::Read),
        rating: Some(8),
        read_at: ts(300),
        ..BookState::default()
    };
    let result = plan(
        &local,
        ts(5),
        Some(&remote(remote_state, ts(20))),
        ts(10),
        None,
    );
    assert_eq!(
        result,
        from(&[
            ServiceField::Status,
            shelf("owned"),
            ServiceField::Rating,
            ServiceField::DateRead,
        ])
    );
}

#[test]
fn without_a_base_the_newer_side_wins() {
    let local = reading(Some(30.0));
    let remote_state = BookState {
        status: Some(ReadingStatus::Read),
        ..reading(None)
    };
    let remote_wins = |local_at, remote_at| {
        plan(
            &local,
            local_at,
            Some(&remote(remote_state.clone(), remote_at)),
            ts(10),
            None,
        )
    };
    assert_eq!(remote_wins(ts(30), ts(20)), to(&[ServiceField::Status]));
    assert_eq!(remote_wins(ts(20), ts(30)), from(&[ServiceField::Status]));
    assert_eq!(remote_wins(ts(20), ts(20)), to(&[ServiceField::Status]));
}

#[test]
fn without_a_base_neither_changed_does_nothing() {
    let local = reading(Some(30.0));
    let remote_state = BookState {
        status: Some(ReadingStatus::Read),
        ..BookState::default()
    };
    assert_eq!(
        plan(
            &local,
            ts(5),
            Some(&remote(remote_state.clone(), ts(6))),
            ts(10),
            None,
        ),
        SyncPlan::default()
    );
    assert_eq!(
        plan(
            &local,
            None,
            Some(&remote(remote_state, None)),
            ts(10),
            None
        ),
        SyncPlan::default()
    );
}

#[test]
fn progress_is_no_field() {
    let local = reading(Some(55.0));
    let first = plan(
        &local,
        ts(5),
        Some(&remote(reading(None), ts(7))),
        None,
        None,
    );
    assert_eq!(first, SyncPlan::default());
    let later = plan(
        &local,
        ts(20),
        Some(&remote(reading(None), ts(5))),
        ts(10),
        None,
    );
    assert_eq!(later, SyncPlan::default());
}

#[test]
fn read_at_on_the_same_date_is_not_a_difference() {
    let local = BookState {
        status: Some(ReadingStatus::Read),
        read_at: Timestamp::parse_rfc3339("2024-01-03T08:00:00Z"),
        ..BookState::default()
    };
    let remote_state = BookState {
        read_at: Timestamp::parse_rfc3339("2024-01-03T18:00:00Z"),
        ..local.clone()
    };
    let result = plan(
        &local,
        ts(5),
        Some(&remote(remote_state, ts(7))),
        None,
        None,
    );
    assert_eq!(result, SyncPlan::default());
}

#[test]
fn with_a_base_each_field_goes_from_the_side_that_changed() {
    let base = reading(None).shown();
    // The library added "owned2" and a rating; the service removed "owned" and set a review.
    let local = BookState {
        shelves: vec!["owned".to_owned(), "owned2".to_owned()],
        rating: Some(8),
        ..reading(Some(40.0))
    };
    let remote_state = BookState {
        shelves: Vec::new(),
        review: Some("Slow start.".to_owned()),
        ..reading(None)
    };
    let result = plan(
        &local,
        ts(1),
        Some(&remote(remote_state, ts(2))),
        None,
        Some(&base),
    );
    assert_eq!(
        result,
        SyncPlan {
            to_service: vec![shelf("owned2"), ServiceField::Rating],
            from_service: vec![shelf("owned"), ServiceField::Review],
        }
    );
}

#[test]
fn with_a_base_a_shelf_that_left_the_library_leaves_the_service() {
    let base = reading(None).shown();
    let local = BookState {
        shelves: Vec::new(),
        ..reading(None)
    };
    let result = plan(
        &local,
        ts(1),
        Some(&remote(reading(None), ts(2))),
        ts(10),
        Some(&base),
    );
    assert_eq!(result, to(&[shelf("owned")]));
}

#[test]
fn with_a_base_a_field_that_changed_on_both_sides_goes_from_the_newer_side() {
    let base = reading(None).shown();
    let local = BookState {
        rating: Some(6),
        ..reading(None)
    };
    let remote_state = BookState {
        rating: Some(10),
        ..reading(None)
    };
    let both = |local_at, remote_at| {
        plan(
            &local,
            local_at,
            Some(&remote(remote_state.clone(), remote_at)),
            ts(1),
            Some(&base),
        )
    };
    assert_eq!(both(ts(30), ts(20)), to(&[ServiceField::Rating]));
    assert_eq!(both(ts(20), ts(30)), from(&[ServiceField::Rating]));
    assert_eq!(both(ts(20), ts(20)), to(&[ServiceField::Rating]));
}

#[test]
fn with_a_base_an_unchanged_book_does_nothing_whatever_the_times() {
    let base = reading(None).shown();
    let result = plan(
        &reading(Some(70.0)),
        ts(50),
        Some(&remote(reading(None), ts(60))),
        ts(1),
        Some(&base),
    );
    assert_eq!(result, SyncPlan::default());
}

#[test]
fn status_and_date_read_tick_together() {
    let plan = SyncPlan {
        to_service: vec![ServiceField::Status, shelf("owned"), ServiceField::DateRead],
        from_service: vec![ServiceField::Status, ServiceField::DateRead],
    };
    assert_eq!(
        links(&plan, true),
        [
            ServiceLink {
                direction: ServiceDirection::ToService,
                fields: vec![ServiceField::Status, ServiceField::DateRead],
            },
            ServiceLink {
                direction: ServiceDirection::FromService,
                fields: vec![ServiceField::Status, ServiceField::DateRead],
            },
        ]
    );
}

#[test]
fn a_review_and_its_spoiler_flag_tick_together() {
    let plan = to(&[
        ServiceField::Rating,
        ServiceField::Review,
        ServiceField::Spoilers,
    ]);
    assert_eq!(
        links(&plan, true),
        [ServiceLink {
            direction: ServiceDirection::ToService,
            fields: vec![ServiceField::Review, ServiceField::Spoilers],
        }]
    );
}

#[test]
fn a_book_not_on_the_service_sends_its_review_data_with_the_status() {
    let plan = to(&[
        ServiceField::Status,
        shelf("owned"),
        ServiceField::Rating,
        ServiceField::Review,
    ]);
    assert_eq!(
        links(&plan, false),
        [ServiceLink {
            direction: ServiceDirection::ToService,
            fields: vec![
                ServiceField::Status,
                ServiceField::Rating,
                ServiceField::Review
            ],
        }]
    );
    // On the service, each of them ticks alone.
    assert!(links(&plan, true).is_empty());
}

#[test]
fn a_change_without_a_partner_has_no_link() {
    let plan = to(&[shelf("owned"), ServiceField::DateRead]);
    assert!(links(&plan, false).is_empty());
}

#[test]
fn with_takes_the_status_with_its_start() {
    let local = reading(Some(10.0));
    let remote_state = BookState {
        status: Some(ReadingStatus::Read),
        started_at: ts(5),
        rating: Some(4),
        ..BookState::default()
    };
    let pulled = local.with(&[ServiceField::Status], &remote_state);
    assert_eq!(pulled.status, Some(ReadingStatus::Read));
    assert_eq!(pulled.started_at, ts(5));
    assert_eq!(pulled.rating, None);
    assert_eq!(pulled.shelves, ["owned"]);
    assert_eq!(pulled.percent_read, Some(10.0));
}

#[test]
fn a_status_that_the_library_does_not_have_never_goes() {
    let base = reading(None).shown();
    let local = BookState {
        status: None,
        ..reading(None)
    };
    let result = plan(
        &local,
        ts(20),
        Some(&remote(reading(None), ts(5))),
        ts(10),
        Some(&base),
    );
    assert_eq!(result, SyncPlan::default());
}

/// Goodreads keeps quarter stars: a rating goes as it is and comes back as it is, so the
/// same quarter on the service is no change. A base of a sync before the quarter stars holds
/// the whole star that the sync sent for a half star: the half star goes again.
#[test]
fn a_quarter_star_is_the_same_on_the_service_and_an_old_rounded_base_sends_the_half_star_again() {
    let local = BookState {
        rating: Some(15),
        ..reading(None)
    };
    let on_service = |rating| {
        remote(
            BookState {
                rating: Some(rating),
                ..reading(None)
            },
            ts(50),
        )
    };
    assert_eq!(
        plan(&local, ts(100), Some(&on_service(15)), None, None),
        SyncPlan::default()
    );
    let base = ServiceBookState {
        rating: Some(15),
        ..reading(None).shown()
    };
    assert_eq!(
        plan(&local, ts(100), Some(&on_service(15)), ts(60), Some(&base)),
        SyncPlan::default()
    );
    // A rating that changed on the service since comes into the library.
    assert_eq!(
        plan(&local, ts(10), Some(&on_service(13)), ts(60), Some(&base)),
        from(&[ServiceField::Rating])
    );
    // The rating of the library differs from the base, and the service has the rating of
    // the base: the rating of the library goes.
    let half = BookState {
        rating: Some(14),
        ..reading(None)
    };
    let rounded = ServiceBookState {
        rating: Some(16),
        ..reading(None).shown()
    };
    assert_eq!(
        plan(
            &half,
            ts(100),
            Some(&on_service(16)),
            ts(60),
            Some(&rounded)
        ),
        to(&[ServiceField::Rating])
    );
}

#[test]
fn a_review_that_goodreads_gives_with_one_line_break_for_a_blank_line_is_no_change() {
    // Goodreads gives "<br /><br />" back, and the parse keeps one line break.
    let local = BookState {
        review: Some("4.5/5\n\nLoved the lore.".to_owned()),
        ..reading(None)
    };
    let on_goodreads = BookState {
        review: Some("4.5/5\nLoved the lore.".to_owned()),
        ..reading(None)
    };
    for (last_synced, base) in [
        (None, None),
        (ts(1_500), None),
        (ts(1_500), Some(local.shown())),
    ] {
        let plan = plan(
            &local,
            ts(2_000),
            Some(&remote(on_goodreads.clone(), ts(3_000))),
            last_synced,
            base.as_ref(),
        );
        assert!(plan.is_empty(), "{plan:?}");
    }
}

fn reviewed(text: &str) -> BookState {
    BookState {
        review: Some(text.to_owned()),
        ..reading(None)
    }
}

const LONG: &str = "What a journey! If following the life across 3 generations of a family sounds \
                    like your cup of tea, you should try this out.";
const CUT: &str = "What a journey! If following the life across 3 generations of a fam";

/// The book with the review [`CUT`], which Goodreads cut.
fn cut() -> RemoteBook {
    RemoteBook {
        review_cut: true,
        ..remote(reviewed(CUT), ts(3_000))
    }
}

#[test]
fn the_start_of_a_long_review_on_goodreads_is_no_change() {
    for (last_synced, base) in [
        (None, None),
        (ts(1_500), None),
        (ts(1_500), Some(reviewed(LONG).shown())),
    ] {
        let plan = plan(
            &reviewed(LONG),
            ts(2_000),
            Some(&cut()),
            last_synced,
            base.as_ref(),
        );
        assert!(plan.is_empty(), "{plan:?}");
    }
}

#[test]
fn a_sentence_deleted_at_the_end_of_a_short_review_on_goodreads_leaves_the_library() {
    let both = "Loved it. The end was weak.";
    let plan = plan(
        &reviewed(both),
        ts(2_000),
        Some(&remote(reviewed("Loved it."), ts(3_000))),
        ts(2_500),
        Some(&reviewed(both).shown()),
    );
    assert_eq!(plan, from(&[ServiceField::Review]));
}

#[test]
fn a_change_of_the_library_after_the_start_that_goodreads_gives_goes_to_goodreads() {
    let changed = LONG.replace("cup of tea", "kind of book");
    let plan = plan(
        &reviewed(&changed),
        ts(4_000),
        Some(&cut()),
        ts(3_500),
        Some(&reviewed(LONG).shown()),
    );
    assert_eq!(plan, to(&[ServiceField::Review]));
}

#[test]
fn a_review_on_goodreads_that_is_longer_comes_into_the_library() {
    let short = "What a journey!";
    let plan = plan(
        &reviewed(short),
        ts(2_000),
        Some(&cut()),
        ts(2_500),
        Some(&reviewed(short).shown()),
    );
    assert_eq!(plan.from_service, [ServiceField::Review]);
    assert!(plan.to_service.is_empty());
}

#[test]
fn a_line_break_removed_in_the_library_goes_to_goodreads() {
    let plan = plan(
        &reviewed("Loved the lore."),
        ts(4_000),
        Some(&remote(reviewed("Loved the\nlore."), ts(3_000))),
        ts(3_500),
        Some(&reviewed("Loved the\nlore.").shown()),
    );
    assert_eq!(plan, to(&[ServiceField::Review]));
}

#[test]
fn a_double_space_fixed_in_the_library_is_no_change() {
    // Goodreads makes each run of plain spaces one space: it cannot keep the double space.
    let plan = plan(
        &reviewed("Loved the lore."),
        ts(4_000),
        Some(&remote(reviewed("Loved  the lore."), ts(3_000))),
        ts(3_500),
        Some(&reviewed("Loved  the lore.").shown()),
    );
    assert_eq!(plan, SyncPlan::default());
}
