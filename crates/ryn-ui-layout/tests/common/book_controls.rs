use gpui::VisualTestContext;

pub fn copied(vcx: &mut VisualTestContext) -> String {
    let item = vcx.read_from_clipboard().expect("a text in the clipboard");
    item.text().expect("a text in the clipboard")
}
