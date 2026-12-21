//! A small reader of glTF 2.0 models (the `.gltf` JSON file with its `.bin` buffer and image
//! files), as the Khronos specification describes them: the meshes of the default scene with
//! their node transforms, and their metallic-roughness materials. It reads what the photo
//! models of the 3D library use (`docs/library/3d.md`, "Assets"): triangles with positions,
//! normals, and one set of texture coordinates, and materials with a base colour, normal,
//! metallic-roughness, and occlusion texture, an alpha mask, and two sides.

use std::path::{Path, PathBuf};

use serde_json::Value;

/// A model: its parts in the coordinates of the model (metres, +y up), and their materials.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub parts: Vec<Part>,
    pub materials: Vec<ModelMaterial>,
}

#[derive(Clone, Debug, Default)]
pub struct Part {
    pub name: String,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub material: usize,
}

/// A metallic-roughness material. The texture paths are absolute.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelMaterial {
    pub name: String,
    pub base_color: [f32; 4],
    pub base_texture: Option<PathBuf>,
    pub normal_texture: Option<PathBuf>,
    pub normal_scale: f32,
    /// G: roughness, B: metalness.
    pub metallic_roughness_texture: Option<PathBuf>,
    pub occlusion_texture: Option<PathBuf>,
    pub roughness: f32,
    pub metalness: f32,
    /// `alphaMode` MASK: the cutoff.
    pub alpha_cutoff: Option<f32>,
    /// `alphaMode` BLEND: a transparent surface (glass).
    pub blend: bool,
    pub double_sided: bool,
}

impl Default for ModelMaterial {
    fn default() -> Self {
        ModelMaterial {
            name: String::new(),
            base_color: [1.0; 4],
            base_texture: None,
            normal_texture: None,
            normal_scale: 1.0,
            metallic_roughness_texture: None,
            occlusion_texture: None,
            roughness: 1.0,
            metalness: 1.0,
            alpha_cutoff: None,
            blend: false,
            double_sided: false,
        }
    }
}

impl Model {
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for p in &self.parts {
            for v in &p.positions {
                for i in 0..3 {
                    lo[i] = lo[i].min(v[i]);
                    hi[i] = hi[i].max(v[i]);
                }
            }
        }
        (lo, hi)
    }

    pub fn triangles(&self) -> usize {
        self.parts.iter().map(|p| p.indices.len() / 3).sum()
    }
}

type Result<T> = std::result::Result<T, String>;

pub fn load(path: &Path) -> Result<Model> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let json: Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let dir = path.parent().unwrap_or(Path::new("."));
    let buffers: Vec<Vec<u8>> = array(&json, "buffers")
        .iter()
        .map(|b| {
            let uri = b["uri"].as_str().ok_or("a buffer without a uri")?;
            std::fs::read(dir.join(uri)).map_err(|e| format!("{uri}: {e}"))
        })
        .collect::<Result<_>>()?;
    let doc = Doc {
        json: &json,
        buffers,
        dir,
    };
    let materials = array(&json, "materials")
        .iter()
        .map(|m| doc.material(m))
        .collect();
    let mut model = Model {
        parts: Vec::new(),
        materials,
    };
    let scene = json["scene"].as_u64().unwrap_or(0) as usize;
    let roots: Vec<usize> = match json["scenes"].get(scene) {
        Some(s) => array(s, "nodes")
            .iter()
            .filter_map(|n| n.as_u64().map(|v| v as usize))
            .collect(),
        None => (0..array(&json, "nodes").len()).collect(),
    };
    for root in roots {
        doc.node(root, IDENTITY, &mut model, 0)?;
    }
    Ok(model)
}

fn array<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v[key].as_array().map_or(&[], |a| a.as_slice())
}

/// A column-major 4 × 4 matrix.
type Mat = [f32; 16];
const IDENTITY: Mat = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn mul(a: &Mat, b: &Mat) -> Mat {
    let mut r = [0.0; 16];
    for c in 0..4 {
        for row in 0..4 {
            r[c * 4 + row] = (0..4).map(|k| a[k * 4 + row] * b[c * 4 + k]).sum();
        }
    }
    r
}

fn trs(t: [f32; 3], q: [f32; 4], s: [f32; 3]) -> Mat {
    let [x, y, z, w] = q;
    let r = [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y + z * w),
        2.0 * (x * z - y * w),
        2.0 * (x * y - z * w),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z + x * w),
        2.0 * (x * z + y * w),
        2.0 * (y * z - x * w),
        1.0 - 2.0 * (x * x + y * y),
    ];
    [
        r[0] * s[0],
        r[1] * s[0],
        r[2] * s[0],
        0.0,
        r[3] * s[1],
        r[4] * s[1],
        r[5] * s[1],
        0.0,
        r[6] * s[2],
        r[7] * s[2],
        r[8] * s[2],
        0.0,
        t[0],
        t[1],
        t[2],
        1.0,
    ]
}

