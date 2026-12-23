use super::*;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// An ar archive with the members in this order, as `dpkg-deb` writes a .deb.
fn ar(members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = b"!<arch>\n".to_vec();
    for (name, body) in members {
        let header = format!(
            "{:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n",
            format!("{name}/"),
            0,
            0,
            0,
            100644,
            body.len()
        );
        assert_eq!(header.len(), 60);
        out.extend_from_slice(header.as_bytes());
        out.extend_from_slice(body);
        if body.len() % 2 == 1 {
            out.push(b'\n');
        }
    }
    out
}

/// A tar archive: a folder, a file with the mode 0o4775, and a symbolic link.
fn sample_tar() -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    let mut dir = tar::Header::new_gnu();
    dir.set_entry_type(tar::EntryType::Directory);
    dir.set_mode(0o755);
    dir.set_mtime(1_600_000_000);
    dir.set_size(0);
    builder
        .append_data(&mut dir, "./usr/lib/", std::io::empty())
        .unwrap();
    let mut file = tar::Header::new_gnu();
    file.set_mode(0o4775);
    file.set_mtime(1_600_000_000);
    file.set_size(5);
    builder
        .append_data(&mut file, "./usr/lib/libx.so.1", &b"hello"[..])
        .unwrap();
    let mut link = tar::Header::new_gnu();
    link.set_entry_type(tar::EntryType::Symlink);
    link.set_mode(0o777);
    link.set_size(0);
    builder
        .append_link(&mut link, "./usr/lib/libx.so", "libx.so.1")
        .unwrap();
    builder.into_inner().unwrap()
}

#[cfg(unix)]
fn check_sample(target: &Path) {
    let lib = target.join("usr/lib");
    assert_eq!(std::fs::read(lib.join("libx.so.1")).unwrap(), b"hello");
    let mode = std::fs::metadata(lib.join("libx.so.1"))
        .unwrap()
        .permissions()
        .mode();
    // No set-user-ID bit, no write for the group and others.
    assert_eq!(mode & 0o7777, 0o755);
    assert_eq!(
        std::fs::read_link(lib.join("libx.so")).unwrap(),
        Path::new("libx.so.1")
    );
}

#[test]
fn the_index_keeps_the_last_file_of_each_package() {
    let mut found = HashMap::new();
    index_text(
        "Package: libfoo1\nVersion: 1\nFilename: pool/main/f/foo/libfoo1_1_arm64.deb\n\
         Description: foo\n with: a continuation line\n\n\
         Package: libbar\nFilename: pool/main/b/bar/libbar_2_arm64.deb\n",
        &mut found,
    );
    index_text(
        "Package: libfoo1\nFilename: pool/main/f/foo/libfoo1_1.1_arm64.deb\n\n\
         Package: nofile\nVersion: 3\n",
        &mut found,
    );
    assert_eq!(found["libfoo1"], "pool/main/f/foo/libfoo1_1.1_arm64.deb");
    assert_eq!(found["libbar"], "pool/main/b/bar/libbar_2_arm64.deb");
    assert!(!found.contains_key("nofile"));
    assert!(!found.contains_key(" with"));
}

#[test]
fn the_ar_members_come_in_order_with_their_padding() {
    let deb = ar(&[
        ("debian-binary", b"2.0\n"),
        ("control.tar.zst", b"abc"),
        ("data.tar", b"xyz!"),
    ]);
    let members = ar_members(&deb).unwrap();
    let names: Vec<&str> = members.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["debian-binary", "control.tar.zst", "data.tar"]);
    assert_eq!(members[1].1, b"abc");
    assert_eq!(members[2].1, b"xyz!");
}

#[test]
fn a_file_that_is_not_an_ar_archive_fails() {
    assert!(ar_members(b"PK\x03\x04 not a deb").is_err());
}

#[cfg(unix)]
#[test]
fn the_data_unpacks_from_each_compression() {
    let tar = sample_tar();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&tar).unwrap();
    let gz = gz.finish().unwrap();
    let mut xz =
        lzma_rust2::XzWriter::new(Vec::new(), lzma_rust2::XzOptions::with_preset(6)).unwrap();
    xz.write_all(&tar).unwrap();
    let xz = xz.finish().unwrap();
    let zst =
        ruzstd::encoding::compress_to_vec(&tar[..], ruzstd::encoding::CompressionLevel::Fastest);
    for (name, body) in [
        ("data.tar", tar.clone()),
        ("data.tar.gz", gz),
        ("data.tar.xz", xz),
        ("data.tar.zst", zst),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let deb = ar(&[
            ("debian-binary", b"2.0\n"),
            ("control.tar.xz", b"ignored"),
            (name, &body),
        ]);
        extract(&deb, dir.path()).unwrap();
        check_sample(dir.path());
        assert!(!dir.path().join("control").exists(), "{name}");
    }
}

