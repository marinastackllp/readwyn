//! The drawings of reading devices that the device box shows. `ryn-make-brand devices`
//! (`tools/make-brand`) writes them to `assets/devices`. The app draws them in the colours of
//! the theme.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use gpui::{Image, ImageFormat};
use parking_lot::Mutex;

use crate::theme::{Rgba, Theme};

macro_rules! drawings {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../assets/devices/", $name, ".svg")).as_slice())),*]
    };
}

const DRAWINGS: &[(&str, &[u8])] = drawings!(
    "kobo-310",
    "kobo-320",
    "kobo-330",
    "kobo-340",
    "kobo-350",
    "kobo-360",
    "kobo-370",
    "kobo-371",
    "kobo-372",
    "kobo-373",
    "kobo-374",
    "kobo-375",
    "kobo-376",
    "kobo-378",
    "kobo-379",
    "kobo-380",
    "kobo-381",
    "kobo-382",
    "kobo-383",
    "kobo-384",
    "kobo-386",
    "kobo-387",
    "kobo-388",
    "kobo-389",
    "kobo-390",
    "kobo-391",
    "kobo-393",
    "kindle",
    "kindle-keyboard",
    "generic",
    "none",
);

/// Swaps red and blue in every `#rrggbb` colour. GPUI 0.2 uploads a rendered SVG image
/// as RGBA where it reads BGRA, so it shows red and blue swapped; this undoes that.
fn swap_red_and_blue(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(i) = rest.find('#') {
        out.push_str(&rest[..=i]);
        rest = &rest[i + 1..];
        let hex = rest
            .get(..6)
            .filter(|h| h.chars().all(|c| c.is_ascii_hexdigit()));
        let next = rest[6.min(rest.len())..].chars().next();
        match hex {
            Some(hex) if !next.is_some_and(|c| c.is_ascii_hexdigit()) => {
                out.push_str(&hex[4..6]);
                out.push_str(&hex[2..4]);
                out.push_str(&hex[0..2]);
                rest = &rest[6..];
            }
            _ => {}
        }
    }
    out.push_str(rest);
    out
}

/// The colours of a drawing (`Sync.dc.html`, `SyncNoDevice.dc.html`): the body in
/// `ctrl` with its edge and keys in `ink-2`, the screen in `win`, the text on the screen
/// in `line`, and the outline of no device in `ctrl-line`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ArtColours {
    pub body: Rgba,
    pub edge: Rgba,
    pub screen: Rgba,
    pub text: Rgba,
    pub empty: Rgba,
}

impl ArtColours {
    pub fn of(t: &Theme) -> Self {
        let colors = &t.colors;
        Self {
            body: colors.ctrl,
            edge: colors.ink_2,
            screen: colors.win,
            text: colors.line,
            empty: colors.ctrl_line,
        }
    }
}

/// `svg` with the colours of `tools/make-brand/src/devices.rs` in `colours`. The colours of a
/// colour page stay.
fn recolour(svg: &str, colours: ArtColours) -> String {
    let hex = |colour: Rgba| format!("#{:06x}", colour >> 8);
    [
        ("#2a2a2e", colours.body),
        ("#47474d", colours.edge),
        ("#3d3d43", colours.edge),
        ("#ecebe5", colours.screen),
        ("#b8b6ae", colours.text),
        ("#8a857b", colours.empty),
    ]
    .into_iter()
    .fold(svg.to_owned(), |svg, (from, to)| {
        svg.replace(from, &hex(to))
    })
}

type Images = HashMap<(&'static str, ArtColours), Arc<Image>>;

fn image(name: &'static str, colours: ArtColours) -> Arc<Image> {
    static IMAGES: OnceLock<Mutex<Images>> = OnceLock::new();
    let mut images = IMAGES.get_or_init(Default::default).lock();
    images
        .entry((name, colours))
        .or_insert_with(|| {
            let bytes = DRAWINGS
                .iter()
                .find(|(n, _)| *n == name)
                .expect("each caller gives a name of `DRAWINGS`")
                .1;
            let svg = recolour(&String::from_utf8_lossy(bytes), colours);
            let svg = swap_red_and_blue(&svg);
            Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()))
        })
        .clone()
}

pub fn device_art(art: Option<&str>, colours: ArtColours) -> Arc<Image> {
    let name = art
        .and_then(|key| DRAWINGS.iter().find(|(n, _)| *n == key))
        .map_or("generic", |(n, _)| *n);
    image(name, colours)
}

/// True if the drawing `art` has a grip at one side of its screen (`Grip` and `GripPlain`
/// in `tools/make-brand/src/devices.rs`): the Kobo Forma, Libra, Sage, and Elipsa.
pub fn has_grip(art: Option<&str>) -> bool {
    matches!(
        art,
        Some(
            "kobo-380"
                | "kobo-383"
                | "kobo-384"
                | "kobo-387"
                | "kobo-388"
                | "kobo-389"
                | "kobo-390"
        )
    )
}

pub fn no_device_art(colours: ArtColours) -> Arc<Image> {
    image("none", colours)
}

#[cfg(test)]
#[path = "device_art_tests.rs"]
mod tests;
