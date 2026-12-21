//! The photo assets of the 3D library (`docs/library/3d.md`, "Assets"): CC0 textures, sky
//! panoramas, and glTF models. `tools/fetch-library3d-assets` puts them into
//! `.tools/library3d/` and checks each file. The app downloads the files that a library needs
//! ([`use_folder`]). Without them the scene uses plain materials and simple shapes, and the
//! log says so.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use parking_lot::Mutex;
use rayon::prelude::*;
use ryn_parse::bytes::Cursor;
use ryn_render3d::{ColorSpace, Texture};

/// The folder that the app chose ([`use_folder`]): `None` while it chose none.
static CHOSEN: Mutex<Option<Option<PathBuf>>> = Mutex::new(None);

/// The folder of the assets: the knob `READWYN_LIBRARY3D_ASSETS`
/// ([`ryn_knobs::LIBRARY3D_ASSETS`]), else the folder that the app chose
/// ([`use_folder`]), else `.tools/library3d` of the checkout (tests, examples, and a debug
/// run). `None` if there is none: the scene then uses plain materials and simple shapes.
pub fn root() -> Option<PathBuf> {
    static FOUND: OnceLock<Option<PathBuf>> = OnceLock::new();
    if let Some(chosen) = CHOSEN.lock().clone() {
        if let Some(p) = ryn_knobs::LIBRARY3D_ASSETS.var_os() {
            let p = PathBuf::from(p);
            return p.is_dir().then_some(p);
        }
        return chosen;
    }
    FOUND
        .get_or_init(|| {
            let found = find_root();
            match &found {
                Some(p) => eprintln!("3D library: assets in {}", p.display()),
                None => eprintln!(
                    "3D library: no assets (run tools/fetch-library3d-assets): plain materials"
                ),
            }
            found
        })
        .clone()
}

/// The app chooses the folder of the downloaded assets (`docs/library/3d.md`, "Assets"):
/// `Some` when every file that the library needs is there, `None` for plain materials. After
/// the first call, [`root`] no longer looks in the checkout. The knob
/// `READWYN_LIBRARY3D_ASSETS` still wins.
pub fn use_folder(folder: Option<PathBuf>) {
    *CHOSEN.lock() = Some(folder);
}

fn find_root() -> Option<PathBuf> {
    if let Some(p) = ryn_knobs::LIBRARY3D_ASSETS.var_os() {
        let p = PathBuf::from(p);
        return p.is_dir().then_some(p);
    }
    let starts = [
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
        std::env::current_dir().ok(),
    ];
    for start in starts.into_iter().flatten() {
        for dir in start.ancestors() {
            let p = dir.join(".tools/library3d");
            if p.join("textures").is_dir() {
                return Some(p);
            }
        }
    }
    None
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A colour image (sRGB).
    Color,
    /// A colour image whose dark background becomes transparent: leaves on black.
    ColorMasked,
    /// Data: a normal map (linear).
    Linear,
    /// The pattern of a photo without its colour: the luminance divided by its mean, times
    /// 0.5, in a linear texture. `strength` (in hundredths) keeps that much of the pattern.
    /// The material's base colour, times 2, gives the colour.
    Detail { strength: u8 },
    /// An ORM texture (occlusion, roughness, metalness) from a glTF metallic-roughness image
    /// (G roughness, B metalness) and an optional occlusion image (R).
    Orm { occlusion: Option<PathBuf> },
    /// An ORM texture from a grey roughness image: occlusion 1, metalness 0.
    Roughness,
    /// An ORM texture of a metal from a grey roughness image: occlusion 1, metalness 1, so
    /// that the metalness of the material is the metalness of the surface.
    MetalRoughness,
    /// The image of the inner kind turned a quarter counter-clockwise: the grain of a veneer
    /// photographed across the image then runs up it, as the planks of a floor need
    /// (`Planks` of `ryn-render3d`). A normal map turns its normals with it.
    Turned(Box<Kind>),
    /// Several veneers in one image: the file as `inner`, then each file of `more` as its own
    /// kind, in upright strips of equal width side by side (across the grain), with a soft
    /// seam between them. A colour strip takes most of the mean colour of the first file, so
    /// that the planks of a floor that take their wood from different strips differ in figure,
    /// not in tone. The planks of one floor then show the wood of several photos.
    Strips {
        inner: Box<Kind>,
        more: Vec<(PathBuf, Kind)>,
    },
}

