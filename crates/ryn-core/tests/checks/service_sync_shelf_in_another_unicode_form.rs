use crate::support::goodreads::sync_all;
use ryn_api::calls::*;
use ryn_api::{BookId, Timestamp};
use ryn_store::Clock;
use ryn_sync::RemoteBook;

use super::service_sync_race::{Connected, PIRANESI, START, connected_with, remote_piranesi};

const DUNE: BookId = BookId(1);
const DUNE_ID: &str = "234225";

const COMPOSED: &str = "caf\u{e9}";
const DECOMPOSED: &str = "cafe\u{301}";

fn on_the_service(env: &Connected) -> Vec<Vec<String>> {
    let remote = env.service.remote.lock().unwrap();
    remote.iter().map(|b| b.state.shelves.clone()).collect()
}

fn in_the_library(env: &Connected, book: BookId) -> Vec<String> {
    let mut shelves = env.core.book(&env.lib, book).unwrap().row.shelves;
    shelves.sort();
    shelves
}

fn sync(env: &Connected) {
    env.clock.advance(3600);
    sync_all(&env.core, &env.lib).unwrap();
}

fn synced_with_a_decomposed_shelf() -> Connected {
    let env = connected_with(&[DUNE, PIRANESI]);
    let mut piranesi = remote_piranesi(None, START - 86_400_000);
    piranesi.state.shelves = vec![DECOMPOSED.to_owned()];
    let mut dune = RemoteBook {
        remote_id: DUNE_ID.to_owned(),
        isbn13: None,
        ..piranesi.clone()
    };
    dune.state.shelves = Vec::new();
    *env.service.remote.lock().unwrap() = vec![piranesi, dune];
    sync(&env);
    assert!(in_the_library(&env, PIRANESI).contains(&COMPOSED.to_owned()));
    env
}

#[test]
fn a_book_stays_on_a_goodreads_shelf_whose_name_has_a_decomposed_letter() {
    let env = synced_with_a_decomposed_shelf();
    let before = on_the_service(&env);
    let preview = env
        .core
        .preview_service_sync(&env.lib, "goodreads")
        .unwrap();
    let change = preview.changes.iter().find(|c| c.book == PIRANESI);
    assert_eq!(change, None);
    sync(&env);
    assert_eq!(on_the_service(&env), before);
}

#[test]
fn a_book_that_leaves_the_shelf_here_leaves_it_on_goodreads() {
    let env = synced_with_a_decomposed_shelf();
    env.clock.advance(3600);
    env.core
        .set_shelf(&env.lib, PIRANESI, COMPOSED, false)
        .unwrap();
    sync(&env);
    let here = in_the_library(&env, PIRANESI);
    assert!(!here.contains(&COMPOSED.to_owned()));
    assert_eq!(on_the_service(&env)[0], here);
}

#[test]
fn a_book_that_joins_the_shelf_here_joins_the_same_shelf_on_goodreads_and_stays_on_it() {
    let env = synced_with_a_decomposed_shelf();
    env.clock.advance(3600);
    env.core.set_shelf(&env.lib, DUNE, COMPOSED, true).unwrap();
    sync(&env);
    let there = on_the_service(&env)[1].clone();
    assert!(there.contains(&DECOMPOSED.to_owned()), "{there:?}");
    assert!(!there.contains(&COMPOSED.to_owned()), "{there:?}");

    env.clock.advance(3600);
    {
        let mut remote = env.service.remote.lock().unwrap();
        remote[1].state.rating = Some(8);
        remote[1].updated_at = Some(Timestamp(env.clock.now().0));
    }
    sync(&env);
    let dune = env.core.book(&env.lib, DUNE).unwrap();
    assert_eq!(dune.row.rating, Some(8));
    assert!(in_the_library(&env, DUNE).contains(&COMPOSED.to_owned()));
    assert_eq!(on_the_service(&env)[1], there);
}
