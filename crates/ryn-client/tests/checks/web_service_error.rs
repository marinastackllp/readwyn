use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{ErrorKind, Level, LinkState};
use ryn_http::{FakeHttp, Method, Response};

use crate::two_computers::{Computer, small_book};

fn computer_whose_services_are_down(address: &str) -> Computer {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, address, Response::new(500, "down"));
    Computer::with_services(move |services| {
        services.metadata_sources = ryn_core::default_metadata_sources(http.clone(), None);
        let key = ryn_sync::DeveloperKey {
            key: "k".into(),
            secret: "s".into(),
        };
        services.sync_services = ryn_core::default_sync_services(http.clone(), key);
        services.http = http.clone();
    })
}

#[test]
fn a_web_error_on_the_other_mac_is_not_a_lost_connection() {
    let a = computer_whose_services_are_down("https://");
    let b = Computer::new();
    let (library, book) = a.library_with(&small_book("A book"));
    b.pair_with(&a, Level::Admin);

    let error = b.client.fetch_metadata(&library, book).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Other, "{error:?}");
    // The state of the last call, without a new look at the other computer.
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
}

#[test]
fn a_goodreads_error_does_not_blame_another_mac() {
    let mac = computer_whose_services_are_down("https://www.goodreads.com");
    let library = mac.client.create_library("Books").unwrap().id;
    let account = r#"{"token":"t","secret":"s"}"#;
    let secrets = mac.server.core().secrets();
    secrets.set("goodreads.credentials", account).unwrap();

    let error = mac.client.preview_service_sync(&library, "goodreads");
    let message = error.unwrap_err().message;
    assert!(message.contains("Goodreads"), "{message}");
    assert!(!message.contains("cannot be reached"), "{message}");
}
