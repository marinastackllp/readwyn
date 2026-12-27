use std::path::PathBuf;

use ryn_http::{FakePaceClock, Method, Response};

use super::*;
use crate::access::Access;
use crate::support::{ACCOUNT, FakeServer, Folder, TOKEN, sample};

const LIST: &str = "book-lists/readwyn-classics.json";

struct Run {
    said: String,
    result: Result<(), String>,
    waits: Vec<Duration>,
}

fn upload(server: &FakeServer, folder: &Folder, today: &str) -> Run {
    upload_with(server, folder, today, &[ADD, CHANGE])
}

fn upload_with(server: &FakeServer, folder: &Folder, today: &str, flags: &[&'static str]) -> Run {
    let layout = Layout::of_the_app().unwrap();
    let clock = FakePaceClock::default();
    let bucket = Bucket::new(server, &clock, Access::new(ACCOUNT, TOKEN).unwrap());
    let mut said = String::new();
    let result = read_out(&layout, &folder.out()).and_then(|entries| {
        let upload = Upload {
            layout: &layout,
            bucket: &bucket,
            web: server,
            clock: &clock,
            today: today.to_owned(),
            flags: flags.to_vec(),
        };
        upload.run(&folder.out(), entries, &mut |line| {
            said.push_str(&line);
            said.push('\n');
        })
    });
    Run {
        said,
        result,
        waits: clock.waits(),
    }
}

fn two_books(folder: &Folder) -> [PathBuf; 2] {
    [
        folder.book("a.epub", &sample(1, "The Tin Harbour")),
        folder.book("b.epub", &sample(2, "The Salt Road")),
    ]
}

fn live(server: &FakeServer) -> Vec<BookEntry> {
    let read = list::read_list(&server.objects.lock()[LIST].bytes).unwrap();
    assert_eq!(read.left_out, []);
    read.entries
}

#[test]
fn the_files_come_first_with_their_types_and_the_list_comes_last() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    let built = folder.build(&two_books(&folder)).unwrap();
    let run = upload(&server, &folder, "2027-02-03");
    run.result.unwrap();

    let puts = server.keys_of(Method::Put);
    assert_eq!(puts.len(), 5);
    assert_eq!(puts[4], format!("api {LIST}"));
    let objects = server.objects.lock().clone();
    for entry in &built {
        let epub = &objects[&format!("books/{}", entry.epub.sha256.as_str())];
        assert_eq!(epub.content_type, "application/epub+zip");
        assert_eq!(epub.cache_control, "public, max-age=31536000, immutable");
        assert_eq!(source_file(&epub.bytes), entry.epub);
        let cover = &objects[&format!("books/{}", entry.cover.sha256.as_str())];
        assert_eq!(cover.content_type, "image/jpeg");
    }
    assert_eq!(objects[LIST].content_type, "application/json");
    assert_eq!(objects[LIST].cache_control, "public, max-age=300");
    assert!(live(&server).iter().all(|e| e.added == "2027-02-03"));
    assert!(
        run.said
            .contains("added: \"The Tin Harbour\" (00000001-0000-4000-8000-00000000000a)")
    );
    assert!(run.said.contains("2 added, 0 changed, 0 removed"));
}

#[test]
fn no_file_is_asked_from_the_download_server_before_it_is_stored() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    folder.build(&two_books(&folder)).unwrap();
    upload(&server, &folder, "2027-02-03").result.unwrap();
    let mut stored = Vec::new();
    for request in server.requests.lock().iter() {
        let key = request.url.rsplit('/').next().unwrap().to_owned();
        if request.method == Method::Put {
            stored.push(key);
        } else if request.url.starts_with("https://downloads.readwyn.com/") {
            assert!(stored.contains(&key), "{}", request.url);
        }
    }
}