/// A texture of the scene that the builder asks for: a file and its kind, at most `max`
/// pixels wide (a power of two that halves the image), or an image that the builder made.
enum Request {
    File { path: PathBuf, kind: Kind, max: u32 },
    Made(Texture),
}

/// The textures of one scene. The builder asks for textures as it goes ([`Textures::file`]);
/// [`Textures::finish`] decodes them all at once, in parallel.
#[derive(Default)]
pub struct Textures {
    requests: Vec<Request>,
    index: HashMap<(PathBuf, Kind, u32), usize>,
}

impl Textures {
    /// The index of the texture of the file `path` (relative to the asset root, or absolute)
    /// as `kind`, at most `max` pixels wide.
    pub fn file(&mut self, path: impl AsRef<Path>, kind: Kind, max: u32) -> usize {
        let path = match root() {
            Some(r) => r.join(path),
            None => path.as_ref().to_path_buf(),
        };
        let key = (path.clone(), kind.clone(), max);
        if let Some(&i) = self.index.get(&key) {
            return i;
        }
        if let Some(list) = RECORD.get() {
            list.lock().textures.push(key.clone());
        }
        let i = self.requests.len();
        self.requests.push(Request::File { path, kind, max });
        self.index.insert(key, i);
        i
    }

    pub fn made(&mut self, texture: Texture) -> usize {
        self.requests.push(Request::Made(texture));
        self.requests.len() - 1
    }

    pub fn len(&self) -> usize {
        self.requests.len()
    }

    pub fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }

    /// Decodes every file. A file that does not decode gives a neutral texture of its kind,
    /// and the log names it.
    pub fn finish(self) -> Vec<Texture> {
        self.requests
            .into_par_iter()
            .map(|r| match r {
                Request::Made(t) => t,
                Request::File { path, kind, max } => match read_packed(&path, &kind, max)
                    .map(Ok)
                    .unwrap_or_else(|| decode(&path, &kind, max))
                {
                    Ok(t) => t,
                    Err(e) => {
                        eprintln!("3D library: texture {}: {e}", path.display());
                        neutral(&kind)
                    }
                },
            })
            .collect()
    }
}

/// The texture of a kind that changes nothing: grey for colour, a flat normal, white ORM.
fn neutral(kind: &Kind) -> Texture {
    if let Kind::Turned(inner) | Kind::Strips { inner, .. } = kind {
        return neutral(inner);
    }
    let (rgba, color_space) = match kind {
        Kind::Color | Kind::ColorMasked => ([200, 200, 200, 255], ColorSpace::Srgb),
        Kind::Linear => ([128, 128, 255, 255], ColorSpace::Linear),
        Kind::Detail { .. } => ([128, 128, 128, 255], ColorSpace::Linear),
        Kind::Orm { .. } | Kind::Roughness => ([255, 255, 0, 255], ColorSpace::Linear),
        Kind::MetalRoughness => ([255, 255, 255, 255], ColorSpace::Linear),
        // The `if let` above returned for these two kinds.
        Kind::Turned(_) | Kind::Strips { .. } => unreachable!(),
    };
    Texture {
        compressed: None,
        width: 1,
        height: 1,
        rgba: rgba.to_vec(),
        color_space,
    }
}

struct Rgba {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

fn read_image(path: &Path, max: u32) -> Result<Rgba, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let image = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
    let rgba = image.to_rgba8();
    let mut img = Rgba {
        width: rgba.width(),
        height: rgba.height(),
        data: rgba.into_raw(),
    };
    while img.width > max.max(1) && img.width.is_multiple_of(2) && img.height.is_multiple_of(2) {
        img = halve(&img);
    }
    Ok(img)
}

fn halve(img: &Rgba) -> Rgba {
    let (w, h) = (img.width / 2, img.height / 2);
    let mut data = vec![0u8; (w * h * 4) as usize];
    let src = &img.data;
    let stride = (img.width * 4) as usize;
    data.par_chunks_mut((w * 4) as usize)
        .enumerate()
        .for_each(|(y, row)| {
            let r0 = y * 2 * stride;
            let r1 = r0 + stride;
            for x in 0..w as usize {
                let c = x * 8;
                for k in 0..4 {
                    let sum = src[r0 + c + k] as u32
                        + src[r0 + c + 4 + k] as u32
                        + src[r1 + c + k] as u32
                        + src[r1 + c + 4 + k] as u32;
                    row[x * 4 + k] = ((sum + 2) / 4) as u8;
                }
            }
        });
    Rgba {
        width: w,
        height: h,
        data,
    }
}

