//! The card of the last time that Readwyn closed unexpectedly
//! (`LibraryClosedUnexpectedly.dc.html`): it shows at the start of the window if the app or
//! the background server wrote a report that the user did not dismiss
//! (`ryn_platform::crash::pending`).

pub mod actions;

use ryn_api::CrashReport;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrashNotice {
    report: Option<CrashReport>,
}

impl CrashNotice {
    /// The report that the backend gave: the card shows it, or no card shows.
    pub fn apply_report(&mut self, report: Option<CrashReport>) {
        self.report = report;
    }

    /// The report of the card, if the card shows.
    pub fn report(&self) -> Option<&CrashReport> {
        self.report.as_ref()
    }

    /// "Dismiss": hides the card, and gives its report for
    /// [`actions::dismiss_crash_report`]. `None` if no card shows.
    pub fn dismiss(&mut self) -> Option<CrashReport> {
        self.report.take()
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
