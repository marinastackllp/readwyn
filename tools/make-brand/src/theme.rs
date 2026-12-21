//! The accents of the design system Quire (`crates/ryn-ui/assets/design/tokens.json`) as
//! the brand uses them.

/// One accent: the icon gradient (light, accent, dark), the colour of the mark on the
/// accent, the colour of the mark and of the word on a light ground, whether
/// the icon has a black edge, and the bottom stop of the gradient in the `.icon`. On a
/// light ground the mark takes the accent-line colour, which keeps 3:1 on white.
pub struct Theme {
    pub light: &'static str,
    pub accent: &'static str,
    pub dark: &'static str,
    pub on: &'static str,
    pub mark: &'static str,
    pub ink: &'static str,
    pub edge: bool,
    pub icon_bottom: &'static str,
}

pub const INK: &str = "#0b0d12";
pub const WHITE: &str = "#ffffff";

pub const THEMES: [(&str, Theme); 5] = [
    (
        "cobalt",
        Theme {
            light: "#6f8dff",
            accent: "#2f5bff",
            dark: "#2448d8",
            on: "#ffffff",
            mark: "#2f5bff",
            ink: "#0d1017",
            edge: false,
            icon_bottom: "#1e4cf5",
        },
    ),
    (
        "mint",
        Theme {
            light: "#7ff0df",
            accent: "#2dd4bf",
            dark: "#14a897",
            on: "#042420",
            mark: "#0d9488",
            ink: "#0d1017",
            edge: false,
            icon_bottom: "#1fc4ae",
        },
    ),
    (
        "ember",
        Theme {
            light: "#ff9466",
            accent: "#ff5a1f",
            dark: "#e0420a",
            on: "#0c0c0d",
            mark: "#ff5a1f",
            ink: "#0d1017",
            edge: false,
            icon_bottom: "#f9480e",
        },
    ),
    (
        "lime",
        Theme {
            light: "#e4ff80",
            accent: "#c8ff00",
            dark: "#a8d900",
            on: "#0a0a0a",
            mark: "#5f8f00",
            ink: "#0d1017",
            edge: false,
            icon_bottom: "#b4f900",
        },
    ),
    (
        "magenta",
        Theme {
            light: "#ff7ab3",
            accent: "#ff2e88",
            dark: "#d9106a",
            on: "#0a0a0a",
            mark: "#ff2e88",
            ink: "#0d1017",
            edge: false,
            icon_bottom: "#f51c78",
        },
    ),
];

pub fn theme(name: &str) -> &'static Theme {
    &THEMES
        .iter()
        .find(|(n, _)| *n == name)
        .expect("a known accent")
        .1
}
