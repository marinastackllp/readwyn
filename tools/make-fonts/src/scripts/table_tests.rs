use super::*;

#[test]
fn an_empty_table_imports_no_script() {
    let text = render(&[]);
    assert!(text.ends_with(
        "\nuse crate::script_fonts::FontFile;\n\npub(crate) const FILES: &[FontFile] = &[];\n"
    ));
    assert!(!text.contains("ryn_api"));
}

#[test]
fn each_face_is_one_font_file() {
    let text = render(&[Entry {
        script: Script::SimplifiedChinese,
        name: "NotoSansSC-Regular.ttf".to_owned(),
        family: "Noto Sans SC".to_owned(),
        serif: false,
        size: 1204,
        sha256: "ab".repeat(32),
    }]);
    let expected = format!(
        "use ryn_api::Script;

use crate::script_fonts::FontFile;

// Not UI text: the files and the font families of a table of data.
pub(crate) const FILES: &[FontFile] = &[
    FontFile {{
        script: Script::SimplifiedChinese,
        name: \"NotoSansSC-Regular.ttf\",
        family: \"Noto Sans SC\",
        serif: false,
        size: 1204,
        sha256: \"{}\",
    }},
];
",
        "ab".repeat(32)
    );
    assert!(text.ends_with(&expected), "{text}");
    assert!(text.starts_with("//! `ryn-make-fonts scripts publish` writes"));
}
