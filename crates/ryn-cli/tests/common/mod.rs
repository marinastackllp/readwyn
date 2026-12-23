//! A home of its own for each test: a real `Core` with fake services, and the CLI run on it as
//! the program runs it, without a process.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{BookSpec, epub};
use serde_json::Value;

pub struct Home {
    pub dir: tempfile::TempDir,
    pub core: Arc<Core>,
}

/// What one run of the CLI gave.
pub struct Run {
    pub code: i32,
    /// The standard output as text. `bytes` holds it as it is, for an image.
    pub stdout: String,
    pub bytes: Vec<u8>,
    pub stderr: String,
}

impl Run {
    /// The JSON of the output. Fails the test if the run failed or printed no JSON.
    pub fn json(&self) -> Value {
        assert_eq!(
            self.code, 0,
            "the run failed: {}{}",
            self.stdout, self.stderr
        );
        serde_json::from_str(&self.stdout)
            .unwrap_or_else(|e| panic!("no JSON ({e}): {}", self.stdout))
    }

    /// The JSON of the error on the standard error.
    pub fn error(&self) -> Value {
        assert_ne!(self.code, 0, "the run did not fail: {}", self.stdout);
        serde_json::from_str(&self.stderr)
            .unwrap_or_else(|e| panic!("no JSON error ({e}): {}", self.stderr))
    }
}

/// A standard output that takes nothing, as a file on a full disk or a closed pipe.
struct NoOutput(std::io::ErrorKind);

impl std::io::Write for NoOutput {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(self.0.into())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Err(self.0.into())
    }
}

impl Home {
    pub fn new() -> Home {
        Home::with_clock(Arc::new(ryn_store::SystemClock))
    }

    /// A home whose core reads the time from `clock`.
    pub fn with_clock(clock: Arc<dyn ryn_store::Clock>) -> Home {
        let http = Arc::new(ryn_http::FakeHttp::new());
        Home::with_services(clock, http, false, ryn_dict::Dictionaries::default())
    }

    /// A home whose core asks Open Library and Google Books through `http`.
    pub fn with_metadata_sources(http: Arc<dyn ryn_http::HttpClient>) -> Home {
        let clock = Arc::new(ryn_store::SystemClock);
        Home::with_services(clock, http, true, ryn_dict::Dictionaries::default())
    }

    pub fn with_dictionaries(dictionaries: ryn_dict::Dictionaries) -> Home {
        let http = Arc::new(ryn_http::FakeHttp::new());
        Home::with_services(Arc::new(ryn_store::SystemClock), http, false, dictionaries)
    }

    fn with_services(
        clock: Arc<dyn ryn_store::Clock>,
        http: Arc<dyn ryn_http::HttpClient>,
        sources: bool,
        dictionaries: ryn_dict::Dictionaries,
    ) -> Home {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(dir.path());
        // The e-readers of a test are in a folder of its own: never a device of the computer.
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        let core = Core::new(
            paths,
            Services {
                clock,
                secrets: Arc::new(MemorySecrets::default()),
                http: http.clone(),
                metadata_sources: if sources {
                    ryn_core::default_metadata_sources(http.clone(), None)
                } else {
                    Vec::new()
                },
                sync_services: ryn_core::default_sync_services(
                    http,
                    ryn_sync::DeveloperKey {
                        key: "k".into(),
                        secret: "s".into(),
                    },
                ),
                dictionaries,
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap();
        // The server gives a new home its first library when it takes the libraries.
        core.ensure_a_library().unwrap();
        Home {
            dir,
            core: Arc::new(core),
        }
    }

    /// Runs `readwyn-cli ARGS` on this home.
    pub fn run(&self, args: &[&str]) -> Run {
        self.run_with(&ryn_cli::Env::default(), args)
    }

    pub fn run_with(&self, env: &ryn_cli::Env, args: &[&str]) -> Run {
        run_on(self.core.as_ref(), env, args)
    }

    /// Runs `readwyn-cli ARGS` while each write to the standard output fails with `kind`.
    pub fn run_without_output(&self, kind: std::io::ErrorKind, args: &[&str]) -> Run {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let mut stderr = Vec::new();
        let env = ryn_cli::Env::default();
        let out = &mut NoOutput(kind);
        let code = ryn_cli::run(self.core.as_ref(), &env, &args, out, &mut stderr);
        Run {
            code,
            stdout: String::new(),
            bytes: Vec::new(),
            stderr: String::from_utf8(stderr).unwrap(),
        }
    }

    /// Writes an EPUB of `spec` into the home and returns its path.
    pub fn book_file(&self, spec: &BookSpec) -> PathBuf {
        let name: String = spec
            .title
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let path = self.dir.path().join(format!("{name}.epub"));
        std::fs::write(&path, epub(spec)).unwrap();
        path
    }

    /// Adds a book with `spec` through the CLI and returns its ID.
    pub fn add(&self, spec: &BookSpec) -> u64 {
        let file = self.book_file(spec);
        let added = self.run(&["book", "add", path(&file)]).json();
        added["added"][0].as_u64().unwrap()
    }
}

/// Runs `readwyn-cli ARGS` on `backend`.
pub fn run_on(backend: &dyn ryn_api::Backend, env: &ryn_cli::Env, args: &[&str]) -> Run {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let code = ryn_cli::run(backend, env, &args, &mut stdout, &mut stderr);
    Run {
        code,
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        bytes: stdout,
        stderr: String::from_utf8(stderr).unwrap(),
    }
}

impl Home {
    /// The folder where a Kobo of this home is mounted.
    pub fn kobo(&self) -> PathBuf {
        self.dir.path().join("Volumes").join("KOBOeReader")
    }
}

pub fn path(file: &Path) -> &str {
    file.to_str().unwrap()
}

/// A book with three chapters of known text.
pub fn moby() -> BookSpec {
    let mut spec = BookSpec::new("Moby-Dick", "Herman Melville");
    spec.chapters = vec![
        vec![
            "Call me Ishmael.".to_owned(),
            "Some years ago, never mind how long precisely, I went to sea.".to_owned(),
        ],
        vec!["The Carpet-Bag rested on the floor of the inn.".to_owned()],
        vec!["The Spouter-Inn had a whale of a painting.".to_owned()],
    ];
    spec.toc = vec![
        (0, "Loomings".to_owned()),
        (1, "The Carpet-Bag".to_owned()),
        (2, "The Spouter-Inn".to_owned()),
    ];
    spec
}
