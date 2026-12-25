use super::*;
use ryn_api::{Formula, ListPlace, StyledRun};

fn no_style_sheet(_: &str) -> Option<String> {
    None
}

fn no_link(_: &str) -> Option<ryn_api::LinkTarget> {
    None
}

fn no_footnote(_: &str, _: Option<&str>) -> Option<ryn_formats::NoteText> {
    None
}

fn an_image(src: &str) -> Option<ImageInfo> {
    Some(ImageInfo {
        path: PathBuf::from(src),
        width: Some(10),
        height: Some(10),
    })
}

fn chapter(body: &str) -> Built {
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &an_image,
    };
    build_chapter(body, &resolver)
}

fn texts(blocks: &[RenderBlock]) -> Vec<&TextBlock> {
    blocks
        .iter()
        .flat_map(|b| match b {
            RenderBlock::Text(t) => vec![t],
            RenderBlock::Table { rows, .. } => rows.iter().flatten().flatten().collect(),
            _ => Vec::new(),
        })
        .collect()
}

fn runs(blocks: &[RenderBlock]) -> Vec<&StyledRun> {
    texts(blocks)
        .into_iter()
        .flat_map(|t| &t.inlines)
        .filter_map(|i| match i {
            Inline::Text(run) => Some(run),
            Inline::LineBreak => None,
        })
        .collect()
}

fn langs(built: &Built) -> Vec<(String, Option<String>)> {
    runs(&built.blocks)
        .into_iter()
        .map(|r| (r.text.clone(), r.lang.clone()))
        .collect()
}

#[test]
fn a_run_keeps_its_language_if_it_is_not_the_language_of_the_chapter() {
    let built = chapter(
        "<html xmlns=\"http://www.w3.org/1999/xhtml\" xml:lang=\"en\" lang=\"en\"><body>\
         <p>Hello <span xml:lang=\"fr\">bonjour</span> there</p>\
         <p lang=\"de\">Guten Tag</p>\
         <p xml:lang=\"fr\" lang=\"it\">Merci</p></body></html>",
    );
    assert_eq!(built.lang.as_deref(), Some("en"));
    assert_eq!(
        langs(&built),
        [
            ("Hello ".to_owned(), None),
            ("bonjour".to_owned(), Some("fr".to_owned())),
            (" there".to_owned(), None),
            ("Guten Tag".to_owned(), Some("de".to_owned())),
            ("Merci".to_owned(), Some("fr".to_owned())),
        ]
    );
}

#[test]
fn the_language_of_the_body_is_the_language_of_the_chapter() {
    let built = chapter(
        "<html lang=\"en\"><body lang=\"fr\"><p>Bonjour <span lang=\"EN\">hello</span></p></body></html>",
    );
    assert_eq!(built.lang.as_deref(), Some("fr"));
    let built_en =
        chapter("<html lang=\"en\"><body><p>Hi <span lang=\"EN\">there</span></p></body></html>");
    assert_eq!(built_en.lang.as_deref(), Some("en"));
    assert_eq!(
        langs(&built_en),
        [("Hi there".to_owned(), None)],
        "a span in the language of the chapter is no new run"
    );
    assert_eq!(
        langs(&built),
        [
            ("Bonjour ".to_owned(), None),
            ("hello".to_owned(), Some("EN".to_owned()))
        ]
    );
}

#[test]
fn a_chapter_without_a_language_has_none() {
    let built = chapter("<html><body><p>Text</p></body></html>");
    assert_eq!(built.lang, None);
    assert_eq!(langs(&built), [("Text".to_owned(), None)]);
}

#[test]
fn a_formula_is_one_unit_with_its_source_and_its_description() {
    let built = chapter(
        "<html><body><p>Let <math alttext=\"x squared\"><msup><mi>x</mi><mn>2</mn></msup></math> be.</p></body></html>",
    );
    assert_eq!(
        built.formulas,
        [Formula {
            start: 4,
            end: 6,
            mathml: "<math alttext=\"x squared\"><msup><mi>x</mi><mn>2</mn></msup></math>"
                .to_owned(),
            description: Some("x squared".to_owned()),
            block: false,
        }]
    );
    let runs: Vec<(String, Option<u32>)> = runs(&built.blocks)
        .into_iter()
        .map(|r| (r.text.clone(), r.formula))
        .collect();
    assert_eq!(
        runs,
        [
            ("Let ".to_owned(), None),
            ("x2".to_owned(), Some(0)),
            (" be.".to_owned(), None)
        ]
    );
}

