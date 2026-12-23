use ryn_api::{ApiResult, Backend, CrashReport};

pub fn load_crash_report(backend: &dyn Backend) -> ApiResult<Option<CrashReport>> {
    backend.crash_report()
}

pub fn dismiss_crash_report(backend: &dyn Backend, report: &CrashReport) -> ApiResult<()> {
    backend.dismiss_crash_report(report)
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;
