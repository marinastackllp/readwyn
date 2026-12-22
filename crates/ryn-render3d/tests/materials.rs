//! The material features of the realism (docs/engine/render3d.md, "Materials"): tints, the ORM map,
//! cut-out leaves, rounded edges, planks, the view out of a window, decals, meshes that the
//! bake does not see, the sky of the bake, the light level of the rooms, and the grade.
//! Offscreen renders open no window, so these tests run on the host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use ryn_render3d::{
    Camera, ColorSpace, Frame, Grade, Image, LightBake, Material, Mesh, Planks, Renderer, Scene,
    Settings, Sky, Sun, Texture, ToneMap, ViewPanorama,
};

const W: u32 = 320;
const H: u32 = 200;

fn save(image: &Image, name: &str) {
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("materials-{name}.png")))
            .unwrap();
    }
}

fn render(scene: &Scene, bake: bool, settings: Settings, name: &str) -> (Image, Renderer) {
    let mut renderer = Renderer::with_default_device(scene, settings).expect("renderer");
    renderer.set_light_bake(LightBake {
        enabled: bake,
        texels_per_metre: 20.0,
        samples: 96,
        shadow_samples: 16,
        ..LightBake::default()
    });
    let image = renderer
        .render_image(
            &Frame {
                camera: camera(),
                moved_books: &[],
            },
            W,
            H,
        )
        .expect("render");
    save(&image, name);
    (image, renderer)
}

fn camera() -> Camera {
    Camera {
        position: [0.0, 1.0, 0.0],
        ..Camera::default()
    }
}

fn at(image: &Image, p: [f32; 3]) -> [u8; 3] {
    let [x, y] = camera().project(p, image.width, image.height).unwrap();
    let px = image.pixel(x as u32, y as u32);
    [px[0], px[1], px[2]]
}

fn lum(c: [u8; 3]) -> f32 {
    0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32
}

fn sun() -> Option<Sun> {
    Some(Sun {
        direction: [0.0, 0.3, 1.0],
        color: [1.0; 3],
        intensity: 2.0,
        shadow: None,
    })
}

fn wall(material: usize) -> Mesh {
    Mesh::quad(
        [-2.0, 0.0, -3.0],
        [4.0, 0.0, 0.0],
        [0.0, 2.0, 0.0],
        material,
    )
}

fn solid(rgba: [u8; 4], size: u32, color_space: ColorSpace) -> Texture {
    Texture {
        compressed: None,
        width: size,
        height: size,
        rgba: rgba.repeat((size * size) as usize),
        color_space,
    }
}

#[test]
fn a_tint_multiplies_the_base_colour_at_each_vertex() {
    let mut mesh = wall(0);
    mesh.tints = Some(vec![[1.0, 0.3, 0.3], [1.0; 3], [1.0; 3], [1.0, 0.3, 0.3]]);
    let scene = Scene {
        meshes: vec![mesh],
        materials: vec![Material::default()],
        sun: sun(),
        ..Scene::default()
    };
    let (image, _) = render(&scene, false, Settings::default(), "tint");
    let left = at(&image, [-1.8, 1.0, -3.0]);
    let right = at(&image, [1.8, 1.0, -3.0]);
    assert!(left[0] > left[1] + 40, "left {left:?}");
    assert!(
        (right[0] as i32 - right[1] as i32).abs() < 6,
        "right {right:?}"
    );
}

