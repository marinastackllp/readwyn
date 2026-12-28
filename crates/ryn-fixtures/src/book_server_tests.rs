use std::io::Read;

use super::*;

const FILE: &str = "/books/a";

fn get(server: &BookServer, path: &str) -> Result<(u16, Vec<u8>), String> {
    let request = Request::get(format!("{SOURCE}{path}"));
    let download = server
        .client()
        .download(&request)
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let mut body = download.body;
    body.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    Ok((download.status, bytes))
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
    std::thread::scope(|scope| {
        let file = scope.spawn(|| get(&server, FILE));
        while server.asked().is_empty() {
            std::thread::sleep(Duration::from_millis(5));
        }
        server.go_away();
        assert!(file.join().unwrap().is_err());
    });
}

#[test]
fn a_pace_holds_a_file_back_and_its_end_lets_the_rest_go() {
    let server = BookServer::new();
    server.put(FILE, vec![7; 40_000]);
    server.pace(Some(100_000));
    let start = Instant::now();
    assert_eq!(get(&server, FILE).unwrap().1.len(), 40_000);
    assert!(start.elapsed() >= Duration::from_millis(350));
    server.pace(Some(10));
    std::thread::scope(|scope| {
        let file = scope.spawn(|| get(&server, FILE));
        while server.asked().len() < 2 {
            std::thread::sleep(Duration::from_millis(5));
        }
        server.pace(None);
        assert_eq!(file.join().unwrap().unwrap().1.len(), 40_000);
    });
}

#[test]
fn too_many_requests_for_files_get_429_for_one_period() {
    let server = BookServer::new();
    server.put(FILE, b"book".to_vec());
    server.put("/list", b"list".to_vec());
    let period = Duration::from_millis(400);
    server.limit_requests(3, period);
    let status = |path| get(&server, path).unwrap().0;
    assert_eq!([FILE; 4].map(status), [200, 200, 200, 429]);
    assert_eq!([status("/list"), status(FILE)], [200, 429]);
    std::thread::sleep(period * 2);
    assert_eq!(status(FILE), 200);
}
