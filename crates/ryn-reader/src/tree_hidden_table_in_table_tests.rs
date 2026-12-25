use super::*;

fn no_style_sheet(_: &str) -> Option<String> {
    None
}

fn no_link(_: &str) -> Option<ryn_api::LinkTarget> {
    None
}

fn no_footnote(_: &str, _: Option<&str>) -> Option<ryn_formats::NoteText> {
    None
}

fn no_image(_: &str) -> Option<ImageInfo> {
    None
}

fn chapter(body: &str) -> Vec<RenderBlock> {
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &no_image,
    };
    build_chapter(body, &resolver).blocks
}

fn table_cells(blocks: &[RenderBlock]) -> Vec<Vec<String>> {
    let tables: Vec<_> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Table { rows, .. } => Some(rows),
            _ => None,
        })
        .collect();
    assert_eq!(tables.len(), 1, "one table: {blocks:#?}");
    tables[0]
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell| {
                    cell.iter()
                        .flat_map(|block| &block.inlines)
                        .filter_map(|inline| match inline {
                            Inline::Text(run) => Some(run.text.as_str()),
                            Inline::LineBreak => None,
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect()
        })
        .collect()
}

fn expected() -> Vec<Vec<String>> {
    vec![
        vec!["Name".to_owned(), "Value".to_owned()],
        vec!["Width".to_owned(), "Wide".to_owned()],
    ]
}

#[test]
fn a_table_that_its_style_hides_keeps_the_outer_table() {
    let blocks = chapter(
        "<html><body><table>\
         <tr><td>Name</td><td>Value</td></tr>\
         <tr><td>Width<table style=\"display: none\"><tr><td>Secret</td></tr></table></td>\
         <td>Wide</td></tr>\
         </table></body></html>",
    );
    assert_eq!(table_cells(&blocks), expected());
}

#[test]
fn a_table_in_a_hidden_element_keeps_the_outer_table() {
    let blocks = chapter(
        "<html><body><table>\
         <tr><td>Name</td><td>Value</td></tr>\
         <tr><td>Width<div hidden=\"\"><table><tr><td>Secret</td></tr></table></div></td>\
         <td>Wide</td></tr>\
         </table></body></html>",
    );
    assert_eq!(table_cells(&blocks), expected());
}
