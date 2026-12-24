use std::net::TcpListener;
use std::sync::mpsc;
use std::time::Duration;

use super::*;

fn pack_file(name: &'static str, url: &'static str, bytes: &[u8]) -> catalog::PackFile {
    catalog::PackFile {
        name,
        url,
        size: bytes.len() as u64,
        sha256: Box::leak(ryn_hash::sha256_hex(bytes).into_boxed_str()),
    }
}

fn pack_of(files: Vec<catalog::PackFile>) -> catalog::Pack {
    catalog::Pack {
        id: "standard-test",
        engine: Engine::Piper,
        model: "test",
        revision: "2",
        languages: &["en"],
        files: Box::leak(files.into_boxed_slice()),
        credits: &[],
    }
}

#[test]
fn a_pack_folder_gets_the_files_that_the_catalog_names_now() {
    let dir = tempfile::tempdir().unwrap();
    let tts = dir.path();
    let piper = tts.join("piper");
    std::fs::create_dir_all(&piper).unwrap();
    for (name, bytes) in [
        ("old.onnx", "old model"),
        ("old.onnx.json", "old settings"),
        ("new.onnx", "new model"),
        ("new.onnx.json", "new settings"),
    ] {
        std::fs::write(piper.join(name), bytes).unwrap();
    }
    let old = pack_of(vec![
        pack_file("model.onnx", "https://example.test/old.onnx", b"old model"),
        pack_file(
            "model.onnx.json",
            "https://example.test/old.onnx.json",
            b"old settings",
        ),
    ]);
    let new = pack_of(vec![
        pack_file("model.onnx", "https://example.test/new.onnx", b"new model"),
        pack_file(
            "model.onnx.json",
            "https://example.test/new.onnx.json",
            b"new settings",
        ),
    ]);
    let folder = tts.join("packs").join(new.id);
    let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();

    piper_files(tts, &old).unwrap();
    assert_eq!(read("model.onnx"), "old model");

    piper_files(tts, &new).unwrap();
    assert_eq!(read("model.onnx"), "new model");
    assert_eq!(read("model.onnx.json"), "new settings");
    assert_eq!(
        std::fs::read_to_string(piper.join("old.onnx")).unwrap(),
        "old model"
    );
}

#[test]
fn a_pack_folder_gets_a_good_file_in_place_of_a_damaged_copy_or_a_dead_link() {
    let dir = tempfile::tempdir().unwrap();
    let tts = dir.path();
    std::fs::create_dir_all(tts.join("piper")).unwrap();
    std::fs::write(tts.join("piper/new.onnx"), "new model").unwrap();
    let pack = pack_of(vec![pack_file(
        "model.onnx",
        "https://example.test/new.onnx",
        b"new model",
    )]);
    let folder = tts.join("packs").join(pack.id);
    std::fs::create_dir_all(&folder).unwrap();
    let model = folder.join("model.onnx");

    std::fs::write(&model, "new mo").unwrap();
    piper_files(tts, &pack).unwrap();
    assert_eq!(std::fs::read_to_string(&model).unwrap(), "new model");

    #[cfg(unix)]
    {
        std::fs::remove_file(&model).unwrap();
        std::os::unix::fs::symlink("../../piper/gone.onnx", &model).unwrap();
        piper_files(tts, &pack).unwrap();
        assert_eq!(std::fs::read_to_string(&model).unwrap(), "new model");
    }
}

fn file_server(answer: &'static [u8]) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/model.onnx", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 1024];
        let _ = stream.read(&mut request).unwrap();
        stream.write_all(answer).unwrap();
        while stream.read(&mut request).is_ok_and(|n| n > 0) {}
    });
    url
}

fn downloaded(client: UreqClient, answer: &'static [u8]) -> (String, Result<Vec<u8>, String>) {
    let url = file_server(answer);
    let (send, result) = mpsc::channel();
    let from = url.clone();
    std::thread::spawn(move || {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("model.onnx");
        let done = download_with(&client, &from, &dest, 0, "");
        let _ = send.send(done.map(|()| std::fs::read(&dest).unwrap()));
    });
    let result = result
        .recv_timeout(Duration::from_secs(30))
        .expect("the download never ends");
    (url, result)
}

#[test]
fn a_download_ends_with_an_error_that_names_the_url_if_the_server_stops_sending() {
    let (url, result) = downloaded(
        UreqClient::build(false, Duration::from_millis(300)),
        b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n0123456789",
    );
    let error = result.unwrap_err();
    assert!(error.contains(&url), "{error}");
}

#[test]
fn a_download_takes_the_body_of_a_good_answer_only() {
    let (_, good) = downloaded(
        UreqClient::allowing_plain_http(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nmodel",
    );
    assert_eq!(good, Ok(b"model".to_vec()));
    let (url, missing) = downloaded(
        UreqClient::allowing_plain_http(),
        b"HTTP/1.1 404 Not Found\r\nContent-Length: 4\r\n\r\ngone",
    );
    let error = missing.unwrap_err();
    assert!(error.contains(&url) && error.contains("404"), "{error}");
}
