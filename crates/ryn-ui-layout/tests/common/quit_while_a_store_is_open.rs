use gpui::{Context, Entity, VisualTestContext};
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderView;

pub type View = Entity<LibraryWindow>;

pub fn in_reader(
    view: &View,
    vcx: &mut VisualTestContext,
    act: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>),
) {
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    reader.update(vcx, act);
}
