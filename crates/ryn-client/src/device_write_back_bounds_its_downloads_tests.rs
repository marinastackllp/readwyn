use super::*;

pub(super) fn kobo_copy(base: &Path) -> DeviceCopy {
    let mount = base.join("mount").join("KOBOeReader");
    let root = base.join("copies").join("x").join("device");
    fs::create_dir_all(&mount).unwrap();
    fs::create_dir_all(&root).unwrap();
    DeviceCopy {
        mount,
        root,
        card: None,
        on_card: false,
        hashes: BTreeMap::new(),
        server: Some(PathBuf::from("/server/uploads/KOBOeReader")),
        backups: base.join("backups"),
        backup: None,
        kindle: false,
        empty: Default::default(),
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    }
}

type Answer<T> = Box<dyn Fn(&Path) -> T + Send + Sync>;

struct Answers {
    changed: Answer<Vec<String>>,
    body: Answer<Vec<u8>>,
}

fn serve(
    stream: std::net::TcpStream,
    answers: &Answers,
    asked: std::sync::mpsc::Sender<PathBuf>,
) -> std::io::Result<()> {
    use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};
    stream.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;
    let (read, write) = crate::conn::fake::tls(stream, "other")?;
    let mut read = std::io::BufReader::new(read);
    let mut write = std::io::BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = crate::conn::fake::greeting("other", "Other Mac");
    write_frame(&mut write, &greeting, &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: ryn_api::Level::Admin,
        },
        &[],
    )?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        match call {
            Call::DeviceChanges { device } => {
                let changed = (answers.changed)(&device);
                write_frame(&mut write, &Reply::Ok(serde_json::json!(changed)), &[])?;
            }
            Call::GetFile { path } => {
                let body = (answers.body)(&path);
                let _ = asked.send(path);
                write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &body)?;
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

pub(super) fn wired_naming(changed: Vec<String>) -> (Wired, std::sync::mpsc::Receiver<PathBuf>) {
    wired_with(Answers {
        changed: Box::new(move |_| changed.clone()),
        body: Box::new(|_| b"a book".to_vec()),
    })
}

pub(super) fn wired_holding(files: Vec<(PathBuf, String, Vec<u8>)>) -> Wired {
    let mut names: Vec<(PathBuf, String)> = files
        .iter()
        .map(|(copy, relative, _)| (copy.clone(), relative.clone()))
        .collect();
    names.sort();
    let bodies: HashMap<PathBuf, Vec<u8>> = files
        .into_iter()
        .map(|(copy, relative, body)| (copy.join(relative), body))
        .collect();
    let answers = Answers {
        changed: Box::new(move |device| {
            names
                .iter()
                .filter(|(copy, _)| copy == device)
                .map(|(_, relative)| relative.clone())
                .collect()
        }),
        body: Box::new(move |path| bodies[path].clone()),
    };
    wired_with(answers).0
}

fn wired_with(answers: Answers) -> (Wired, std::sync::mpsc::Receiver<PathBuf>) {
    let answers = std::sync::Arc::new(answers);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (asked_tx, asked_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let answers = answers.clone();
            let asked = asked_tx.clone();
            std::thread::spawn(move || {
                let _ = serve(stream, &answers, asked);
            });
        }
    });
    let pool = crate::conn::Pool::new(
        crate::conn::Endpoint::Tcp(address),
        crate::conn::Identity {
            mac_id: "mac-a".into(),
            mac_name: "Mac A".into(),
        },
        Some(crate::conn::fake::paired("other")),
    );
    (Wired::local(pool), asked_rx)
}

#[test]
fn sec_the_write_back_downloads_each_named_path_once() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let (wired, asked) = wired_naming(vec!["Books/New.epub".to_owned(); 50]);
    copy.write_back(&wired).unwrap();
    assert_eq!(asked.try_iter().count(), 1);
    assert_eq!(
        fs::read(copy.mount.join("Books/New.epub")).unwrap(),
        b"a book"
    );
}

#[test]
fn sec_the_downloads_of_a_write_back_stop_at_their_budget() {
    let base = tempfile::tempdir().unwrap();
    let staging = base.path().join("staging");
    let (wired, asked) = wired_naming(vec!["Books/A.epub".to_owned(), "Books/B.epub".to_owned()]);
    let server = PathBuf::from("/server/uploads/KOBOeReader");
    let result = wired.device_changes(&server, &staging, 8, |_| true);
    assert!(result.is_err(), "{result:?}");
    assert!(asked.try_iter().count() <= 2);
    let staging = base.path().join("staging-2");
    let changes = wired
        .device_changes(&server, &staging, 12, |_| true)
        .unwrap();
    assert_eq!(changes.len(), 2);
}

#[test]
fn the_write_back_leaves_no_downloaded_body_behind() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let (wired, _asked) = wired_naming(vec!["Books/New.epub".to_owned()]);
    copy.write_back(&wired).unwrap();
    let staged = staging_root(&copy.backups);
    let left = fs::read_dir(&staged).map(|d| d.count()).unwrap_or(0);
    assert_eq!(left, 0, "{}", staged.display());
}
