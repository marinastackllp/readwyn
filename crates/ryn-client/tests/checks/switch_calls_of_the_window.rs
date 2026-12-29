use ryn_api::BookId;
use ryn_api::calls::*;
use ryn_server::ServerConfig;

use crate::one_computer::{Home, WAIT, hold};

#[test]
fn a_change_of_the_window_during_the_switch_does_not_make_a_second_writer_of_the_log() {
    let home = Home::new(&ServerConfig {
        port: 0,
        ..ServerConfig::default()
    });
    let (client, background) = home.app();
    let calibre = home.paths.home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_books(&calibre, &[1, 3, 9]);
    let library = client.import_calibre(None).unwrap().library.id;
    let [first, second, third] = [1, 3, 9].map(BookId);
    let review = |text: &str| Some(text.to_owned());

    let (started, go) = hold(&background.started);
    std::thread::scope(|scope| {
        let switching = scope.spawn(|| client.set_server_enabled(true));
        let server = started.recv_timeout(WAIT).unwrap();
        let of_the_server = review("Written in the background server.");
        let written = server.core().set_review(&library, first, of_the_server);
        written.unwrap();
        client
            .set_review(&library, second, review("Saved during the switch."))
            .unwrap();
        go.send(()).unwrap();
        switching.join().unwrap().unwrap();
    });
    client
        .set_review(&library, third, review("Saved after the switch."))
        .unwrap();

    // A second writer of the log gives its record a number that another record has, and the cache
    // skips one of them.
    let stored = |book| client.book(&library, book).unwrap().review;
    assert_eq!(
        [first, second, third].map(stored),
        [
            review("Written in the background server."),
            review("Saved during the switch."),
            review("Saved after the switch."),
        ]
    );
}
