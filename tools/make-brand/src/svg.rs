use crate::theme::Theme;

/// The mark on a 64-unit grid. Every outer corner has a radius of 1 unit; the two inner
/// corners of the W are sharp.
pub const MARK_PATH: &str = concat!(
    "M17 4H47A1 1 0 0 1 48 5V56A1 1 0 0 1 46.118 56.471L40 45",
    "L32.747 53.159A1 1 0 0 1 31.253 53.159L24 45L17.882 56.471",
    "A1 1 0 0 1 16 56V5A1 1 0 0 1 17 4Z",
);
/// The tight box of the mark on that grid: x, y, width, height.
pub const MARK_X: f64 = 16.0;
pub const MARK_Y: f64 = 4.0;
pub const MARK_W: f64 = 32.0;
pub const MARK_H: f64 = 53.0;

/// The mark in the app icon: 0.8 of the icon grid, centred on the middle of the mark.
pub const ICON_MARK: &str = "translate(32 32) scale(0.8) translate(-32 -30.5)";

/// The macOS icon grid: a 1024 canvas with an 824 body.
pub const CANVAS: u32 = 1024;
pub const BODY: u32 = 824;
/// The black edge, inside the body.
pub const EDGE: f64 = 13.0;
/// The CSS angle of the lit gradient, and its stops.
pub const GRADIENT_DEG: f64 = 165.0;
pub const GRADIENT_STOPS: [f64; 3] = [0.0, 0.55, 1.0];

/// A number for SVG: three decimals at most, without trailing zeros.
pub fn num(v: f64) -> String {
    let s = format!("{v:.3}");
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        s
    };
    if s == "-0" { "0".to_owned() } else { s }
}

pub fn svg(width: f64, height: f64, view_box: &str, body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"{view_box}\">{body}</svg>\n",
        num(width),
        num(height)
    )
}

pub fn mark_svg(fill: &str) -> String {
    svg(
        MARK_W,
        MARK_H,
        &format!("{MARK_X} {MARK_Y} {MARK_W} {MARK_H}"),
        &format!("<path fill=\"{fill}\" d=\"{MARK_PATH}\"/>"),
    )
}

/// The rail icon: a mask on the square grid of the UI icons, the mark centred.
pub fn rail_icon_svg() -> String {
    svg(
        16.0,
        16.0,
        "0 0 64 64",
        &format!("<path fill=\"#000\" transform=\"translate(0 1.5)\" d=\"{MARK_PATH}\"/>"),
    )
}

/// The continuous-corner icon shape: a superellipse of exponent `n`, as `steps` points.
pub fn squircle(cx: f64, cy: f64, half: f64, n: f64, steps: usize) -> String {
    let points: Vec<String> = (0..steps)
        .map(|i| {
            let t = 2.0 * std::f64::consts::PI * i as f64 / steps as f64;
            let (c, s) = (t.cos(), t.sin());
            let x = cx + half * c.abs().powf(2.0 / n).copysign(c);
            let y = cy + half * s.abs().powf(2.0 / n).copysign(s);
            format!("{} {}", num(x), num(y))
        })
        .collect();
    format!("M{}Z", points.join("L"))
}

/// The lit gradient over a square, as CSS draws `linear-gradient(165deg, …)`: the line
/// runs through the centre at the angle, and its ends lie where the perpendiculars
/// through the corners cross it.
pub fn gradient(id: &str, theme: &Theme, x: f64, y: f64, size: f64) -> String {
    let a = GRADIENT_DEG.to_radians();
    let (dx, dy) = (a.sin(), -a.cos());
    let half = size * (a.sin().abs() + a.cos().abs()) / 2.0;
    let (cx, cy) = (x + size / 2.0, y + size / 2.0);
    let colors = [theme.light, theme.accent, theme.dark];
    let stops: String = GRADIENT_STOPS
        .iter()
        .zip(colors)
        .map(|(o, c)| format!("<stop offset=\"{}\" stop-color=\"{c}\"/>", num(*o)))
        .collect();
    format!(
        "<linearGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">{stops}</linearGradient>",
        num(cx - dx * half),
        num(cy - dy * half),
        num(cx + dx * half),
        num(cy + dy * half)
    )
}

/// The macOS app icon: the body on the 1024 grid, without the shadow.
pub fn icon_svg(theme: &Theme) -> String {
    let (canvas, body) = (f64::from(CANVAS), f64::from(BODY));
    let off = (canvas - body) / 2.0;
    let c = canvas / 2.0;
    let defs = format!("<defs>{}</defs>", gradient("lit", theme, off, off, body));
    let shape = if theme.edge {
        format!(
            "<path fill=\"#0a0a0a\" d=\"{}\"/><path fill=\"url(#lit)\" d=\"{}\"/>",
            squircle(c, c, body / 2.0, 5.0, 720),
            squircle(c, c, body / 2.0 - EDGE, 5.0, 720)
        )
    } else {
        format!(
            "<path fill=\"url(#lit)\" d=\"{}\"/>",
            squircle(c, c, body / 2.0, 5.0, 720)
        )
    };
    let mark = format!(
        "<path fill=\"{}\" transform=\"translate({} {}) scale({}) {ICON_MARK}\" d=\"{MARK_PATH}\"/>",
        theme.on,
        num(off),
        num(off),
        num(body / 64.0)
    );
    svg(
        canvas,
        canvas,
        &format!("0 0 {CANVAS} {CANVAS}"),
        &(defs + &shape + &mark),
    )
}

/// A full-bleed square or rounded square: the favicon and the web icons.
pub fn tile_svg(theme: &Theme, size: u32, radius_ratio: f64) -> String {
    let s = f64::from(size);
    let defs = format!("<defs>{}</defs>", gradient("lit", theme, 0.0, 0.0, s));
    let shape = format!(
        "<rect width=\"{size}\" height=\"{size}\" rx=\"{}\" fill=\"url(#lit)\"/>",
        num(s * radius_ratio)
    );
    let mark = format!(
        "<path fill=\"{}\" transform=\"scale({}) {ICON_MARK}\" d=\"{MARK_PATH}\"/>",
        theme.on,
        num(s / 64.0)
    );
    svg(
        s,
        s,
        &format!("0 0 {size} {size}"),
        &(defs + &shape + &mark),
    )
}

/// The two layers for Icon Composer: the full-bleed background and the mark.
pub fn layer_svgs(theme: &Theme) -> (String, String) {
    let canvas = f64::from(CANVAS);
    let view_box = format!("0 0 {CANVAS} {CANVAS}");
    let background = svg(
        canvas,
        canvas,
        &view_box,
        &format!(
            "<defs>{}</defs><rect width=\"{CANVAS}\" height=\"{CANVAS}\" fill=\"url(#lit)\"/>",
            gradient("lit", theme, 0.0, 0.0, canvas)
        ),
    );
    let mark = svg(
        canvas,
        canvas,
        &view_box,
        &format!(
            "<path fill=\"{}\" transform=\"scale({}) {ICON_MARK}\" d=\"{MARK_PATH}\"/>",
            theme.on,
            num(canvas / 64.0)
        ),
    );
    (background, mark)
}

#[cfg(test)]
#[path = "svg_tests.rs"]
mod tests;
