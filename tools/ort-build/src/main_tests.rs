use super::*;

fn download(folder: &Path, pack: &ryn_tts::catalog::Pack) {
    for file in pack.files {
        let path = folder.join(pack.id).join(file.name);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
        std::fs::write(path, b"").expect("file");
    }
}

#[test]
fn the_operators_need_the_models_of_each_voice() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let (first, others) = ryn_tts::catalog::packs().split_first().expect("packs");
    download(folder.path(), first);
    let error = pack_models(folder.path()).expect_err("the other packs are missing");
    for pack in others {
        assert!(error.contains(pack.id), "{} is not in: {error}", pack.id);
    }

    for pack in others {
        download(folder.path(), pack);
    }
    let models = pack_models(folder.path()).expect("each pack is there");
    assert!(models.len() >= ryn_tts::catalog::packs().len());

    let mut files = first.files.iter().map(|f| f.name);
    let model = files.find(|name| name.ends_with(".onnx")).expect("a model");
    std::fs::remove_file(folder.path().join(first.id).join(model)).expect("remove");
    let error = pack_models(folder.path()).expect_err("a model is missing");
    assert!(error.contains(first.id), "{} is not in: {error}", first.id);
}

const GOOD: &[u8] = b"the archive of the source";

fn server(answer: &'static [u8]) -> String {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
    let url = format!(
        "http://{}/a.tar.gz",
        listener.local_addr().expect("address")
    );
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.expect("a connection");
            let mut request = [0u8; 4096];
            let _ = stream.read(&mut request);
            let _ = stream.write_all(answer);
            while stream.read(&mut request).is_ok_and(|n| n > 0) {}
        }
    });
    url
}

#[test]
fn a_damaged_archive_is_downloaded_again() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let archive = folder.path().join("download/onnxruntime.tar.gz");
    std::fs::create_dir_all(archive.parent().expect("a folder")).expect("folder");
    std::fs::write(&archive, &GOOD[..5]).expect("a partial file");
    let url = server(b"HTTP/1.1 200 OK\r\nContent-Length: 25\r\n\r\nthe archive of the source");
    let client = UreqClient::allowing_plain_http();
    let fetched = fetch(&client, &url, &ryn_hash::sha256_hex(GOOD), &archive);
    assert_eq!(fetched, Ok(()));
    assert_eq!(std::fs::read(&archive).expect("the archive"), GOOD);
}

#[test]
fn a_download_with_other_bytes_leaves_no_archive() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let archive = folder.path().join("onnxruntime.tar.gz");
    let url = server(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nportal");
    let client = UreqClient::allowing_plain_http();
    let error = fetch(&client, &url, &ryn_hash::sha256_hex(GOOD), &archive)
        .expect_err("these are other bytes");
    assert!(error.contains("SHA-256"), "{error}");
    assert!(!archive.exists());
}

#[test]
fn a_download_ends_with_an_error_if_the_server_stops_sending() {
    let url = server(b"HTTP/1.1 200 OK\r\nContent-Length: 25\r\n\r\nthe archive");
    let (send, result) = std::sync::mpsc::channel();
    let from = url.clone();
    std::thread::spawn(move || {
        let folder = tempfile::tempdir().expect("temporary folder");
        let client = UreqClient::build(false, std::time::Duration::from_millis(300));
        let archive = folder.path().join("onnxruntime.tar.gz");
        let _ = send.send(fetch(&client, &from, &ryn_hash::sha256_hex(GOOD), &archive));
    });
    let error = result
        .recv_timeout(std::time::Duration::from_secs(30))
        .expect("the download never ends")
        .expect_err("the body is not whole");
    assert!(error.contains(&url), "{error}");
}

fn source_archive(files: &[(&str, &[u8])]) -> Vec<u8> {
    let encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::none());
    let mut builder = tar::Builder::new(encoder);
    for (path, bytes) in files {
        let mut header = tar::Header::new_gnu();
        header.set_mode(if path.ends_with('/') { 0o755 } else { 0o644 });
        if path.ends_with('/') {
            header.set_entry_type(tar::EntryType::Directory);
        }
        header.set_size(bytes.len() as u64);
        builder
            .append_data(&mut header, format!("onnxruntime/{path}"), *bytes)
            .expect("an entry");
    }
    let encoder = builder.into_inner().expect("the archive");
    encoder.finish().expect("the archive")
}

#[test]
fn an_unpack_that_stops_leaves_no_source_that_a_later_build_takes() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let archive = folder.path().join("onnxruntime.tar.gz");
    let src = folder.path().join("src");
    let good = source_archive(&[
        ("", b""),
        ("tools/", b""),
        ("tools/ci_build/", b""),
        ("tools/ci_build/build.py", b"build"),
        ("cmake/", b""),
        ("cmake/CMakeLists.txt", &[b'#'; 100_000]),
    ]);
    std::fs::write(&archive, &good[..50_000]).expect("a cut archive");
    unpack(&archive, &src).expect_err("the archive is cut");

    std::fs::write(&archive, &good).expect("the archive");
    assert_eq!(unpack(&archive, &src), Ok(()));
    let list = std::fs::read(src.join("cmake/CMakeLists.txt")).expect("each file");
    assert_eq!(list.len(), 100_000);
    assert!(src.join("tools/ci_build/build.py").is_file());
}

#[cfg(unix)]
fn python(path: &Path, version_status: u8, pip_status: u8) {
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    let calls = path.with_file_name("calls");
    ryn_test_rules::script::write(
        path,
        &format!(
            "#!/bin/sh\n\
             case \"$*\" in\n\
             -c*) exit {version_status} ;;\n\
             \"-m pip\"*) exit {pip_status} ;;\n\
             \"-m venv\"*)\n\
             \x20   echo \"$*\" >>'{}'\n\
             \x20   for venv; do :; done\n\
             \x20   mkdir -p \"$venv/bin\"\n\
             \x20   printf '#!/bin/sh\\nexit 0\\n' >\"$venv/bin/python3\"\n\
             \x20   chmod 755 \"$venv/bin/python3\" ;;\n\
             esac\n",
            calls.display()
        ),
    );
}

#[cfg(unix)]
fn made_again(version_status: u8, pip_status: u8) -> bool {
    let folder = tempfile::tempdir().expect("temporary folder");
    let (path, venv) = (
        folder.path().join("path/python3"),
        folder.path().join("venv"),
    );
    python(&path, 0, 0);
    python(&venv.join("bin/python3"), version_status, pip_status);
    assert_eq!(environment(&path, &venv), Ok(venv.join("bin/python3")));
    path.with_file_name("calls").exists()
}

#[cfg(unix)]
#[test]
fn the_environment_is_made_again_if_its_python_is_too_old_or_has_no_pip() {
    assert!(made_again(1, 0), "an environment of Python 3.9 stays");
    assert!(made_again(0, 1), "an environment without pip stays");
    assert!(!made_again(0, 0), "a good environment is made again");
}

#[cfg(unix)]
#[test]
fn a_python_that_is_too_old_makes_no_environment() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let (path, venv) = (
        folder.path().join("path/python3"),
        folder.path().join("venv"),
    );
    python(&path, 1, 0);
    let error = environment(&path, &venv).expect_err("Python 3.9 cannot build");
    assert!(error.contains("3.10"), "{error}");
    assert!(!venv.exists());
}
