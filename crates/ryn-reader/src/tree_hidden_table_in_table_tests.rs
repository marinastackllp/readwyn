use crate::test_tree::{built, text};
use ryn_api::RenderBlock;

#[test]
fn a_hidden_table_in_a_cell_keeps_the_outer_table() {
    for hidden in [
        "<table style=\"display: none\"><tr><td>Secret</td></tr></table>",
        "<div hidden=\"\"><table><tr><td>Secret</td></tr></table></div>",
    ] {
        let built = built(&format!(
            "<html><body><table>\
             <tr><td>Name</td><td>Value</td></tr>\
             <tr><td>Width{hidden}</td><td>Wide</td></tr>\
             </table></body></html>"
        ));
        let [RenderBlock::Table { rows, .. }] = built.blocks.as_slice() else {
            panic!("{hidden}: one table: {:#?}", built.blocks);
        };
        let cells: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| cell.iter().map(text).collect::<Vec<_>>().join(" "))
                    .collect()
            })
            .collect();
        assert_eq!(cells, [["Name", "Value"], ["Width", "Wide"]], "{hidden}");
    }
}
