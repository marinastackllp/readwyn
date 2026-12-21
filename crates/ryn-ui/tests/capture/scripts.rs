//! The capture screens of the scripts: the letters of Latin and the forms of Han, and the
//! system language of a capture.

use super::*;

/// Each letter of the Latin languages of the app, in each face of the UI and its weights:
/// a letter that a face lacks draws in another design (`ryn_ui::fonts`,
/// `fonts_latin_letters_tests.rs`).
pub(crate) struct LatinLetters;

impl gpui::Render for LatinLetters {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{FontWeight, ParentElement, Styled, div, rgb};
        const LINES: [&str; 4] = [
            "ÄÖÜäöüßẞ „Grüße“ ÀÂÆÇÉÈÊËÎÏÔŒÙÛÜŸàâæçéèêëîïôœùûüÿ «déjà»",
            "ÁÉÍÓÚÑÜáéíóúñü ¿Qué? ¡Sí! ÌÍÎÒÓÙàèéìíîòóù ÁÂÃÀÇÉÊÍÓÔÕÚáâãàçéêíóôõú",
            "ĄĆĘŁŃÓŚŹŻąćęłńóśźż „Zażółć gęślą jaźń” – — … · ’ ”",
            "1,204 · 1.204 · 1\u{00A0}204 · 0.8 MB",
        ];
        // Not UI text: the families and the weights of the faces of the UI.
        let faces: [(&str, &[f32]); 4] = [
            ("Geist", &[400., 500., 600., 700.]),
            ("Literata", &[400., 500., 600., 700.]),
            ("Lexend", &[400., 700.]),
            ("Atkinson Hyperlegible", &[400., 700.]),
        ];
        let mut sheet = div()
            .size_full()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x1c1f24))
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(px(6.));
        for (family, weights) in faces {
            for weight in weights {
                sheet = sheet.child(
                    div()
                        .font_family(family)
                        .font_weight(FontWeight(*weight))
                        .text_size(px(13.))
                        .line_height(px(17.))
                        .child(format!("{family} {weight}: {}", LINES.join("  "))),
                );
            }
        }
        sheet
    }
}

/// The same characters in Japanese, Simplified Chinese, Traditional Chinese, and Korean,
/// each line in the font of the system of its language: each line draws the forms of its
/// language (`docs/ui/components.md`, "The fonts of the scripts"; no board).
pub(crate) struct HanForms;

impl gpui::Render for HanForms {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement, Styled, div, rgb};
        // Characters whose forms differ between the four languages.
        // Not UI text: a sample of characters.
        const SAMPLE: &str = "直 骨 角 写 誤 説 次 冷 化 令 海 曜 半 述 吾";
        let mut sheet = div()
            .size_full()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x1c1f24))
            .p(px(24.))
            .flex()
            .flex_col()
            .gap(px(16.));
        let scripts = [
            Script::Japanese,
            Script::SimplifiedChinese,
            Script::TraditionalChinese,
            Script::Korean,
        ];
        for script in scripts {
            let family = ryn_ui::languages::system_fonts::system_font(script);
            let label = format!(
                "{} · {}",
                ryn_view::languages::language_name(script.language()),
                family.unwrap_or("—")
            );
            sheet = sheet.child(
                div()
                    .flex()
                    .gap(px(24.))
                    .items_center()
                    .child(div().w(px(260.)).text_size(px(13.)).child(label))
                    .child(
                        div()
                            // The font of the system of the language is the family of the
                            // line: on Linux, cosmic-text has one list of fallbacks for every
                            // font, so a fallback for each line would draw one form for all.
                            // Not UI text: a font family.
                            .font(gpui::font(family.unwrap_or("Geist").to_owned()))
                            .text_size(px(40.))
                            .child(SAMPLE),
                    ),
            );
        }
        sheet
    }
}

/// The language of the app and the fonts of the system that the boards of `screen` show,
/// before the first text. On the screens of the offer of a language, the system is in
/// Tamil, which has no font here: the app is in English with the offer. The fonts of the
/// system are those of the boards of each system, whatever the VM has (`SettingsLanguage`,
/// `LinuxSettingsLanguage`, `WindowsSettingsLanguage`). The book in Japanese of the reader
/// has no font of the system.
///
/// The app runs in a language only if its script has a font (`ryn_core::languages::decide`),
/// so the script of the language of the app always has the first font of the system of
/// its table (`system_fonts::candidates`): on Linux, Noto Sans Tamil for a capture in
/// Tamil. Without it, the text of the app drew with the small font of the names, which
/// lacks letters such as ங and ந: these letters took a font of the system in the weight of
/// the text, and the other letters the one weight of the small font, so a bold word mixed
/// two weights (`docs/ui/components.md`, "The fonts of the scripts").
///
/// A script with a Readwyn font in the folder of `RYN_SCRIPT_FONTS` has no font of the
/// system: it draws with its Readwyn font (`readwyn_fonts`).
pub(crate) fn capture_languages(screen: &str) {
    use ryn_ui::languages::system_fonts;
    // The forms of the Han characters use the real fonts of the system.
    if screen == "han-forms" {
        return;
    }
    if screen.starts_with("library-language-offer") {
        ryn_text::set_language(ryn_text::Decision {
            language: "en".into(),
            wanted: "ta".into(),
        });
    }
    let mut of_system: [Option<&'static str>; 5] = if screen == "reader-script-offer" {
        [None; 5]
    } else if cfg!(target_os = "macos") {
        [
            Some("Tamil Sangam MN"),
            Some("Hiragino Sans"),
            Some("PingFang SC"),
            Some("PingFang TC"),
            Some("Apple SD Gothic Neo"),
        ]
    } else if cfg!(windows) {
        [
            Some("Nirmala UI"),
            Some("Yu Gothic UI"),
            Some("Microsoft YaHei UI"),
            Some("Microsoft JhengHei UI"),
            Some("Malgun Gothic"),
        ]
    } else {
        [None, None, Some("Noto Sans CJK SC"), None, None]
    };
    let book = (screen == "reader-script-offer").then_some(Script::Japanese);
    if let Some(script) = Script::of_language(ryn_text::language())
        && Some(script) != book
        && let Some(at) = Script::ALL.iter().position(|s| *s == script)
    {
        of_system[at] = of_system[at].or(system_fonts::candidates(script).first().copied());
    }
    // A script with a Readwyn font of `RYN_SCRIPT_FONTS` draws with that font only: the
    // check of the Readwyn font without a font of the system (`fonts hide`).
    for (at, script) in Script::ALL.into_iter().enumerate() {
        if crate::readwyn_fonts::readwyn_font(script).is_some() {
            of_system[at] = None;
        }
    }
    system_fonts::assume(Script::ALL.into_iter().zip(of_system).collect());
}
