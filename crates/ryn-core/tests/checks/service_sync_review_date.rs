use crate::support::goodreads::sync_all;
use ryn_api::Timestamp;
use ryn_api::calls::*;
use ryn_store::Clock;
use ryn_sync::RemoteBook;

use super::service_sync_race::{Connected, PIRANESI, START, connected, remote_piranesi};

const WRITTEN: i64 = START - 86_400_000;

fn sync(env: &Connected) {
    env.clock.advance(3600);
    sync_all(&env.core, &env.lib).unwrap();
}

fn synced_with_a_review() -> Connected {
    let env = connected();
    let piranesi = remote_piranesi(Some("The house is the world."), WRITTEN);
    *env.service.remote.lock().unwrap() = vec![piranesi];
    sync(&env);
    assert_eq!(review_date(&env), Timestamp(WRITTEN));
    env
}

fn change_on_the_service(env: &Connected, change: impl FnOnce(&mut RemoteBook)) -> Timestamp {
    env.clock.advance(3600);
    let now = env.clock.now();
    let mut remote = env.service.remote.lock().unwrap();
    change(&mut remote[0]);
    remote[0].updated_at = Some(now);
    now
}

fn review_date(env: &Connected) -> Timestamp {
    let book = env.core.book(&env.lib, PIRANESI).unwrap();
    book.service_reviews[0].updated
}

#[test]
fn the_book_says_if_its_review_is_the_same_on_goodreads() {
    let env = synced_with_a_review();
    let same = || {
        let book = env.core.book(&env.lib, PIRANESI).unwrap();
        book.service_reviews[0].unchanged_here
    };
    assert!(same());
    env.clock.advance(3600);
    let review = Some("The house is kind.".to_owned());
    env.core.set_review(&env.lib, PIRANESI, review).unwrap();
    assert!(!same());
    sync(&env);
    assert!(same());
    env.clock.advance(3600);
    env.core
        .set_review_spoilers(&env.lib, PIRANESI, true)
        .unwrap();
    assert!(!same());
    sync(&env);
    assert!(same());
    change_on_the_service(&env, |book| book.state.shelves.push("owned".to_owned()));
    assert!(same());
}

#[test]
fn a_new_shelf_on_goodreads_does_not_change_the_date_of_the_review() {
    let env = synced_with_a_review();
    change_on_the_service(&env, |book| book.state.shelves.push("owned".to_owned()));
    sync(&env);
    let shelves = env.core.book(&env.lib, PIRANESI).unwrap().row.shelves;
    assert!(shelves.contains(&"owned".to_owned()), "{shelves:?}");
    assert_eq!(review_date(&env), Timestamp(WRITTEN));
}

#[test]
fn a_rating_that_goes_to_goodreads_does_not_change_the_date_of_the_review() {
    let env = synced_with_a_review();
    env.clock.advance(3600);
    env.core.set_rating(&env.lib, PIRANESI, Some(12)).unwrap();
    sync(&env);
    sync(&env);
    let remote = env.service.remote.lock().unwrap()[0].clone();
    assert_eq!(remote.state.rating, Some(12));
    assert!(remote.updated_at > Some(Timestamp(WRITTEN)));
    assert_eq!(review_date(&env), Timestamp(WRITTEN));
}

#[test]
fn a_changed_review_on_goodreads_has_the_date_of_its_change() {
    let env = synced_with_a_review();
    let rewritten = change_on_the_service(&env, |book| {
        book.state.review = Some("The house is kind.".to_owned());
    });
    sync(&env);
    assert_eq!(review_date(&env), rewritten);
    let flagged = change_on_the_service(&env, |book| book.state.review_spoilers = true);
    sync(&env);
    assert_eq!(review_date(&env), flagged);
}

fn import(env: &Connected, review: &str) {
    env.clock.advance(3600);
    let export = format!(
        "Book Id,Title,Author,Exclusive Shelf,My Review\n\
         50202953,Piranesi,Susanna Clarke,next-up,{review}\n"
    );
    let preview = env.core.preview_goodreads_import(&env.lib, &export);
    let mut changes = preview.unwrap().changes;
    for change in &mut changes {
        change.unpicked.clear();
    }
    env.core
        .import_goodreads(&env.lib, &export, &changes)
        .unwrap();
    let book = env.core.book(&env.lib, PIRANESI).unwrap();
    assert_eq!(book.review.as_deref(), Some(review));
}

#[test]
fn a_changed_review_that_an_export_brings_has_the_date_of_its_change() {
    let env = synced_with_a_review();
    let review = "The house is kind.";
    let rewritten = change_on_the_service(&env, |book| {
        book.state.review = Some(review.to_owned());
    });
    import(&env, review);
    sync(&env);
    assert_eq!(review_date(&env), rewritten);
}

#[test]
fn the_rest_of_a_long_review_that_an_export_brings_does_not_change_its_date() {
    let env = connected();
    let whole = "The house is the world. ".repeat(30).trim().to_owned();
    let mut piranesi = remote_piranesi(Some(&whole[..300]), WRITTEN);
    piranesi.review_cut = true;
    *env.service.remote.lock().unwrap() = vec![piranesi];
    sync(&env);
    import(&env, &whole);
    change_on_the_service(&env, |book| book.state.shelves.push("owned".to_owned()));
    sync(&env);
    let book = env.core.book(&env.lib, PIRANESI).unwrap();
    assert_eq!(book.review.as_deref(), Some(whole.as_str()));
    assert_eq!(review_date(&env), Timestamp(WRITTEN));
}
