use ryn_http::{HttpError, Method, NetFault, Redirects, Response};

use super::*;
use crate::list::write_list;
use crate::support::{LIST, SOURCE, TestSources, cover_bytes, entry};

fn kept_file(sources: &TestSources) -> PathBuf {
    sources
        .host
        .paths
        .book_source_folder(SOURCE)
        .join("list.json")
}

fn serve(sources: &TestSources, entries: &[BookEntry]) {
    let list = write_list(entries).unwrap();
    sources.http().on(Method::Get, LIST, Response::ok(list));
}

fn read(sources: &TestSources) -> (Vec<BookEntry>, BookListState) {
    let list = sources.sources().book_list(SOURCE).unwrap();
    assert_eq!(list.source, SOURCE);
    (list.entries, list.state)
}

fn lose_the_connection(sources: &TestSources) {
    let lost = HttpError::net(NetFault::NoName, "no network");
    sources.http().fail(Method::Get, LIST, lost);
}

#[test]
fn each_call_asks_the_server_again() {
    let sources = TestSources::new();
    serve(&sources, &[]);
    assert_eq!(read(&sources), (vec![], BookListState::Fresh));
    serve(&sources, &[entry(1)]);
    assert_eq!(read(&sources), (vec![entry(1)], BookListState::Fresh));
    let requests = sources.http().requests();
    assert_eq!(requests.len(), 2);
    for request in requests {
        assert_eq!(request.url, LIST);
        assert_eq!(request.redirects, Redirects::Within(Vec::new()));
        assert_eq!(request.limit, MAX_LIST_BYTES);
    }
}

#[test]
fn a_lost_connection_gives_the_kept_list() {
    let sources = TestSources::new();
    serve(&sources, &[entry(1), entry(2)]);
    read(&sources);
    lose_the_connection(&sources);
    let kept = BookListState::Kept(BookListFault::NoConnection);
    assert_eq!(read(&sources), (vec![entry(1), entry(2)], kept));
}

#[test]
fn the_kept_list_needs_no_server_and_names_the_day_when_it_came() {
    let sources = TestSources::new();
    assert_eq!(sources.sources().kept_book_list(SOURCE).unwrap(), None);
    serve(&sources, &[entry(1)]);
    read(&sources);
    let day = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_773_316_800);
    let file = std::fs::File::options()
        .write(true)
        .open(kept_file(&sources))
        .unwrap();
    file.set_modified(day).unwrap();
    // The same list again is not a new list.
    read(&sources);
    lose_the_connection(&sources);
    let asked = sources.http().requests().len();
    let kept = sources.sources().kept_book_list(SOURCE).unwrap();
    assert_eq!(kept, Some(vec![entry(1)]));
    assert_eq!(sources.http().requests().len(), asked);
    let list = sources.sources().book_list(SOURCE).unwrap();
    assert_eq!(list.arrived, Some(Timestamp(1_773_316_800_000)));
}

#[test]
fn a_first_call_without_a_connection_has_no_list() {
    let sources = TestSources::new();
    lose_the_connection(&sources);
    let missing = BookListState::Missing(BookListFault::NoConnection);
    assert_eq!(read(&sources), (vec![], missing));
}

