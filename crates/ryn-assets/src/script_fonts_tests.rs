use super::*;

use std::io;
use std::time::{Duration, Instant};

use ryn_api::fault::Fault;
use ryn_http::{Download, HttpError, Request, Response};

const FACE: &[u8] = b"the bytes of the face of a font, a little longer than a line";

const A_FOLDER_IN_PLACE_OF_THE_SETTINGS: Fault = if cfg!(windows) {
    Fault::NoAccess
} else {
    Fault::DiskError
};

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
fn each_script_of_the_app_has_files_with_an_address_under_fonts() {
    for file in crate::script_fonts_table::FILES {
        assert_eq!(file.sha256.len(), 64, "{}", file.name);
        assert_eq!(
            file.url(),
            format!("https://downloads.readwyn.com/fonts/{}", file.sha256)
        );
    }
    for script in Script::ALL {
        for serif in [false, true] {
            let families = families_of(crate::script_fonts_table::FILES, script, serif);
            assert_eq!(families.len(), 1, "{script:?}, serif {serif}: {families:?}");
        }
    }
}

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
    assert_eq!(error.message, A_FOLDER_IN_PLACE_OF_THE_SETTINGS.message());
    assert!(folder_of(&paths, Script::Tamil).exists());
    std::fs::remove_dir(&file).unwrap();
    std::fs::write(&file, kept).unwrap();
    downloads.remove(&paths, Script::Tamil).unwrap();
    let left: Vec<String> = std::fs::read_dir(paths.script_fonts_folder())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| !name.ends_with(downloads::LOCK))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[cfg(unix)]
#[test]
fn a_font_file_that_does_not_read_says_why() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    let table = table(FACE);
    let folder = folder_of(&paths, Script::Tamil);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join(table[0].name);
    std::os::unix::fs::symlink(&path, &path).unwrap();
    let state = Downloads::default().state(&paths, &table).remove(0);
    assert!(!state.ready);
    assert!(
        matches!(state.download, DictionaryState::Failed { .. }),
        "{state:?}"
    );
}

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
            message: A_FOLDER_IN_PLACE_OF_THE_SETTINGS.message()
        }
    );
}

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
    let removal = downloads::hold(&downloads::beside(&folder), &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    let host = Host::new(FACE, None);
    downloads
        .start(&paths, &table, host.clone(), Script::Tamil)
        .unwrap();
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
