//! Sample libraries for the screenshots and the benchmark of the demo: bays of books with
//! varied formats, materials, bands, titles, and markers (docs/engine/render3d.md, "Measurements").
//! The app makes its scene in `ryn-library3d`; this is only test data.

use ryn_render3d::{
    Bands, BookInstance, CoverMaterial, Environment, Ink, Lamp, LampKind, Marker, Material, Mesh,
    MeshLighting, Scene, SpineStyle, SpineText, Sun, SunShadow, Typeface,
};

pub fn hash(i: u32, salt: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFFFF) as f32 / 65536.0
}

fn pick<T: Copy>(items: &[T], u: f32) -> T {
    items[((u * items.len() as f32) as usize).min(items.len() - 1)]
}

fn srgb(hex: u32) -> [f32; 3] {
    let c = |v: u32| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    [c(hex >> 16 & 255), c(hex >> 8 & 255), c(hex & 255)]
}

const ADJECTIVES: &[&str] = &[
    "Silent",
    "Northern",
    "Hidden",
    "Last",
    "Winter",
    "Glass",
    "Salt",
    "Quiet",
    "Distant",
    "Burning",
    "Lost",
    "Paper",
    "Iron",
    "Small",
    "Long",
    "Bright",
    "Hollow",
    "Restless",
    "Golden",
    "Empty",
    "Painted",
    "Forgotten",
    "Wild",
    "Second",
];
const NOUNS: &[&str] = &[
    "Harbour",
    "Orchard",
    "Lighthouse",
    "River",
    "Garden",
    "Island",
    "Archive",
    "Mountain",
    "Library",
    "Season",
    "Kingdom",
    "Letters",
    "Daughter",
    "Shore",
    "Bridge",
    "Forest",
    "Atlas",
    "Engine",
    "Lantern",
    "Summer",
    "Meridian",
    "Weather",
    "Cartographer",
    "Inheritance",
];
const SUBJECTS: &[&str] = &[
    "Rain",
    "the Sea",
    "Silence",
    "Light",
    "Small Things",
    "the North",
    "Memory",
    "Birds",
    "Stone",
    "Time",
    "the Body",
    "Cities",
    "Snow",
    "Clocks",
];
const SURNAMES: &[&str] = &[
    "Lindqvist",
    "Okafor",
    "Marlowe",
    "Haldane",
    "Nakamura",
    "Ferrante",
    "Ashworth",
    "Delacroix",
    "Vasquez",
    "Brennan",
    "Sørensen",
    "Kowalski",
    "Achebe",
    "Le Guin",
    "Mantel",
    "Ishiguro",
    "Whitfield",
    "Moreau",
    "Castellano",
    "Aaltonen",
    "Price",
    "Holloway",
    "Murakami",
    "Tolstoy",
];
const FIRST: &[&str] = &[
    "Anna", "Chidi", "Clara", "Thomas", "Yuki", "Elena", "Margaret", "Henri", "Lucia", "Sean",
    "Karin", "Piotr", "Ursula", "Hilary", "Kazuo", "James",
];

fn title(i: u32) -> String {
    let u = hash(i, 11);
    let a = pick(ADJECTIVES, hash(i, 12));
    let n = pick(NOUNS, hash(i, 13));
    let s = pick(SUBJECTS, hash(i, 14));
    if u < 0.35 {
        format!("The {a} {n}")
    } else if u < 0.5 {
        format!("A History of {s}")
    } else if u < 0.62 {
        format!("{a} {n}")
    } else if u < 0.74 {
        format!("The {n} of {s}")
    } else if u < 0.84 {
        n.to_string()
    } else if u < 0.92 {
        format!("On {s}")
    } else {
        format!("The {a} {n} and Other Stories")
    }
}

