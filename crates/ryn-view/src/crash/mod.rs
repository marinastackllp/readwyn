pub mod actions;

use ryn_api::CrashReport;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrashNotice {
    report: Option<CrashReport>,
}

impl CrashNotice {
    pub fn apply_report(&mut self, report: Option<CrashReport>) {
        self.report = report;
    }

    pub fn report(&self) -> Option<&CrashReport> {
        self.report.as_ref()
    }

    pub fn dismiss(&mut self) -> Option<CrashReport> {
        self.report.take()
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
