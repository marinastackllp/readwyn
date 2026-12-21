use std::path::PathBuf;
use std::sync::Mutex;

use ryn_api::PartialBackend;

use super::*;

/// A backend with one pending report, which records each dismissal.
#[derive(Default)]
struct Reports {
    pending: Option<CrashReport>,
    dismissed: Mutex<Vec<CrashReport>>,
}

impl PartialBackend for Reports {
    fn crash_report(&self) -> ApiResult<Option<CrashReport>> {
        Ok(self.pending.clone())
    }

    fn dismiss_crash_report(&self, report: &CrashReport) -> ApiResult<()> {
        self.dismissed.lock().unwrap().push(report.clone());
        Ok(())
    }
}

fn report() -> CrashReport {
    CrashReport {
        path: PathBuf::from("/Crash Reports/readwyn-2026-11-17-120000-app-1.txt"),
    }
}

#[test]
fn the_pending_report_comes_from_the_backend() {
    let backend = Reports {
        pending: Some(report()),
        ..Reports::default()
    };
    assert_eq!(load_crash_report(&backend), Ok(Some(report())));
    assert_eq!(load_crash_report(&Reports::default()), Ok(None));
}

#[test]
fn dismiss_tells_the_backend_which_report() {
    let backend = Reports::default();
    dismiss_crash_report(&backend, &report()).unwrap();
    assert_eq!(*backend.dismissed.lock().unwrap(), vec![report()]);
}
