//! The connection to a server, the status of the server of this Mac, and the Macs that
//! connect to it.

pub mod actions;
pub mod state;

pub use state::{
    AccessAnswer, AccessAnswered, AskButton, ConnectionChange, ConnectionFollowUp, PairAnswer,
    PollFollowUp, PollRequest, QueuedFiles, SeenVersion, ServerLoad, ServerPoll, ServerState,
    VersionStep, not_available_offline, takes_show,
};

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