#[test]
fn a_list_with_no_entry_goes_to_an_empty_server() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    folder.build(&[]).unwrap();
    let run = upload(&server, &folder, "2027-02-03");
    run.result.unwrap();
    assert_eq!(live(&server), []);
    assert_eq!(server.keys_of(Method::Put), [format!("api {LIST}")]);
    assert!(run.said.ends_with("readwyn-classics.json has 0 entries.\n"));
}

#[test]
fn a_known_book_keeps_its_day_and_its_file_does_not_upload_again() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    let [first, second] = two_books(&folder);
    folder.build(&[first, second.clone()]).unwrap();
    upload(&server, &folder, "2027-02-03").result.unwrap();
    server.requests.lock().clear();

    let mut corrected = sample(1, "The Tin Harbour");
    corrected.chapters[0].push("A corrected paragraph.".to_owned());
    let corrected = folder.book("a2.epub", &corrected);
    let third = folder.book("c.epub", &sample(3, "A Lamp for the Ferry"));
    folder.build(&[corrected, second, third]).unwrap();
    let run = upload(&server, &folder, "2027-03-04");
    run.result.unwrap();

    let days: Vec<String> = live(&server).into_iter().map(|e| e.added).collect();
    assert_eq!(days, ["2027-02-03", "2027-02-03", "2027-03-04"]);
    assert!(
        run.said.contains("changed: \"The Tin Harbour\"") && run.said.contains(": epub, words"),
        "{}",
        run.said
    );
    assert!(
        run.said
            .contains("1 added, 1 changed, 0 removed, 1 the same")
    );
    // The corrected EPUB file, the two files of the third book, and the list.
    assert_eq!(server.keys_of(Method::Put).len(), 4);
}

#[test]
fn the_same_list_again_changes_nothing_on_the_server() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    folder.build(&two_books(&folder)).unwrap();
    upload(&server, &folder, "2027-02-03").result.unwrap();
    server.requests.lock().clear();
    let run = upload(&server, &folder, "2027-03-04");
    run.result.unwrap();
    assert_eq!(server.keys_of(Method::Put), Vec::<String>::new());
    assert!(run.said.contains("already the same"));
}

#[test]
fn a_file_that_the_server_loses_or_changes_stops_the_upload_before_the_list() {
    let key = |entry: &BookEntry| format!("books/{}", entry.epub.sha256.as_str());
    for lose in [true, false] {
        let (server, folder) = (FakeServer::default(), Folder::new());
        let built = folder.build(&two_books(&folder)).unwrap();
        let faulty = if lose {
            &server.lost_puts
        } else {
            &server.wrong_bytes
        };
        faulty.lock().push(key(&built[0]));
        let error = upload(&server, &folder, "2027-02-03").result.unwrap_err();
        assert!(error.contains(built[0].epub.sha256.as_str()), "{error}");
        assert!(!server.objects.lock().contains_key(LIST));
    }
}

#[test]
fn a_file_that_was_on_the_server_is_checked_too() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    let books = two_books(&folder);
    let built = folder.build(&books[..1]).unwrap();
    upload(&server, &folder, "2027-02-03").result.unwrap();
    let before = server.objects.lock()[LIST].bytes.clone();
    server
        .wrong_bytes
        .lock()
        .push(format!("books/{}", built[0].cover.sha256.as_str()));
    folder.build(&books).unwrap();
    let run = upload(&server, &folder, "2027-02-04");
    assert!(run.result.unwrap_err().contains("another file"));
    assert_eq!(server.objects.lock()[LIST].bytes, before);
}

#[test]
fn a_busy_download_server_gets_the_request_again() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    folder.build(&two_books(&folder)).unwrap();
    *server.next_downloads.lock() = vec![Response::new(429, ""), Response::new(429, "")];
    let run = upload(&server, &folder, "2027-02-03");
    run.result.unwrap();
    assert_eq!(run.waits, [PAUSE, PAUSE]);
}

