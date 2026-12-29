use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ImportInto, Job, JobId, JobState, LibraryId};
use ryn_client::{Agent, Client, Host};
use ryn_server::ServerConfig;

use crate::one_computer::{Background, Home, NOT_YET, WAIT, hold};

fn off() -> ServerConfig {
    ServerConfig {
        port: 0,
        opds_port: 0,
        ..ServerConfig::default()
    }
}

#[test]
fn turning_readwyn_server_off_while_the_window_reads_leaves_it_off() {
    let home = Home::new(&off());
    let (client, background) = home.app();
    client.set_server_enabled(true).unwrap();
    assert!(client.server_status().unwrap().enabled);

    let (stopped, go) = hold(&background.stopped);
    std::thread::scope(|scope| {
        let switch = scope.spawn(|| client.set_server_enabled(false));
        stopped.recv_timeout(WAIT).unwrap();
        let (answered, answers) = channel();
        let window = &client;
        scope.spawn(move || answered.send(window.libraries().is_ok()).unwrap());
        let during_the_switch = answers.recv_timeout(NOT_YET);
        go.send(()).unwrap();
        switch.join().unwrap().unwrap();
        assert!(during_the_switch.is_err(), "no process has the libraries");
        assert_eq!(answers.recv_timeout(WAIT), Ok(true));
    });
    let status = client.server_status().unwrap();
    assert!(!status.enabled);
    assert!(status.addresses.is_empty(), "{:?}", status.addresses);
    assert!(client.in_process().is_some());
}

#[test]
fn the_reader_apps_follow_the_libraries_to_the_background_server() {
    let home = Home::new(&off());
    let (client, _background) = home.app();
    let added = client
        .add_reader_app("Kindle Scribe KOReader", false)
        .unwrap();
    assert_eq!(added.app.user, "kindle-scribe-koreader");
    client.set_reader_app_sharing(true).unwrap();
    let apps = client.reader_apps().unwrap();
    assert!(apps.sharing && !apps.server_enabled);
    assert!(apps.addresses.is_empty());
    assert!(!apps.listening());

    client.set_server_enabled(true).unwrap();
    let apps = client.reader_apps().unwrap();
    assert!(apps.listening(), "{apps:?}");
    assert_eq!(apps.addresses.len(), 1, "{apps:?}");
    assert!(apps.addresses[0].starts_with("http://127.0.0.1:"));
    assert_eq!(apps.apps.len(), 1);
    client
        .set_reader_app_currently_reading(&added.app.id, true)
        .unwrap();
    assert!(client.reader_apps().unwrap().apps[0].currently_reading);
    client.remove_reader_app(&added.app.id).unwrap();
    assert!(client.reader_apps().unwrap().apps.is_empty());
}

#[test]
fn a_call_of_the_reader_apps_takes_the_libraries_back_after_the_server_stopped() {
    let home = Home::new(&off());
    let (client, background) = home.app();
    let added = client.add_reader_app("Phone", false).unwrap();
    client.set_server_enabled(true).unwrap();
    background.server.lock().unwrap().take().unwrap().release();
    client
        .set_reader_app_currently_reading(&added.app.id, true)
        .expect("the call runs in this process after the other one stopped");
    assert!(client.reader_apps().unwrap().apps[0].currently_reading);
}

