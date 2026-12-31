use super::quit_while_a_change_of_the_library_is_open::click;
use super::setting_not_stored::fake;
use super::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_ui::LibraryWindow;

pub type View = Entity<LibraryWindow>;
pub type Step = fn(&mut VisualTestContext);

pub const CHOICE: (Step, &str) = (
    |vcx| click(vcx, Role::RadioButton, "Emma, British"),
    "The setting was not saved. The disk is full.",
);

pub fn open_book(cx: &mut TestAppContext, fails: bool) -> (View, &mut VisualTestContext) {
    let chapter = chapter("吾輩は猫である。", 4, vec![]);
    let mut book = reader_book("吾輩は猫である", &chapter, 0);
    book.language = Some("ja".into());
    let fake = fake();
    *fake.voice_packs.lock().unwrap() = vec![VoicePack {
        id: "natural".into(),
        quality: VoiceQuality::Natural,
        languages: vec!["ja".into()],
        size: 123_000_000,
        state: DictionaryState::Ready,
        kept: 0,
    }];
    let saves_fail = fake.saves_fail.clone();
    let (view, vcx) = open_reader(cx, fake, book, chapter, 1280., 800.);
    *saves_fail.lock().unwrap() = fails;
    (view, vcx)
}