#[test]
fn entries_leave_the_list_only_with_the_flag() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    let books = two_books(&folder);
    folder.build(&books).unwrap();
    upload(&server, &folder, "2027-02-03").result.unwrap();
    for left in [&books[..1], &[]] {
        folder.build(left).unwrap();
        server.requests.lock().clear();
        let run = upload(&server, &folder, "2027-02-04");
        assert!(run.result.unwrap_err().contains(REMOVE));
        assert!(run.said.contains("removed: \"The Salt Road\""));
        assert_eq!(server.keys_of(Method::Put), Vec::<String>::new());
        assert_eq!(live(&server).len(), 2);
    }
    upload_with(&server, &folder, "2027-02-04", &[ADD, REMOVE])
        .result
        .unwrap();
    assert_eq!(live(&server), []);
}

#[test]
fn an_entry_is_published_or_changed_only_with_its_flag() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    let first = folder.book("a.epub", &sample(1, "The Tin Harbour"));
    let refused = |flags: &[&'static str], needed: &str, said: &str| {
        server.requests.lock().clear();
        let run = upload_with(&server, &folder, "2027-02-03", flags);
        let error = run.result.unwrap_err();
        assert!(error.contains(needed), "{error}");
        assert!(run.said.contains(said), "{}", run.said);
        assert_eq!(server.keys_of(Method::Put), Vec::<String>::new());
    };
    folder.build(&[first]).unwrap();
    refused(&[], ADD, "added: \"The Tin Harbour\"");
    refused(&[CHANGE, REMOVE], ADD, "1 added, 0 changed, 0 removed");
    upload_with(&server, &folder, "2027-02-03", &[ADD])
        .result
        .unwrap();

    let mut corrected = sample(1, "The Tin Harbour");
    corrected.chapters[0].push("A corrected paragraph.".to_owned());
    folder.build(&[folder.book("b.epub", &corrected)]).unwrap();
    refused(&[ADD, REMOVE], CHANGE, "changed: \"The Tin Harbour\"");
    upload_with(&server, &folder, "2027-02-03", &[CHANGE])
        .result
        .unwrap();
}

#[test]
fn a_live_list_that_the_app_cannot_read_needs_the_flag() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    folder.build(&two_books(&folder)).unwrap();
    for damaged in ["no list", r#"{"version":1,"entries":[{"id":"a"}]}"#] {
        server.store(LIST, damaged.as_bytes());
        let run = upload(&server, &folder, "2027-02-03");
        assert!(run.result.unwrap_err().contains("--remove-entries"));
        assert_eq!(server.objects.lock()[LIST].bytes, damaged.as_bytes());
    }
    upload_with(&server, &folder, "2027-02-03", &[ADD, REMOVE])
        .result
        .unwrap();
    assert_eq!(live(&server).len(), 2);
}

#[test]
fn a_damaged_file_in_the_folder_stops_before_the_first_request() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    let built = folder.build(&two_books(&folder)).unwrap();
    let layout = Layout::of_the_app().unwrap();
    let path = layout.file_path(&folder.out(), &built[1].cover.sha256);
    fs::write(&path, "damaged").unwrap();
    let error = upload(&server, &folder, "2027-02-03").result.unwrap_err();
    assert!(error.contains("the content is not that of its name"));
    fs::remove_file(&path).unwrap();
    assert!(upload(&server, &folder, "2027-02-03").result.is_err());
    assert_eq!(server.requests.lock().len(), 0);
}

#[test]
fn the_last_step_waits_until_the_server_gives_the_new_list() {
    let (server, folder) = (FakeServer::default(), Folder::new());
    folder.build(&[]).unwrap();
    *server.next_downloads.lock() = vec![Response::ok("the older list"); 3];
    let run = upload(&server, &folder, "2027-02-03");
    run.result.unwrap();
    assert_eq!(run.waits.len(), 3);

    *server.next_downloads.lock() = vec![Response::ok("the older list"); 100];
    let error = upload(&server, &folder, "2027-02-03").result.unwrap_err();
    assert!(error.contains("another book list"), "{error}");
}
