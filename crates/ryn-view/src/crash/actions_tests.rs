use std::path::PathBuf;
use std::sync::Mutex;

use ryn_api::PartialBackend;

use super::*;
use crate::crash::CrashNotice;

struct Reports(Mutex<Option<CrashReport>>);

impl PartialBackend for Reports {
    fn crash_report(&self) -> ApiResult<Option<CrashReport>> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn dismiss_crash_report(&self, report: &CrashReport) -> ApiResult<()> {
        let mut pending = self.0.lock().unwrap();
        if pending.as_ref() == Some(report) {
            *pending = None;
        }
        Ok(())
    }
}

#[test]
fn the_report_of_a_crash_shows_at_each_launch_until_the_user_dismisses_it() {
    let report = CrashReport {
        path: PathBuf::from("/Crash Reports/readwyn-2026-11-17-120000-app-1.txt"),
    };
    let backend = Reports(Mutex::new(Some(report.clone())));
    let launch = || {
        let mut notice = CrashNotice::default();
        notice.apply_report(load_crash_report(&backend).unwrap());
        notice
    };
    assert_eq!(launch().report(), Some(&report));
    let mut notice = launch();
    assert_eq!(notice.report(), Some(&report));
    let dismissed = notice.dismiss().unwrap();
    dismiss_crash_report(&backend, &dismissed).unwrap();
    assert_eq!(launch().report(), None);
}