fn floats<const N: usize>(v: &Value, default: [f32; N]) -> [f32; N] {
    match v.as_array() {
        Some(a) if a.len() == N => std::array::from_fn(|i| a[i].as_f64().unwrap_or(0.0) as f32),
        _ => default,
    }
}

struct Doc<'a> {
    json: &'a Value,
    buffers: Vec<Vec<u8>>,
    dir: &'a Path,
}

impl Doc<'_> {
    fn texture_path(&self, info: &Value) -> Option<PathBuf> {
        let texture = info["index"].as_u64()? as usize;
        let source = self.json["textures"].get(texture)?["source"].as_u64()? as usize;
        let uri = self.json["images"].get(source)?["uri"].as_str()?;
        Some(self.dir.join(uri))
    }

    fn material(&self, m: &Value) -> ModelMaterial {
        let pbr = &m["pbrMetallicRoughness"];
        let mode = m["alphaMode"].as_str().unwrap_or("OPAQUE");
        ModelMaterial {
            name: m["name"].as_str().unwrap_or("").to_string(),
            base_color: floats(&pbr["baseColorFactor"], [1.0; 4]),
            base_texture: self.texture_path(&pbr["baseColorTexture"]),
            normal_texture: self.texture_path(&m["normalTexture"]),
            normal_scale: m["normalTexture"]["scale"].as_f64().unwrap_or(1.0) as f32,
            metallic_roughness_texture: self.texture_path(&pbr["metallicRoughnessTexture"]),
            occlusion_texture: self.texture_path(&m["occlusionTexture"]),
            roughness: pbr["roughnessFactor"].as_f64().unwrap_or(1.0) as f32,
            metalness: pbr["metallicFactor"].as_f64().unwrap_or(1.0) as f32,
            alpha_cutoff: (mode == "MASK").then(|| m["alphaCutoff"].as_f64().unwrap_or(0.5) as f32),
            blend: mode == "BLEND",
            double_sided: m["doubleSided"].as_bool().unwrap_or(false),
        }
    }

    fn node(&self, index: usize, parent: Mat, model: &mut Model, depth: usize) -> Result<()> {
        if depth > 64 {
            return Err("the nodes form a cycle".into());
        }
        let node = self.json["nodes"]
            .get(index)
            .ok_or_else(|| format!("no node {index}"))?;
        let local = match node["matrix"].as_array() {
            Some(_) => floats(&node["matrix"], IDENTITY),
            None => trs(
                floats(&node["translation"], [0.0; 3]),
                floats(&node["rotation"], [0.0, 0.0, 0.0, 1.0]),
                floats(&node["scale"], [1.0; 3]),
            ),
        };
        let world = mul(&parent, &local);
        if let Some(mesh) = node["mesh"].as_u64() {
            let mesh = &self.json["meshes"][mesh as usize];
            let name = node["name"]
                .as_str()
                .or(mesh["name"].as_str())
                .unwrap_or("")
                .to_string();
            for prim in array(mesh, "primitives") {
                if prim["mode"].as_u64().unwrap_or(4) != 4 {
                    continue;
                }
                let mut part = self.primitive(prim, &world)?;
                part.name = name.clone();
                model.parts.push(part);
            }
        }
        for child in array(node, "children") {
            if let Some(c) = child.as_u64() {
                self.node(c as usize, world, model, depth + 1)?;
            }
        }
        Ok(())
    }

    fn primitive(&self, prim: &Value, m: &Mat) -> Result<Part> {
        let attrs = &prim["attributes"];
        let position = attrs["POSITION"]
            .as_u64()
            .ok_or("a primitive without positions")?;
        let positions: Vec<[f32; 3]> = self
            .read(position as usize, 3)?
            .chunks_exact(3)
            .map(|p| {
                std::array::from_fn(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r])
            })
            .collect();
        let n = positions.len();
        // Normals turn with the inverse transpose; for the rotations and uniform scales of
        // these models, the matrix itself and a normalisation do.
        let normals: Vec<[f32; 3]> = match attrs["NORMAL"].as_u64() {
            Some(a) => self
                .read(a as usize, 3)?
                .chunks_exact(3)
                .map(|p| {
                    let v: [f32; 3] =
                        std::array::from_fn(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2]);
                    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12);
                    v.map(|x| x / l)
                })
                .collect(),
            None => vec![[0.0, 1.0, 0.0]; n],
        };
        let uvs: Vec<[f32; 2]> = match attrs["TEXCOORD_0"].as_u64() {
            Some(a) => self
                .read(a as usize, 2)?
                .chunks_exact(2)
                .map(|p| [p[0], p[1]])
                .collect(),
            None => vec![[0.0; 2]; n],
        };
        let mut indices: Vec<u32> = match prim["indices"].as_u64() {
            Some(a) => self.read_indices(a as usize)?,
            None => (0..n as u32).collect(),
        };
        // A mirrored transform turns the winding of the triangles.
        let det = m[0] * (m[5] * m[10] - m[9] * m[6]) - m[4] * (m[1] * m[10] - m[9] * m[2])
            + m[8] * (m[1] * m[6] - m[5] * m[2]);
        if det < 0.0 {
            for t in indices.chunks_exact_mut(3) {
                t.swap(1, 2);
            }
        }
        if normals.len() != n || uvs.len() != n || indices.iter().any(|&i| i as usize >= n) {
            return Err("a primitive whose attributes do not match".into());
        }
        Ok(Part {
            name: String::new(),
            positions,
            normals,
            uvs,
            indices,
            material: prim["material"].as_u64().unwrap_or(0) as usize,
        })
    }

    fn view(&self, a: &Value, element: usize) -> Result<(&[u8], usize, usize)> {
        let view = &self.json["bufferViews"][a["bufferView"]
            .as_u64()
            .ok_or("a sparse accessor without a buffer view")?
            as usize];
        let buffer = self
            .buffers
            .get(view["buffer"].as_u64().unwrap_or(0) as usize)
            .ok_or("no such buffer")?;
        let start = view["byteOffset"].as_u64().unwrap_or(0) as usize
            + a["byteOffset"].as_u64().unwrap_or(0) as usize;
        let stride = view["byteStride"].as_u64().map_or(element, |s| s as usize);
        let count = a["count"].as_u64().unwrap_or(0) as usize;
        let end = start + stride * count.saturating_sub(1) + element;
        if count > 0 && end > buffer.len() {
            return Err("an accessor beyond its buffer".into());
        }
        Ok((&buffer[start.min(buffer.len())..], count, stride))
    }

    fn read(&self, index: usize, components: usize) -> Result<Vec<f32>> {
        let a = &self.json["accessors"][index];
        let kind = a["componentType"].as_u64().unwrap_or(0);
        let normalized = a["normalized"].as_bool().unwrap_or(false);
        let size = match kind {
            5126 | 5125 => 4,
            5123 | 5122 => 2,
            5121 | 5120 => 1,
            _ => return Err(format!("component type {kind}")),
        };
        let (bytes, count, stride) = self.view(a, size * components)?;
        let mut out = Vec::with_capacity(count * components);
        for i in 0..count {
            for c in 0..components {
                let o = i * stride + c * size;
                let b = &bytes[o..o + size];
                let v = match kind {
                    5126 => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                    5125 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32,
                    5123 => {
                        let v = u16::from_le_bytes([b[0], b[1]]) as f32;
                        if normalized { v / 65535.0 } else { v }
                    }
                    5122 => {
                        let v = i16::from_le_bytes([b[0], b[1]]) as f32;
                        if normalized {
                            (v / 32767.0).max(-1.0)
                        } else {
                            v
                        }
                    }
                    5121 => {
                        let v = b[0] as f32;
                        if normalized { v / 255.0 } else { v }
                    }
                    _ => {
                        let v = b[0] as i8 as f32;
                        if normalized { (v / 127.0).max(-1.0) } else { v }
                    }
                };
                out.push(v);
            }
        }
        Ok(out)
    }

    fn read_indices(&self, index: usize) -> Result<Vec<u32>> {
        let a = &self.json["accessors"][index];
        let kind = a["componentType"].as_u64().unwrap_or(0);
        let size = match kind {
            5125 => 4,
            5123 => 2,
            5121 => 1,
            _ => return Err(format!("index component type {kind}")),
        };
        let (bytes, count, stride) = self.view(a, size)?;
        Ok((0..count)
            .map(|i| {
                let b = &bytes[i * stride..i * stride + size];
                match size {
                    4 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                    2 => u16::from_le_bytes([b[0], b[1]]) as u32,
                    _ => b[0] as u32,
                }
            })
            .collect())
    }
}

#[cfg(test)]
#[path = "gltf_tests.rs"]
mod tests;