#[test]
fn a_bad_answer_does_not_replace_the_kept_list() {
    let sources = TestSources::new();
    serve(&sources, &[entry(1)]);
    read(&sources);
    let page = "<!DOCTYPE html><html>Sign in</html>";
    for (answer, fault) in [
        (Response::ok("{"), BookListFault::BadAnswer),
        (Response::new(503, "busy"), BookListFault::BadAnswer),
        (Response::new(404, ""), BookListFault::BadAnswer),
        (Response::ok(page), BookListFault::NoConnection),
        (Response::ok(r#"{"version":2}"#), BookListFault::NewerFormat),
    ] {
        sources.http().on(Method::Get, LIST, answer.clone());
        assert_eq!(
            read(&sources),
            (vec![entry(1)], BookListState::Kept(fault)),
            "{answer:?}"
        );
    }
}

#[test]
fn a_list_without_one_valid_entry_does_not_replace_the_kept_list() {
    let sources = TestSources::new();
    serve(&sources, &[entry(1)]);
    read(&sources);
    let list = r#"{"version":1,"entries":[{"id":"sample-2"},{"id":"sample-3"}]}"#;
    sources.http().on(Method::Get, LIST, Response::ok(list));
    let kept = BookListState::Kept(BookListFault::BadAnswer);
    assert_eq!(read(&sources), (vec![entry(1)], kept));
    lose_the_connection(&sources);
    let kept = BookListState::Kept(BookListFault::NoConnection);
    assert_eq!(read(&sources), (vec![entry(1)], kept));
}

#[test]
fn a_late_answer_does_not_replace_the_list_of_a_newer_question() {
    let sources = TestSources::new();
    let source = crate::sources::find(SOURCE).unwrap();
    let covers = sources.host.paths.book_source_folder(SOURCE).join("covers");
    std::fs::create_dir_all(&covers).unwrap();
    let cover = covers.join(format!("{}.jpg", entry(2).cover.sha256.as_str()));
    std::fs::write(&cover, cover_bytes(2)).unwrap();

    let lists = &sources.fields.lists;
    let (older, newer) = (lists.ask(), lists.ask());
    for (question, entries) in [(newer, vec![entry(2)]), (older, vec![entry(1)])] {
        let bytes = write_list(&entries).unwrap();
        lists.keep(sources.sources(), &source, question, &bytes, &entries);
    }
    assert!(cover.exists());
    lose_the_connection(&sources);
    let kept = BookListState::Kept(BookListFault::NoConnection);
    assert_eq!(read(&sources), (vec![entry(2)], kept));
}

#[test]
fn a_write_that_an_ended_process_left_goes_with_the_next_list() {
    let sources = TestSources::new();
    let file = kept_file(&sources);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let stopped = file.with_file_name(".list.json.99999999-1a.tmp");
    std::fs::write(&stopped, "half a list").unwrap();
    serve(&sources, &[entry(1)]);
    read(&sources);
    assert!(!stopped.exists());
}

#[test]
fn sec_a_damaged_kept_list_is_no_error_and_the_next_list_replaces_it() {
    let sources = TestSources::new();
    let file = kept_file(&sources);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, b"{\"version\":1,\"ent\0\0").unwrap();
    lose_the_connection(&sources);
    let missing = BookListState::Missing(BookListFault::NoConnection);
    assert_eq!(read(&sources), (vec![], missing));

    serve(&sources, &[entry(1)]);
    assert_eq!(read(&sources), (vec![entry(1)], BookListState::Fresh));
    lose_the_connection(&sources);
    let kept = BookListState::Kept(BookListFault::NoConnection);
    assert_eq!(read(&sources), (vec![entry(1)], kept));
}

#[test]
fn a_list_that_the_disk_does_not_take_is_still_shown() {
    let sources = TestSources::new();
    let file = kept_file(&sources);
    // A folder in the place of the file: each write fails.
    std::fs::create_dir_all(file.join("in the way")).unwrap();
    serve(&sources, &[entry(1)]);
    assert_eq!(read(&sources), (vec![entry(1)], BookListState::Fresh));
}

#[test]
fn a_fresh_list_removes_the_covers_that_it_does_not_name() {
    let sources = TestSources::new();
    serve(&sources, &[entry(1), entry(2)]);
    read(&sources);
    let mut paths = Vec::new();
    for n in [1, 2] {
        let url = format!(
            "{}{}",
            crate::support::FILES,
            entry(n).cover.sha256.as_str()
        );
        sources
            .http()
            .on(Method::Get, &url, Response::ok(cover_bytes(n)));
        let cover = sources.sources().cover(SOURCE, &entry(n).cover).unwrap();
        paths.push(cover.unwrap().path);
    }
    let other = paths[0].with_file_name("notes.txt");
    std::fs::write(&other, "not a cover").unwrap();

    lose_the_connection(&sources);
    read(&sources);
    assert!(paths[0].exists() && paths[1].exists());

    serve(&sources, &[entry(2)]);
    read(&sources);
    assert!(!paths[0].exists());
    assert!(paths[1].exists() && other.exists());
}

/// Answers one request for each of `files`, and gives the path of each request.
fn serve_on_this_computer(
    files: Vec<(String, Vec<u8>)>,
) -> (String, std::thread::JoinHandle<Vec<String>>) {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let mut asked = Vec::new();
        for _ in 0..files.len() {
            let (mut stream, _) = listener.accept().unwrap();
            let lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let head: Vec<String> = lines
                .map_while(Result::ok)
                .take_while(|line| !line.is_empty())
                .collect();
            let path = head[0].split(' ').nth(1).unwrap().to_owned();
            let body = files.iter().find(|(name, _)| *name == path);
            let body = body.map(|(_, body)| body.as_slice()).unwrap_or_default();
            let length = body.len();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            stream.write_all(body).unwrap();
            asked.push(path);
        }
        asked
    });
    (origin, server)
}

#[test]
fn a_server_on_this_computer_serves_a_whole_test_source() {
    let sources = TestSources::new();
    let cover = entry(1).cover;
    let cover_path = format!("/books/{}", cover.sha256.as_str());
    let (origin, server) = serve_on_this_computer(vec![
        (
            "/lists/test.json".to_owned(),
            write_list(&[entry(1)]).unwrap(),
        ),
        (cover_path.clone(), cover_bytes(1)),
    ]);
    let list = format!("{origin}/lists/test.json");
    let source = &crate::sources::all_with(Some(&list))[0];
    let read = book_list(sources.sources(), &sources.fields.lists, source);
    assert_eq!(read.state, BookListState::Fresh);
    assert_eq!(read.entries, [entry(1)]);
    let shown = covers::cover(sources.sources(), &sources.fields.covers, source, &cover);
    assert_eq!(shown.map(|cover| cover.width), Some(48));
    assert_eq!(server.join().unwrap(), ["/lists/test.json", &cover_path]);
    assert!(sources.http().requests().is_empty());
}
