//! The tone map: from linear HDR colour to sRGB display values. The shader
//! `shaders/post.metal` does the same on the GPU; these CPU functions are the reference for
//! the tests and for the scene logic (docs/engine/render3d.md, "Tone map").

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToneMap {
    /// The Khronos PBR Neutral curve: colours below about 0.76 keep their value and hue
    /// (minus a small offset of the darkest channel, taken from all channels in proportion,
    /// so that a dark colour keeps its hue); brighter colours roll off to white.
    #[default]
    Neutral,
    /// The ACES filmic fit by Krzysztof Narkowicz: more contrast, desaturated highlights.
    AcesFilmic,
    /// AgX (Troy Sobotka's curve, with the polynomial fit of Benjamin Wrensch): a log
    /// encoding with a wide range, soft highlights that turn to white without a hue shift,
    /// as film does.
    Agx,
}

pub fn tone_map(curve: ToneMap, rgb: [f32; 3]) -> [f32; 3] {
    match curve {
        ToneMap::Neutral => neutral(rgb),
        ToneMap::AcesFilmic => rgb.map(aces),
        ToneMap::Agx => agx(rgb),
    }
}

fn mat3(m: [[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    // Columns, as in the shader.
    std::array::from_fn(|i| m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2])
}

const SRGB_TO_2020: [[f32; 3]; 3] = [
    [0.6274, 0.0691, 0.0164],
    [0.3293, 0.9195, 0.0880],
    [0.0433, 0.0113, 0.8956],
];
const REC2020_TO_SRGB: [[f32; 3]; 3] = [
    [1.6605, -0.1246, -0.0182],
    [-0.5876, 1.1329, -0.1006],
    [-0.0728, -0.0083, 1.1187],
];
const AGX_INSET: [[f32; 3]; 3] = [
    [0.856_627_15, 0.137_318_97, 0.111_898_21],
    [0.095_121_24, 0.761_242, 0.076_799_42],
    [0.048_251_6, 0.101_439_04, 0.811_302_37],
];
const AGX_OUTSET: [[f32; 3]; 3] = [
    [1.127_100_6, -0.141_329_76, -0.141_329_76],
    [-0.110_606_64, 1.157_823_7, -0.110_606_64],
    [-0.016_493_94, -0.016_493_94, 1.251_936_4],
];

/// The AgX tone map of one linear sRGB colour.
pub fn agx(rgb: [f32; 3]) -> [f32; 3] {
    const MIN_EV: f32 = -12.473_93;
    /// The top of the log encoding of the AgX curve, in stops (log2 of the linear value).
    /// A brighter channel clamps to the top of the curve. With `MIN_EV`, the encoding
    /// covers 16.5 stops. `shaders/post.metal` and
    /// `shaders/wgsl/post.wgsl` use the same value.
    const MAX_EV: f32 = 4.026_069;
    let c = mat3(AGX_INSET, mat3(SRGB_TO_2020, rgb));
    let c = c.map(|v| {
        let x = ((v.max(1e-10).log2() - MIN_EV) / (MAX_EV - MIN_EV)).clamp(0.0, 1.0);
        let x2 = x * x;
        let x4 = x2 * x2;
        15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x
            - 0.00232
    });
    let c = mat3(AGX_OUTSET, c).map(|v| v.max(0.0).powf(2.2));
    mat3(REC2020_TO_SRGB, c).map(|v| v.clamp(0.0, 1.0))
}

pub fn neutral(mut c: [f32; 3]) -> [f32; 3] {
    const START: f32 = 0.8 - 0.04;
    const DESATURATION: f32 = 0.15;
    let x = c[0].min(c[1]).min(c[2]);
    let offset = if x < 0.08 { x - 6.25 * x * x } else { 0.04 };
    // The toe takes the offset from the brightest channel and the same share from the
    // others, so that a dark colour keeps its hue.
    let peak = c[0].max(c[1]).max(c[2]);
    if peak > 0.0 {
        let f = 1.0 - offset / peak;
        for v in &mut c {
            *v *= f;
        }
    }
    let peak = c[0].max(c[1]).max(c[2]);
    if peak < START {
        return c;
    }
    let d = 1.0 - START;
    let new_peak = 1.0 - d * d / (peak + d - START);
    let g = 1.0 - 1.0 / (DESATURATION * (peak - new_peak) + 1.0);
    c.map(|v| {
        let v = v * new_peak / peak;
        v + (new_peak - v) * g
    })
}

/// The ACES filmic fit of Narkowicz (2015), per channel.
pub fn aces(x: f32) -> f32 {
    let x = x.max(0.0);
    ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
}

pub fn srgb_encode(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

pub fn srgb_decode(v: f32) -> f32 {
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// The 8-bit sRGB value that the tone-map pass writes for a linear HDR colour.
pub fn display_value(curve: ToneMap, exposure: f32, rgb: [f32; 3]) -> [u8; 3] {
    tone_map(curve, rgb.map(|v| v * exposure)).map(|v| (srgb_encode(v) * 255.0).round() as u8)
}

#[cfg(test)]
#[path = "tone_map_tests.rs"]
mod tests;
