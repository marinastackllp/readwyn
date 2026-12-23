//! The exit status of each kind of error (`status_of` in `crates/ryn-cli/src/lib.rs`). A fake
//! backend gives each error of Readwyn; the JSON of the error on the standard error keeps its
//! form.

use ryn_api::calls::PartialBackend;
use ryn_api::{
    ApiError, ApiResult, ErrorKind, Job, JobId, JobKind, JobState, LibraryId, LibraryInfo,
};
use serde_json::Value;

/// A backend whose libraries fail with an error of `kind`, and whose job 7 always runs.
struct Fake(Option<ErrorKind>);

impl PartialBackend for Fake {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        match self.0 {
            Some(kind) => Err(ApiError::new(kind, "the fake fails")),
            None => Ok(Vec::new()),
        }
    }

    fn jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(vec![Job {
            id: JobId(7),
            kind: JobKind::Import,
            library: LibraryId("lib".into()),
            state: JobState::Running,
            done: 1,
            total: 3,
            percent: 33,
            current: None,
            step: None,
            seconds_left: None,
            message: None,
            warnings: Vec::new(),
            problem_books: 0,
            device: None,
        }])
    }
}

/// Runs `args` on `backend`: the exit status and the JSON of the error, if any.
fn run(backend: &Fake, args: &[&str]) -> (i32, Option<Value>) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = ryn_cli::run(backend, &ryn_cli::Env::default(), &args, &mut out, &mut err);
    let error = (!err.is_empty()).then(|| serde_json::from_slice(&err).unwrap());
    (code, error)
}

fn kind(error: &Option<Value>) -> &str {
    error.as_ref().unwrap()["error"]["kind"].as_str().unwrap()
}

#[test]
fn success_is_status_0() {
    let (code, error) = run(&Fake(None), &["libraries"]);
    assert_eq!((code, error), (0, None));
}

#[test]
fn each_kind_of_error_has_its_status() {
    let rows = [
        (ErrorKind::Invalid, "invalid", 1),
        (ErrorKind::Io, "io", 1),
        (ErrorKind::Other, "other", 1),
        (ErrorKind::NotFound, "not-found", 3),
        (ErrorKind::Network, "network", 4),
        (ErrorKind::NotConnected, "not-connected", 4),
        (ErrorKind::Forbidden, "forbidden", 5),
    ];
    for (error_kind, name, status) in rows {
        let (code, error) = run(&Fake(Some(error_kind)), &["libraries"]);
        assert_eq!(code, status, "{name}");
        assert_eq!(kind(&error), name);
        assert_eq!(
            error.as_ref().unwrap()["error"]["message"],
            "the fake fails"
        );
    }
}

#[test]
fn a_wrong_command_line_is_status_2() {
    let (code, error) = run(&Fake(None), &["libraries", "--colour"]);
    assert_eq!(code, 2);
    assert_eq!(kind(&error), "usage");
}

#[test]
fn a_wait_that_reaches_its_limit_is_status_6() {
    let (code, error) = run(&Fake(None), &["job", "wait", "7", "--timeout", "0.2"]);
    assert_eq!(code, 6);
    assert_eq!(kind(&error), "timeout");
    let message = error.as_ref().unwrap()["error"]["message"]
        .as_str()
        .unwrap();
    assert!(message.contains("job wait 7"), "{message}");
    let (code, error) = run(&Fake(None), &["job", "wait", "7", "--timeout", "-1"]);
    assert_eq!(code, 2);
    assert_eq!(kind(&error), "usage");
}
