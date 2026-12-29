use super::*;

/// The app runs in a language only if its script has a font, so that script always gets one here:
/// without it, a bold word mixes two weights.
pub(crate) fn capture_languages(screen: &str) {
    use ryn_ui::languages::system_fonts;
    if screen.contains("language-offer") {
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
    for (at, script) in Script::ALL.into_iter().enumerate() {
        if crate::readwyn_fonts::readwyn_font(script).is_some() {
            of_system[at] = None;
        }
    }
    system_fonts::assume(Script::ALL.into_iter().zip(of_system).collect());
}