pub fn book_look(i: u32, size: [f32; 3]) -> (SpineStyle, [f32; 3], [f32; 3], f32, SpineText) {
    let hard = size[1] > 0.225 || hash(i, 20) < 0.25;
    let jacket = hard && hash(i, 21) < 0.45;
    let leather = hard && !jacket && hash(i, 22) < 0.08;
    let material = if leather {
        CoverMaterial::Leather
    } else if hard && !jacket {
        CoverMaterial::Cloth
    } else {
        CoverMaterial::Paper
    };
    let cloth = [
        0x1f2a44, 0x5a1f22, 0x2f4a3a, 0x1c1c1e, 0x6b5a3a, 0x3a3f4a, 0x7a2e1f, 0x23434f, 0x4a2c3d,
        0x8a7a5a, 0x2c2a26, 0x6e6a5e,
    ];
    let printed = [
        0xe9e2d0, 0xf2efe6, 0xefe9dc, 0x1d1d1f, 0x262626, 0xa8432f, 0x2b4f66, 0xc99a45, 0x3f5e4a,
        0x7d2a31, 0x5f7380, 0xe3c9a6, 0x24324a, 0xb9b3a5, 0x5b4a6b, 0xc0754e, 0x9fb0a0, 0xd8cbb8,
        0x3a3a3a, 0x6b2229, 0xd6d0c4, 0x8a8f7a,
    ];
    let hex = if material == CoverMaterial::Paper {
        pick(&printed, hash(i, 23))
    } else {
        pick(&cloth, hash(i, 24))
    };
    let color = srgb(hex);
    let light = color.iter().sum::<f32>() / 3.0 > 0.25;
    let ink = if material != CoverMaterial::Paper && hash(i, 25) < 0.7 {
        Ink::Gold
    } else if light {
        if hash(i, 26) < 0.75 {
            Ink::Dark
        } else {
            Ink::Band
        }
    } else if hash(i, 26) < 0.7 {
        Ink::Light
    } else {
        Ink::Band
    };
    let band_hex = match ink {
        Ink::Gold => 0xc9a45c,
        _ if light => pick(&[0x8c2f39, 0x1d1d1f, 0x2b5d7c, 0x3f6e4f], hash(i, 27)),
        _ => pick(&[0xe9e2d0, 0xd9a441, 0xc4442e, 0xb9b3a5], hash(i, 27)),
    };
    let bands = if leather {
        Bands::Raised
    } else {
        pick(
            &[
                Bands::None,
                Bands::None,
                Bands::None,
                Bands::Lines,
                Bands::Head,
                Bands::HeadTail,
                Bands::Tail,
            ],
            hash(i, 28),
        )
    };
    let typeface = pick(
        &[
            Typeface::Serif,
            Typeface::Serif,
            Typeface::SerifBold,
            Typeface::Sans,
            Typeface::SerifLight,
        ],
        hash(i, 29),
    );
    let style = SpineStyle {
        bands,
        material,
        hardcover: hard,
        jacket,
        foil: material != CoverMaterial::Paper && hash(i, 30) < 0.6,
        ink,
        typeface,
        caps: typeface == Typeface::Sans || hash(i, 31) < 0.3,
        flat_back: hard && hash(i, 37) < 0.3,
        wear: (hash(i, 32).powi(2) * 15.0) as u8,
        fade: if hash(i, 33) < 0.2 {
            (hash(i, 34) * 15.0) as u8
        } else {
            0
        },
        seed: (hash(i, 35) * 255.0) as u8,
    };
    let roughness = match material {
        CoverMaterial::Cloth => 0.88,
        CoverMaterial::Leather => 0.5,
        CoverMaterial::Paper if jacket => 0.35 + 0.15 * hash(i, 36),
        CoverMaterial::Paper => 0.4 + 0.35 * hash(i, 36),
    };
    let surname = pick(SURNAMES, hash(i, 40)).to_string();
    let text = SpineText {
        direction: Default::default(),
        title: title(i),
        author: format!("{} {surname}", pick(FIRST, hash(i, 41))),
        surname,
        series_number: (hash(i, 42) < 0.15).then(|| format!("{}", 1 + (hash(i, 43) * 6.0) as u32)),
    };
    (style, color, srgb(band_hex), roughness, text)
}

fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

/// A bay of 7 shelves, 0.9 m wide and 0.3 m deep, filled with books. `origin` is the
/// middle of its foot at the front; `yaw` turns it (0: the books face +z).
pub struct Bay {
    pub origin: [f32; 3],
    pub yaw: f32,
}

pub const SHELF_YS: [f32; 7] = [0.08, 0.42, 0.76, 1.10, 1.44, 1.78, 2.12];

/// Fills `bay` with books from `next` on and adds its wood to `wood`. Returns the next
/// book number.
pub fn fill_bay(
    bay: &Bay,
    mut next: u32,
    books: &mut Vec<BookInstance>,
    texts: &mut Vec<SpineText>,
    wood: &mut Mesh,
    max_books: usize,
) -> u32 {
    let (s, c) = bay.yaw.sin_cos();
    let to_world = |p: [f32; 3]| {
        [
            bay.origin[0] + c * p[0] + s * p[2],
            bay.origin[1] + p[1],
            bay.origin[2] - s * p[0] + c * p[2],
        ]
    };
    let yaw_q = ryn_render3d::math::quat_from_yaw(bay.yaw);
    let add_box = |center: [f32; 3], size: [f32; 3], wood: &mut Mesh| {
        let mut m = Mesh::cuboid([0.0; 3], size, wood.material);
        for p in &mut m.positions {
            let q = [p[0] + center[0], p[1] + center[1], p[2] + center[2]];
            *p = to_world(q);
        }
        for n in &mut m.normals {
            *n = [c * n[0] + s * n[2], n[1], -s * n[0] + c * n[2]];
        }
        wood.append(&m);
    };
    for x in [-0.46, 0.46] {
        add_box([x, 1.1, -0.15], [0.022, 2.2, 0.3], wood);
    }
    add_box([0.0, 1.1, -0.302], [0.9, 2.2, 0.008], wood);
    for &y in &SHELF_YS {
        add_box([0.0, y - 0.011, -0.15], [0.898, 0.022, 0.296], wood);
    }
    for (k, &y) in SHELF_YS.iter().enumerate().take(6) {
        let clear = SHELF_YS[k + 1] - y - 0.022;
        let mut x = -0.445 + 0.004;
        let end = 0.445 - 0.05 - 0.08 * hash(next, 90);
        while x < end && books.len() < max_books {
            let i = next;
            let format = hash(i, 1);
            let (h, d) = if format < 0.3 {
                (0.178, 0.108)
            } else if format < 0.7 {
                (0.21, 0.137)
            } else if format < 0.93 {
                (0.237, 0.16)
            } else {
                (0.262, 0.19)
            };
            let h = (h * (1.0 + 0.05 * (hash(i, 2) - 0.5))).min(clear - 0.008);
            let pages = 120.0 + 600.0 * hash(i, 3).powf(1.4);
            let hard = h > 0.225 || hash(i, 20) < 0.25;
            let w = pages * 0.058 / 1000.0 + if hard { 0.0046 } else { 0.0009 };
            if x + w > end {
                break;
            }
            let size = [w, h, d];
            let (style, color, band, roughness, text) = book_look(i, size);
            let marker_u = hash(i, 50);
            let (marker, pull) = if marker_u < 0.025 {
                (
                    Marker::Ribbon {
                        progress: hash(i, 51),
                        lead: 0.0,
                    },
                    0.04,
                )
            } else if marker_u < 0.04 {
                (
                    Marker::Ribbon {
                        progress: hash(i, 51),
                        lead: 0.0,
                    },
                    0.0,
                )
            } else if marker_u < 0.07 {
                (Marker::AccentSlip, 0.0)
            } else if marker_u < 0.13 {
                (Marker::PaperSlip, 0.0)
            } else {
                (Marker::None, 0.0)
            };
            let inset = if pull > 0.0 {
                0.012
            } else {
                0.005 + 0.015 * hash(i, 4)
            };
            // A ribbon of a book in line lies on the shelf to the edge, then hangs.
            let marker = match marker {
                Marker::Ribbon { progress, .. } if pull == 0.0 => Marker::Ribbon {
                    progress,
                    lead: inset + 0.003,
                },
                m => m,
            };
            let lean = if pull > 0.0 {
                0.0
            } else {
                (hash(i, 5) - 0.5) * 0.02
            };
            let local = [
                x + w / 2.0,
                y + h / 2.0 * lean.cos() + w / 2.0 * lean.sin().abs(),
                -inset - d / 2.0 + pull,
            ];
            books.push(BookInstance {
                position: to_world(local),
                rotation: quat_mul(yaw_q, [0.0, 0.0, (lean / 2.0).sin(), (lean / 2.0).cos()]),
                size,
                color,
                band_color: band,
                roughness,
                occlusion: 0.75 + 0.2 * (k as f32 / 6.0),
                style: style.bits(),
                flags: marker.bits(),
                ..BookInstance::default()
            });
            texts.push(text);
            x += w + 0.0006 + 0.0022 * hash(i, 6);
            next += 1;
        }
    }
    next
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Light {
    Day,
    Dusk,
}

pub fn library(book_count: usize, light: Light) -> (Scene, Vec<SpineText>) {
    let (floor, plaster, birch, ceiling) = (0, 1, 2, 3);
    let materials = vec![
        Material {
            base_color: srgb(0x8a6a4a),
            roughness: 0.55,
            ..Material::default()
        },
        Material {
            base_color: srgb(0xe6e1d6),
            roughness: 0.95,
            ..Material::default()
        },
        Material {
            base_color: srgb(0xd8c3a0),
            roughness: 0.6,
            ..Material::default()
        },
        Material {
            base_color: srgb(0xeeeee9),
            roughness: 0.95,
            ..Material::default()
        },
        Material {
            base_color: srgb(0xe8dcc4),
            roughness: 0.9,
            emissive: match light {
                Light::Day => [0.0; 3],
                Light::Dusk => [2.6, 1.8, 0.95],
            },
            double_sided: true,
            ..Material::default()
        },
    ];
    let mut books = Vec::new();
    let mut texts = Vec::new();
    // The bays get a finer light map than the room: the contact shadows of the books on
    // the shelves are a few centimetres wide.
    let mut wood = Mesh {
        material: birch,
        light_map_density: std::env::var("RENDER3D_WOOD_DENSITY")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(24.0),
        ..Mesh::default()
    };
    let mut next = 0u32;
    let per_row = 8;
    let mut side = 0;
    while books.len() < book_count {
        let unit = side / 2;
        let z = -2.7 - 2.0 * unit as f32;
        let (oz, yaw) = if side % 2 == 0 {
            (z, 0.0)
        } else {
            (z - 0.6, std::f32::consts::PI)
        };
        for b in 0..per_row {
            if books.len() >= book_count {
                break;
            }
            let x = -3.15 + 0.9 * b as f32;
            next = fill_bay(
                &Bay {
                    origin: [x, 0.0, oz],
                    yaw,
                },
                next,
                &mut books,
                &mut texts,
                &mut wood,
                book_count,
            );
        }
        side += 1;
    }
    let last_unit = (side - 1) / 2;
    let back = if side == 1 {
        -2.7 - 0.31
    } else {
        -2.7 - 2.0 * last_unit as f32 - 0.6 - 1.4
    };
    let depth = 3.0 - back;
    let mut meshes = vec![
        Mesh::quad([-4.0, 0.0, 3.0], [8.0, 0.0, 0.0], [0.0, 0.0, -depth], floor),
        Mesh::cuboid(
            [0.0, 3.25, 3.0 - depth / 2.0],
            [8.2, 0.1, depth + 0.2],
            ceiling,
        ),
    ];
    let mid = 3.0 - depth / 2.0;
    let mut walls = Mesh::cuboid([0.0, 1.6, back - 0.05], [8.2, 3.4, 0.1], plaster);
    walls.append(&Mesh::cuboid(
        [4.05, 1.6, mid],
        [0.1, 3.4, depth + 0.2],
        plaster,
    ));
    walls.append(&Mesh::cuboid([0.0, 1.6, 3.05], [8.2, 3.4, 0.1], plaster));
    walls.append(&Mesh::cuboid([-4.05, 1.6, 2.45], [0.1, 3.4, 1.3], plaster));
    walls.append(&Mesh::cuboid(
        [-4.05, 1.6, (back - 1.6) / 2.0],
        [0.1, 3.4, -1.6 - back],
        plaster,
    ));
    walls.append(&Mesh::cuboid([-4.05, 0.3, 0.1], [0.1, 0.8, 3.4], plaster));
    walls.append(&Mesh::cuboid([-4.05, 3.1, 0.1], [0.1, 0.4, 3.4], plaster));
    walls.append(&Mesh::cuboid([-4.05, 1.8, 0.1], [0.1, 2.2, 0.6], plaster));
    meshes.push(walls);
    meshes.push(wood);
    let pendants: Vec<[f32; 3]> = [-2.4f32, 0.0, 2.4]
        .iter()
        .map(|&x| [x, 2.45, -1.55])
        .collect();
    let mut shades = Mesh {
        material: 4,
        lighting: MeshLighting::Probes,
        ..Mesh::default()
    };
    let mut cords = Mesh {
        material: ceiling,
        lighting: MeshLighting::Probes,
        ..Mesh::default()
    };
    for p in &pendants {
        shades.append(&Mesh::cuboid(
            [p[0], p[1] + 0.07, p[2]],
            [0.26, 0.14, 0.26],
            4,
        ));
        cords.append(&Mesh::cuboid(
            [p[0], (p[1] + 3.2) / 2.0 + 0.07, p[2]],
            [0.008, 3.2 - p[1] - 0.14, 0.008],
            ceiling,
        ));
    }
    meshes.push(shades);
    meshes.push(cords);

    let (sun, lamps, ambient, background, intensity) = match light {
        Light::Day => (
            Some(Sun {
                direction: [-1.0, 0.7, 0.45],
                color: [1.0, 0.95, 0.88],
                intensity: 7.0,
                shadow: Some(SunShadow {
                    center: [0.0, 1.5, mid],
                    radius: (depth * 0.6).max(6.0),
                    map_size: 4096,
                }),
            }),
            vec![Lamp {
                position: [2.0, 2.4, -1.4],
                color: [1.0, 0.8, 0.6],
                intensity: 0.8,
                range: 5.0,
                kind: LampKind::Point,
            }],
            [0.05, 0.055, 0.06],
            [0.55, 0.75, 1.1],
            3.0,
        ),
        Light::Dusk => (
            Some(Sun {
                direction: [-1.0, 0.25, 0.35],
                color: [0.35, 0.45, 0.9],
                intensity: 0.25,
                shadow: None,
            }),
            pendants
                .iter()
                .map(|p| Lamp {
                    position: [p[0], p[1] - 0.04, p[2]],
                    color: [1.0, 0.72, 0.45],
                    intensity: 1.4,
                    range: 3.2,
                    kind: LampKind::Point,
                })
                .collect(),
            [0.012, 0.012, 0.018],
            [0.03, 0.05, 0.14],
            1.6,
        ),
    };
    let scene = Scene {
        meshes,
        materials,
        books,
        sun,
        lamps,
        environment: Environment {
            probe: Some([0.0, 1.5, -0.5]),
            intensity,
            ambient,
            size: 128,
        },
        background,
        ..Scene::default()
    };
    (scene, texts)
}