/// A face with a narrow band of another tint, whose tint changes over a tenth of a millimetre
/// (the rule on the spine of a far book), has no pixel darker than the band or brighter than
/// the face: the tint of a pixel that a triangle covers only in part is a tint inside the
/// triangle.
#[test]
fn a_narrow_band_of_a_tint_leaves_no_dots() {
    let mut mesh = wall(0);
    // Slanted a little, so that the band crosses the pixels at every height.
    let rows = [0.0, 0.5, 0.5001, 0.5011, 0.5012, 1.0];
    let tints = [1.0, 1.0, 0.5, 0.5, 1.0, 1.0f32];
    let normal = mesh.normals[0];
    (mesh.positions, mesh.normals, mesh.uvs, mesh.indices) = Default::default();
    let mut tint = Vec::new();
    for (row, t) in rows.iter().zip(tints) {
        for x in [0.0f32, 1.0] {
            mesh.positions
                .push([-2.0 + 4.0 * x, 2.0 * row + 0.1 * x, -3.0]);
            mesh.normals.push(normal);
            mesh.uvs.push([x, *row]);
            tint.push([t; 3]);
        }
    }
    for r in 0..rows.len() as u32 - 1 {
        let b = 2 * r;
        mesh.indices.extend([b, b + 1, b + 3, b, b + 3, b + 2]);
    }
    mesh.tints = Some(tint);
    let scene = Scene {
        meshes: vec![mesh],
        materials: vec![Material::default()],
        sun: sun(),
        ..Scene::default()
    };
    let (image, _) = render(&scene, false, Settings::default(), "tint-band");
    let face = lum(at(&image, [0.0, 0.7, -3.0]));
    let (w, h) = (image.width, image.height);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for y in 0..=40 {
        for x in w / 4..w * 3 / 4 {
            let p = image.pixel(x, h / 2 + 20 - y);
            let l = lum([p[0], p[1], p[2]]);
            (lo, hi) = (lo.min(l), hi.max(l));
        }
    }
    assert!(hi < face + 12.0, "a bright dot: {hi}, the face {face}");
    assert!(lo > 0.55 * face, "a dark dot: {lo}, the face {face}");
}

#[test]
fn the_orm_map_sets_roughness_and_metalness_and_alpha_cutoff_cuts_out() {
    let mut base = solid([200, 200, 200, 255], 4, ColorSpace::Srgb);
    for y in 0..4 {
        for x in 0..2 {
            base.rgba[(y * 4 + x) * 4 + 3] = 0;
        }
    }
    let front = Mesh::quad([-1.0, 0.5, -2.0], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0);
    let back = Mesh::quad([-3.0, -1.0, -4.0], [6.0, 0.0, 0.0], [0.0, 4.0, 0.0], 1);
    let scene = Scene {
        textures: vec![base, solid([255, 255, 0, 255], 4, ColorSpace::Linear)],
        materials: vec![
            Material {
                base_color: [1.0; 3],
                base_color_texture: Some(0),
                alpha_cutoff: Some(0.5),
                orm_texture: Some(1),
                ..Material::default()
            },
            Material {
                base_color: [0.1, 0.1, 0.8],
                ..Material::default()
            },
        ],
        meshes: vec![front, back],
        sun: sun(),
        ..Scene::default()
    };
    let (image, _) = render(&scene, false, Settings::default(), "orm-cutoff");
    let cut = at(&image, [-0.5, 1.0, -2.0]);
    let kept = at(&image, [0.5, 1.0, -2.0]);
    assert!(cut[2] > cut[0] + 40, "cut {cut:?}");
    // Fully metallic: no diffuse light, so it is darker than a grey diffuse quad would be,
    // and neutral.
    assert!(kept[2] < kept[0] + 30, "kept {kept:?}");
}

#[test]
fn rounded_edges_catch_the_light_near_the_edge_only() {
    let mut plain = Mesh::cuboid([0.0, 1.0, -2.0], [0.6, 0.6, 0.1], 0);
    let edges: Vec<[f32; 4]> = (0..plain.positions.len())
        .map(|i| {
            // The +z face is the first four vertices: corner (0,0) at the bottom left.
            let q = i % 4;
            let (a, b) = [(0.0, 0.0), (0.6, 0.0), (0.6, 0.6), (0.0, 0.6)][q];
            [a, b, 0.6, 0.6]
        })
        .collect();
    plain.edges = Some(edges);
    let scene = |bevel: f32| Scene {
        meshes: vec![plain.clone()],
        materials: vec![Material {
            bevel,
            ..Material::default()
        }],
        sun: Some(Sun {
            direction: [1.0, 0.0, 0.4],
            color: [1.0; 3],
            intensity: 2.0,
            shadow: None,
        }),
        ..Scene::default()
    };
    let (sharp, _) = render(&scene(0.0), false, Settings::default(), "bevel-off");
    let (round, _) = render(&scene(0.03), false, Settings::default(), "bevel-on");
    let middle = [0.0, 1.0, -1.95];
    assert!((lum(at(&sharp, middle)) - lum(at(&round, middle))).abs() < 3.0);
    let edge = [0.295, 1.0, -1.95];
    assert!(
        lum(at(&round, edge)) > lum(at(&sharp, edge)) + 8.0,
        "{:?} {:?}",
        at(&round, edge),
        at(&sharp, edge)
    );
}

