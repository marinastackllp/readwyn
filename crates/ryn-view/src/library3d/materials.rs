use ryn_api::server::size_label;
use ryn_api::{DictionaryState, Library3dMaterials};
use ryn_library3d::Tier;

use super::Library3dScreen;

#[derive(Debug, Clone, PartialEq, Default)]
pub enum MaterialsView {
    #[default]
    Unknown,
    Ready,
    Ask {
        bytes: u64,
    },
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MaterialsStep {
    pub download: bool,
    pub poll: bool,
    pub rebuild: bool,
}

pub fn scene_folder(m: &Library3dMaterials) -> Option<String> {
    (m.missing == 0 && !m.folder.is_empty()).then(|| m.folder.clone())
}

impl Library3dScreen {
    pub fn apply_materials(&mut self, m: &Library3dMaterials) -> MaterialsStep {
        if m.accepted {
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
            DictionaryState::Failed { message } if m.missing > 0 => {
                if self.materials != MaterialsView::Declined {
                    self.materials = MaterialsView::Failed {
                        message: message.clone(),
                    };
                }
                return MaterialsStep::default();
            }
            DictionaryState::NotDownloaded
            | DictionaryState::Ready
            | DictionaryState::Failed { .. } => {}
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
            _ if m.accepted && m.stopped && was_downloading => {
                self.materials = MaterialsView::Declined;
                MaterialsStep::default()
            }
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

    pub fn materials_not_started(&mut self, message: String) {
        if matches!(self.materials, MaterialsView::Downloading { .. }) {
            self.materials = MaterialsView::Failed { message };
        }
    }

    pub fn decline_materials(&mut self) {
        self.materials = MaterialsView::Declined;
    }

    pub fn stop_materials(&mut self) {
        self.materials = MaterialsView::Declined;
    }
}

pub fn ask_text(tier: Tier, bytes: u64) -> (String, String) {
    (
        format!("{} · {}", tier.label(), size_label(bytes)),
        ryn_text::text!("library3d-materials-ask").to_owned(),
    )
}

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
