use std::io::Read;

use super::*;

const FILE: &str = "/books/a";

fn download(server: &BookServer, path: &str) -> Result<Download, String> {
    let request = Request::get(format!("{SOURCE}{path}"));
    server
        .client()
        .download(&request)
        .map_err(|e| e.to_string())
}

fn get(server: &BookServer, path: &str) -> Result<(u16, Vec<u8>), String> {
    let mut download = download(server, path)?;
    let mut bytes = Vec::new();
    download
        .body
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    Ok((download.status, bytes))
}

fn with_its_first_byte(server: &BookServer, path: &str) -> Download {
    let mut download = download(server, path).unwrap();
    download.body.read_exact(&mut [0]).unwrap();
    download
}

#[test]
fn a_server_that_went_away_refuses_until_it_comes_back_at_the_same_address() {
    let server = BookServer::new();
    server.put(FILE, b"book".to_vec());
    let address = server.address();
    server.go_away();
    assert!(get(&server, FILE).is_err());
    server.go_away();
    server.come_back();
    server.come_back();
    assert_eq!(server.address(), address);
    assert_eq!(get(&server, FILE), Ok((200, b"book".to_vec())));
}

#[test]
fn a_file_on_its_way_ends_in_the_middle_when_the_server_goes_away() {
    let server = BookServer::new();
    server.put(FILE, vec![7; 100_000]);
    server.pace(Some(20_000));
    let mut file = with_its_first_byte(&server, FILE);
    server.go_away();
    assert!(file.body.read_to_end(&mut Vec::new()).is_err());
}

#[test]
fn a_pace_holds_a_file_back_and_its_end_lets_the_rest_go() {
    let server = BookServer::new();
    server.put(FILE, vec![7; 15_000]);
    server.pace(Some(100_000));
    let start = Instant::now();
    assert_eq!(get(&server, FILE).unwrap().1.len(), 15_000);
    // The last of the three pieces can come before its pause.
    assert!(start.elapsed() >= PIECE_TIME * 2, "{:?}", start.elapsed());
    server.pace(Some(10));
    let mut file = with_its_first_byte(&server, FILE);
    server.pace(None);
    let mut rest = Vec::new();
    file.body.read_to_end(&mut rest).unwrap();
    assert_eq!(rest.len(), 14_999);
}

#[test]
fn too_many_requests_for_files_get_429() {
    let server = BookServer::new();
    server.put(FILE, b"book".to_vec());
    server.put("/list", b"list".to_vec());
    server.limit_requests(3, Duration::from_secs(3_600));
    let status = |path| get(&server, path).unwrap().0;
    assert_eq!([FILE; 4].map(status), [200, 200, 200, 429]);
    assert_eq!([status("/list"), status(FILE)], [200, 429]);
}

#[test]
fn a_limit_refuses_for_one_period_after_the_request_over_it() {
    let start = Instant::now();
    let mut limit = RateLimit {
        requests: 1,
        period: Duration::from_secs(10),
        times: Vec::new(),
        blocked: None,
    };
    for (second, refused) in [
        (0, false),
        (6, true),
        (12, true),
        (16, false),
        (25, true),
        (35, false),
    ] {
        let now = start + Duration::from_secs(second);
        assert_eq!(limit.refuses(now), refused, "at {second} s");
    }
}