fn listed_job(client: &Client, id: JobId, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + WAIT;
    loop {
        let jobs = client.jobs().unwrap();
        let job = jobs.into_iter().find(|job| job.id == id);
        let job = job.expect("the list of jobs shows the import");
        if ready(&job) {
            return job;
        }
        assert!(Instant::now() < deadline, "{job:?}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

const OF_CALIBRE: [u64; 2] = [1, 3];

/// The import stops after its first book, until the switch.
fn import_with_one_book_done(home: &Home, client: &Client) -> (Job, LibraryId) {
    let calibre = home.paths.home.join("Books of calibre");
    ryn_fixtures::calibre::write_standard_books(&calibre, &OF_CALIBRE);
    let library = client.libraries().unwrap()[0].id.clone();
    let into = ImportInto::Library(library.clone());
    let job = client.start_import(Some(calibre), &into, &[]).unwrap();
    listed_job(client, job.id, |job| job.done == 1);
    (job, library)
}

fn has_each_book_once(client: &Client, job: &Job, library: &LibraryId) {
    let ended = listed_job(client, job.id, |job| job.state != JobState::Running);
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    assert_eq!(ended.done as usize, OF_CALIBRE.len());
    let rows = client.list_books(library, &BookQuery::default()).unwrap();
    let mut ids: Vec<BookId> = rows.into_iter().map(|row| row.id).collect();
    ids.sort();
    assert_eq!(ids, OF_CALIBRE.map(BookId));
}

#[test]
fn an_import_goes_on_in_the_background_server_after_the_switch() {
    let home = Home::new(&off());
    let (client, _background) = home.app();
    client.local().hold_jobs(true);
    client.local().let_jobs_take(1);
    let (job, library) = import_with_one_book_done(&home, &client);
    client.set_server_enabled(true).unwrap();
    has_each_book_once(&client, &job, &library);
}

#[test]
fn an_import_of_the_background_server_goes_on_in_the_app_after_the_switch_back() {
    let home = Home::new(&off());
    let (client, background) = home.app();
    client.set_server_enabled(true).unwrap();
    let core = background.running().core().clone();
    core.hold_jobs(true);
    core.let_jobs_take(1);
    let (job, library) = import_with_one_book_done(&home, &client);
    assert_eq!(
        client.app_jobs().unwrap(),
        [],
        "a quit of the app ends no import"
    );
    client.set_server_enabled(false).unwrap();
    has_each_book_once(&client, &job, &library);
}

/// The app starts while a background server of an older build holds the libraries.
fn app_of_an_older_server(home: &Arc<Home>) -> (Client, Arc<Background>) {
    let background = Background::of(home);
    background.register().unwrap();
    background.running().set_build("0.0.9+older");
    let core = home.core();
    let identity = home.identity(&core);
    let wired = ryn_client::running_server(&core, &identity).expect("the background server runs");
    let host = Host::Socket(wired);
    let agent = background.clone();
    let client = Client::new(core, host, identity, home.secrets.clone(), agent);
    (client, background)
}

#[test]
fn the_app_starts_a_background_server_of_another_build_again() {
    let home = Home::new(&ServerConfig {
        enabled: true,
        ..off()
    });
    let (client, background) = app_of_an_older_server(&home);
    let old = background.running();
    assert!(client.restart_server_of_another_build().unwrap());
    let new = background.running();
    assert!(!Arc::ptr_eq(&old, &new), "a new background server runs");
    assert!(!old.holds_libraries());
    assert!(client.in_process().is_none());
    assert!(client.server_status().unwrap().enabled);
    assert!(!client.libraries().unwrap().is_empty());
    assert!(!client.restart_server_of_another_build().unwrap());
    assert!(Arc::ptr_eq(&new, &background.running()));
}

#[test]
fn a_restart_of_the_background_server_shares_on_no_new_network() {
    if ryn_server::network_marks::attached().is_empty() {
        ryn_test_rules::skip("this computer is on no network: the test does not run");
        return;
    }
    let shared = vec!["the network at home".to_owned()];
    let home = Home::new(&ServerConfig {
        enabled: true,
        listen: ryn_api::ListenAddress::AllNetworks,
        shared_networks: shared.clone(),
        ..off()
    });
    let (client, background) = app_of_an_older_server(&home);
    let old = background.running();
    old.check_networks();
    assert!(old.network_paused(), "this network is not the one at home");
    assert!(client.restart_server_of_another_build().unwrap());
    assert_eq!(
        ServerConfig::load(&home.paths.app_support).shared_networks,
        shared,
        "the user shared on no other network"
    );
    let status = client.server_status().unwrap();
    assert!(status.enabled);
    assert!(status.network_paused, "sharing stays paused");
    assert!(status.addresses.is_empty(), "{:?}", status.addresses);
    let new = background.running();
    assert_eq!(new.tcp_address(), None, "no other device can connect");
}