#[test]
fn a_formula_without_a_description_shows_its_text_without_its_annotations() {
    let built = chapter(
        "<html><body><p>So <m:math xmlns:m=\"http://www.w3.org/1998/Math/MathML\"><m:semantics><m:mrow><m:mi>y</m:mi><m:mo>&lt;</m:mo><m:mn>1</m:mn></m:mrow>\
         <m:annotation encoding=\"application/x-tex\">y&lt;1</m:annotation></m:semantics></m:math>.</p></body></html>",
    );
    assert_eq!(built.formulas.len(), 1);
    let formula = &built.formulas[0];
    assert_eq!(formula.description, None);
    assert!(
        formula.mathml.contains("<mo>&lt;</mo>") && formula.mathml.contains("<annotation"),
        "{}",
        formula.mathml
    );
    let text: String = runs(&built.blocks)
        .iter()
        .map(|r| r.text.as_str())
        .collect();
    assert_eq!(text, "So y<1.");
}

#[test]
fn the_description_of_a_formula_is_its_label_else_its_alttext_else_a_plain_annotation() {
    let built = chapter(
        "<html><body>\
         <p><math aria-label=\"one half\" alttext=\"1/2\"><mfrac><mn>1</mn><mn>2</mn></mfrac></math></p>\
         <p><math><semantics><mi>z</mi><annotation encoding=\"text/plain\">zed</annotation></semantics></math></p>\
         <p><math alttext=\"  \"><mi>w</mi></math></p>\
         <p><math><semantics><mi>v</mi><annotation>v</annotation></semantics></math></p></body></html>",
    );
    let descriptions: Vec<Option<&str>> = built
        .formulas
        .iter()
        .map(|f| f.description.as_deref())
        .collect();
    assert_eq!(descriptions, [Some("one half"), Some("zed"), None, None]);
}

#[test]
fn a_display_formula_is_a_block_of_its_own() {
    let built = chapter(
        "<html><body><p>Before <math display=\"block\"><mi>a</mi><mo>=</mo><mi>b</mi></math> after</p></body></html>",
    );
    assert!(built.formulas[0].block);
    let blocks: Vec<String> = texts(&built.blocks)
        .iter()
        .map(|t| {
            t.inlines
                .iter()
                .filter_map(|i| match i {
                    Inline::Text(r) => Some(r.text.as_str()),
                    Inline::LineBreak => None,
                })
                .collect()
        })
        .collect();
    assert_eq!(blocks, ["Before", "a=b", "after"]);
}

#[test]
fn the_text_after_a_display_formula_in_its_paragraph_has_no_indent() {
    let built = chapter(
        "<html><head><style>p { text-indent: 1.5em }</style></head><body>\
         <p>Before <math display=\"block\"><mi>a</mi></math> after</p><p>Next</p>\
         <p>Ends with <math display=\"block\"><mi>b</mi></math></p><p>Indented</p></body></html>",
    );
    let indents: Vec<f32> = texts(&built.blocks).iter().map(|t| t.text_indent).collect();
    assert_eq!(indents, [1.5, 1.5, 0.0, 1.5, 1.5, 1.5, 1.5]);
}

#[test]
fn a_block_knows_the_list_items_that_hold_it() {
    let built = chapter(
        "<html><body><ul><li>One</li><li>Two<ol><li>Inner</li></ol><p>Still two</p></li></ul>\
         <p>After</p><ol><li>Next</li></ol></body></html>",
    );
    let place = |list, item, items, ordered| ListPlace {
        list,
        item,
        items,
        ordered,
    };
    let lists: Vec<Vec<ListPlace>> = texts(&built.blocks)
        .iter()
        .map(|t| t.lists.clone())
        .collect();
    assert_eq!(
        lists,
        [
            vec![place(0, 1, 2, false)],
            vec![place(0, 2, 2, false)],
            vec![place(0, 2, 2, false), place(1, 1, 1, true)],
            vec![place(0, 2, 2, false)],
            vec![],
            vec![place(2, 1, 1, true)],
        ]
    );
}

