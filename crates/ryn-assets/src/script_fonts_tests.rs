use super::*;

use std::io;
use std::time::{Duration, Instant};

use ryn_http::{Download, HttpError, Request, Response};

const FACE: &[u8] = b"the bytes of the face of a font, a little longer than a line";

fn sha(bytes: &[u8]) -> &'static str {
    Box::leak(ryn_hash::sha256_hex(bytes).into_boxed_str())
}

fn table(bytes: &[u8]) -> Vec<FontFile> {
    vec![FontFile {
        script: Script::Tamil,
        name: "NotoSansTamil.ttf",
        family: "Noto Sans Tamil",
        serif: false,
        size: bytes.len() as u64,
        sha256: sha(bytes),
    }]
}

/// A body that gives `cut` bytes and then fails, as a lost connection does.
struct Cut {
    data: io::Cursor<Vec<u8>>,
    left: usize,
}

impl Read for Cut {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.left == 0 {
            return Err(io::Error::new(io::ErrorKind::ConnectionReset, "lost"));
        }
        let n = buffer.len().min(self.left);
        let n = self.data.read(&mut buffer[..n])?;
        self.left -= n;
        Ok(n)
    }
}

/// A host that sends `body`. The first request without a range loses the connection after
/// `cut` bytes, if `cut` is set. A range request gets the rest with 206. It records the
/// `Range` header of each request.
struct Host {
    body: Vec<u8>,
    cut: Mutex<Option<usize>>,
    ranges: Mutex<Vec<Option<String>>>,
}

impl Host {
    fn new(body: &[u8], cut: Option<usize>) -> Arc<Host> {
        Arc::new(Host {
            body: body.to_vec(),
            cut: Mutex::new(cut),
            ranges: Mutex::new(Vec::new()),
        })
    }
}

impl ryn_http::HttpClient for Host {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, Vec::new()))
    }

    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        let range = request.header_value("Range").map(str::to_owned);
        self.ranges.lock().push(range.clone());
        if let Some(range) = range {
            let from: usize = range
                .trim_start_matches("bytes=")
                .trim_end_matches('-')
                .parse()
                .unwrap();
            let rest = self.body[from..].to_vec();
            return Ok(Download {
                status: 206,
                length: Some(rest.len() as u64),
                content_range: Some(format!(
                    "bytes {from}-{}/{}",
                    self.body.len() - 1,
                    self.body.len()
                )),
                body: Box::new(io::Cursor::new(rest)),
            });
        }
        let body: Box<dyn Read + Send> = match self.cut.lock().take() {
            Some(cut) => Box::new(Cut {
                data: io::Cursor::new(self.body.clone()),
                left: cut,
            }),
            None => Box::new(io::Cursor::new(self.body.clone())),
        };
        Ok(Download {
            status: 200,
            length: Some(self.body.len() as u64),
            content_range: None,
            body,
        })
    }
}

/// Waits until the download of Tamil is not running.
fn settled(downloads: &Downloads, paths: &Paths, table: &[FontFile]) -> ScriptFont {
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        let state = downloads.state(paths, table).remove(0);
        if !matches!(
            state.download,
            DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
        ) {
            return state;
        }
        assert!(Instant::now() < end, "the download did not end");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_download_that_stops_in_the_middle_goes_on_from_where_it_stopped() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let table = table(FACE);
    let downloads = Downloads::default();
    let host = Host::new(FACE, Some(20));
    downloads
        .start(&paths, &table, host.clone(), Script::Tamil)
        .unwrap();
    let first = settled(&downloads, &paths, &table);
    assert!(
        matches!(first.download, DictionaryState::Failed { .. }),
        "{first:?}"
    );
    assert!(!first.ready);
    let part = folder_of(&paths, Script::Tamil).join("NotoSansTamil.ttf.part");
    assert_eq!(std::fs::read(&part).unwrap(), &FACE[..20]);

    downloads
        .start(&paths, &table, host.clone(), Script::Tamil)
        .unwrap();
    let second = settled(&downloads, &paths, &table);
    assert!(second.ready, "{second:?}");
    assert_eq!(
        *host.ranges.lock(),
        vec![None, Some("bytes=20-".to_owned())]
    );
    assert_eq!(faces_in(&paths, &table, Script::Tamil), vec![FACE.to_vec()]);
    // The user downloaded the font to use it.
    assert_eq!(second.used, Some(ScriptFontUse::Readwyn));
}

#[test]
fn a_file_with_a_wrong_hash_is_never_used() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let other: Vec<u8> = FACE.iter().map(|b| b ^ 1).collect();
    let table = table(FACE);
    let downloads = Downloads::default();
    downloads
        .start(&paths, &table, Host::new(&other, None), Script::Tamil)
        .unwrap();
    let state = settled(&downloads, &paths, &table);
    assert!(
        matches!(state.download, DictionaryState::Failed { .. }),
        "{state:?}"
    );
    assert!(!state.ready);
    assert!(faces_in(&paths, &table, Script::Tamil).is_empty());
    assert!(
        !folder_of(&paths, Script::Tamil)
            .join("NotoSansTamil.ttf")
            .exists()
    );
    assert_eq!(state.used, None);
}

#[test]
fn a_font_file_that_changed_after_its_check_is_not_used() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let table = table(FACE);
    let downloads = Downloads::default();
    downloads
        .start(&paths, &table, Host::new(FACE, None), Script::Tamil)
        .unwrap();
    assert!(settled(&downloads, &paths, &table).ready);
    let file = folder_of(&paths, Script::Tamil).join("NotoSansTamil.ttf");
    let other: Vec<u8> = FACE.iter().map(|b| b ^ 1).collect();
    std::fs::write(&file, &other).unwrap();
    // The note of the check still names the pinned hash, but the bytes changed.
    assert!(faces_in(&paths, &table, Script::Tamil).is_empty());
}

