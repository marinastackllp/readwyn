use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;

use ryn_api::ApiResult;
use ryn_api::calls::*;
use ryn_client::Client;
use ryn_server::{Server, ServerConfig};

use crate::one_computer::{Home, NOT_YET, WAIT, hold};

fn home() -> Arc<Home> {
    Home::new(&ServerConfig {
        port: 0,
        ..ServerConfig::default()
    })
}

fn switch(client: &Arc<Client>, on: bool) -> JoinHandle<ApiResult<()>> {
    let client = client.clone();
    std::thread::spawn(move || client.set_server_enabled(on))
}

/// The call can return during the switch, or wait for its end.
fn remove_during_the_switch(
    client: &Arc<Client>,
    id: &str,
    go: &Sender<()>,
    switching: JoinHandle<ApiResult<()>>,
) {
    std::thread::scope(|scope| {
        let (removed, is_removed) = channel();
        let removing = scope.spawn(move || {
            let result = client.remove_reader_app(id);
            let _ = removed.send(());
            result
        });
        let _ = is_removed.recv_timeout(NOT_YET);
        go.send(()).unwrap();
        switching.join().unwrap().unwrap();
        let removed = removing.join().unwrap();
        removed.expect("the window says that the reader app is removed");
    });
}

fn has_no_access(client: &Client, server: &Server, added: &ryn_api::NewReaderApp) {
    let listed = client.reader_apps().unwrap().apps;
    assert_eq!(listed, [], "the list shows the removed reader app");
    let signed_in = server.sign_in_reader_app(&added.app.user, &added.password);
    assert!(signed_in.is_none(), "the old password still signs in");
}

#[test]
fn a_reader_app_removed_during_the_switch_loses_its_access_to_the_background_server() {
    let home = home();
    let (client, background) = home.app();
    let added = client.add_reader_app("KOReader", false).unwrap();

    let (started, go) = hold(&background.started);
    let switching = switch(&client, true);
    let server = started.recv_timeout(WAIT).unwrap();
    assert_eq!(
        server.reader_apps().apps.len(),
        1,
        "the background server read the reader app when it took the libraries"
    );
    remove_during_the_switch(&client, &added.app.id, &go, switching);
    has_no_access(&client, &server, &added);
}

#[test]
fn a_reader_app_removed_during_the_switch_back_loses_its_access_to_the_app() {
    let home = home();
    let (client, background) = home.app();
    client.set_server_enabled(true).unwrap();
    let added = client.add_reader_app("KOReader", false).unwrap();

    let (stopping, go) = hold(&background.stopping);
    let switching = switch(&client, false);
    stopping.recv_timeout(WAIT).unwrap();
    remove_during_the_switch(&client, &added.app.id, &go, switching);
    let server = client.in_process().expect("the app holds the libraries");
    has_no_access(&client, &server, &added);
}
