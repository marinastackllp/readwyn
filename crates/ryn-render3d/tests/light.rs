//! The baked light (docs/engine/render3d.md, "Baked light"): bounces, colour bleeding, corners,
//! contact shadows, the cache, and determinism. Offscreen renders open no window, so these
//! tests run on the host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use ryn_render3d::{
    BookInstance, Camera, Frame, Image, LightBake, LightStatus, Material, Mesh, MovedBook,
    Renderer, Scene, Settings,
};

const W: u32 = 320;
const H: u32 = 240;

fn save(image: &Image, name: &str) {
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("light-{name}.png")))
            .unwrap();
    }
}

fn render_with(scene: &Scene, camera: Camera, bake: LightBake, name: &str) -> (Image, Renderer) {
    let mut renderer = Renderer::with_default_device(scene, Settings::default()).unwrap();
    renderer.set_light_bake(bake);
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
    save(&image, name);
    (image, renderer)
}

fn quick() -> LightBake {
    LightBake {
        texels_per_metre: 20.0,
        samples: 96,
        shadow_samples: 16,
        ..LightBake::default()
    }
}

fn at(image: &Image, camera: &Camera, p: [f32; 3]) -> [f32; 3] {
    let [x, y] = camera.project(p, image.width, image.height).unwrap();
    let mut sum = [0.0f32; 3];
    for dy in -2..=2 {
        for dx in -2..=2 {
            let px = image.pixel((x as i32 + dx) as u32, (y as i32 + dy) as u32);
            for c in 0..3 {
                sum[c] += ryn_render3d::tone_map::srgb_decode(px[c] as f32 / 255.0);
            }
        }
    }
    sum.map(|v| v / 25.0)
}

