use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookAccessibility {
    pub access_modes: Vec<String>,
    /// One value is a set of access modes with commas between them, for example `textual,visual`.
    pub access_modes_sufficient: Vec<String>,
    pub features: Vec<String>,
    pub hazards: Vec<String>,
    pub summary: Option<String>,
    pub summary_language: Option<String>,
    pub conforms_to: Vec<String>,
    pub certifier: Option<String>,
    pub certifier_credential: Option<String>,
    pub certification_date: Option<String>,
    pub certifier_report: Option<String>,
    pub exemptions: Vec<String>,
    pub fixed_layout: bool,
}

impl BookAccessibility {
    pub fn is_empty(&self) -> bool {
        BookAccessibility {
            fixed_layout: self.fixed_layout,
            ..BookAccessibility::default()
        } == *self
    }
}