#[test]
fn planks_vary_in_tone_and_have_grooves() {
    let floor = Mesh {
        uvs: vec![[0.0, 4.0], [4.0, 4.0], [4.0, 0.0], [0.0, 0.0]],
        ..Mesh::quad([-2.0, 0.0, -1.0], [4.0, 0.0, 0.0], [0.0, 0.0, -4.0], 0)
    };
    let scene = Scene {
        meshes: vec![floor],
        materials: vec![Material {
            base_color: [0.6, 0.6, 0.6],
            planks: Some(Planks {
                width: 0.15,
                min_length: 0.8,
                max_length: 1.8,
                texture_size: 1.0,
                tone: 0.2,
            }),
            ..Material::default()
        }],
        sun: Some(Sun {
            direction: [0.0, 1.0, 0.0],
            color: [1.0; 3],
            intensity: 2.0,
            shadow: None,
        }),
        ..Scene::default()
    };
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    renderer.set_light_bake(LightBake {
        enabled: false,
        ..LightBake::default()
    });
    let camera = Camera {
        position: [0.0, 2.0, -3.0],
        pitch: -1.5,
        ..Camera::default()
    };
    let image = renderer
        .render_image(
            &Frame {
                camera,
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    save(&image, "planks");
    let values: Vec<f32> = (0..40)
        .map(|i| {
            let x = W / 2;
            let y = 20 + i * 4;
            let p = image.pixel(x, y);
            lum([p[0], p[1], p[2]])
        })
        .collect();
    let lo = values.iter().cloned().fold(f32::MAX, f32::min);
    let hi = values.iter().cloned().fold(0.0, f32::max);
    assert!(hi - lo > 15.0, "{values:?}");
}

#[test]
fn a_window_shows_its_panorama_by_the_view_direction() {
    let mut pano = Texture {
        compressed: None,
        width: 8,
        height: 4,
        rgba: Vec::new(),
        color_space: ColorSpace::Srgb,
    };
    for _y in 0..4 {
        for x in 0..8 {
            pano.rgba.extend(if x < 4 {
                [220, 20, 20, 255]
            } else {
                [20, 20, 220, 255]
            });
        }
    }
    let scene = |turn: f32| Scene {
        textures: vec![pano.clone()],
        materials: vec![Material {
            base_color: [0.0; 3],
            roughness: 0.05,
            emissive: [1.0; 3],
            emissive_texture: Some(0),
            view_panorama: Some(ViewPanorama { turn, lift: 0.0 }),
            ..Material::default()
        }],
        meshes: vec![wall(0)],
        ..Scene::default()
    };
    // The camera looks along -z: azimuth atan2(-1, 0) = -π/2, u = 0.25: red.
    let (a, _) = render(&scene(0.0), false, Settings::default(), "panorama-0");
    let c = at(&a, [0.0, 1.0, -3.0]);
    assert!(c[0] > c[2] + 60, "{c:?}");
    let (b, _) = render(
        &scene(std::f32::consts::PI),
        false,
        Settings::default(),
        "panorama-pi",
    );
    let c = at(&b, [0.0, 1.0, -3.0]);
    assert!(c[2] > c[0] + 60, "{c:?}");
}

#[test]
fn a_lifted_window_view_shows_the_panorama_above_the_view_direction() {
    let mut pano = Texture {
        compressed: None,
        width: 8,
        height: 8,
        rgba: Vec::new(),
        color_space: ColorSpace::Srgb,
    };
    for y in 0..8 {
        for _x in 0..8 {
            pano.rgba.extend(if y < 4 {
                [20, 20, 220, 255]
            } else {
                [220, 20, 20, 255]
            });
        }
    }
    let scene = |lift: f32| Scene {
        textures: vec![pano.clone()],
        materials: vec![Material {
            base_color: [0.0; 3],
            roughness: 0.05,
            emissive: [1.0; 3],
            emissive_texture: Some(0),
            view_panorama: Some(ViewPanorama { turn: 0.0, lift }),
            ..Material::default()
        }],
        meshes: vec![wall(0)],
        ..Scene::default()
    };
    // A point of the window 0.2 rad below the eye: the land without the lift, the sky with
    // a lift of 0.5 rad.
    let p = [0.0, 0.4, -3.0];
    let (a, _) = render(&scene(0.0), false, Settings::default(), "lift-0");
    let c = at(&a, p);
    assert!(c[0] > c[2] + 60, "no lift: {c:?}");
    let (b, _) = render(&scene(0.5), false, Settings::default(), "lift-0.5");
    let c = at(&b, p);
    assert!(c[2] > c[0] + 60, "lift: {c:?}");
}

#[test]
fn a_bright_window_view_keeps_its_detail_at_the_exposure_of_the_room() {
    let mut pano = Texture {
        compressed: None,
        width: 8,
        height: 8,
        rgba: Vec::new(),
        color_space: ColorSpace::Srgb,
    };
    for y in 0..8 {
        for _x in 0..8 {
            pano.rgba.extend(if y < 4 {
                [255, 255, 255, 255]
            } else {
                [150, 150, 150, 255]
            });
        }
    }
    let scene = Scene {
        textures: vec![pano],
        materials: vec![Material {
            base_color: [0.0; 3],
            roughness: 0.05,
            emissive: [1.0; 3],
            emissive_texture: Some(0),
            view_panorama: Some(ViewPanorama {
                turn: 0.0,
                lift: 0.0,
            }),
            ..Material::default()
        }],
        meshes: vec![wall(0)],
        ..Scene::default()
    };
    // The exposure of a room is far higher than that of the view: without the pull, both
    // halves burn out to white.
    let settings = Settings {
        exposure: 8.0,
        ..Settings::default()
    };
    let (image, _) = render(&scene, false, settings, "window-pull");
    let (sky, land) = (at(&image, [0.0, 1.8, -3.0]), at(&image, [0.0, 0.2, -3.0]));
    assert!(lum(sky) < 250.0, "the sky does not burn out: {sky:?}");
    assert!(lum(sky) > lum(land) + 25.0, "sky {sky:?}, land {land:?}");
}

/// At dusk a photographer shows the windows darker than the burnt-out pull of the day: a
/// deep blue, a little brighter than the walls beside them. `Material::view_pull` sets the
/// largest luminance of the view at the exposure of the frame.
#[test]
fn the_pull_of_a_window_view_sets_its_brightness_at_any_exposure() {
    let pano = solid([120, 150, 230, 255], 8, ColorSpace::Srgb);
    let scene = |pull: f32| Scene {
        textures: vec![pano.clone()],
        materials: vec![Material {
            base_color: [0.0; 3],
            roughness: 0.05,
            emissive: [0.05; 3],
            emissive_texture: Some(0),
            view_panorama: Some(ViewPanorama {
                turn: 0.0,
                lift: 0.0,
            }),
            view_pull: pull,
            ..Material::default()
        }],
        meshes: vec![wall(0)],
        ..Scene::default()
    };
    let view = |pull: f32, exposure: f32| {
        let settings = Settings {
            exposure,
            ..Settings::default()
        };
        let (image, _) = render(&scene(pull), false, settings, "window-dusk");
        lum(at(&image, [0.0, 1.0, -3.0]))
    };
    let (dim, bright) = (view(0.25, 40.0), view(0.25, 400.0));
    assert!(
        (dim - bright).abs() < 3.0,
        "the same view at two exposures: {dim}, {bright}"
    );
    let day = view(1.2, 40.0);
    assert!(dim < day - 40.0, "the pull of 0.25: {dim}; of 1.2: {day}");
}

#[test]
fn a_decal_darkens_what_lies_under_it() {
    let floor = Mesh::quad([-2.0, 0.0, -1.0], [4.0, 0.0, 0.0], [0.0, 0.0, -4.0], 0);
    let mut decal = Mesh::quad([-0.4, 0.002, -2.4], [0.8, 0.0, 0.0], [0.0, 0.0, -0.8], 1);
    decal.uvs = vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let scene = Scene {
        textures: vec![solid([255, 255, 255, 255], 4, ColorSpace::Linear)],
        materials: vec![
            Material::default(),
            Material {
                base_color: [0.4; 3],
                base_color_texture: Some(0),
                decal: true,
                ..Material::default()
            },
        ],
        meshes: vec![floor, decal],
        sun: Some(Sun {
            direction: [0.0, 1.0, 0.2],
            color: [1.0; 3],
            intensity: 2.0,
            shadow: None,
        }),
        ..Scene::default()
    };
    for bake in [false, true] {
        let (image, _) = render(&scene, bake, Settings::default(), &format!("decal-{bake}"));
        let under = lum(at(&image, [0.0, 0.0, -2.8]));
        let beside = lum(at(&image, [1.2, 0.0, -2.8]));
        assert!(under < beside * 0.75, "bake {bake}: {under} {beside}");
    }
}

/// A closed box room of 4 × 2.5 × 4 m with a window of 1 × 1 m in its +x wall, and the
/// sun outside shining through it. `glass`: a quad in the window, hidden from the bake.
fn room_with_window(glass: bool) -> Scene {
    let t = 0.1;
    let mut m = Mesh::cuboid([0.0, -t / 2.0, 0.0], [4.0 + 2.0 * t, t, 4.0 + 2.0 * t], 0);
    m.append(&Mesh::cuboid(
        [0.0, 2.5 + t / 2.0, 0.0],
        [4.0 + 2.0 * t, t, 4.0 + 2.0 * t],
        0,
    ));
    for z in [-2.0 - t / 2.0, 2.0 + t / 2.0] {
        m.append(&Mesh::cuboid([0.0, 1.25, z], [4.0, 2.5, t], 0));
    }
    m.append(&Mesh::cuboid([-2.0 - t / 2.0, 1.25, 0.0], [t, 2.5, 4.0], 0));
    let x = 2.0 + t / 2.0;
    m.append(&Mesh::cuboid([x, 1.25, -1.25], [t, 2.5, 1.5], 0));
    m.append(&Mesh::cuboid([x, 1.25, 1.25], [t, 2.5, 1.5], 0));
    m.append(&Mesh::cuboid([x, 0.5, 0.0], [t, 1.0, 1.0], 0));
    m.append(&Mesh::cuboid([x, 2.25, 0.0], [t, 0.5, 1.0], 0));
    let mut meshes = vec![m];
    if glass {
        let mut g = Mesh::quad([2.0, 1.0, 0.5], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0], 1);
        g.bake_hidden = true;
        meshes.push(g);
    }
    Scene {
        meshes,
        materials: vec![
            Material::default(),
            Material {
                base_color: [0.0; 3],
                roughness: 0.05,
                ..Material::default()
            },
        ],
        sun: Some(Sun {
            direction: [0.8, 0.6, 0.0],
            color: [1.0; 3],
            intensity: 3.0,
            shadow: None,
        }),
        background: [0.5, 0.6, 0.8],
        interior: vec![([-2.0, 0.0, -2.0], [2.0, 2.5, 2.0])],
        ..Scene::default()
    }
}

#[test]
fn glass_hidden_from_the_bake_lets_the_light_in() {
    let (_, mut open) = render(
        &room_with_window(false),
        true,
        Settings::default(),
        "window-open",
    );
    let (_, mut glazed) = render(
        &room_with_window(true),
        true,
        Settings::default(),
        "window-glass",
    );
    let (a, b) = (open.light_level().unwrap(), glazed.light_level().unwrap());
    assert!((a - b).abs() < 0.05 * a.max(b), "{a} {b}");
    open.wait_for_light();
    glazed.wait_for_light();
}

#[test]
fn the_light_level_counts_only_the_surfaces_inside_the_rooms() {
    // Outside, the walls face the sun and the sky: with them, the level is far brighter.
    let inside = room_with_window(true);
    let everywhere = Scene {
        interior: Vec::new(),
        ..room_with_window(true)
    };
    let (_, a) = render(&inside, true, Settings::default(), "level-inside");
    let (_, b) = render(&everywhere, true, Settings::default(), "level-everywhere");
    let (a, b) = (a.light_level().unwrap(), b.light_level().unwrap());
    assert!(b > a * 1.5, "inside {a}, everywhere {b}");
}

#[test]
fn a_brighter_zenith_brightens_the_room_through_a_skylight() {
    let scene = |zenith: [f32; 3]| Scene {
        sun: None,
        sky: Some(Sky {
            zenith,
            horizon: [0.3; 3],
            ground: [0.1; 3],
        }),
        ..room_with_window(true)
    };
    let (_, a) = render(&scene([0.3; 3]), true, Settings::default(), "sky-flat");
    let (_, b) = render(&scene([3.0; 3]), true, Settings::default(), "sky-zenith");
    let (a, b) = (a.light_level().unwrap(), b.light_level().unwrap());
    assert!(b > a * 1.2, "flat {a}, bright zenith {b}");
}

#[test]
fn the_grade_darkens_the_corners_and_agx_keeps_a_grey_wall_neutral() {
    let scene = Scene {
        meshes: vec![Mesh::quad(
            [-8.0, -5.0, -3.0],
            [16.0, 0.0, 0.0],
            [0.0, 12.0, 0.0],
            0,
        )],
        materials: vec![Material {
            emissive: [0.4; 3],
            base_color: [0.0; 3],
            ..Material::default()
        }],
        ..Scene::default()
    };
    let graded = Settings {
        tone_map: ToneMap::Agx,
        grade: Grade {
            vignette: 0.6,
            ..Grade::default()
        },
        ..Settings::default()
    };
    let (image, _) = render(&scene, false, graded, "grade");
    let centre = image.pixel(W / 2, H / 2);
    let corner = image.pixel(4, 4);
    assert!(
        (centre[0] as i32 - centre[2] as i32).abs() <= 2,
        "{centre:?}"
    );
    assert!(corner[1] + 20 < centre[1], "{corner:?} {centre:?}");
}

#[test]
fn a_normal_map_tilts_the_normal_toward_its_x_right_and_its_y_up() {
    // A wall facing the camera, with u to the right and v down (Mesh::quad), lit from the
    // right and above.
    let scene = |map: [u8; 4]| Scene {
        textures: vec![solid(map, 4, ColorSpace::Linear)],
        materials: vec![Material {
            normal_texture: Some(0),
            ..Material::default()
        }],
        meshes: vec![wall(0)],
        sun: Some(Sun {
            direction: [0.7, 0.7, 0.2],
            color: [1.0; 3],
            intensity: 2.0,
            shadow: None,
        }),
        ..Scene::default()
    };
    let p = [0.0, 1.0, -3.0];
    let (flat, _) = render(
        &scene([128, 128, 255, 255]),
        false,
        Settings::default(),
        "normal-flat",
    );
    let (right, _) = render(
        &scene([230, 128, 200, 255]),
        false,
        Settings::default(),
        "normal-right",
    );
    let (left, _) = render(
        &scene([26, 128, 200, 255]),
        false,
        Settings::default(),
        "normal-left",
    );
    let (up, _) = render(
        &scene([128, 230, 200, 255]),
        false,
        Settings::default(),
        "normal-up",
    );
    let (down, _) = render(
        &scene([128, 26, 200, 255]),
        false,
        Settings::default(),
        "normal-down",
    );
    let l = |i: &Image| lum(at(i, p));
    assert!(
        l(&right) > l(&flat) && l(&flat) > l(&left),
        "{} {} {}",
        l(&right),
        l(&flat),
        l(&left)
    );
    assert!(
        l(&up) > l(&flat) && l(&flat) > l(&down),
        "{} {} {}",
        l(&up),
        l(&flat),
        l(&down)
    );
}

#[test]
fn tints_and_edges_survive_the_unwrap_of_the_light_map() {
    let mut mesh = Mesh::cuboid([0.0, 1.0, -3.0], [1.0, 1.0, 0.2], 0);
    let n = mesh.positions.len();
    mesh.tints = Some(vec![[1.0, 0.3, 0.3]; n]);
    mesh.edges = Some(vec![[0.1, 0.1, 1.0, 1.0]; n]);
    let scene = Scene {
        meshes: vec![mesh],
        materials: vec![Material::default()],
        sun: sun(),
        ..Scene::default()
    };
    let (_, mut renderer) = render(&scene, true, Settings::default(), "unwrap-tints");
    assert!(
        matches!(
            renderer.wait_for_light(),
            ryn_render3d::LightStatus::Ready { .. }
        ),
        "{:?}",
        renderer.light_status()
    );
    let image = renderer
        .render_image(
            &Frame {
                camera: camera(),
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    let c = at(&image, [0.0, 1.0, -2.9]);
    assert!(c[0] > c[1] + 30, "{c:?}");
}

#[test]
fn the_light_level_counts_only_the_materials_that_the_scene_names() {
    // A box of its own material outside the room, in the sun: the level of that box alone
    // is far brighter than the level of the walls inside.
    let mut scene = room_with_window(true);
    scene
        .meshes
        .push(Mesh::cuboid([6.0, 0.5, 0.0], [1.0, 1.0, 1.0], 2));
    scene.materials.push(Material::default());
    scene.interior.push(([5.0, 0.0, -1.0], [7.0, 2.0, 1.0]));
    let walls = Scene {
        level_materials: vec![0],
        ..scene.clone()
    };
    let outside = Scene {
        level_materials: vec![2],
        ..scene
    };
    let (_, a) = render(&walls, true, Settings::default(), "level-walls");
    let (_, b) = render(&outside, true, Settings::default(), "level-outside");
    let (a, b) = (a.light_level().unwrap(), b.light_level().unwrap());
    assert!(b > a * 3.0, "walls {a}, the box outside {b}");
}

/// One ASTC block of one colour (a void-extent block of the ASTC specification): 16-bit
/// UNORM RGBA after a header that marks the block as constant.
fn astc_constant(rgba: [u16; 4]) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&0xFFFF_FFFF_FFFF_FDFCu64.to_le_bytes());
    for (i, c) in rgba.iter().enumerate() {
        b[8 + 2 * i..10 + 2 * i].copy_from_slice(&c.to_le_bytes());
    }
    b
}

#[test]
fn a_compressed_texture_shows_on_its_mesh_with_its_mipmaps() {
    let red = astc_constant([60000, 3000, 3000, 65535]);
    let texture = Texture {
        width: 8,
        height: 8,
        rgba: Vec::new(),
        color_space: ColorSpace::Srgb,
        compressed: Some(ryn_render3d::Compressed {
            levels: vec![red.repeat(4), red.to_vec(), red.to_vec(), red.to_vec()],
            mean: [0.8, 0.002, 0.002],
        }),
    };
    let scene = Scene {
        textures: vec![texture],
        materials: vec![Material {
            base_color_texture: Some(0),
            ..Material::default()
        }],
        meshes: vec![wall(0)],
        sun: sun(),
        ..Scene::default()
    };
    let (image, _) = render(&scene, true, Settings::default(), "astc");
    let c = at(&image, [0.0, 1.0, -3.0]);
    assert!(c[0] > c[1] + 60 && c[0] > c[2] + 60, "{c:?}");
}

#[test]
fn variation_makes_a_flat_wall_lighter_and_darker_over_metres() {
    let spread = |variation: f32, name: &str| {
        let scene = Scene {
            materials: vec![Material {
                base_color: [0.6; 3],
                roughness: 1.0,
                variation,
                ..Material::default()
            }],
            meshes: vec![wall(0)],
            sun: sun(),
            ..Scene::default()
        };
        let (image, _) = render(&scene, false, Settings::default(), name);
        let l: Vec<f32> = (0..7)
            .map(|i| lum(at(&image, [-1.5 + 0.5 * i as f32, 1.0, -3.0])))
            .collect();
        let max = l.iter().cloned().fold(f32::MIN, f32::max);
        let min = l.iter().cloned().fold(f32::MAX, f32::min);
        max - min
    };
    let plain = spread(0.0, "variation-none");
    let varied = spread(0.4, "variation");
    assert!(plain < 2.0, "{plain}");
    assert!(varied > 4.0, "{varied}");
}