#[test]
fn a_table_marks_its_header_cells() {
    let built = chapter(
        "<html><body><table><tr><th>Hall</th><th>Statues</th></tr><tr><td>First</td><td>48</td></tr></table>\
         <table><tr><td>a</td></tr></table></body></html>",
    );
    let headers: Vec<Vec<Vec<bool>>> = built
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Table { headers, .. } => Some(headers.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        headers,
        [vec![vec![true, true], vec![false, false]], Vec::new()]
    );
}

#[test]
fn a_decorative_image_keeps_its_empty_description() {
    let built = chapter(
        "<html><body><img src=\"a.jpg\" alt=\"A hall\"/><img src=\"b.jpg\" alt=\"\"/><img src=\"c.jpg\"/></body></html>",
    );
    let alts: Vec<Option<&str>> = built
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Image(image) => Some(image.alt.as_deref()),
            _ => None,
        })
        .collect();
    assert_eq!(alts, [Some("A hall"), Some(""), None]);
}

#[test]
fn the_cells_of_a_table_in_a_cell_are_separate_texts() {
    let built = chapter(
        "<html><head><style>td { padding: 0.25em }</style></head><body><p>Before</p>\
         <table><tr><td>Costs<table><tbody><tr><th>Price</th><td>10</td></tr>\
         <tr><td>Tax</td><td>2</td></tr></tbody></table>Paid</td><td>Next</td></tr></table>\
         </body></html>",
    );
    let RenderBlock::Table { rows, .. } = &built.blocks[1] else {
        panic!("a table: {:?}", built.blocks);
    };
    let cells: Vec<Vec<String>> = rows[0]
        .iter()
        .map(|cell| {
            cell.iter()
                .map(|block| {
                    block
                        .inlines
                        .iter()
                        .map(|i| match i {
                            Inline::Text(run) => run.text.as_str(),
                            Inline::LineBreak => "|",
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        cells,
        [
            vec!["Costs", "Price", "10", "Tax", "2", "Paid"],
            vec!["Next"]
        ]
    );
    assert_eq!(texts(&built.blocks)[0].space_after, 0.6);
}

#[test]
fn the_padding_of_empty_cells_of_a_table_in_a_cell_does_not_add_up() {
    let space = |cells: &str| {
        let built = chapter(&format!(
            "<html><head><style>td {{ padding: 0.25em }} p {{ margin: 0 }}</style></head><body>\
             <table><tr><td>A<table><tr>{cells}</tr></table></td></tr></table><p>Two.</p>\
             </body></html>"
        ));
        let texts = texts(&built.blocks);
        texts.last().expect("a block").space_before
    };
    assert_eq!(space(&"<td></td>".repeat(4)), space("<td></td>"));
}

fn cell_texts(built: &Built) -> Vec<Vec<Vec<Vec<String>>>> {
    built
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Table { rows, .. } => Some(rows),
            _ => None,
        })
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    row.iter()
                        .map(|cell| {
                            cell.iter()
                                .flat_map(|block| &block.inlines)
                                .filter_map(|i| match i {
                                    Inline::Text(run) => Some(run.text.clone()),
                                    Inline::LineBreak => None,
                                })
                                .collect()
                        })
                        .collect()
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_table_without_end_tags_is_the_table_with_its_end_tags() {
    let style = "<style>td { padding-left: 1em; font-size: 0.8em } tbody { font-style: italic } \
                 td + td { font-weight: bold }</style>";
    for (open, closed) in [
        (
            "<table><tr><td>Alpha<td>Beta<tr><td>Gamma<td>Delta</table>",
            "<table><tr><td>Alpha</td><td>Beta</td></tr>\
             <tr><td>Gamma</td><td>Delta</td></tr></table>",
        ),
        (
            "<table><tr><td>Alpha<td>Beta</td></tr><tr><td>Gamma</td></tr></table>",
            "<table><tr><td>Alpha</td><td>Beta</td></tr><tr><td>Gamma</td></tr></table>",
        ),
        (
            "<table><th>Alpha<td>Beta<tr><td>Gamma<td>Delta</table>",
            "<table><tr><th>Alpha</th><td>Beta</td></tr>\
             <tr><td>Gamma</td><td>Delta</td></tr></table>",
        ),
        (
            "<table><th>Alpha</th><td>Beta</td><tr><td>Gamma</td><td>Delta</td></tr></table>",
            "<table><tr><th>Alpha</th><td>Beta</td></tr>\
             <tr><td>Gamma</td><td>Delta</td></tr></table>",
        ),
        (
            "<table><thead><tr><th colspan=\"2\">Alpha<tbody><tr><td><p>Beta<td>Gamma\
             <tfoot><tr><td>Delta</table>",
            "<table><thead><tr><th colspan=\"2\">Alpha</th></tr></thead>\
             <tbody><tr><td><p>Beta</p></td><td>Gamma</td></tr></tbody>\
             <tfoot><tr><td>Delta</td></tr></tfoot></table>",
        ),
        (
            "<table><tr><td>Alpha<table><tr><td>One<td>Two<tr><td>Three</table>Beta\
             <td>Gamma</table>",
            "<table><tr><td>Alpha<table><tr><td>One</td><td>Two</td></tr><tr><td>Three</td></tr>\
             </table>Beta</td><td>Gamma</td></tr></table>",
        ),
    ] {
        let built = |table: &str| {
            chapter(&format!(
                "<html><head>{style}</head><body>{table}<p>After.</p></body></html>"
            ))
        };
        assert_eq!(built(open).blocks, built(closed).blocks, "{open}");
    }
}

#[test]
fn a_long_table_without_end_tags_keeps_each_cell() {
    let rows = MAX_DEPTH;
    let table: String = (0..rows).map(|n| format!("<tr><td>A{n}<td>B{n}")).collect();
    let built = chapter(&format!("<html><body><table>{table}</table></body></html>"));
    let expected: Vec<Vec<Vec<String>>> = (0..rows)
        .map(|n| vec![vec![format!("A{n}")], vec![format!("B{n}")]])
        .collect();
    assert_eq!(cell_texts(&built), [expected]);
}

#[test]
fn a_chapter_whose_head_has_no_end_tag_shows_its_text() {
    for head in ["<head><title>T</title>", "<head><title>T</title><head>"] {
        let built = chapter(&format!("<html>{head}<body><p>Hello</p></body></html>"));
        let shown: Vec<&str> = runs(&built.blocks)
            .iter()
            .map(|r| r.text.as_str())
            .collect();
        assert_eq!(shown, ["Hello"], "{head}");
    }
}

#[test]
fn a_picture_in_a_link_keeps_the_target_and_the_note_of_the_link() {
    let target = LinkTarget {
        chapter: 3,
        offset: 40,
        ..LinkTarget::default()
    };
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &|_| Some(target.clone()),
        footnote: &|href, _| {
            Some(ryn_formats::NoteText {
                text: format!("The note {href}."),
                ..Default::default()
            })
        },
        image: &an_image,
    };
    let built = build_chapter(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>\
         <p>Text<a epub:type=\"noteref\" href=\"#n1\"><img src=\"note.png\" alt=\"note\"/></a></p>\
         <a href=\"map.xhtml\"><div><img src=\"map.png\"/></div></a>\
         <p><img src=\"plain.png\"/></p></body></html>",
        &resolver,
    );
    let links: Vec<Option<LinkTarget>> = built
        .blocks
        .iter()
        .flat_map(|b| match b {
            RenderBlock::Image(image) => vec![image.link.as_deref().cloned()],
            RenderBlock::Text(text) => {
                let runs = text.inlines.iter().filter_map(|inline| match inline {
                    Inline::Text(run) if run.picture.is_some() => {
                        Some(run.link.as_deref().cloned())
                    }
                    _ => None,
                });
                runs.collect()
            }
            _ => Vec::new(),
        })
        .collect();
    let note = LinkTarget {
        footnote: Some("The note #n1.".to_owned()),
        ..target.clone()
    };
    assert_eq!(links, [Some(note), Some(target.clone()), None]);
}
