#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    BackedUp,
    Written,
    Committed,
    CheckedOut,
    CheckAfterCommit,
    RestoreCopied,
    RestoreFolded,
    RestoreRenamed,
    SendFileWritten,
    SendRowWritten,
    SendRenamed,
}

#[cfg(not(test))]
#[inline(always)]
pub(crate) fn reached(_step: Step) -> Result<(), crate::KoboError> {
    Ok(())
}

#[cfg(test)]
pub(crate) use planned::{Fault, plan, plan_change, reached};

#[cfg(test)]
#[path = "stops_planned_tests.rs"]
mod planned;
