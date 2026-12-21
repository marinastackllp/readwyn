//! The materials of the 3D library as a download (`docs/library/3d.md`, "Assets"): the
//! question, the progress, and what the front end does next. Design:
//! `Library3dDownload.dc.html`, `Library3dDownloading.dc.html`.

use ryn_api::server::size_label;
use ryn_api::{DictionaryState, Library3dMaterials};
use ryn_library3d::Tier;

use super::Library3dScreen;

/// The materials of the visit, as the 3D library shows them.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum MaterialsView {
    /// The front end has not asked yet.
    #[default]
    Unknown,
    /// The scene of the tier has every file.
    Ready,
    /// The question: download `bytes`, or not now.
    Ask {
        bytes: u64,
    },
    /// Not now, or Stop: plain materials for this visit.
    Declined,
    Downloading {
        done: u64,
        total: u64,
        seconds_left: Option<u64>,
    },
    Failed {
        message: String,
    },
}

/// What the front end does after a change of the materials.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MaterialsStep {
    /// Start the download of the files of the tier.
    pub download: bool,
    /// Ask for the materials again in a moment, for the progress.
    pub poll: bool,
    /// The files came: build the scene again with them ([`scene_folder`]).
    pub rebuild: bool,
}

/// The folder of the assets for the scene of the visit: the downloaded folder when the tier
/// has every file, else `None` for plain materials. A backend without a folder (a fake) gives
/// plain materials.
pub fn scene_folder(m: &Library3dMaterials) -> Option<String> {
    (m.missing == 0 && !m.folder.is_empty()).then(|| m.folder.clone())
}

impl Library3dScreen {
    /// The materials of the tier of the visit came.
    pub fn apply_materials(&mut self, m: &Library3dMaterials) -> MaterialsStep {
        if m.accepted {
            // The backend has the yes: a later save of the settings of the visit keeps it.
            self.settings.materials = true;
        }
        let was_downloading = matches!(self.materials, MaterialsView::Downloading { .. });
        match &m.download {
            DictionaryState::Downloading {
                done,
                total,
                seconds_left,
            } => {
                self.materials = MaterialsView::Downloading {
                    done: *done,
                    total: total.unwrap_or(m.missing),
                    seconds_left: *seconds_left,
                };
                return MaterialsStep {
                    poll: true,
                    ..MaterialsStep::default()
                };
            }
            DictionaryState::Finishing { done, total } => {
                self.materials = MaterialsView::Downloading {
                    done: *done,
                    total: *total,
                    seconds_left: None,
                };
                return MaterialsStep {
                    poll: true,
                    ..MaterialsStep::default()
                };
            }
            DictionaryState::Failed { message } => {
                if self.materials != MaterialsView::Declined {
                    self.materials = MaterialsView::Failed {
                        message: message.clone(),
                    };
                }
                return MaterialsStep::default();
            }
            DictionaryState::NotDownloaded | DictionaryState::Ready => {}
        }
        if m.missing == 0 {
            self.materials = MaterialsView::Ready;
            return MaterialsStep {
                rebuild: was_downloading,
                ..MaterialsStep::default()
            };
        }
        match self.materials {
            MaterialsView::Declined => MaterialsStep::default(),
            _ if m.accepted => {
                self.materials = MaterialsView::Downloading {
                    done: 0,
                    total: m.missing,
                    seconds_left: None,
                };
                MaterialsStep {
                    download: true,
                    poll: true,
                    rebuild: false,
                }
            }
            _ => {
                self.materials = MaterialsView::Ask { bytes: m.missing };
                MaterialsStep::default()
            }
        }
    }

    /// "Download" of the question, or "Try again" of a failure. The backend stores the yes
    /// (`Library3dSettings::materials`), and the settings of the visit take it too: a later
    /// save of these settings (the first close of the card of the controls) keeps it.
    pub fn accept_materials(&mut self) -> MaterialsStep {
        self.settings.materials = true;
        let total = match self.materials {
            MaterialsView::Ask { bytes } => bytes,
            MaterialsView::Downloading { total, .. } => total,
            _ => 0,
        };
        self.materials = MaterialsView::Downloading {
            done: 0,
            total,
            seconds_left: None,
        };
        MaterialsStep {
            download: true,
            poll: true,
            rebuild: false,
        }
    }

    /// "Not now" of the question.
    pub fn decline_materials(&mut self) {
        self.materials = MaterialsView::Declined;
    }

    /// "Stop" of the progress: plain materials for this visit. The front end stops the
    /// download; the bytes so far stay.
    pub fn stop_materials(&mut self) {
        self.materials = MaterialsView::Declined;
    }
}

/// The question (`Library3dDownload.dc.html`): the small line and the text.
pub fn ask_text(tier: Tier, bytes: u64) -> (String, String) {
    (
        format!("{} · {}", tier.label(), size_label(bytes)),
        ryn_text::text!("library3d-materials-ask").to_owned(),
    )
}

/// The progress (`Library3dDownloading.dc.html`): the share of the bar and the line, or the
/// reason of a failure with no bar share. `None` when nothing shows.
pub fn progress_line(view: &MaterialsView) -> Option<(f32, String)> {
    match view {
        MaterialsView::Downloading {
            done,
            total,
            seconds_left,
        } => {
            let share = if *total == 0 {
                0.0
            } else {
                ((*done as f64 / *total as f64).clamp(0.0, 1.0) * 100.0).round() as f32 / 100.0
            };
            let bytes = crate::settings::state::bytes_of(*done, *total);
            let line = match crate::format::time_left(*seconds_left) {
                Some(left) => ryn_text::text!(
                    "library3d-materials-downloading-left",
                    bytes = bytes,
                    left = left
                ),
                None => ryn_text::text!("library3d-materials-downloading", bytes = bytes),
            };
            Some((share, line))
        }
        MaterialsView::Failed { message } => Some((0.0, message.clone())),
        _ => None,
    }
}

#[cfg(test)]
#[path = "materials_tests.rs"]
mod tests;
