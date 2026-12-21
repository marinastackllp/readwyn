use super::*;

fn sum(c: char) -> String {
    c.to_string().repeat(64)
}

#[test]
fn the_sums_of_sha256sum_and_of_the_manifest_are_sums_by_absolute_path() {
    let text = format!(
        "{a}  work/readwyn/Cargo.toml\n{b} /var/target-windows/x.exe\r\n\u{feff}{c} *var/y.exe\nnot a sum line\n",
        a = sum('a'),
        b = sum('b'),
        c = sum('c')
    );
    let sums = parse_sums(&text);
    assert_eq!(sums.len(), 3);
    assert_eq!(sums["/work/readwyn/Cargo.toml"], sum('a'));
    assert_eq!(sums["/var/target-windows/x.exe"], sum('b'));
    assert_eq!(sums["/var/y.exe"], sum('c'));
    assert_eq!(parse_sums(&render_sums(&sums)), sums);
}

#[test]
fn a_copy_sends_the_changed_files_and_removes_only_below_a_complete_folder() {
    let old: Sums = [
        ("/work/readwyn/a.rs", 'a'),
        ("/work/readwyn/gone.rs", 'b'),
        ("/var/target-windows/old.exe", 'c'),
        ("/work/readwyn/same.rs", 'd'),
    ]
    .into_iter()
    .map(|(p, c)| (p.to_owned(), sum(c)))
    .collect();
    let new: Sums = [
        ("/work/readwyn/a.rs", 'e'),
        ("/work/readwyn/same.rs", 'd'),
        ("/work/readwyn/new.rs", 'f'),
    ]
    .into_iter()
    .map(|(p, c)| (p.to_owned(), sum(c)))
    .collect();
    let plan = plan(&old, &new, &["/work/readwyn/"]);
    assert_eq!(plan.send, ["/work/readwyn/a.rs", "/work/readwyn/new.rs"]);
    // The program of an earlier build stays: the copy names no whole target folder.
    assert_eq!(plan.remove, ["/work/readwyn/gone.rs"]);
}

#[test]
fn the_vm_makes_each_folder_of_the_files_first() {
    let dirs = folders(&[
        "/var/target-windows/x86_64-pc-windows-msvc/debug/deps/a.exe".to_owned(),
        "/var/target-windows/x86_64-pc-windows-msvc/debug/deps/b.exe".to_owned(),
        "/work/readwyn/Cargo.toml".to_owned(),
    ]);
    assert_eq!(
        dirs,
        [
            r"C:\var\target-windows\x86_64-pc-windows-msvc\debug\deps",
            r"C:\work\readwyn",
        ]
    );
}

#[test]
fn each_copy_has_its_own_port_and_files() {
    let a = Copy::new(4242, 100);
    let b = Copy::new(4243, 100);
    assert_ne!(a.port, b.port);
    assert_ne!(a.tag, b.tag);
    assert!((COPY_PORTS.0..COPY_PORTS.1).contains(&a.port));
    assert!(a.tag.starts_with(TAG_PREFIX));
    assert!(STOP_OLD_COPIES.contains(TAG_PREFIX));
}

#[test]
fn the_server_sends_an_http_answer_with_the_length_of_the_tar_file() {
    let copy = Copy::new(7, 1);
    let serve = copy.serve_script();
    assert!(serve.contains("HTTP/1.0 200 OK"), "{serve}");
    assert!(serve.contains("Content-Length"), "{serve}");
    assert!(
        serve.contains(&format!("nc -N -l {}", copy.port)),
        "{serve}"
    );
    assert!(serve.contains("setsid"), "{serve}");
    let pack = copy.pack_script();
    assert!(
        pack.contains(&format!("-T /tmp/{}.send", copy.tag)),
        "{pack}"
    );
    let stop = copy.stop_script();
    assert!(stop.contains(&format!("/tmp/{}.tar", copy.tag)), "{stop}");
}

#[test]
fn the_vm_unpacks_only_a_whole_stream_and_removes_after_the_unpack() {
    let copy = Copy::new(7, 1);
    let receive = copy.receive_script("10.0.0.2", &sum('a'));
    assert!(
        receive.contains(&format!("http://10.0.0.2:{}/", copy.port)),
        "{receive}"
    );
    let check = receive.find("Get-FileHash").unwrap_or(usize::MAX);
    let unpack = receive.find("tar.exe -xmf").unwrap_or(0);
    let remove = receive.find("Remove-Item -LiteralPath").unwrap_or(0);
    assert!(check < unpack && unpack < remove, "{receive}");
    assert!(receive.contains(&sum('a')), "{receive}");
}

#[test]
fn the_sum_of_a_stream_is_the_first_word_of_64_hex_digits() {
    assert_eq!(
        stream_sum(&format!("{}  /tmp/x.tar\n", sum('a'))),
        Some(sum('a'))
    );
    assert_eq!(stream_sum("tar: warning\n"), None);
}