#[test]
fn a_later_package_replaces_a_file() {
    let dir = tempfile::tempdir().unwrap();
    extract(&ar(&[("data.tar", &sample_tar())]), dir.path()).unwrap();
    let mut builder = tar::Builder::new(Vec::new());
    let mut file = tar::Header::new_gnu();
    file.set_mode(0o644);
    file.set_size(3);
    builder
        .append_data(&mut file, "./usr/lib/libx.so.1", &b"new"[..])
        .unwrap();
    extract(
        &ar(&[("data.tar", &builder.into_inner().unwrap())]),
        dir.path(),
    )
    .unwrap();
    assert_eq!(
        std::fs::read(dir.path().join("usr/lib/libx.so.1")).unwrap(),
        b"new"
    );
}

#[test]
fn a_member_outside_the_target_fails() {
    let mut header = [0u8; 512];
    header[..13].copy_from_slice(b"../escape.txt");
    let mut tar_header = tar::Header::from_byte_slice(&header).clone();
    tar_header.set_entry_type(tar::EntryType::Regular);
    tar_header.set_mode(0o644);
    tar_header.set_size(1);
    tar_header.set_cksum();
    let mut tar = tar_header.as_bytes().to_vec();
    tar.extend_from_slice(&[b'x'; 512]);
    tar.extend_from_slice(&[0; 1024]);
    let dir = tempfile::tempdir().unwrap();
    let inner = dir.path().join("root");
    std::fs::create_dir(&inner).unwrap();
    assert!(extract(&ar(&[("data.tar", &tar)]), &inner).is_err());
    assert!(!dir.path().join("escape.txt").exists());
}

#[test]
fn the_directories_get_the_time_of_the_archive() {
    let dir = tempfile::tempdir().unwrap();
    extract(&ar(&[("data.tar", &sample_tar())]), dir.path()).unwrap();
    let modified = std::fs::metadata(dir.path().join("usr/lib"))
        .unwrap()
        .modified()
        .unwrap();
    assert_eq!(
        modified,
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000)
    );
}

#[test]
fn the_architectures_have_their_debian_names_and_mirrors() {
    assert_eq!(arch_name("amd64"), "x86_64");
    assert_eq!(arch_name("arm64"), "aarch64");
    assert_eq!(arch_name("aarch64"), "aarch64");
    assert_eq!(
        mirror("x86_64"),
        Some(("amd64", "http://archive.ubuntu.com/ubuntu"))
    );
    assert_eq!(
        mirror("aarch64"),
        Some(("arm64", "http://ports.ubuntu.com/ubuntu-ports"))
    );
    assert_eq!(mirror("riscv64"), None);
}

#[test]
fn an_old_sysroot_is_set_aside() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("aarch64");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("a"), "1").unwrap();
    set_aside(&target).unwrap();
    assert!(!target.exists());
    assert_eq!(
        std::fs::read_to_string(dir.path().join("aarch64.old/a")).unwrap(),
        "1"
    );
    // A second old copy goes into the first one.
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("b"), "2").unwrap();
    set_aside(&target).unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.path().join("aarch64.old/aarch64/b")).unwrap(),
        "2"
    );
}

