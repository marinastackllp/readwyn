use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookId, Level, LibraryId, LinkState, ReadingPosition};
use ryn_client::{Client, NoAgent};
use ryn_server::ServerConfig;
use ryn_store::StepClock;
use ryn_test_rules::ports::port_to_use_again;

use crate::one_computer::Home;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1)
}

fn on(port: u16) -> ServerConfig {
    ServerConfig {
        enabled: true,
        port,
        ..ServerConfig::default()
    }
}

fn off() -> ServerConfig {
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
}

/// Dune: the reader of calibre gave it 10 h of reading time.
fn library_with_a_book(home: &Home, client: &Client) -> (LibraryId, BookId) {
    ryn_fixtures::calibre::write_standard_books(&home.paths.home.join("Calibre Library"), &[1]);
    (client.import_calibre(None).unwrap().library.id, BookId(1))
}

fn pair(client: &Client, owner: &Client, address: std::net::SocketAddr, level: Level) {
    let code = owner.new_pairing_code(level).unwrap();
    client.connect_to(&address.to_string()).unwrap();
    let connection = client.pair_with_code(&code.code).unwrap();
    assert_eq!(connection.state, LinkState::Connected);
}

fn time_read(client: &Client, library: &LibraryId, book: BookId) -> u64 {
    let detail = client.book(library, book).unwrap();
    detail.time_spent_seconds.unwrap_or(0)
}

#[test]
fn a_book_that_stays_open_through_the_switch_counts_each_minute_once() {
    let clock = clock();
    let home = Home::with_clock(&off(), &clock);
    let (client, _background) = home.app();
    let (library, book) = library_with_a_book(&home, &client);
    let before = time_read(&client, &library, book);

    let reader = client.open_reader(&library, book).unwrap();
    let mut offset = 0;
    let mut read_a_minute = |client: &Client| {
        clock.advance(60);
        offset += 1;
        let position = ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset,
        };
        client
            .set_reading_position(&library, book, &position)
            .unwrap();
    };
    read_a_minute(&client);
    read_a_minute(&client);
    client.set_server_enabled(true).unwrap();
    assert!(client.in_process().is_none(), "the background server runs");
    for _ in 0..3 {
        read_a_minute(&client);
    }
    client.set_server_enabled(false).unwrap();
    assert!(client.in_process().is_some(), "the app holds the libraries");
    assert_eq!(
        time_read(&client, &library, book) - before,
        5 * 60,
        "the time read in the app and then in the background server"
    );
    for _ in 0..4 {
        read_a_minute(&client);
    }
    clock.advance(30);
    client.close_reader(&library, book).unwrap();
    assert_eq!(
        time_read(&client, &library, book) - before,
        9 * 60 + 30,
        "the time read through both switches"
    );
}

#[test]
fn a_book_that_a_paired_mac_reads_counts_after_the_server_starts_again() {
    let clock = clock();
    let a = Home::with_clock(&on(port_to_use_again()), &clock);
    let server = a.server();
    let address = server.tcp_address().unwrap();
    let owner = a.client(server.clone(), Arc::new(NoAgent));
    let (library, book) = library_with_a_book(&a, &owner);
    let b = Home::with_clock(&on(0), &clock);
    let paired = b.client(b.server(), Arc::new(NoAgent));
    pair(&paired, &owner, address, Level::Reading);
    let before = time_read(&paired, &library, book);

    let reader = paired.open_reader(&library, book).unwrap();
    let page = |offset| {
        clock.advance(60);
        let position = ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset,
        };
        paired
            .set_reading_position(&library, book, &position)
            .unwrap();
    };
    page(1);
    page(2);
    server.release();
    on(address.port()).save(&a.paths.app_support).unwrap();
    let _again = a.server();
    page(3);
    page(4);
    paired.close_reader(&library, book).unwrap();
    assert_eq!(time_read(&paired, &library, book) - before, 4 * 60);
}

#[test]
fn a_book_without_a_page_turn_before_the_switch_counts_each_minute() {
    let clock = clock();
    let home = Home::with_clock(&off(), &clock);
    let (client, _background) = home.app();
    let (library, book) = library_with_a_book(&home, &client);
    let chapter = client.open_reader(&library, book).unwrap().chapters[0].clone();
    let page = |offset| {
        let position = ReadingPosition {
            chapter: chapter.clone(),
            offset,
        };
        client
            .set_reading_position(&library, book, &position)
            .unwrap();
    };
    page(1);
    client.close_reader(&library, book).unwrap();
    let mut before = time_read(&client, &library, book);

    for on in [true, false] {
        let reader = client.open_reader(&library, book).unwrap();
        assert!(reader.position.is_some(), "the book has a stored place");
        clock.advance(60);
        client.set_server_enabled(on).unwrap();
        for offset in 2..5 {
            clock.advance(60);
            page(offset);
        }
        clock.advance(60);
        client.close_reader(&library, book).unwrap();
        let after = time_read(&client, &library, book);
        assert_eq!(after - before, 5 * 60, "the switch: {on}");
        before = after;
    }
}

#[test]
fn a_paired_mac_reads_on_without_a_page_turn_and_a_private_reading_leaves_no_trace() {
    let clock = clock();
    let a = Home::with_clock(&on(port_to_use_again()), &clock);
    let mut server = a.server();
    let address = server.tcp_address().unwrap();
    let owner = a.client(server.clone(), Arc::new(NoAgent));
    let (library, book) = library_with_a_book(&a, &owner);
    let [(_b, paired), (_c, guest)] = [Level::Reading, Level::Guest].map(|level| {
        let home = Home::with_clock(&on(0), &clock);
        let client = home.client(home.server(), Arc::new(NoAgent));
        pair(&client, &owner, address, level);
        (home, client)
    });
    let before = time_read(&paired, &library, book);
    let handed = a.paths.sessions_to_continue_file();

    paired.open_reader_privately(&library, book).unwrap();
    guest.open_reader(&library, book).unwrap();
    server.release();
    assert!(!handed.exists(), "a private reading leaves no trace");
    on(address.port()).save(&a.paths.app_support).unwrap();
    server = a.server();

    let reader = paired.open_reader(&library, book).unwrap();
    clock.advance(60);
    server.release();
    assert!(handed.is_file());
    on(address.port()).save(&a.paths.app_support).unwrap();
    let _again = a.server();
    clock.advance(60);
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 1,
    };
    paired
        .set_reading_position(&library, book, &position)
        .unwrap();
    paired.close_reader(&library, book).unwrap();
    assert_eq!(time_read(&paired, &library, book) - before, 2 * 60);
}
