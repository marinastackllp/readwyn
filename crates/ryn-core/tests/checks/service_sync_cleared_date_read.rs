use crate::support::goodreads::sync_all;
use ryn_api::calls::*;
use ryn_api::{ReadingStatus, ServiceDirection, ServiceField, Timestamp};
use ryn_core::Core;
use ryn_store::Clock;

use super::service_sync_race::{Connected, PIRANESI, connected};

const DAY_SECONDS: i64 = 86_400;

fn set_status(env: &Connected, status: ReadingStatus) {
    env.clock.advance(30 * DAY_SECONDS);
    env.core
        .set_status(&env.lib, PIRANESI, Some(status))
        .unwrap();
}

fn sync(env: &Connected) {
    sync_all(&env.core, &env.lib).unwrap();
}

fn clear_the_date_read_on_the_service(env: &Connected) {
    env.clock.advance(30 * DAY_SECONDS);
    let mut remote = env.service.remote.lock().unwrap();
    assert!(remote[0].state.read_at.is_some(), "the service has a date");
    remote[0].state.status = Some(ReadingStatus::Read);
    remote[0].state.read_at = None;
    remote[0].updated_at = Some(env.clock.now());
}

fn finishes(env: &Connected) -> Vec<Option<Timestamp>> {
    let reads = env.core.book(&env.lib, PIRANESI).unwrap().reads;
    reads.iter().map(|r| r.finished).collect()
}

fn the_date_read_stays_away(env: &Connected) {
    env.clock.advance(DAY_SECONDS);
    env.core.set_rating(&env.lib, PIRANESI, Some(12)).unwrap();
    let preview = env
        .core
        .preview_service_sync(&env.lib, "goodreads")
        .unwrap();
    let change = preview.changes.iter().find(|c| c.book == PIRANESI);
    let change = change.expect("the rating goes");
    for direction in [ServiceDirection::ToService, ServiceDirection::FromService] {
        assert!(
            !change.fields(direction).contains(&ServiceField::DateRead),
            "{change:?}"
        );
    }
    sync(env);
    let remote = env.service.remote.lock().unwrap();
    assert_eq!(remote[0].state.rating, Some(12));
    assert_eq!(remote[0].state.read_at, None);
}

#[test]
fn a_date_read_that_the_user_clears_on_goodreads_goes_from_the_library() {
    let env = connected();
    set_status(&env, ReadingStatus::Read);
    sync(&env);
    clear_the_date_read_on_the_service(&env);
    sync(&env);
    assert_eq!(finishes(&env), [None]);
    the_date_read_stays_away(&env);
}

#[test]
fn a_cleared_date_read_of_a_reread_leaves_the_day_of_the_earlier_read() {
    let env = connected();
    set_status(&env, ReadingStatus::Read);
    let first = finishes(&env)[0];
    assert!(first.is_some());
    set_status(&env, ReadingStatus::CurrentlyReading);
    set_status(&env, ReadingStatus::Read);
    sync(&env);
    clear_the_date_read_on_the_service(&env);
    sync(&env);
    assert_eq!(finishes(&env), [first, None]);
    the_date_read_stays_away(&env);

    set_status(&env, ReadingStatus::CurrentlyReading);
    set_status(&env, ReadingStatus::Read);
    sync(&env);
    let remote = env.service.remote.lock().unwrap();
    assert!(remote[0].state.read_at > first, "a new finish goes");
}

#[test]
fn a_reread_that_ends_on_goodreads_without_a_date_sends_no_day_of_the_earlier_read() {
    let env = connected();
    set_status(&env, ReadingStatus::Read);
    let first = finishes(&env)[0];
    set_status(&env, ReadingStatus::CurrentlyReading);
    sync(&env);
    clear_the_date_read_on_the_service(&env);
    sync(&env);
    assert_eq!(finishes(&env), [first, None]);
    the_date_read_stays_away(&env);
}

#[test]
fn a_date_read_of_a_read_before_the_last_one_stays_when_goodreads_clears_it() {
    let env = connected();
    set_status(&env, ReadingStatus::Read);
    let first = finishes(&env)[0];
    sync(&env);
    set_status(&env, ReadingStatus::ToRead);
    sync(&env);
    env.clock.advance(DAY_SECONDS);
    {
        let mut remote = env.service.remote.lock().unwrap();
        remote[0].state.status = Some(ReadingStatus::Read);
        remote[0].updated_at = Some(env.clock.now());
    }
    sync(&env);
    assert_eq!(finishes(&env), [first, None]);
    clear_the_date_read_on_the_service(&env);
    the_date_read_stays_away(&env);
    assert_eq!(finishes(&env), [first, None]);
}

#[test]
fn a_new_date_read_on_goodreads_stays_when_the_book_changes_during_the_push() {
    let env = connected();
    set_status(&env, ReadingStatus::Read);
    let first = finishes(&env)[0];
    set_status(&env, ReadingStatus::CurrentlyReading);
    set_status(&env, ReadingStatus::Read);
    sync(&env);
    clear_the_date_read_on_the_service(&env);
    sync(&env);

    env.clock.advance(30 * DAY_SECONDS);
    let now = env.clock.now();
    let day = Some(Timestamp(now.0 - now.0.rem_euclid(DAY_SECONDS * 1000)));
    {
        let mut remote = env.service.remote.lock().unwrap();
        remote[0].state.read_at = day;
        remote[0].updated_at = Some(now);
    }
    env.clock.advance(60);
    env.core.set_rating(&env.lib, PIRANESI, Some(12)).unwrap();
    let library = env.lib.clone();
    *env.service.during_push.lock().unwrap() = Some(Box::new(move |core: &Core| {
        core.set_rating(&library, PIRANESI, Some(16)).unwrap();
    }));
    sync(&env);
    env.clock.advance(3600);
    sync(&env);
    let remote = env.service.remote.lock().unwrap();
    assert_eq!(remote[0].state.read_at, day);
    assert_eq!(finishes(&env), [first, day]);
}