#[test]
fn remove_deletes_the_files_of_the_script_and_its_choice() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let table = table(FACE);
    let downloads = Downloads::default();
    downloads
        .start(&paths, &table, Host::new(FACE, None), Script::Tamil)
        .unwrap();
    assert!(settled(&downloads, &paths, &table).ready);
    let other = paths.script_fonts_folder().join(Script::Korean.id());
    std::fs::create_dir_all(&other).unwrap();

    downloads.remove(&paths, Script::Tamil).unwrap();
    assert!(!folder_of(&paths, Script::Tamil).exists());
    assert!(other.exists(), "the fonts of the other scripts stay");
    let state = downloads.state(&paths, &table).remove(0);
    assert!(!state.ready);
    assert_eq!(state.used, None);
    // A second remove finds nothing and is fine.
    downloads.remove(&paths, Script::Tamil).unwrap();
}

#[test]
fn a_script_without_files_has_no_font() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    assert!(!ready_in(&paths, &[], Script::Japanese));
    assert_eq!(size_of(&table(FACE), Script::Japanese), 0);
    assert_eq!(size_of(&table(FACE), Script::Tamil), FACE.len() as u64);
}

#[test]
fn each_file_of_the_table_of_the_app_has_an_address_under_fonts() {
    for file in crate::script_fonts_table::FILES {
        assert_eq!(file.sha256.len(), 64, "{}", file.name);
        assert!(file.url().ends_with(&format!("/fonts/{}", file.sha256)));
    }
    for script in Script::ALL {
        let _ = size_of(crate::script_fonts_table::FILES, script);
    }
}

/// Settings that do not read: the removal fails with the fault, and the font stays with its
/// choice. A removal leaves only the lock of the downloads beside the folder of the font.
#[test]
fn remove_with_settings_that_do_not_read_keeps_the_font() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let table = table(FACE);
    let downloads = Downloads::default();
    downloads
        .start(&paths, &table, Host::new(FACE, None), Script::Tamil)
        .unwrap();
    assert!(settled(&downloads, &paths, &table).ready);
    let file = paths.settings_file();
    let kept = std::fs::read(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    let error = downloads.remove(&paths, Script::Tamil).unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::DiskError.message());
    assert!(folder_of(&paths, Script::Tamil).exists());
    std::fs::remove_dir(&file).unwrap();
    std::fs::write(&file, kept).unwrap();
    downloads.remove(&paths, Script::Tamil).unwrap();
    // Only the lock of the downloads stays beside the folder of the font.
    let left: Vec<String> = std::fs::read_dir(paths.script_fonts_folder())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| !name.ends_with(downloads::LOCK))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

/// A font file that does not read: the state says why, the font is not silently missing.
#[cfg(unix)]
#[test]
fn a_font_file_that_does_not_read_says_why() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    let table = table(FACE);
    let folder = folder_of(&paths, Script::Tamil);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join(table[0].name);
    // A link to itself: each open of it fails.
    std::os::unix::fs::symlink(&path, &path).unwrap();
    let state = Downloads::default().state(&paths, &table).remove(0);
    assert!(!state.ready);
    assert!(
        matches!(state.download, DictionaryState::Failed { .. }),
        "{state:?}"
    );
}

/// If the app folder is gone, the state of a font says so.
#[test]
fn a_font_in_an_app_folder_that_is_gone_says_why() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    let table = table(FACE);
    let state = Downloads::default().state(&paths, &table).remove(0);
    assert_eq!(
        state.download,
        DictionaryState::Failed {
            message: ryn_api::fault::Fault::FolderGone.message()
        }
    );
}

/// A choice of the downloaded font that the settings cannot keep: the download says why, and
/// does not say that it worked.
#[test]
fn a_choice_that_is_not_saved_fails_the_download() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    std::fs::create_dir(paths.settings_file()).unwrap();
    let table = table(FACE);
    let downloads = Downloads::default();
    downloads
        .start(&paths, &table, Host::new(FACE, None), Script::Tamil)
        .unwrap();
    let state = settled(&downloads, &paths, &table);
    assert!(state.ready);
    assert_eq!(
        state.download,
        DictionaryState::Failed {
            message: ryn_api::fault::Fault::DiskError.message()
        }
    );
}

/// A start whose files are all there still checks them under the lock of the downloads. If a
/// removal took the files meanwhile, the start downloads them again, and saves the choice
/// only with them.
#[test]
fn a_start_after_a_removal_that_took_the_files_downloads_them_again() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let table = table(FACE);
    let downloads = Downloads::default();
    downloads
        .start(&paths, &table, Host::new(FACE, None), Script::Tamil)
        .unwrap();
    assert!(settled(&downloads, &paths, &table).ready);
    let folder = folder_of(&paths, Script::Tamil);
    // The removal of a second copy of the app holds the lock.
    let removal = downloads::hold(&downloads::beside(&folder), &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    let host = Host::new(FACE, None);
    // The start returns at once: its download waits for the lock on its own thread, and
    // checks the files only once it holds the lock.
    downloads
        .start(&paths, &table, host.clone(), Script::Tamil)
        .unwrap();
    // The removal takes the choice and the files, then frees the lock.
    let mut stored = config::Settings::read(&paths).unwrap();
    stored.script_fonts.remove(Script::Tamil.id());
    stored.save(&paths, &[]).unwrap();
    std::fs::rename(&folder, home.path().join("removed")).unwrap();
    drop(removal);
    let state = settled(&downloads, &paths, &table);
    assert!(state.ready, "{state:?}");
    assert_eq!(state.used, Some(ScriptFontUse::Readwyn));
    assert_eq!(host.ranges.lock().len(), 1, "the files downloaded again");
}
