//! The backend calls of the card of a crash report.

use ryn_api::{ApiResult, Backend, CrashReport};

/// The report that the card shows, if the user did not dismiss it.
pub fn load_crash_report(backend: &dyn Backend) -> ApiResult<Option<CrashReport>> {
    backend.crash_report()
}

/// "Dismiss": `report` and every earlier report do not show again.
pub fn dismiss_crash_report(backend: &dyn Backend, report: &CrashReport) -> ApiResult<()> {
    backend.dismiss_crash_report(report)
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;