fn lum(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn open_box() -> Scene {
    let (white, red, green) = (0, 1, 2);
    let t = 0.1;
    let mut walls = Mesh::cuboid([0.0, 1.0, -1.5 - t / 2.0], [3.0 + 2.0 * t, 2.0, t], white);
    walls.append(&Mesh::cuboid(
        [0.0, 1.0, 1.5 + t / 2.0],
        [3.0 + 2.0 * t, 2.0, t],
        white,
    ));
    Scene {
        materials: vec![
            Material {
                base_color: [0.75; 3],
                ..Material::default()
            },
            Material {
                base_color: [0.75, 0.05, 0.05],
                ..Material::default()
            },
            Material {
                base_color: [0.05, 0.75, 0.05],
                ..Material::default()
            },
        ],
        meshes: vec![
            Mesh::cuboid(
                [0.0, -t / 2.0, 0.0],
                [3.0 + 2.0 * t, t, 3.0 + 2.0 * t],
                white,
            ),
            walls,
            Mesh::cuboid([-1.5 - t / 2.0, 1.0, 0.0], [t, 2.0, 3.0], red),
            Mesh::cuboid([1.5 + t / 2.0, 1.0, 0.0], [t, 2.0, 3.0], green),
            Mesh::cuboid([0.0, 0.2, -0.6], [0.4, 0.4, 0.4], white),
        ],
        background: [1.0, 1.0, 1.0],
        ..Scene::default()
    }
}

fn top_camera() -> Camera {
    Camera {
        position: [0.0, 4.2, 0.6],
        pitch: -1.35,
        fov_y: 60f32.to_radians(),
        ..Camera::default()
    }
}

#[test]
fn light_bounces_off_a_coloured_wall_onto_the_white_floor() {
    let camera = top_camera();
    let (image, renderer) = render_with(&open_box(), camera, quick(), "open-box");
    assert!(matches!(renderer.light_status(), LightStatus::Ready { .. }));
    let near_red = at(&image, &camera, [-1.3, 0.0, 0.5]);
    let near_green = at(&image, &camera, [1.3, 0.0, 0.5]);
    let red_ratio = near_red[0] / near_red[1];
    let green_ratio = near_green[1] / near_green[0];
    assert!(red_ratio > 1.15, "floor by the red wall: {near_red:?}");
    assert!(
        green_ratio > 1.15,
        "floor by the green wall: {near_green:?}"
    );
}

#[test]
fn the_share_of_the_indirect_light_scales_the_bounces_only() {
    let camera = top_camera();
    let (full, _) = render_with(&open_box(), camera, quick(), "indirect-full");
    let low_bake = LightBake {
        indirect: 0.3,
        ..quick()
    };
    let (low, _) = render_with(&open_box(), camera, low_bake, "indirect-low");
    let red = |i: &Image| {
        let c = at(i, &camera, [-1.3, 0.0, 0.5]);
        c[0] / c[1]
    };
    assert!(
        red(&low) - 1.0 < 0.6 * (red(&full) - 1.0),
        "red by the wall: {} with all the bounces, {} with 0.3",
        red(&full),
        red(&low)
    );
    let middle = |i: &Image| lum(at(i, &camera, [0.0, 0.0, 0.6]));
    assert!(
        middle(&low) > 0.75 * middle(&full),
        "middle {} with all the bounces, {} with 0.3",
        middle(&full),
        middle(&low)
    );
}

/// An emissive panel lights the floor in the bake, unless its `bake_emission` is 0 (the glow
/// under a shade, whose light a lamp of the scene gives).
#[test]
fn a_glow_without_bake_emission_lights_nothing() {
    let camera = top_camera();
    let lit = |bake_emission: f32| {
        let mut scene = open_box();
        scene.background = [0.0; 3];
        scene.materials.push(Material {
            base_color: [0.0; 3],
            emissive: [20.0; 3],
            bake_emission,
            double_sided: true,
            ..Material::default()
        });
        scene
            .meshes
            .push(Mesh::cuboid([0.6, 1.0, 0.6], [0.3, 0.02, 0.3], 3));
        let (image, _) = render_with(&scene, camera, quick(), "glow");
        lum(at(&image, &camera, [0.6, 0.0, 0.2]))
    };
    let (on, off) = (lit(1.0), lit(0.0));
    assert!(
        on > 0.05 && off < 0.1 * on,
        "with the emission {on}, without {off}"
    );
}

#[test]
fn a_corner_is_darker_than_the_middle_of_the_floor() {
    let camera = top_camera();
    let (image, _) = render_with(&open_box(), camera, quick(), "corner");
    let corner = lum(at(&image, &camera, [-1.42, 0.0, 1.42]));
    let middle = lum(at(&image, &camera, [0.0, 0.0, 0.6]));
    assert!(corner < 0.75 * middle, "corner {corner}, middle {middle}");
}

#[test]
fn a_box_on_the_floor_darkens_the_floor_where_it_stands() {
    let camera = top_camera();
    let (image, _) = render_with(&open_box(), camera, quick(), "contact");
    let contact = lum(at(&image, &camera, [0.0, 0.0, -0.37]));
    let open = lum(at(&image, &camera, [0.0, 0.0, 0.2]));
    assert!(contact < 0.8 * open, "contact {contact}, open {open}");
}

#[test]
fn books_get_their_own_light_darker_deep_in_a_shelf() {
    let mut scene = open_box();
    let board = scene.meshes.len();
    scene
        .meshes
        .push(Mesh::cuboid([0.8, 0.27, 0.6], [0.5, 0.02, 0.4], 0));
    let _ = board;
    let book = |x: f32| BookInstance {
        position: [x, 0.11, 0.6],
        size: [0.04, 0.22, 0.15],
        color: [0.6, 0.6, 0.6],
        ..BookInstance::default()
    };
    scene.books = vec![book(0.2), book(0.8)];
    let camera = Camera {
        position: [0.5, 0.3, 1.4],
        pitch: -0.2,
        ..Camera::default()
    };
    let (image, _) = render_with(&scene, camera, quick(), "books");
    let open = lum(at(&image, &camera, [0.2, 0.11, 0.676]));
    let covered = lum(at(&image, &camera, [0.8, 0.11, 0.676]));
    assert!(covered < 0.85 * open, "covered {covered}, open {open}");
}

#[test]
fn the_bake_is_deterministic_and_the_cache_gives_the_same_light() {
    let dir = std::env::temp_dir().join(format!("ryn-light-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let camera = top_camera();
    let cached = LightBake {
        cache_dir: Some(dir.clone()),
        ..quick()
    };
    let (first, r1) = render_with(&open_box(), camera, cached.clone(), "cache-1");
    assert!(
        matches!(
            r1.light_status(),
            LightStatus::Ready {
                from_cache: false,
                ..
            }
        ),
        "{:?}",
        r1.light_status()
    );
    let (second, r2) = render_with(&open_box(), camera, cached, "cache-2");
    assert!(
        matches!(
            r2.light_status(),
            LightStatus::Ready {
                from_cache: true,
                ..
            }
        ),
        "{:?}",
        r2.light_status()
    );
    assert!(first == second, "the cached light differs from the bake");
    let (third, _) = render_with(&open_box(), camera, quick(), "cache-3");
    assert!(first == third, "two bakes differ");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn frames_go_on_while_the_light_bakes() {
    let mut renderer = Renderer::with_default_device(&open_box(), Settings::default()).unwrap();
    renderer.set_light_bake(quick());
    let queue = renderer.device().new_command_queue();
    let mut ring = ryn_render3d::PixelBufferRing::new(64, 48).unwrap();
    let start = std::time::Instant::now();
    let mut frames = 0;
    loop {
        let cb = queue.new_command_buffer();
        renderer
            .encode_frame(
                cb,
                ring.next_buffer(),
                &Frame {
                    camera: top_camera(),
                    moved_books: &[],
                },
            )
            .unwrap();
        cb.commit();
        cb.wait_until_completed();
        frames += 1;
        match renderer.light_status() {
            LightStatus::Ready { .. } => break,
            LightStatus::Baking { progress } => assert!((0.0..=1.0).contains(&progress)),
            other => panic!("{other:?}"),
        }
        assert!(start.elapsed().as_secs() < 60, "the bake does not end");
    }
    assert!(frames > 1, "the first frame waited for the bake");
}

#[test]
fn the_software_tracer_gives_the_light_of_metal_ray_tracing() {
    let camera = top_camera();
    let (hard, _) = render_with(&open_box(), camera, quick(), "hardware");
    let soft_bake = LightBake {
        hardware_ray_tracing: false,
        ..quick()
    };
    let (soft, _) = render_with(&open_box(), camera, soft_bake, "software");
    let mut worst = 0i32;
    let mut sum = 0i64;
    for (a, b) in hard.rgba.iter().zip(&soft.rgba) {
        let d = (*a as i32 - *b as i32).abs();
        worst = worst.max(d);
        sum += d as i64;
    }
    let mean = sum as f64 / hard.rgba.len() as f64;
    assert!(mean < 1.0 && worst < 40, "mean {mean}, worst {worst}");
}

#[test]
fn a_book_darkens_the_shelf_at_its_foot() {
    let mut scene = open_box();
    scene
        .meshes
        .push(Mesh::cuboid([0.0, 0.39, 0.6], [1.0, 0.02, 0.3], 0));
    let book = |x: f32, z: f32| BookInstance {
        position: [x, 0.5, z],
        size: [0.03, 0.2, 0.14],
        color: [0.5, 0.5, 0.5],
        ..BookInstance::default()
    };
    scene.books = vec![book(-0.1, 0.66), book(0.1, 0.71)];
    let camera = Camera {
        position: [0.0, 0.62, 0.98],
        pitch: -0.75,
        ..Camera::default()
    };
    let (image, _) = render_with(&scene, camera, quick(), "book-contact");
    let near = lum(at(&image, &camera, [-0.1, 0.40, 0.733]));
    let far = lum(at(&image, &camera, [-0.1, 0.40, 0.745]));
    assert!(
        near < 0.85 * far,
        "at the foot {near}, 15 mm in front {far}"
    );
}

/// A post of 3 cm on a light-mapped floor in the sun casts a crisp shadow with the baked
/// light: the shadow map gives the visibility of the sun where it covers the surface, not
/// the texels of the light map (12.5 cm here), which miss the post.
#[test]
fn a_thin_post_casts_a_sun_shadow_on_a_baked_floor() {
    let scene = Scene {
        materials: vec![Material {
            base_color: [0.6; 3],
            roughness: 1.0,
            ..Material::default()
        }],
        meshes: vec![
            Mesh::cuboid([0.0, -0.05, 0.0], [4.0, 0.1, 4.0], 0),
            Mesh::cuboid([0.0, 0.5, 0.0], [0.03, 1.0, 0.03], 0),
        ],
        sun: Some(ryn_render3d::Sun {
            direction: [1.0, 1.0, 0.0],
            color: [1.0; 3],
            intensity: 3.0,
            shadow: Some(ryn_render3d::SunShadow {
                center: [0.0, 0.0, 0.0],
                radius: 2.5,
                map_size: 2048,
            }),
        }),
        background: [0.3, 0.35, 0.45],
        ..Scene::default()
    };
    let camera = Camera {
        position: [-0.5, 2.0, 1.2],
        pitch: -1.03,
        fov_y: 25f32.to_radians(),
        ..Camera::default()
    };
    let mut renderer = Renderer::with_default_device(
        &scene,
        Settings {
            ambient_occlusion: false,
            ..Settings::default()
        },
    )
    .unwrap();
    renderer.set_light_bake(LightBake {
        texels_per_metre: 8.0,
        ..quick()
    });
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
    save(&image, "post-sun");
    let shadow = lum(at(&image, &camera, [-0.5, 0.0, 0.0]));
    let open = lum(at(&image, &camera, [-0.5, 0.0, 0.25]));
    assert!(
        shadow < 0.7 * open,
        "in the shadow {shadow}, beside it {open}"
    );
}

/// The edge of a sun patch is a soft ramp, not the stair steps of the texels of the shadow
/// map: a roof edge at 30° to the texels of a coarse map (4 cm), seen from above.
#[test]
fn the_edge_of_a_sun_shadow_has_no_steps() {
    let (s, c) = 0.5f32.sin_cos();
    let mut roof = Mesh::cuboid([0.0, 1.2, 0.0], [3.0, 0.05, 3.0], 0);
    for p in &mut roof.positions {
        let (x, z) = (p[0] - 1.5, p[2]);
        p[0] = x * c - z * s;
        p[2] = x * s + z * c;
    }
    for n in &mut roof.normals {
        let (x, z) = (n[0], n[2]);
        n[0] = x * c - z * s;
        n[2] = x * s + z * c;
    }
    let scene = Scene {
        materials: vec![Material {
            base_color: [0.6; 3],
            roughness: 1.0,
            ..Material::default()
        }],
        meshes: vec![Mesh::cuboid([0.0, -0.05, 0.0], [4.0, 0.1, 4.0], 0), roof],
        sun: Some(ryn_render3d::Sun {
            direction: [0.0, 1.0, 0.0],
            color: [1.0; 3],
            intensity: 3.0,
            shadow: Some(ryn_render3d::SunShadow {
                center: [0.0, 0.0, 0.0],
                radius: 20.0,
                map_size: 1024,
            }),
        }),
        background: [0.3, 0.35, 0.45],
        ..Scene::default()
    };
    let camera = Camera {
        position: [0.0, 0.8, 0.3],
        pitch: -1.3,
        fov_y: 40f32.to_radians(),
        ..Camera::default()
    };
    let mut renderer = Renderer::with_default_device(
        &scene,
        Settings {
            ambient_occlusion: false,
            ..Settings::default()
        },
    )
    .unwrap();
    renderer.set_light_bake(quick());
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
    save(&image, "sun-edge");
    let l = |x: u32, y: u32| {
        let p = image.pixel(x, y);
        0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32
    };
    let (mut lo, mut hi) = (f32::MAX, 0.0f32);
    for y in 40..H - 40 {
        for x in 40..W - 40 {
            lo = lo.min(l(x, y));
            hi = hi.max(l(x, y));
        }
    }
    assert!(hi - lo > 60.0, "a sun patch and a shadow: {lo} to {hi}");
    let mut worst = 0.0f32;
    for y in 40..H - 40 {
        for x in 40..W - 41 {
            worst = worst.max((l(x + 1, y) - l(x, y)).abs());
            worst = worst.max((l(x, y + 1) - l(x, y)).abs());
        }
    }
    assert!(worst < 0.08 * (hi - lo), "a step of {worst} in {}", hi - lo);
}

/// A probe-lit object in the shadow of a roof stays in the shadow when the adaptive quality
/// turns the shadows off: the shadows off save the filter, not the shadow of the sun (a
/// steel bookend inside a bay drew white in the frames with the shadows off).
#[test]
fn a_probe_lit_object_in_the_shade_stays_in_the_shade_without_the_shadow_filter() {
    let mut cube = Mesh::cuboid([0.0, 0.15, 0.0], [0.3, 0.3, 0.3], 1);
    cube.lighting = ryn_render3d::MeshLighting::Probes;
    let scene = Scene {
        materials: vec![
            Material {
                base_color: [0.6; 3],
                roughness: 1.0,
                ..Material::default()
            },
            Material {
                base_color: [0.3; 3],
                roughness: 0.5,
                ..Material::default()
            },
        ],
        meshes: vec![
            Mesh::cuboid([0.0, -0.05, 0.0], [4.0, 0.1, 4.0], 0),
            Mesh::cuboid([0.0, 1.0, 0.0], [1.6, 0.05, 1.6], 0),
            cube,
        ],
        sun: Some(ryn_render3d::Sun {
            direction: [0.0, 1.0, 0.0],
            color: [1.0; 3],
            intensity: 3.0,
            shadow: Some(ryn_render3d::SunShadow {
                center: [0.0, 0.0, 0.0],
                radius: 2.5,
                map_size: 1024,
            }),
        }),
        background: [0.3, 0.35, 0.45],
        ..Scene::default()
    };
    let camera = Camera {
        position: [0.0, 0.5, 1.6],
        pitch: -0.2,
        fov_y: 40f32.to_radians(),
        ..Camera::default()
    };
    let light = |shadows: ryn_render3d::ShadowQuality| {
        let mut renderer = Renderer::with_default_device(
            &scene,
            Settings {
                shadows,
                ambient_occlusion: false,
                ..Settings::default()
            },
        )
        .unwrap();
        renderer.set_light_bake(quick());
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
        save(&image, &format!("shade-{shadows:?}"));
        lum(at(&image, &camera, [0.0, 0.3, 0.0]))
    };
    let soft = light(ryn_render3d::ShadowQuality::Soft);
    let off = light(ryn_render3d::ShadowQuality::Off);
    assert!(
        off < soft * 1.3 + 0.01,
        "the top of the cube: {soft} with the shadows, {off} without"
    );
}

fn two_rooms(lamp_z: f32) -> Scene {
    two_rooms_with_wall(lamp_z, 0.2)
}

fn two_rooms_with_wall(lamp_z: f32, wall: f32) -> Scene {
    use ryn_render3d::{Lamp, LampKind};
    let t = 0.2;
    let mut shell = Mesh::cuboid([0.0, -t / 2.0, 0.0], [4.0 + 2.0 * t, t, 8.0 + 2.0 * t], 0);
    shell.append(&Mesh::cuboid(
        [0.0, 3.0 + t / 2.0, 0.0],
        [4.0 + 2.0 * t, t, 8.0 + 2.0 * t],
        1,
    ));
    for x in [-2.0 - t / 2.0, 2.0 + t / 2.0] {
        shell.append(&Mesh::cuboid([x, 1.5, 0.0], [t, 3.0, 8.0], 1));
    }
    for z in [-4.0 - t / 2.0, 4.0 + t / 2.0] {
        shell.append(&Mesh::cuboid([0.0, 1.5, z], [4.0, 3.0, t], 1));
    }
    shell.append(&Mesh::cuboid([0.0, 1.5, 0.0], [4.0, 3.0, wall], 1));
    Scene {
        materials: vec![
            Material {
                base_color: [0.5; 3],
                roughness: 0.25,
                ..Material::default()
            },
            Material {
                base_color: [0.8; 3],
                ..Material::default()
            },
        ],
        meshes: vec![shell],
        lamps: vec![Lamp {
            position: [0.0, 2.0, lamp_z],
            color: [1.0; 3],
            intensity: 10.0,
            range: 7.0,
            kind: LampKind::Spot {
                direction: [0.0, -1.0, 0.0],
                inner_angle: 0.3,
                outer_angle: 0.9,
            },
        }],
        background: [0.0; 3],
        ..Scene::default()
    }
}

/// The lamps of a frame add their highlights without a shadow. A lamp behind a wall must
/// not put its highlight on the floor of the room in front of the wall: a bright strip
/// along the foot of a wall at dusk read as a light leak. The baked light shows that the
/// lamp does not reach the floor.
#[test]
fn a_lamp_behind_a_wall_puts_no_highlight_on_the_floor_in_front_of_it() {
    let camera = Camera {
        position: [0.0, 1.6, 3.5],
        pitch: -0.45,
        fov_y: 60f32.to_radians(),
        ..Camera::default()
    };
    let brightest = |i: &Image| {
        let mut best = 0.0f32;
        for y in 0..i.height {
            for x in 0..i.width {
                let p = i.pixel(x, y);
                let c = [0, 1, 2].map(|k| ryn_render3d::tone_map::srgb_decode(p[k] as f32 / 255.0));
                best = best.max(lum(c));
            }
        }
        best
    };
    let (seen, _) = render_with(&two_rooms(1.0), camera, quick(), "lamp-seen");
    let (hidden, _) = render_with(&two_rooms(-0.6), camera, quick(), "lamp-hidden");
    let (seen, hidden) = (brightest(&seen), brightest(&hidden));
    assert!(seen > 0.2, "the highlight of the lamp in the room: {seen}");
    assert!(
        hidden < 0.01,
        "the highlight of the lamp behind the wall: {hidden}, in the room {seen}"
    );
}

/// The floor runs under the wall between a lit room and a dark one, in one chart of the
/// light map. The texels under the wall lie inside a solid, and the bake fills them from
/// the texels around them. The floor at the foot of the wall in the dark room must stay
/// dark: a fill from the lit side drew a bright strip along the foot of a wall at dusk.
#[test]
fn the_light_of_a_lit_room_does_not_leak_under_the_wall_into_a_dark_room() {
    let camera = Camera {
        position: [0.0, 1.2, 1.6],
        pitch: -0.6,
        fov_y: 60f32.to_radians(),
        ..Camera::default()
    };
    for (wall, texels) in [
        (0.1, 20.0),
        (0.2, 20.0),
        (0.2, 8.0),
        (0.3, 7.0),
        (0.25, 10.0),
    ] {
        let bake = LightBake {
            texels_per_metre: texels,
            ..quick()
        };
        let (image, _) = render_with(&two_rooms_with_wall(-0.5, wall), camera, bake, "leak");
        let foot = lum(at(&image, &camera, [0.0, 0.0, wall / 2.0 + 0.02]));
        eprintln!("{wall} {texels}: {foot}");
        assert!(
            foot < 0.005,
            "the floor at the foot of a wall of {wall} m, {texels} texels a metre: {foot}"
        );
    }
}

fn table_scene() -> Scene {
    Scene {
        materials: vec![Material {
            base_color: [0.5; 3],
            roughness: 0.45,
            ..Material::default()
        }],
        meshes: vec![
            Mesh::cuboid([0.0, -0.05, 0.0], [4.0, 0.1, 4.0], 0),
            Mesh::cuboid([0.0, 0.375, 0.0], [1.2, 0.75, 1.2], 0),
        ],
        background: [0.0; 3],
        ..Scene::default()
    }
}

/// A grey hardcover of 0.24 × 0.16 m lying closed on the top of [`table_scene`] with its
/// middle at (x, z): its front cover (+x) up, its head (+y) to -z, its spine (+z) to -x.
fn lying_book(x: f32, z: f32) -> BookInstance {
    BookInstance {
        position: [x, 0.75 + 0.015 + 0.0015, z],
        rotation: [-0.5, -0.5, 0.5, 0.5],
        size: [0.03, 0.24, 0.16],
        color: [0.5; 3],
        band_color: [0.5; 3],
        roughness: 0.45,
        occlusion: 1.0,
        style: ryn_render3d::SpineStyle {
            hardcover: true,
            ..Default::default()
        }
        .bits(),
        flags: 0,
        atlas_rect: [-1.0; 4],
    }
}

fn render_moved_with(
    scene: &Scene,
    settings: Settings,
    camera: Camera,
    moved: MovedBook,
    bake: LightBake,
    name: &str,
) -> Image {
    let mut renderer = Renderer::with_default_device(scene, settings).unwrap();
    renderer.set_light_bake(bake);
    let image = renderer
        .render_image_settled(
            &Frame {
                camera,
                moved_books: &[moved],
            },
            640,
            480,
        )
        .unwrap();
    save(&image, name);
    image
}

/// A book that lies on a table takes the light of the table under it (docs/engine/render3d.md,
/// "The open book"): where the pool of a lamp ends on the table, it ends on the book too,
/// and the book in the pool is as bright as the table in the pool. The probes, 0.5 m
/// apart, gave the book one even light: at dusk a cover under a lamp came out washed out,
/// and another in the dark between two lamps.
#[test]
fn a_book_lying_on_a_table_takes_the_light_of_the_table_under_it() {
    use ryn_render3d::{Lamp, LampKind};
    let mut scene = table_scene();
    scene.lamps.push(Lamp {
        position: [0.0, 1.35, 0.0],
        color: [1.0; 3],
        intensity: 1.5,
        range: 3.0,
        kind: LampKind::Spot {
            direction: [0.0, -1.0, 0.0],
            inner_angle: 0.28,
            outer_angle: 0.36,
        },
    });
    let mut instance = lying_book(0.2, 0.0);
    scene.books = vec![BookInstance {
        position: [3.0, 0.2, 3.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        ..instance
    }];
    instance.position[1] = 0.75 + 0.015 + 0.0015;
    let camera = Camera {
        position: [0.0, 1.9, 1.1],
        pitch: -0.8,
        fov_y: 40f32.to_radians(),
        ..Camera::default()
    };
    let image = render_moved_with(
        &scene,
        Settings {
            ambient_occlusion: false,
            ..Settings::default()
        },
        camera,
        MovedBook::new(0, instance).opened(0.0, 1.0),
        quick(),
        "lying-pool",
    );
    let top = 0.75 + 0.0315;
    let book_in = lum(at(&image, &camera, [0.14, top, 0.0]));
    let book_out = lum(at(&image, &camera, [0.27, top, 0.0]));
    let table_in = lum(at(&image, &camera, [-0.14, 0.75, 0.0]));
    let table_out = lum(at(&image, &camera, [-0.27, 0.75, 0.0]));
    eprintln!("book {book_in} / {book_out}, table {table_in} / {table_out}");
    assert!(
        table_in > 4.0 * table_out,
        "no pool on the table: {table_in} {table_out}"
    );
    assert!(
        book_in / book_out.max(1e-4) > 0.5 * table_in / table_out.max(1e-4),
        "the pool ends on the table but not on the book: book {book_in} / {book_out}, table {table_in} / {table_out}"
    );
    assert!(
        (0.6..1.6).contains(&(book_in / table_in)),
        "the book in the pool {book_in}, the table {table_in}"
    );
}

/// A post on the table, and the sun from +x at 45°: the shadow of the post lies along -x
/// on the top, over a book that lies there. Without the shadow filter (the lowest levels of
/// the adaptive quality) the table takes the soft visibility of the bake: the book must
/// take it too, not a hard dark shadow of the shadow map.
#[test]
fn a_book_lying_in_the_sun_has_the_shadows_of_the_table_under_it() {
    let mut scene = table_scene();
    scene
        .meshes
        .push(Mesh::cuboid([0.45, 1.05, 0.0], [0.03, 0.6, 0.03], 0));
    scene.sun = Some(ryn_render3d::Sun {
        direction: [1.0, 1.0, 0.0],
        color: [1.0; 3],
        intensity: 3.0,
        shadow: Some(ryn_render3d::SunShadow {
            center: [0.0, 0.75, 0.0],
            radius: 2.0,
            map_size: 2048,
        }),
    });
    scene.background = [0.3, 0.35, 0.45];
    let instance = lying_book(0.0, 0.0);
    scene.books = vec![BookInstance {
        position: [3.0, 0.2, 3.0],
        ..instance
    }];
    let camera = Camera {
        position: [0.05, 1.7, 0.75],
        pitch: -0.95,
        fov_y: 35f32.to_radians(),
        ..Camera::default()
    };
    let image = render_moved_with(
        &scene,
        Settings {
            ambient_occlusion: false,
            shadows: ryn_render3d::ShadowQuality::Off,
            ..Settings::default()
        },
        camera,
        MovedBook::new(0, instance).opened(0.0, 1.0),
        quick(),
        "lying-sun-off",
    );
    // The darkest share of the light across the shadow, on the book (x = 0.05) and on the
    // table beyond the book (x = 0.15): 1 is no shadow.
    let darkest = |x: f32, y: f32| {
        let lit = lum(at(&image, &camera, [x, y, 0.1]));
        (-12..=12)
            .map(|k| lum(at(&image, &camera, [x, y, k as f32 * 0.002])) / lit.max(1e-4))
            .fold(f32::INFINITY, f32::min)
    };
    let book = darkest(0.05, 0.7815);
    let table = darkest(0.15, 0.75);
    // The edges of the pages at the tail (+z, toward the camera) see the sunlit top in
    // front of them: paper in the shade, not a dark band.
    let edge = lum(at(&image, &camera, [-0.03, 0.766, 0.1205]));
    let cover = lum(at(&image, &camera, [-0.03, 0.7815, 0.1]));
    eprintln!("the edges of the pages {edge}, the cover {cover}");
    assert!(
        edge > 0.3 * cover,
        "the edges of the pages {edge}, the cover {cover}"
    );
    eprintln!("the shadow of the post: on the book {book}, on the table {table}");
    assert!(
        book > table - 0.15,
        "a hard shadow on the book ({book}) where the table has a soft one ({table})"
    );
}

/// The sun shadow on a book in the hand matches the softness of the light of the room:
/// without the shadow filter (the room takes the soft visibility of the bake), it is not
/// sharper than with the soft filter.
#[test]
fn the_sun_shadow_on_a_book_in_the_hand_is_soft_without_the_shadow_filter() {
    let mut scene = table_scene();
    scene
        .meshes
        .push(Mesh::cuboid([0.45, 1.25, 0.0], [0.03, 1.0, 0.03], 0));
    scene.sun = Some(ryn_render3d::Sun {
        direction: [1.0, 1.0, 0.0],
        color: [1.0; 3],
        intensity: 3.0,
        shadow: Some(ryn_render3d::SunShadow {
            center: [0.0, 0.75, 0.0],
            radius: 2.0,
            map_size: 2048,
        }),
    });
    scene.background = [0.3, 0.35, 0.45];
    let mut instance = lying_book(0.0, 0.0);
    instance.position[1] += 0.3;
    scene.books = vec![BookInstance {
        position: [3.0, 0.2, 3.0],
        ..instance
    }];
    let camera = Camera {
        position: [0.05, 1.9, 0.6],
        pitch: -1.05,
        fov_y: 30f32.to_radians(),
        ..Camera::default()
    };
    let steepest = |shadows: ryn_render3d::ShadowQuality| {
        let image = render_moved_with(
            &scene,
            Settings {
                ambient_occlusion: false,
                shadows,
                ..Settings::default()
            },
            camera,
            MovedBook::new(0, instance).in_hand(1.0, [0.0; 3]),
            quick(),
            &format!("hand-sun-{shadows:?}"),
        );
        let y = instance.position[1] + 0.015;
        let lit = lum(at(&image, &camera, [0.05, y, 0.1]));
        let row: Vec<f32> = (-40..=40)
            .map(|k| lum(at(&image, &camera, [0.05, y, k as f32 * 0.001])) / lit.max(1e-4))
            .collect();
        let dark = row.iter().copied().fold(f32::INFINITY, f32::min);
        let step = row
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        eprintln!("{shadows:?}: the darkest {dark}, the steepest step {step}");
        assert!(dark < 0.8, "{shadows:?}: no shadow on the book ({dark})");
        step
    };
    let soft = steepest(ryn_render3d::ShadowQuality::Soft);
    let off = steepest(ryn_render3d::ShadowQuality::Off);
    assert!(
        off <= soft * 1.1,
        "without the filter {off}, with it {soft}"
    );
}

/// A flat thing on a wall does not darken the wall around it, also where a texel of the light
/// map is as wide as in the largest halls: the texels behind it, which no eye sees, take the
/// light of the wall beside them. Without this, a dark halo stood around the pictures.
#[test]
fn a_picture_on_a_wall_has_no_dark_halo_in_a_coarse_light_map() {
    let camera = Camera {
        position: [0.0, 1.0, 1.2],
        fov_y: 60f32.to_radians(),
        ..Camera::default()
    };
    let bake = LightBake {
        texels_per_metre: 4.0,
        ..quick()
    };
    let plain = open_box();
    let mut hung = open_box();
    hung.meshes
        .push(Mesh::cuboid([0.0, 1.2, -1.48], [0.7, 0.5, 0.02], 0));
    let (plain, _) = render_with(&plain, camera, bake.clone(), "picture-none");
    let (hung, _) = render_with(&hung, camera, bake, "picture-hung");
    for p in [[0.45, 1.2, -1.5], [-0.45, 1.2, -1.5], [0.0, 1.55, -1.5]] {
        let (a, b) = (lum(at(&plain, &camera, p)), lum(at(&hung, &camera, p)));
        assert!(b > 0.88 * a, "{p:?}: {b} beside the picture, {a} without");
    }
}

/// The thin faces of a dark room stay dark: at the edge of a far, thin face, the middle of a
/// pixel lies outside the face, and the light map there is that of another face, here of the
/// bright outer side of the room. Without the rule, bright dots stood along a dark rail.
#[test]
fn a_thin_face_takes_no_light_from_its_neighbours_in_the_light_map() {
    let mut room = Mesh::cuboid([0.0, -0.1, 0.0], [4.4, 0.2, 14.4], 0);
    for (centre, size) in [
        ([0.0, 3.1, 0.0], [4.4, 0.2, 14.4]),
        ([-2.1, 1.5, 0.0], [0.2, 3.0, 14.4]),
        ([2.1, 1.5, 0.0], [0.2, 3.0, 14.4]),
        ([0.0, 1.5, -7.1], [4.0, 3.0, 0.2]),
        ([0.0, 1.5, 7.1], [4.0, 3.0, 0.2]),
    ] {
        room.append(&Mesh::cuboid(centre, size, 0));
    }
    for k in 0..12 {
        let y = 0.1 + 0.1 * k as f32;
        room.append(&Mesh::cuboid([0.0, y, -6.99], [3.6, 0.03, 0.02], 0));
        room.append(&Mesh::cuboid([-1.99, y, 0.0], [0.02, 0.03, 12.0], 0));
    }
    let scene = Scene {
        meshes: vec![room],
        ..open_box()
    };
    let camera = Camera {
        position: [0.6, 1.6, 6.0],
        yaw: 0.12,
        pitch: -0.12,
        ..Camera::default()
    };
    let bake = LightBake {
        texels_per_metre: 4.0,
        ..quick()
    };
    let (image, _) = render_with(&scene, camera, bake, "thin-faces");
    let brightest = (image.rgba.chunks(4))
        .map(|p| p[0].max(p[1]).max(p[2]))
        .max();
    assert!(brightest < Some(40), "a bright dot: {brightest:?}");
}
