//! The status card of the library (`LibraryStatusStack.dc.html`) and the place of Sync in
//! the sidebar.

use ryn_api::{Level, Timestamp};

use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncPlace {
    Shown,
    Disabled(String),
    Hidden,
}

pub fn sync_place(state: &ViewState) -> SyncPlace {
    if state.server.connection.shows_another_mac() && !state.can_save() {
        SyncPlace::Hidden
    } else if state.unreachable() {
        SyncPlace::Disabled(ryn_text::text!(
            "library-sync-needs",
            name = state.server.connection.name.as_str()
        ))
    } else {
        SyncPlace::Shown
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardSection {
    Request {
        id: String,
        name: String,
        level: Level,
        /// The pairing number in two groups of three ("731 054"), and what the owner
        /// checks before Allow (`PairRequest::same_number`).
        number: String,
        same_number: String,
        /// The time of the request (`PairRequest::at`): Allow and Deny answer only this
        /// request.
        at: Timestamp,
    },
    Device {
        title: String,
        line: String,
        needs_access: bool,
        /// [`crate::sync::state::SyncState::card_hints`].
        hints: Vec<String>,
    },
    /// An MTP device that Readwyn cannot read now: its name and "Connected · busy", without
    /// a button (`SyncMtpBusy.dc.html`, `SyncMtpHeld.dc.html`).
    Blocked {
        title: String,
        line: String,
        /// As for [`CardSection::Device`].
        hints: Vec<String>,
    },
    NoDevice {
        line: String,
    },
    Guest {
        name: String,
        connected: bool,
    },
    Access {
        id: String,
        name: String,
        line: String,
        /// The level and the time of the request (`AccessRequest::level`,
        /// `AccessRequest::at`): Allow and Deny answer only this request.
        level: Level,
        at: Timestamp,
    },
    Import {
        /// "Importing from calibre".
        title: String,
        percent: u8,
        line: String,
        note: String,
    },
    Sending {
        title: String,
        line: String,
    },
    Waiting {
        line: String,
    },
}

/// The sections of the status card, in their fixed order (`LibraryStatusStack.dc.html`):
/// the requests to pair, the access requests, the import that runs, the changes that wait
/// for the other device, then the device (always last). A device that Readwyn does not support
/// shows only without a supported device. A Guest Mac shows its access in
/// place of the device. "No device" shows only on a card without another section.
pub fn card_sections(state: &ViewState) -> Vec<CardSection> {
    let mut sections = Vec::new();
    let remote = state.server.connection.shows_another_mac();
    if !remote {
        for request in &state.server.macs.requests {
            sections.push(CardSection::Request {
                id: request.id.clone(),
                name: request.name.clone(),
                level: state.server.request_level(&request.id),
                number: request.grouped_number(),
                same_number: request.same_number(),
                at: request.at,
            });
        }
        for request in &state.server.macs.access_requests {
            sections.push(CardSection::Access {
                id: request.id.clone(),
                name: request.name.clone(),
                line: crate::library::access_line(request),
                level: request.level,
                at: request.at,
            });
        }
    }
    if let Some(job) = crate::library::running_import(&state.library.extras.jobs, None) {
        sections.push(CardSection::Import {
            title: crate::library::import_title(job),
            percent: job.percent,
            line: crate::library::import_stack_line(job),
            note: crate::library::import_card_line(job),
        });
    }
    let pending = &state.library.extras.pending;
    if remote && !pending.is_empty() {
        let name = &state.server.connection.name;
        if state.unreachable() {
            if let Some(line) = pending.sentence(name) {
                sections.push(CardSection::Waiting { line });
            }
        } else {
            sections.push(CardSection::Sending {
                title: ryn_text::text!("library-sending-to", name = name.as_str()),
                line: crate::library::sending_line(pending, state.library.extras.pending_peak),
            });
        }
    }
    if remote && !state.can_save() {
        sections.push(CardSection::Guest {
            name: state.server.connection.name.clone(),
            connected: !state.unreachable(),
        });
        return sections;
    }
    match state.sync.device() {
        Some(device) => {
            let registered = state.sync.registered();
            let known = state.sync.known_of(device);
            let hints = state.sync.card_hints();
            let title = crate::sync::device_name(device, registered, known);
            match &device.blocked {
                // An MTP device that Readwyn cannot read now: no review
                // (`SyncMtpBusy.dc.html`, `SyncMtpHeld.dc.html`).
                Some(blocked) => sections.push(CardSection::Blocked {
                    title,
                    line: crate::sync::blocked_card_line(blocked),
                    hints,
                }),
                None => sections.push(CardSection::Device {
                    title,
                    line: state.sync.card_line(device),
                    needs_access: device.needs_access,
                    hints,
                }),
            }
        }
        None if sections.is_empty() => sections.push(CardSection::NoDevice {
            line: crate::sync::no_device_line(&state.sync.known, Timestamp::now()),
        }),
        None => {}
    }
    sections
}
