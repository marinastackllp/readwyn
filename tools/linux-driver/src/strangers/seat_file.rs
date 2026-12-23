//! `tools/readwyn-windows strangers seat` writes this file too, for a Windows seat.

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::incus::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Linux,
    Windows,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Linux => "linux",
            Kind::Windows => "windows",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatFile {
    pub kind: Kind,
    pub vm: String,
    pub remote: Option<String>,
    pub out: PathBuf,
    pub holder: Option<String>,
    pub freed: bool,
}

impl SeatFile {
    pub fn to_json(&self) -> Value {
        let mut value = json!({
            "kind": self.kind.name(),
            "vm": self.vm,
            "out": self.out,
        });
        if let Some(remote) = &self.remote {
            value["remote"] = json!(remote);
        }
        if let Some(holder) = &self.holder {
            value["holder"] = json!(holder);
        }
        if self.freed {
            value["freed"] = json!(true);
        }
        value
    }
}

pub fn parse(bytes: &[u8]) -> Result<SeatFile> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("the seat file is not JSON: {e}"))?;
    let kind = match value.get("kind") {
        None => Kind::Linux,
        Some(Value::String(name)) if name == "linux" => Kind::Linux,
        Some(Value::String(name)) if name == "windows" => Kind::Windows,
        Some(other) => return Err(format!("`{other}` is not a kind of seat")),
    };
    let text = |name: &str| {
        value[name]
            .as_str()
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    Ok(SeatFile {
        kind,
        vm: text("vm").ok_or("the seat file names no VM")?,
        remote: text("remote"),
        out: PathBuf::from(text("out").ok_or("the seat file names no record")?),
        holder: text("holder"),
        freed: value["freed"].as_bool().unwrap_or(false),
    })
}

#[cfg(test)]
#[path = "seat_file_tests.rs"]
mod tests;