#[cfg(unix)]
#[test]
fn the_fetch_reads_the_three_suites_and_unpacks_every_package() {
    let dir = tempfile::tempdir().unwrap();
    let mut asked = Vec::new();
    let tar = sample_tar();
    let deb = ar(&[("data.tar", &tar)]);
    let target = fetch_with("aarch64", dir.path(), &["libx"], |url| {
        asked.push(url.to_string());
        if url.ends_with("Packages.xz") {
            let text = if url.contains("/jammy-updates/") {
                "Package: libx\nFilename: pool/main/x/libx_2_arm64.deb\n"
            } else {
                "Package: libx\nFilename: pool/main/x/libx_1_arm64.deb\n"
            };
            let mut xz =
                lzma_rust2::XzWriter::new(Vec::new(), lzma_rust2::XzOptions::with_preset(1))
                    .unwrap();
            xz.write_all(text.as_bytes()).unwrap();
            Ok(xz.finish().unwrap())
        } else {
            Ok(deb.clone())
        }
    })
    .unwrap();
    assert_eq!(target, dir.path().join("aarch64"));
    check_sample(&target);
    let base = "http://ports.ubuntu.com/ubuntu-ports";
    assert_eq!(
        asked,
        [
            format!("{base}/dists/jammy/main/binary-arm64/Packages.xz"),
            format!("{base}/dists/jammy-updates/main/binary-arm64/Packages.xz"),
            format!("{base}/dists/jammy-security/main/binary-arm64/Packages.xz"),
            // jammy-security comes last and names version 1 again.
            format!("{base}/pool/main/x/libx_1_arm64.deb"),
        ]
    );
}

#[test]
fn a_missing_package_fails() {
    let dir = tempfile::tempdir().unwrap();
    let error = fetch_with("x86_64", dir.path(), &["libnone"], |_| {
        let mut xz =
            lzma_rust2::XzWriter::new(Vec::new(), lzma_rust2::XzOptions::with_preset(1)).unwrap();
        xz.write_all(b"Package: other\nFilename: pool/o.deb\n")
            .unwrap();
        Ok(xz.finish().unwrap())
    })
    .unwrap_err();
    assert_eq!(error, "no package libnone for amd64");
}

/// A release of ONNX Runtime as Microsoft packs it: the library, its links, and the
/// licence files, under one folder.
fn onnxruntime_tgz(body: &[u8]) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    let mut add = |path: &str, data: &[u8]| {
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_size(data.len() as u64);
        builder.append_data(&mut header, path, data).unwrap();
    };
    add("onnxruntime-linux-x64-1.31.0/LICENSE", b"MIT");
    add(
        "onnxruntime-linux-x64-1.31.0/ThirdPartyNotices.txt",
        b"notices",
    );
    add(
        "onnxruntime-linux-x64-1.31.0/lib/libonnxruntime.so.1.31.0",
        body,
    );
    add(
        "onnxruntime-linux-x64-1.31.0/include/onnxruntime_c_api.h",
        b"header",
    );
    let tar = builder.into_inner().unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&tar).unwrap();
    gz.finish().unwrap()
}

#[test]
fn onnx_runtime_keeps_the_library_and_its_licences() {
    let dir = tempfile::tempdir().unwrap();
    let tgz = onnxruntime_tgz(b"ELF");
    onnxruntime_files(&tgz, dir.path()).unwrap();
    let folder = dir.path().join("onnxruntime");
    assert_eq!(
        std::fs::read(folder.join("libonnxruntime.so")).unwrap(),
        b"ELF"
    );
    assert_eq!(std::fs::read(folder.join("LICENSE")).unwrap(), b"MIT");
    assert!(folder.join("ThirdPartyNotices.txt").is_file());
    assert!(!folder.join("onnxruntime_c_api.h").exists());
    assert!(onnxruntime_files(b"not gzip", dir.path()).is_err());
    assert_eq!(
        onnxruntime_release("x86_64").map(|r| r.1),
        Some(ONNXRUNTIME_X64_SHA256)
    );
    assert!(onnxruntime_release("riscv64").is_none());
}

/// Reads one request of `client` to the end of its header. `false`: the client closed the
/// connection.
fn read_request(client: &TcpStream) -> bool {
    BufReader::new(client)
        .lines()
        .map_while(|line| line.ok())
        .any(|line| line.is_empty())
}

/// A mirror closes an idle connection after 1 s to 5 s. If the next request is on its way
/// at that moment, the client gets the end of the connection in place of an answer. This
/// server does the same with each second request of a connection.
#[test]
fn a_download_does_not_fail_when_the_server_closes_the_idle_connection_of_the_last_one() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let url = format!("http://{}/Packages.xz", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let mut client = client.unwrap();
            if read_request(&client) {
                client
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nindex")
                    .unwrap();
                read_request(&client);
            }
        }
    });
    let agent = agent();
    for _ in 0..3 {
        assert_eq!(download(&agent, &url), Ok(b"index".to_vec()));
    }
}
