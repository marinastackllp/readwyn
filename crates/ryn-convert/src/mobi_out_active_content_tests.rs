//! The MOBI of a Kindle send holds no code of a script as text (`docs/security.md`,
//! "Files that the app writes from a book").

use ryn_fixtures::books::{BookSpec, epub};

use super::*;
use crate::mobi::Section;
use crate::pdb::Pdb;

#[test]
fn the_code_of_a_prefixed_svg_script_is_no_text_of_the_mobi() {
    let mut spec = BookSpec::new("Hidden Code", "An Author");
    spec.markup = true;
    spec.chapters = vec![vec!["ZOO-SVG-VISIBLE".to_owned()]];
    spec.blocks = vec![(
        0,
        1,
        "<svg:svg xmlns:svg=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><svg:script type=\"text/ecmascript\"><![CDATA[ alert(\"ZOO-SVG-SCRIPT\"); ]]></svg:script><svg:handler type=\"application/ecmascript\">alert(\"ZOO-HANDLER\")</svg:handler></svg:svg><p>After.</p>"
            .to_owned(),
    )];
    let meta = MobiMeta {
        title: "Hidden Code".to_owned(),
        authors: vec!["An Author".to_owned()],
        ..MobiMeta::default()
    };
    let output = epub_bytes_to_mobi6(&epub(&spec), &meta).unwrap();
    let pdb = Pdb::parse(&output.bytes).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let text = String::from_utf8(section.text().unwrap()).unwrap();
    assert!(
        text.contains("ZOO-SVG-VISIBLE") && text.contains("After."),
        "{text}"
    );
    assert!(!text.contains("ZOO-SVG-SCRIPT"), "{text}");
    assert!(!text.contains("ZOO-HANDLER"), "{text}");
}
