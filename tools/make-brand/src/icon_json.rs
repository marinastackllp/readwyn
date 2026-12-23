//! The background is a two-stop fill, so it cannot hold the three stops of the lit gradient: with
//! `icon_bottom`, the render by ictool matches the flat icon best.
//! The black edge is not in the `.icon`: the system draws the edge of every icon.

use serde_json::{Value, json};

use crate::theme::Theme;

/// The colours of the "system-dark" fill, written out. With the preset, actool of Xcode 27 names
/// the gradient "system-dark", and macOS 26 then draws the mark white instead of in its dark fill.
const DARK: [&str; 2] = ["#2d2d2d", "#0c0c0c"];

pub fn icon_color(hex: &str) -> String {
    let channel = |i: usize| f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0)) / 255.0;
    format!(
        "srgb:{:.5},{:.5},{:.5},1.00000",
        channel(1),
        channel(3),
        channel(5)
    )
}

fn text(value: &Value) -> String {
    fn sorted(v: &Value) -> Value {
        match v {
            Value::Object(map) => {
                let mut keys: Vec<&String> = map.keys().collect();
                keys.sort();
                let mut out = serde_json::Map::new();
                for k in keys {
                    out.insert(k.clone(), sorted(&map[k]));
                }
                Value::Object(out)
            }
            Value::Array(items) => Value::Array(items.iter().map(sorted).collect()),
            other => other.clone(),
        }
    }
    let mut out = serde_json::to_string_pretty(&sorted(value)).unwrap_or_default();
    out.push('\n');
    out
}

pub fn icon_json(theme: &Theme) -> String {
    // The 165 degrees of the lit gradient, in unit coordinates.
    let gradient = json!({
        "linear-gradient": [icon_color(theme.light), icon_color(theme.icon_bottom)],
        "orientation": {"start": {"x": 0.34, "y": 0}, "stop": {"x": 0.66, "y": 1}},
    });
    let icon = json!({
        "fill-specializations": [
            {"value": gradient},
            {"appearance": "dark", "value": {
                "linear-gradient": [icon_color(DARK[0]), icon_color(DARK[1])],
                "orientation": {"start": {"x": 0.5, "y": 0}, "stop": {"x": 0.5, "y": 1}},
            }},
        ],
        "groups": [{
            "layers": [{
                "fill-specializations": [
                    {"appearance": "dark", "value": {"solid": icon_color(theme.light)}},
                    {"appearance": "tinted", "value": {"solid": "extended-gray:1.00000,1.00000"}},
                ],
                "glass": true,
                "image-name": "mark.svg",
                "name": "mark",
                "position": {"scale": 1, "translation-in-points": [0, 0]},
            }],
            "shadow": {"kind": "neutral", "opacity": 0.5},
            "specular": true,
            "translucency": {"enabled": false, "value": 0},
        }],
        "supported-platforms": {"squares": ["macOS"]},
    });
    text(&icon)
}

#[cfg(test)]
#[path = "icon_json_tests.rs"]
mod tests;
