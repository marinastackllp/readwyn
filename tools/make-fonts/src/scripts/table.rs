use std::fmt::Write;

use ryn_text::Script;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub script: Script,
    pub name: String,
    pub family: String,
    pub serif: bool,
    pub size: u64,
    pub sha256: String,
}

const HEADER: &str = "\
//! `ryn-make-fonts scripts publish` writes this file: do not edit it by hand.
";

pub fn render(entries: &[Entry]) -> String {
    let mut out = String::from(HEADER);
    out.push('\n');
    if entries.is_empty() {
        out.push_str("use crate::script_fonts::FontFile;\n\n");
        out.push_str("pub(crate) const FILES: &[FontFile] = &[];\n");
        return out;
    }
    out.push_str("use ryn_api::Script;\n\nuse crate::script_fonts::FontFile;\n\n");
    out.push_str("// Not UI text: the files and the font families of a table of data.\n");
    out.push_str("pub(crate) const FILES: &[FontFile] = &[\n");
    for e in entries {
        let _ = write!(
            out,
            "    FontFile {{\n        script: Script::{:?},\n        name: {:?},\n        family: {:?},\n        serif: {},\n        size: {},\n        sha256: {:?},\n    }},\n",
            e.script, e.name, e.family, e.serif, e.size, e.sha256
        );
    }
    out.push_str("];\n");
    out
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
