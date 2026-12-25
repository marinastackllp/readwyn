use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::AddReport;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CannotImport {
    Protected,
    NeedsPassword,
    Format(String),
    Cloud,
    Gone,
    Damaged,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceImportBook {
    /// The path of the file on the e-reader; a path on the card starts with `card:`.
    pub key: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// 0 to 100; `None` for a book that is not opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent_read: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cannot: Option<CannotImport>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DeviceImportBooks {
    pub books: Vec<DeviceImportBook>,
    pub in_library: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceBookFacts {
    pub key: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibre: Option<CalibreDeviceBook>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalibreDeviceBook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    pub title: String,
    /// The authors with `, ` between them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authors: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DeviceImportLook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cannot: Option<CannotImport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DeviceImportReport {
    pub report: AddReport,
    pub not_imported: Vec<(String, CannotImport)>,
    pub total: u32,
    pub stopped: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fault: Option<String>,
}

impl DeviceImportReport {
    pub fn in_library(&self) -> usize {
        self.report.added.len() + self.report.duplicates.len()
    }
}
