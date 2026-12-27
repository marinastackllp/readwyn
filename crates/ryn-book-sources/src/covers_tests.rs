use ryn_http::{Method, Redirects, Response};

use super::*;
use crate::support::{FILES, SOURCE, TestSources, cover_bytes, file_of};

fn url_of(cover: &SourceFile) -> String {
    format!("{FILES}{}", cover.sha256.as_str())
}

fn serve(sources: &TestSources, cover: &SourceFile, answer: Response) {
    sources.http().on(Method::Get, &url_of(cover), answer);
}

fn ask(sources: &TestSources, cover: &SourceFile) -> Option<BookSourceCover> {
    sources.sources().cover(SOURCE, cover).unwrap()
}

#[test]
fn a_cover_comes_from_the_server_once() {
    let sources = TestSources::new();
    let bytes = cover_bytes(1);
    let cover = file_of(&bytes);
    serve(&sources, &cover, Response::ok(bytes.clone()));
    let first = ask(&sources, &cover).unwrap();
    assert_eq!((first.width, first.height), (48, 72));
    assert_eq!(fs::read(&first.path).unwrap(), bytes);
    assert_eq!(ask(&sources, &cover), Some(first));
    let requests = sources.http().requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].url, url_of(&cover));
    assert_eq!(requests[0].redirects, Redirects::Within(Vec::new()));
    assert_eq!(requests[0].limit, cover.size);
}

#[test]
fn a_damaged_kept_cover_comes_again() {
    let sources = TestSources::new();
    let bytes = cover_bytes(1);
    let cover = file_of(&bytes);
    serve(&sources, &cover, Response::ok(bytes.clone()));
    let path = ask(&sources, &cover).unwrap().path;
    fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
    assert_eq!(ask(&sources, &cover).unwrap().path, path);
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[test]
fn sec_a_wrong_cover_is_not_shown_and_not_kept() {
    let sources = TestSources::new();
    let real = cover_bytes(1);
    let svg = b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec();
    let mut tail = real.clone();
    tail.extend_from_slice(b"more data");
    let cut = real[..real.len() / 2].to_vec();
    let long = ryn_fixtures::books::cover_jpeg_sized([0; 3], [9; 3], 8, 2_049);
    let cases = [
        (file_of(&real), cover_bytes(2)),
        (file_of(&svg), svg),
        (file_of(&tail), tail),
        (file_of(&cut), cut),
        (file_of(&long), long),
    ];
    for (n, (cover, answer)) in cases.into_iter().enumerate() {
        serve(&sources, &cover, Response::ok(answer));
        assert_eq!(ask(&sources, &cover), None, "case {n}");
    }
    let folder = sources.host.paths.book_source_folder(SOURCE).join("covers");
    assert!(!folder.exists());
}

#[test]
fn each_fault_of_a_cover_has_its_name() {
    let real = cover_bytes(1);
    let cover = file_of(&real);
    assert_eq!(check_cover(&cover, &real), Ok((48, 72)));
    assert_eq!(check_cover(&cover, &real[1..]), Err(CoverFault::Size));
    let mut changed = real.clone();
    changed[40] ^= 1;
    assert_eq!(check_cover(&cover, &changed), Err(CoverFault::Hash));
    let text = b"no image";
    assert_eq!(
        check_cover(&file_of(text), text),
        Err(CoverFault::NotAnImage)
    );
    let long = ryn_fixtures::books::cover_jpeg_sized([0; 3], [9; 3], 8, 2_049);
    assert_eq!(
        check_cover(&file_of(&long), &long),
        Err(CoverFault::TooLarge)
    );
}

#[test]
fn a_cover_past_the_limit_is_not_asked_for() {
    let sources = TestSources::new();
    let mut cover = file_of(&cover_bytes(1));
    cover.size = MAX_COVER_BYTES + 1;
    assert_eq!(ask(&sources, &cover), None);
    assert!(sources.http().requests().is_empty());
}

#[test]
fn after_too_many_requests_the_app_waits() {
    let sources = TestSources::new();
    let (first, second) = (file_of(&cover_bytes(1)), file_of(&cover_bytes(2)));
    serve(&sources, &first, Response::new(429, ""));
    serve(&sources, &second, Response::ok(cover_bytes(2)));
    assert_eq!(ask(&sources, &first), None);
    assert_eq!(ask(&sources, &second), None);
    assert_eq!(sources.http().requests().len(), 1);

    *sources.fields.covers.busy_until.lock() = Some(Instant::now());
    assert!(ask(&sources, &second).is_some());
}

#[test]
fn a_quick_look_at_many_covers_stays_under_the_limit_of_the_server() {
    let sources = TestSources::new();
    let cover = |n: usize| SourceFile {
        sha256: FileHash::new(&format!("{n:064x}")).unwrap(),
        size: 10,
    };
    for n in 0..200 {
        ask(&sources, &cover(n));
    }
    assert_eq!(sources.http().requests().len(), REQUESTS_IN_A_PAUSE);

    let long_ago = Instant::now().checked_sub(BUSY_PAUSE).unwrap();
    sources.fields.covers.asked.lock()[..10].fill(long_ago);
    for n in 200..300 {
        ask(&sources, &cover(n));
    }
    assert_eq!(sources.http().requests().len(), REQUESTS_IN_A_PAUSE + 10);
}

#[test]
fn the_folder_is_trimmed_once_for_each_part_of_its_limit() {
    let requests = CoverRequests::default();
    assert!(!requests.trim_is_due(TRIM_AFTER_BYTES - 1));
    assert!(requests.trim_is_due(1));
    assert!(!requests.trim_is_due(1));
}

#[test]
fn the_folder_of_the_covers_stays_under_its_limit() {
    let sources = TestSources::new();
    let folder = sources.host.paths.book_source_folder(SOURCE).join("covers");
    fs::create_dir_all(&folder).unwrap();
    let paths: Vec<PathBuf> = (0..4_u64)
        .map(|n| {
            let path = folder.join(format!("{n:064x}.jpg"));
            fs::write(&path, [0; 100]).unwrap();
            // The names are not in the order of the times.
            let written = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000 + (n + 2) % 4);
            let file = fs::File::options().write(true).open(&path).unwrap();
            file.set_modified(written).unwrap();
            path
        })
        .collect();
    trim(&folder, 200);
    let stay: Vec<bool> = paths.iter().map(|path| path.exists()).collect();
    assert_eq!(stay, [true, true, false, false]);
}