/// The image turned a quarter counter-clockwise: the texel at (x, y) goes to (y, W - 1 - x).
/// A normal map (`normals`) turns its normals with it: +x of the image becomes +y (up).
fn turned(img: Rgba, normals: bool) -> Rgba {
    let (w, h) = (img.width as usize, img.height as usize);
    let mut data = vec![0u8; w * h * 4];
    for yn in 0..w {
        for xn in 0..h {
            let (x, y) = (w - 1 - yn, xn);
            let src = &img.data[(y * w + x) * 4..(y * w + x) * 4 + 4];
            let dst = &mut data[(yn * h + xn) * 4..(yn * h + xn) * 4 + 4];
            dst.copy_from_slice(src);
            if normals {
                dst[0] = 255 - src[1];
                dst[1] = src[0];
            }
        }
    }
    Rgba {
        width: h as u32,
        height: w as u32,
        data,
    }
}

fn decode(path: &Path, kind: &Kind, max: u32) -> Result<Texture, String> {
    if let Kind::Strips { inner, more } = kind {
        let first = decode(path, inner, max)?;
        let others = more
            .iter()
            .map(|(p, k)| decode(p, k, max))
            .collect::<Result<Vec<_>, _>>()?;
        let rgba = strips(&first, &others, inner);
        return Ok(Texture { rgba, ..first });
    }
    if let Kind::Turned(inner) = kind {
        let t = decode(path, inner, max)?;
        let img = turned(
            Rgba {
                width: t.width,
                height: t.height,
                data: t.rgba,
            },
            **inner == Kind::Linear,
        );
        return Ok(Texture {
            width: img.width,
            height: img.height,
            rgba: img.data,
            ..t
        });
    }
    let mut img = read_image(path, max)?;
    let color_space = match kind {
        Kind::Color | Kind::ColorMasked => ColorSpace::Srgb,
        _ => ColorSpace::Linear,
    };
    match kind {
        Kind::Color | Kind::Linear | Kind::Turned(_) | Kind::Strips { .. } => {}
        Kind::ColorMasked => {
            // The leaves of the photo models stand on black: the dark texels are cut away.
            for p in img.data.chunks_exact_mut(4) {
                let m = p[0].max(p[1]).max(p[2]);
                p[3] = if m < 14 { 0 } else { 255 };
            }
        }
        Kind::Detail { strength } => {
            let lum = |p: &[u8]| 0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32;
            let n = (img.data.len() / 4).max(1) as f32;
            let mean = img.data.chunks_exact(4).map(lum).sum::<f32>() / n;
            let s = *strength as f32 / 100.0;
            for p in img.data.chunks_exact_mut(4) {
                let v = 0.5 * (1.0 + s * (lum(p) / mean.max(1.0) - 1.0));
                let b = (v * 255.0).round().clamp(0.0, 255.0) as u8;
                p[..3].copy_from_slice(&[b, b, b]);
            }
        }
        Kind::Orm { occlusion } => {
            let ao = match occlusion {
                Some(o) if o != path => Some(read_image(o, img.width)?),
                _ => None,
            };
            let same = occlusion.as_deref() == Some(path);
            for (i, p) in img.data.chunks_exact_mut(4).enumerate() {
                p[0] = match &ao {
                    Some(a) if a.width == img.width && a.height == img.height => a.data[i * 4],
                    _ if same => p[0],
                    _ => 255,
                };
                p[3] = 255;
            }
        }
        Kind::Roughness | Kind::MetalRoughness => {
            let metal = if *kind == Kind::MetalRoughness {
                255
            } else {
                0
            };
            for p in img.data.chunks_exact_mut(4) {
                let r = p[1];
                p.copy_from_slice(&[255, r, metal, 255]);
            }
        }
    }
    Ok(Texture {
        compressed: None,
        width: img.width,
        height: img.height,
        rgba: img.data,
        color_space,
    })
}

