use std::sync::mpsc;

use ryn_protocol::wire::{Call, Reply};

use super::*;
use crate::conn::fake;

/// An empty copy of a mounted e-reader without files. The app folder is there.
pub fn copy_in(base: &Path, kindle: bool) -> DeviceCopy {
    let name = if kindle { "Kindle" } else { "KOBOeReader" };
    let mount = base.join("mount").join(name);
    let root = base.join("copies/x").join(name);
    let app = base.join("app");
    for folder in [&mount, &root, &app] {
        fs::create_dir_all(folder).unwrap();
    }
    DeviceCopy {
        mount,
        root,
        card: None,
        on_card: false,
        hashes: BTreeMap::new(),
        server: Some(Path::new("/server/uploads").join(name)),
        backups: app.join("kobo-backups"),
        backup: None,
        kindle,
        empty: BTreeSet::new(),
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    }
}

pub fn kobo_copy(base: &Path) -> DeviceCopy {
    copy_in(base, false)
}

pub const SIDECAR: &str = "documents/Book.sdr/Book.mbp";

/// The Kindle has the folder of the books, and the copy holds the files of `recorded`.
pub fn kindle_copy(base: &Path, recorded: &[(&str, &[u8])]) -> DeviceCopy {
    let mut copy = copy_in(base, true);
    fs::create_dir(copy.mount.join("documents")).unwrap();
    copy.hashes = recorded
        .iter()
        .map(|(path, bytes)| ((*path).to_owned(), sha256_hex(bytes)))
        .collect();
    copy
}

/// A server that names `changed` for each copy, and a channel of the paths of the downloads.
pub fn wired_naming(changed: Vec<String>) -> (Wired, mpsc::Receiver<PathBuf>) {
    let (send, asked) = mpsc::channel();
    let wired = wired_with(
        move |_| changed.clone(),
        move |path| {
            let _ = send.send(path.to_owned());
            b"a book".to_vec()
        },
    );
    (wired, asked)
}

/// Each file is the server path of a copy, the path in the copy, and the bytes.
pub fn wired_holding(files: Vec<(PathBuf, String, Vec<u8>)>) -> Wired {
    let mut names: Vec<(PathBuf, String)> = files
        .iter()
        .map(|(copy, relative, _)| (copy.clone(), relative.clone()))
        .collect();
    names.sort();
    let bodies: HashMap<PathBuf, Vec<u8>> = files
        .into_iter()
        .map(|(copy, relative, body)| (copy.join(relative), body))
        .collect();
    wired_with(
        move |device| {
            names
                .iter()
                .filter(|(copy, _)| copy == device)
                .map(|(_, relative)| relative.clone())
                .collect()
        },
        move |path| bodies[path].clone(),
    )
}

fn wired_with(
    changed: impl Fn(&Path) -> Vec<String> + Send + Sync + 'static,
    body: impl Fn(&Path) -> Vec<u8> + Send + Sync + 'static,
) -> Wired {
    Wired::local(fake::serve(move |call, _| match call {
        Call::DeviceChanges { device } => {
            let changed = serde_json::json!(changed(&device));
            (Reply::Ok(changed), Vec::new())
        }
        Call::GetFile { path } => (Reply::Ok(serde_json::Value::Null), body(&path)),
        _ => (Reply::Ok(serde_json::Value::Null), Vec::new()),
    }))
}