/// The strips of `first` and `others` side by side (see [`Kind::Strips`]). Each image must be
/// as large as the first; one that is not keeps the first in its strip.
fn strips(first: &Texture, others: &[Texture], kind: &Kind) -> Vec<u8> {
    let mut kind = kind;
    while let Kind::Turned(inner) = kind {
        kind = inner;
    }
    let color = *kind == Kind::Color;
    // The roughness of each strip is the roughness of the first: planks of one floor shine
    // alike, and none reflects the windows much more than its neighbours.
    let rough = *kind == Kind::Roughness;
    let (w, h) = (first.width as usize, first.height as usize);
    let n = others.len() + 1;
    let mean = |t: &Texture| {
        let mut m = [0f64; 3];
        for p in t.rgba.chunks_exact(4) {
            for k in 0..3 {
                m[k] += p[k] as f64;
            }
        }
        m.map(|v| v / (t.rgba.len() / 4).max(1) as f64)
    };
    let m0 = mean(first);
    // A colour strip keeps a tenth of its own tone; a roughness strip none.
    let gains: Vec<[f64; 3]> = others
        .iter()
        .map(|t| {
            let m = mean(t);
            std::array::from_fn(|k| {
                if color {
                    (m0[k] / m[k].max(1.0)).powf(0.9)
                } else if rough {
                    m0[k] / m[k].max(1.0)
                } else {
                    1.0
                }
            })
        })
        .collect();
    let images: Vec<Option<&Texture>> = std::iter::once(Some(first))
        .chain(
            others
                .iter()
                .map(|t| (t.width as usize == w && t.height as usize == h).then_some(t)),
        )
        .collect();
    // A colour photo loses most of its broad tone (lighter and darker areas larger than a
    // few centimetres), so that no plank comes out much lighter or darker than the others;
    // the grain stays. The tone of the planks comes from `Planks::tone`.
    let broad: Vec<Option<Broad>> = images
        .iter()
        .map(|t| (color || rough).then(|| Broad::of(t.unwrap_or(first))))
        .collect();
    let band = w as f64 / n as f64;
    let seam = band * 0.06;
    let mut out = first.rgba.clone();
    for y in 0..h {
        for x in 0..w {
            let fx = x as f64;
            let k = ((fx / band) as usize).min(n - 1);
            let local = fx - k as f64 * band;
            let (j, t) = if local < seam && k > 0 {
                (k - 1, 0.5 - 0.5 * (local / seam))
            } else if band - local < seam && k + 1 < n {
                (k + 1, 0.5 - 0.5 * ((band - local) / seam))
            } else {
                (k, 0.0)
            };
            let i = (y * w + x) * 4;
            let texel = |s: usize| -> [f64; 3] {
                let img = images[s].unwrap_or(first);
                let g = if s == 0 { [1.0; 3] } else { gains[s - 1] };
                let f = match &broad[s] {
                    Some(b) => b.even(x, y),
                    None => [1.0; 3],
                };
                std::array::from_fn(|c| img.rgba[i + c] as f64 * g[c] * f[c])
            };
            let (a, b) = (texel(k), texel(j));
            for c in 0..3 {
                out[i + c] = (a[c] * (1.0 - t) + b[c] * t).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

struct Broad {
    cells: Vec<[f64; 3]>,
    whole: [f64; 3],
    width: usize,
    height: usize,
}

impl Broad {
    const CELLS: usize = 16;
    /// The share of the broad tone that stays.
    const KEEP: f64 = 0.25;

    fn of(t: &Texture) -> Broad {
        let (w, h) = (t.width as usize, t.height as usize);
        let n = Self::CELLS;
        let mut sums = vec![[0f64; 4]; n * n];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 4;
                let cell = &mut sums[(y * n / h.max(1)) * n + x * n / w.max(1)];
                for (sum, &v) in cell.iter_mut().zip(&t.rgba[i..i + 3]) {
                    *sum += v as f64;
                }
                cell[3] += 1.0;
            }
        }
        let mut whole = [0f64; 3];
        let total: f64 = sums.iter().map(|s| s[3]).sum();
        for s in &sums {
            for c in 0..3 {
                whole[c] += s[c] / total.max(1.0);
            }
        }
        let cells = sums
            .iter()
            .map(|s| std::array::from_fn(|c| if s[3] > 0.0 { s[c] / s[3] } else { whole[c] }))
            .collect();
        Broad {
            cells,
            whole,
            width: w,
            height: h,
        }
    }

    fn even(&self, x: usize, y: usize) -> [f64; 3] {
        let n = Self::CELLS;
        let at = |p: usize, size: usize| {
            let u =
                ((p as f64 + 0.5) * n as f64 / size.max(1) as f64 - 0.5).clamp(0.0, (n - 1) as f64);
            let i = (u.floor() as usize).min(n - 2);
            (i, u - i as f64)
        };
        let ((i, fx), (j, fy)) = (at(x, self.width), at(y, self.height));
        let cell = |a: usize, b: usize| self.cells[b * n + a];
        std::array::from_fn(|c| {
            let top = cell(i, j)[c] * (1.0 - fx) + cell(i + 1, j)[c] * fx;
            let bottom = cell(i, j + 1)[c] * (1.0 - fx) + cell(i + 1, j + 1)[c] * fx;
            let local = (top * (1.0 - fy) + bottom * fy).max(1.0);
            Self::KEEP + (1.0 - Self::KEEP) * self.whole[c] / local
        })
    }
}

pub fn model(name: &str) -> Option<&'static crate::gltf::Model> {
    if let Some(r) = RECORD.get() {
        r.lock().models.push(name.to_owned());
    }
    // By the path of the file: the folder of the assets can change while the app runs
    // ([`use_folder`]).
    // A model that did not load is not kept: a download can bring it later.
    static MODELS: OnceLock<Mutex<HashMap<PathBuf, &'static crate::gltf::Model>>> = OnceLock::new();
    let path = root()?.join(format!("models/{name}/{name}_1k.gltf"));
    let map = MODELS.get_or_init(Default::default);
    let mut map = map.lock();
    if let Some(model) = map.get(&path) {
        return Some(*model);
    }
    match crate::gltf::load(&path) {
        Ok(m) => {
            let model: &'static crate::gltf::Model = Box::leak(Box::new(m));
            map.insert(path, model);
            Some(model)
        }
        Err(e) => {
            eprintln!("3D library: model {name}: {e}");
            None
        }
    }
}

/// What the scenes ask for while [`record`] is on: the textures (the input of [`pack`]) and
/// the models (`docs/library/3d.md`, "Assets").
#[derive(Default)]
struct Recorded {
    textures: Vec<(PathBuf, Kind, u32)>,
    models: Vec<String>,
}

static RECORD: OnceLock<Mutex<Recorded>> = OnceLock::new();

pub fn record() {
    let _ = RECORD.set(Default::default());
}

/// Forgets what the scenes asked for so far: the next scene records anew.
pub fn clear_recorded() {
    if let Some(r) = RECORD.get() {
        *r.lock() = Recorded::default();
    }
}

/// The names of the models that the scenes asked for, sorted, each once.
pub fn recorded_models() -> Vec<String> {
    let mut list = RECORD
        .get()
        .map(|r| r.lock().models.clone())
        .unwrap_or_default();
    list.sort();
    list.dedup();
    list
}

pub fn recorded() -> Vec<(PathBuf, Kind, u32)> {
    let mut list = RECORD
        .get()
        .map(|r| r.lock().textures.clone())
        .unwrap_or_default();
    list.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
    list.dedup();
    list
}

/// The files under `root` that a scene needs (`docs/library/3d.md`, "Assets"), as paths relative
/// to `root` with `/`, sorted: for each texture of `textures`, its packed file (`packed`,
/// macOS) or its source images (Linux); for each of `models`, its glTF file and its buffers.
/// The glTF files must be under `root`: a model names its buffers there.
pub fn needed_files(
    root: &Path,
    textures: &[(PathBuf, Kind, u32)],
    models: &[String],
    packed: bool,
) -> Result<std::collections::BTreeSet<String>, String> {
    let mut out = std::collections::BTreeSet::new();
    let relative = |p: &Path| -> Result<String, String> {
        let rel = p
            .strip_prefix(root)
            .map_err(|_| format!("{} is not under {}", p.display(), root.display()))?;
        Ok(ryn_parse::path::slash_path(rel))
    };
    for (path, kind, max) in textures {
        if packed {
            out.insert(relative(&packed_path(root, path, kind, *max))?);
        } else {
            out.insert(relative(path)?);
            let mut kinds = vec![kind];
            while let Some(kind) = kinds.pop() {
                match kind {
                    Kind::Orm { occlusion: Some(o) } => {
                        out.insert(relative(o)?);
                    }
                    Kind::Turned(inner) => kinds.push(inner),
                    Kind::Strips { inner, more } => {
                        kinds.push(inner);
                        for (p, k) in more {
                            out.insert(relative(p)?);
                            kinds.push(k);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    for name in models {
        let gltf = format!("models/{name}/{name}_1k.gltf");
        let path = root.join(&gltf);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("model {name}: {e}"))?;
        let json: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("model {name}: {e}"))?;
        for buffer in json["buffers"].as_array().into_iter().flatten() {
            let uri = buffer["uri"]
                .as_str()
                .ok_or_else(|| format!("model {name}: a buffer without a uri"))?;
            out.insert(format!("models/{name}/{uri}"));
        }
        out.insert(gltf);
    }
    Ok(out)
}

const PACKED_NAME: &str = "packed_path ends in the name of a file";

/// The file of the compressed texture of `path` (under the asset root) as `kind`, at most
/// `max` wide: `packed/<hash>.rwt` in the asset root. The hash covers the path relative to the
/// root, the kind, and the size, so that the packed files of a checkout serve a bundle.
pub fn packed_path(root: &Path, path: &Path, kind: &Kind, max: u32) -> PathBuf {
    let relative = |p: &Path| ryn_parse::path::slash_path(p.strip_prefix(root).unwrap_or(p));
    // The kind names its occlusion image by its path relative to the root too.
    let kind = match kind {
        Kind::Orm { occlusion: Some(o) } => format!("Orm {{ occlusion: Some({:?}) }}", relative(o)),
        Kind::Strips { inner, more } => {
            let more: Vec<String> = more
                .iter()
                .map(|(p, k)| format!("({:?}, {k:?})", relative(p)))
                .collect();
            format!("Strips {{ inner: {inner:?}, more: [{}] }}", more.join(", "))
        }
        k => format!("{k:?}"),
    };
    let key = format!("{PACK_VERSION}|{}|{kind}|{max}", relative(path));
    let hash = ryn_hash::fnv1a_64(key.as_bytes());
    root.join("packed").join(format!("{hash:016x}.rwt"))
}

const PACKED_MAGIC: &[u8; 4] = b"RWT1";

/// The version of the packing: a change of the encoding or of the decoding of a kind changes
/// it, so that the packed files of another version are not used.
const PACK_VERSION: u32 = 3;

/// Reads a packed texture: the magic, the width, the height, the colour space (0 sRGB, 1
/// linear), the mean colour (3 floats), the number of levels, then each level as its length
/// and its ASTC 4 × 4 blocks. All numbers little-endian 32 bits.
///
/// On Linux it reads nothing: most GPUs of Linux have no ASTC, so the scene decodes the
/// source images (docs/engine/render3d.md, "Linux").
fn read_packed(path: &Path, kind: &Kind, max: u32) -> Option<Texture> {
    if cfg!(not(target_os = "macos")) {
        return None;
    }
    let root = root()?;
    let bytes = std::fs::read(packed_path(&root, path, kind, max)).ok()?;
    let mut reader = Cursor::new(&bytes);
    if reader.take(4)? != PACKED_MAGIC {
        return None;
    }
    let width = reader.le_u32()?;
    let height = reader.le_u32()?;
    let color_space = if reader.le_u32()? == 0 {
        ColorSpace::Srgb
    } else {
        ColorSpace::Linear
    };
    let mean = [0, 1, 2].map(|_| f32::from_bits(reader.le_u32().unwrap_or(0)));
    let count = reader.le_u32()? as usize;
    let mut levels = Vec::with_capacity(count);
    for _ in 0..count {
        let len = reader.le_u32()? as usize;
        levels.push(reader.take(len)?.to_vec());
    }
    Some(Texture {
        width,
        height,
        rgba: Vec::new(),
        color_space,
        compressed: Some(ryn_render3d::Compressed { levels, mean }),
    })
}

/// Writes the texture `path` (under the asset root `source`) as `kind` (at most `max` wide)
/// compressed into the packed folder of `out`, with its mipmaps down to 4 × 4 texels. The encoder is the ASTC encoder of
/// macOS (ImageIO, through `sips`). Gives the size of the file.
pub fn pack(
    source: &Path,
    out: &Path,
    path: &Path,
    kind: &Kind,
    max: u32,
    work: &Path,
) -> Result<u64, String> {
    let texture = decode(path, kind, max)?;
    let name = packed_path(source, path, kind, max);
    let packed = out.join("packed");
    std::fs::create_dir_all(&packed).map_err(|e| e.to_string())?;
    let out = packed.join(name.file_name().expect(PACKED_NAME));
    let srgb = texture.color_space == ColorSpace::Srgb;
    let n = (texture.rgba.len() / 4).max(1) as f64;
    let mut mean = [0f64; 3];
    for p in texture.rgba.chunks_exact(4) {
        for c in 0..3 {
            let v = p[c] as f32 / 255.0;
            mean[c] += if srgb {
                ryn_render3d::tone_map::srgb_decode(v)
            } else {
                v
            } as f64;
        }
    }
    let mean = mean.map(|m| (m / n) as f32);
    let mut level = Rgba {
        width: texture.width,
        height: texture.height,
        data: texture.rgba,
    };
    let mut blocks = Vec::new();
    let stem = out
        .file_stem()
        .expect(PACKED_NAME)
        .to_string_lossy()
        .to_string();
    loop {
        let png = work.join(format!("{stem}-{}.png", blocks.len()));
        let astc = work.join(format!("{stem}-{}.astc", blocks.len()));
        // The ASTC files of `sips` hold the rows from the bottom up; Metal reads them from the
        // top down. Write the image upside down so that the blocks come out the right way.
        let stride = level.width as usize * 4;
        let flipped: Vec<u8> = level
            .data
            .chunks_exact(stride)
            .rev()
            .flatten()
            .copied()
            .collect();
        image::save_buffer(
            &png,
            &flipped,
            level.width,
            level.height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| e.to_string())?;
        let status = std::process::Command::new("sips")
            .args(["-s", "format", "astc"])
            .arg(&png)
            .arg("--out")
            .arg(&astc)
            .stdout(std::process::Stdio::null())
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!("sips failed on {}", png.display()));
        }
        let data = std::fs::read(&astc).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&png);
        let _ = std::fs::remove_file(&astc);
        // The .astc file: a header of 16 bytes, then the blocks.
        let expected = (level.width.div_ceil(4) * level.height.div_ceil(4)) as usize * 16;
        if data.len() != expected + 16 {
            return Err(format!(
                "{} bytes of ASTC for {} × {}",
                data.len(),
                level.width,
                level.height
            ));
        }
        blocks.push(data[16..].to_vec());
        if level.width <= 4
            || level.height <= 4
            || !level.width.is_multiple_of(2)
            || !level.height.is_multiple_of(2)
        {
            break;
        }
        level = if srgb {
            halve_srgb(&level)
        } else {
            halve(&level)
        };
    }
    let mut file = Vec::new();
    file.extend_from_slice(PACKED_MAGIC);
    for v in [texture.width, texture.height, (!srgb) as u32] {
        file.extend(v.to_le_bytes());
    }
    for m in mean {
        file.extend(m.to_bits().to_le_bytes());
    }
    file.extend((blocks.len() as u32).to_le_bytes());
    for b in &blocks {
        file.extend((b.len() as u32).to_le_bytes());
        file.extend_from_slice(b);
    }
    let tmp = out.with_extension("partial");
    std::fs::write(&tmp, &file).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
    Ok(file.len() as u64)
}

fn halve_srgb(img: &Rgba) -> Rgba {
    let lut: Vec<f32> = (0..256)
        .map(|v| ryn_render3d::tone_map::srgb_decode(v as f32 / 255.0))
        .collect();
    let (w, h) = (img.width / 2, img.height / 2);
    let stride = (img.width * 4) as usize;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h as usize {
        for x in 0..w as usize {
            for k in 0..4 {
                let at = |yy: usize, xx: usize| img.data[yy * stride + xx * 4 + k];
                let (a, b, c, d) = (
                    at(2 * y, 2 * x),
                    at(2 * y, 2 * x + 1),
                    at(2 * y + 1, 2 * x),
                    at(2 * y + 1, 2 * x + 1),
                );
                data[(y * w as usize + x) * 4 + k] = if k == 3 {
                    ((a as u32 + b as u32 + c as u32 + d as u32 + 2) / 4) as u8
                } else {
                    let m = (lut[a as usize] + lut[b as usize] + lut[c as usize] + lut[d as usize])
                        / 4.0;
                    (ryn_render3d::tone_map::srgb_encode(m) * 255.0).round() as u8
                };
            }
        }
    }
    Rgba {
        width: w,
        height: h,
        data,
    }
}

#[cfg(test)]
#[path = "assets_tests.rs"]
mod tests;
