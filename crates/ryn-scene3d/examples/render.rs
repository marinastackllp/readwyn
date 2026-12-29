use std::path::{Path, PathBuf};
use std::time::Instant;

use ryn_api::{BookId, Genre, Library3dBook, ReadingStatus, SeriesRef};
use ryn_library3d::movement::Pose;
use ryn_library3d::rng::Rng;
use ryn_render3d::{Camera, Frame, Renderer, Settings};
use ryn_scene3d::{Library3d, Light};

#[path = "../tests/support/books.rs"]
mod library_books;
#[path = "../tests/support/material_libraries.rs"]
mod material_libraries;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("publish") {
        publish(Path::new(&args[2]));
        return;
    }
    if args.get(1).map(String::as_str) == Some("pack") {
        pack(Path::new(&args[2]));
        return;
    }
    if args.get(1).map(String::as_str) == Some("art") {
        let arts = ryn_scene3d::art::catalogue();
        let t = ryn_scene3d::art::atlas(&arts);
        image::RgbaImage::from_raw(t.width, t.height, t.rgba)
            .expect("atlas")
            .save(&args[2])
            .expect("png");
        return;
    }
    if args.get(1).map(String::as_str) == Some("fade") {
        fade(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("read") {
        read_frames(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("seats") {
        seats(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("bench") {
        bench(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("walk") {
        walk(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) == Some("views") {
        views(&args[2], Path::new(&args[3]), &args[4..]);
        return;
    }
    let out = args.get(1).expect("OUT.png");
    let count: usize = args.get(2).and_then(|n| n.parse().ok()).unwrap_or(600);
    let light = if args.iter().any(|a| a == "dusk") {
        Light::Dusk
    } else {
        Light::Day
    };
    let library = Library3d::new(sample_library(count), ryn_library3d::Tier::for_count(count));
    let pose = if let Some(name) = args.iter().find_map(|a| a.strip_prefix("view=")) {
        library
            .layout
            .view(name)
            .expect("a fixed view of the layout")
    } else {
        match args.get(3).and_then(|s| s.parse::<usize>().ok()) {
            Some(slot) => library.layout.view_of_book(slot),
            None => Pose {
                pitch: -0.05,
                ..library.entrance()
            },
        }
    };
    let exposure = args
        .iter()
        .find_map(|a| a.strip_prefix("exposure=")?.parse().ok());
    let plain = args.iter().any(|a| a == "plain");
    render(
        &library,
        light,
        pose,
        (55.0, 0.0),
        (1280, 800),
        exposure,
        plain,
        Path::new(out),
    );
    println!(
        "{:?}: {} bays, {} books",
        library.tier,
        library.layout.bays.len(),
        library.len()
    );
}

fn read_frames(args: &[String]) {
    let count: usize = args[0].parse().expect("COUNT");
    let out = Path::new(&args[1]);
    std::fs::create_dir_all(out).expect("the output folder");
    let light = if args.iter().any(|a| a == "dusk") {
        Light::Dusk
    } else {
        Light::Day
    };
    let reduce = args.iter().any(|a| a == "reduce");
    let library = Library3d::new(sample_library(count), ryn_library3d::Tier::for_count(count));
    let slot = args
        .get(2)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(library.len() / 2);
    let from = library.layout.view_of_book(slot);
    let read = library.read(slot, from, ryn_scene3d::TAKE_OUT_TIME, reduce);
    println!(
        "{:?}, book {slot}: {} in {:.2} s",
        library.tier,
        match &read.place {
            Some(p) => format!(
                "to the {:?} at {:.2} {:.2} {:.2}",
                p.surface, p.spot.x, p.spot.y, p.spot.z
            ),
            None => "in the hand".into(),
        },
        read.duration()
    );
    let scene = library.scene(light);
    let mut renderer =
        Renderer::with_default_device(&scene, Settings::default()).expect("renderer");
    let cache = std::env::var_os("RENDER_LIGHT_CACHE").map(PathBuf::from);
    renderer.set_light_bake(ryn_scene3d::light_bake(cache));
    renderer.wait_for_light();
    let exposure = ryn_scene3d::exposure(light, renderer.light_level());
    renderer.set_settings(Settings {
        exposure,
        ..ryn_scene3d::settings(light)
    });
    let _ = renderer.set_spine_texts(
        library.spine_texts(),
        ryn_render3d::SpineFonts::from_dir(&fonts_dir()),
        ryn_render3d::SpineAtlasConfig::default(),
    );
    let steps = (read.duration() / 0.1).ceil() as usize;
    for i in 0..=steps {
        let t = (i as f64 * 0.1).min(read.duration());
        let f = library.read_frame(&read, t);
        let camera = Camera {
            position: [
                f.pose.eye.x as f32,
                f.pose.eye.y as f32,
                f.pose.eye.z as f32,
            ],
            yaw: f.pose.yaw as f32,
            pitch: f.pose.pitch as f32,
            fov_y: 55f32.to_radians(),
            ..Camera::default()
        };
        let moved = [library.read_moved(&read, t)];
        let frame = Frame {
            camera,
            moved_books: &moved,
        };
        let image = renderer
            .render_image_settled(&frame, 1280, 800)
            .expect("render");
        let path = out.join(format!("read-{:04}.png", (t * 1000.0).round() as u32));
        image.save_png(&path).expect("png");
        println!(
            "{}: {:?}, open {:.2}, black {:.2}, wash {:.2}",
            path.display(),
            f.phase,
            f.open,
            f.black,
            f.wash
        );
    }
    let ret = library.return_from(&read, reduce);
    let steps = (ret.duration() / 0.1).ceil() as usize;
    for i in 0..=steps {
        let t = (i as f64 * 0.1).min(ret.duration());
        let f = library.return_frame(&ret, t);
        let camera = Camera {
            position: [
                f.pose.eye.x as f32,
                f.pose.eye.y as f32,
                f.pose.eye.z as f32,
            ],
            yaw: f.pose.yaw as f32,
            pitch: f.pose.pitch as f32,
            fov_y: 55f32.to_radians(),
            ..Camera::default()
        };
        let moved = [library.return_moved(&ret, t)];
        let frame = Frame {
            camera,
            moved_books: &moved,
        };
        let image = renderer
            .render_image_settled(&frame, 1280, 800)
            .expect("render");
        let path = out.join(format!("back-{:04}.png", (t * 1000.0).round() as u32));
        image.save_png(&path).expect("png");
        println!(
            "{}: {:?}, open {:.2}, black {:.2}, wash {:.2}",
            path.display(),
            ret.phase(t),
            f.open,
            f.black,
            f.wash
        );
    }
}

fn seats(args: &[String]) {
    let count: usize = args[0].parse().expect("COUNT");
    let out = Path::new(&args[1]);
    std::fs::create_dir_all(out).expect("the output folder");
    let light = if args.iter().any(|a| a == "dusk") {
        Light::Dusk
    } else {
        Light::Day
    };
    let every: usize = args
        .iter()
        .find_map(|a| a.strip_prefix("every=")?.parse().ok())
        .unwrap_or(1);
    let library = Library3d::new(sample_library(count), ryn_library3d::Tier::for_count(count));
    let slot: usize = args
        .iter()
        .find_map(|a| a.strip_prefix("slot=")?.parse().ok())
        .unwrap_or(library.len() / 2);
    let scene = library.scene(light);
    let mut renderer =
        Renderer::with_default_device(&scene, Settings::default()).expect("renderer");
    let cache = std::env::var_os("RENDER_LIGHT_CACHE").map(PathBuf::from);
    renderer.set_light_bake(ryn_scene3d::light_bake(cache));
    renderer.wait_for_light();
    let exposure = ryn_scene3d::exposure(light, renderer.light_level());
    renderer.set_settings(Settings {
        exposure,
        ..ryn_scene3d::settings(light)
    });
    let _ = renderer.set_spine_texts(
        library.spine_texts(),
        ryn_render3d::SpineFonts::from_dir(&fonts_dir()),
        ryn_render3d::SpineAtlasConfig::default(),
    );
    if args.iter().any(|a| a == "noao") {
        let s = renderer.settings();
        renderer.set_settings(Settings {
            ambient_occlusion: false,
            ..s
        });
    }
    if let Some(q) = args.iter().find_map(|a| a.strip_prefix("shadows=")) {
        let s = renderer.settings();
        renderer.set_settings(Settings {
            shadows: match q {
                "off" => ryn_render3d::ShadowQuality::Off,
                "hard" => ryn_render3d::ShadowQuality::Hard,
                _ => ryn_render3d::ShadowQuality::Soft,
            },
            ..s
        });
    }
    let only: Option<usize> = args
        .iter()
        .find_map(|a| a.strip_prefix("only=")?.parse().ok());
    let size: (u32, u32) = args
        .iter()
        .find_map(|a| {
            let (w, h) = a.strip_prefix("size=")?.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1280, 800));
    let share: f32 = args
        .iter()
        .find_map(|a| a.strip_prefix("share=")?.parse().ok())
        .unwrap_or(0.0);
    if let Some(file) = args.iter().find_map(|a| a.strip_prefix("pages=")) {
        let print = image::open(file).expect("the print").to_rgba8();
        renderer.set_open_pages(
            slot as u32,
            Some(ryn_render3d::OpenPages {
                image: ryn_render3d::Texture::rgba(
                    print.width(),
                    print.height(),
                    print.into_raw(),
                    ryn_render3d::ColorSpace::Srgb,
                ),
                left: args.iter().any(|a| a == "left"),
            }),
        );
    }
    let places = library.layout.reading_places.clone();
    for (i, place) in places.iter().enumerate().step_by(every.max(1)) {
        if only.is_some_and(|o| o != i) {
            continue;
        }
        let pose = if args.iter().any(|a| a == "stand") {
            let back = place.stand - place.facing * 1.6;
            let under = place.spot - place.facing * 0.2;
            Pose::looking_at(
                back,
                ryn_library3d::movement::Vec3::new(under.x, place.floor_y, under.z),
            )
        } else {
            place.seated()
        };
        let camera = Camera {
            position: [pose.eye.x as f32, pose.eye.y as f32, pose.eye.z as f32],
            yaw: pose.yaw as f32,
            pitch: pose.pitch as f32,
            fov_y: 55f32.to_radians(),
            ..Camera::default()
        };
        let mut book = library.open_at(slot, place);
        if let Some(c) = args.iter().find_map(|a| a.strip_prefix("color=")) {
            let v: Vec<f32> = c.split(',').filter_map(|x| x.parse().ok()).collect();
            book.instance.color = [v[0], v[1], v[2]];
        }
        if args.iter().any(|a| a == "closed") {
            book = book.opened(0.0, 1.0);
        }
        let moved = [book.at_share(share)];
        let frame = Frame {
            camera,
            moved_books: &moved,
        };
        let image = renderer
            .render_image_settled(&frame, size.0, size.1)
            .expect("render");
        let path = out.join(format!("seat-{i:03}.png"));
        image.save_png(&path).expect("png");
        println!(
            "{}: metering {:?}, exposure {exposure:.2}: {:?} at {:.2} {:.2} {:.2}",
            path.display(),
            renderer.view_metering(),
            place.surface,
            place.spot.x,
            place.spot.y,
            place.spot.z
        );
    }
}

fn views(file: &str, out: &Path, rest: &[String]) {
    let text = std::fs::read_to_string(file).expect("the views file");
    let json: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let size = json["size"]
        .as_array()
        .map(|s| (s[0].as_u64().unwrap() as u32, s[1].as_u64().unwrap() as u32))
        .unwrap_or((1600, 1000));
    let only = rest.iter().find_map(|a| a.strip_prefix("only="));
    let level = json["level"].as_f64().unwrap_or(0.0) as f32;
    let lights: Vec<Light> = if rest.iter().any(|a| a == "day") {
        vec![Light::Day]
    } else if rest.iter().any(|a| a == "dusk") {
        vec![Light::Dusk]
    } else {
        vec![Light::Day, Light::Dusk]
    };
    std::fs::create_dir_all(out).expect("the output folder");
    let mut cache: Option<(usize, Library3d)> = None;
    for v in json["views"].as_array().expect("views") {
        let name = v["name"].as_str().unwrap();
        if only.is_some_and(|o| !name.contains(o)) {
            continue;
        }
        let books = v["books"].as_u64().unwrap() as usize;
        if cache.as_ref().is_none_or(|(n, _)| *n != books) {
            let t = Instant::now();
            let library =
                Library3d::new(sample_library(books), ryn_library3d::Tier::for_count(books));
            println!(
                "layout of {books} books: {:.0} ms",
                t.elapsed().as_secs_f64() * 1e3
            );
            cache = Some((books, library));
        }
        let library = &cache.as_ref().unwrap().1;
        let mut pose = library
            .layout
            .view(v["view"].as_str().unwrap())
            .unwrap_or_else(|| panic!("no view {} in {:?}", v["view"], library.tier));
        if let Some(eye) = v["eye"].as_f64() {
            pose.eye.y += eye - ryn_library3d::movement::EYE;
        }
        if let Some(pitch) = v["pitch"].as_f64() {
            pose.pitch = pitch;
        }
        if let Some(back) = v["back"].as_f64() {
            let (s, c) = pose.yaw.sin_cos();
            pose.eye.x += s * back;
            pose.eye.z += c * back;
        }
        for &light in &lights {
            let suffix = match light {
                Light::Day => "day",
                Light::Dusk => "dusk",
            };
            let path: PathBuf = out.join(format!("{name}-{suffix}.png"));
            let fov = v["fov"].as_f64().unwrap_or(55.0) as f32;
            render(library, light, pose, (fov, level), size, None, false, &path);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render(
    library: &Library3d,
    light: Light,
    pose: Pose,
    (fov, max_shift): (f32, f32),
    (width, height): (u32, u32),
    exposure: Option<f32>,
    plain: bool,
    out: &Path,
) {
    let t = Instant::now();
    let scene = library.scene(light);
    let built = t.elapsed();
    if std::env::var_os("RENDER_STATS").is_some() {
        let bytes: usize = scene.textures.iter().map(|t| t.rgba.len()).sum();
        let tris: usize = scene.meshes.iter().map(|m| m.indices.len() / 3).sum();
        let verts: usize = scene.meshes.iter().map(|m| m.positions.len()).sum();
        println!(
            "textures {} ({:.0} MB, {:.0} MB with mipmaps), meshes {}, triangles {tris}, vertices {verts}, reflection probes {}",
            scene.textures.len(),
            bytes as f64 / 1e6,
            bytes as f64 * 4.0 / 3.0 / 1e6,
            scene.meshes.len(),
            scene.reflection_probes.len()
        );
        if std::env::var_os("RENDER_STATS_DETAIL").is_some() {
            let books: Vec<_> = (0..library.len()).map(|s| library.instance(s)).collect();
            let (_, names) = ryn_scene3d::build::scene_with_names(&library.layout, books, light);
            let mut per: std::collections::BTreeMap<String, usize> = Default::default();
            for m in &scene.meshes {
                *per.entry(names[m.material].clone()).or_default() += m.indices.len() / 3;
            }
            let mut v: Vec<_> = per.into_iter().collect();
            v.sort_by_key(|x| std::cmp::Reverse(x.1));
            for (n, t) in v.iter().take(15) {
                println!("  {n}: {t}");
            }
        }
    }
    let mut renderer =
        Renderer::with_default_device(&scene, Settings::default()).expect("renderer");
    let cache = std::env::var_os("RENDER_LIGHT_CACHE").map(PathBuf::from);
    renderer.set_light_bake(ryn_render3d::LightBake {
        enabled: !plain,
        probe_spacing: std::env::var("RENDER_PROBE_SPACING")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(ryn_scene3d::light_bake(None).probe_spacing),
        ..ryn_scene3d::light_bake(cache)
    });
    let status = renderer.wait_for_light();
    let level = renderer.light_level();
    let exposure = exposure.unwrap_or_else(|| ryn_scene3d::exposure(light, level));
    let mut settings = Settings {
        exposure,
        ..ryn_scene3d::settings(light)
    };
    match std::env::var("RENDER_TONE").as_deref() {
        Ok("agx") => settings.tone_map = ryn_render3d::ToneMap::Agx,
        Ok("aces") => settings.tone_map = ryn_render3d::ToneMap::AcesFilmic,
        _ => {}
    }
    if let Some(c) = std::env::var("RENDER_CONTRAST")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        settings.grade.contrast = c;
    }
    if let Some(m) = std::env::var("RENDER_METERING")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        settings.room_metering = m;
    }
    if std::env::var("RENDER_CULLING").is_ok_and(|v| v == "0") {
        settings.occlusion_culling = false;
    }
    if std::env::var("RENDER_AO").is_ok_and(|v| v == "0") {
        settings.ambient_occlusion = false;
    }
    if std::env::var("RENDER_LENS").is_ok_and(|v| v == "0") {
        settings.grade.bloom = 0.0;
        settings.grade.softness = 0.0;
        settings.grade.chromatic_aberration = 0.0;
        settings.grade.distortion = 0.0;
    }
    if std::env::var("RENDER_MSAA").is_ok_and(|v| v == "1") {
        settings.msaa_samples = 1;
    }
    if let Some(s) = std::env::var("RENDER_SCALE")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        settings.render_scale = s;
    }
    if let Some(k) = std::env::var("RENDER_EXPOSURE")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        settings.exposure *= k;
    }
    renderer.set_settings(settings);
    let camera = Camera {
        position: [pose.eye.x as f32, pose.eye.y as f32, pose.eye.z as f32],
        yaw: pose.yaw as f32,
        pitch: pose.pitch as f32,
        fov_y: fov.to_radians(),
        ..Camera::default()
    }
    .levelled(max_shift);
    let _ = renderer.set_spine_texts(
        library.spine_texts(),
        ryn_render3d::SpineFonts::from_dir(&fonts_dir()),
        ryn_render3d::SpineAtlasConfig::default(),
    );
    let frame = Frame {
        camera,
        moved_books: &[],
    };
    let image = renderer
        .render_image_settled(&frame, width, height)
        .expect("render");
    image.save_png(out).expect("png");
    let (view_log, view_factor) = renderer.view_metering();
    println!(
        "{}: scene {:.0} ms, light {status:?}, level {level:?}, exposure {exposure:.2}, view {:.3} × {view_factor:.2}, {:.1} s",
        out.display(),
        built.as_secs_f64() * 1e3,
        view_log.map_or(0.0, |l| l.exp() * exposure),
        t.elapsed().as_secs_f64()
    );
}

fn fonts_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts")
}

const PROFILE: [(Genre, f64, f64, f64, f64); 26] = [
    (Genre::LiteraryFiction, 1450.0, 330.0, 0.35, 0.04),
    (Genre::HistoricalFiction, 470.0, 410.0, 0.3, 0.25),
    (Genre::MysteryThriller, 1050.0, 370.0, 0.25, 0.55),
    (Genre::Romance, 520.0, 360.0, 0.22, 0.45),
    (Genre::MythLegend, 120.0, 360.0, 0.3, 0.1),
    (Genre::ScienceFiction, 900.0, 380.0, 0.3, 0.5),
    (Genre::Fantasy, 1050.0, 520.0, 0.35, 0.7),
    (Genre::Horror, 300.0, 360.0, 0.3, 0.15),
    (Genre::YoungAdult, 460.0, 380.0, 0.25, 0.6),
    (Genre::Childrens, 260.0, 140.0, 0.6, 0.35),
    (Genre::Poetry, 190.0, 110.0, 0.4, 0.0),
    (Genre::Drama, 100.0, 140.0, 0.35, 0.0),
    (Genre::Comics, 250.0, 180.0, 0.35, 0.5),
    (Genre::Manga, 400.0, 190.0, 0.12, 0.95),
    (Genre::BiographyMemoir, 400.0, 380.0, 0.3, 0.0),
    (Genre::History, 430.0, 470.0, 0.3, 0.05),
    (Genre::ScienceTechnology, 320.0, 340.0, 0.3, 0.0),
    (Genre::MindHealth, 280.0, 290.0, 0.25, 0.0),
    (Genre::PhilosophyReligion, 240.0, 300.0, 0.35, 0.0),
    (Genre::SocietyPolitics, 290.0, 330.0, 0.25, 0.0),
    (Genre::BusinessMoney, 150.0, 280.0, 0.25, 0.0),
    (Genre::ArtsCulture, 200.0, 300.0, 0.4, 0.0),
    (Genre::TravelPlaces, 120.0, 300.0, 0.3, 0.0),
    (Genre::HomeFoodHobbies, 150.0, 260.0, 0.3, 0.0),
    (Genre::ReferenceLearning, 100.0, 520.0, 0.4, 0.0),
    (Genre::Other, 60.0, 250.0, 0.4, 0.0),
];

const GIVEN: [&str; 32] = [
    "Anna", "Bo", "Clara", "David", "Elin", "Frank", "Greta", "Hugo", "Ingrid", "Jonas", "Karin",
    "Lars", "Maja", "Nils", "Olga", "Per", "Rosa", "Sven", "Tove", "Ulf", "Vera", "Wilma", "Åsa",
    "Émile", "Margaret", "Thomas", "Helen", "James", "Yuki", "Haruto", "Lucia", "Marco",
];

const SURNAMES: [&str; 48] = [
    "Andersson",
    "Berg",
    "Cederholm",
    "Dahl",
    "Ek",
    "Fors",
    "Gran",
    "Holm",
    "Ibsen",
    "Jansson",
    "Kvist",
    "Lind",
    "Lund",
    "Moberg",
    "Nyström",
    "Ohlsson",
    "Persson",
    "Ros",
    "Sandberg",
    "Strand",
    "Tell",
    "Vik",
    "Wallin",
    "Zorn",
    "Åberg",
    "Öberg",
    "Le Guin",
    "du Maurier",
    "Haugen",
    "Greer",
    "Ostrowska",
    "Kim",
    "Sato",
    "Ito",
    "Brown",
    "Smith",
    "Moe",
    "Hart",
    "Whitfield",
    "Calder",
    "Ferrante",
    "Okafor",
    "Novak",
    "Marsh",
    "Lowell",
    "Barnes",
    "Quinn",
    "Ashdown",
];

const NOUNS: [&str; 48] = [
    "Winter",
    "Orchard",
    "Glass",
    "Harbour",
    "Lantern",
    "River",
    "Night",
    "Letters",
    "Island",
    "Garden",
    "Silence",
    "Mirror",
    "Salt",
    "Birch",
    "Snow",
    "Bridge",
    "Map",
    "Light",
    "Stone",
    "Copper",
    "Paper",
    "Fire",
    "Tide",
    "Crown",
    "Forest",
    "Clock",
    "Shadow",
    "House",
    "Sea",
    "Summer",
    "Wolves",
    "Rain",
    "Hours",
    "Ashes",
    "North",
    "Kingdom",
    "Lighthouse",
    "Field",
    "Daughter",
    "Year",
    "Bees",
    "Ice",
    "Mountain",
    "Garden",
    "Voyage",
    "Archive",
    "Atlas",
    "Song",
];

const ADJECTIVES: [&str; 20] = [
    "Silent", "Last", "Hidden", "Long", "Quiet", "Small", "Lost", "Green", "Northern", "Burning",
    "Little", "Wild", "Distant", "Golden", "Broken", "Secret", "Pale", "Bright", "Deep", "Old",
];

fn title(rng: &mut Rng) -> String {
    let n = |rng: &mut Rng| NOUNS[rng.int(0, NOUNS.len() as i64 - 1) as usize];
    let a = |rng: &mut Rng| ADJECTIVES[rng.int(0, ADJECTIVES.len() as i64 - 1) as usize];
    match rng.int(0, 6) {
        0 => format!("The {} of {}", n(rng), n(rng)),
        1 => format!("{} {}", a(rng), n(rng)),
        2 => format!("The {} {}", a(rng), n(rng)),
        3 => n(rng).to_string(),
        4 => format!("A {} in {}", n(rng), n(rng)),
        5 => format!("{} and {}", n(rng), n(rng)),
        _ => format!("After the {}", n(rng)),
    }
}

fn author_book_count(rng: &mut Rng) -> usize {
    let r = rng.next_f64();
    if r < 0.46 {
        1
    } else if r < 0.66 {
        2
    } else if r < 0.77 {
        3
    } else if r < 0.88 {
        rng.int(4, 6) as usize
    } else if r < 0.96 {
        rng.int(7, 12) as usize
    } else {
        rng.int(13, 20) as usize
    }
}

fn sample_library(total: usize) -> Vec<Library3dBook> {
    let mut rng = Rng::new(20_261_019);
    let sum: f64 = PROFILE.iter().map(|p| p.1).sum();
    let mut counts: Vec<usize> = PROFILE
        .iter()
        .map(|p| (p.1 / sum * total as f64).round() as usize)
        .collect();
    let assigned: usize = counts.iter().sum();
    counts[0] = (counts[0] + total).saturating_sub(assigned);
    let mut books = Vec::with_capacity(total);
    let mut author_no = 0usize;
    for (k, &(genre, _, median, sigma, series_share)) in PROFILE.iter().enumerate() {
        let mut left = counts[k];
        while left > 0 {
            author_no += 1;
            let given = GIVEN[author_no % GIVEN.len()];
            let surname = SURNAMES[(author_no / GIVEN.len() + author_no * 7) % SURNAMES.len()];
            let author = format!("{given} {surname}");
            let n = author_book_count(&mut rng).min(left);
            left -= n;
            let mut year = rng.int(1900, 2020) as i32;
            let mut rest = n;
            while rest > 0 {
                let size = if rest >= 2 && rng.chance(series_share) {
                    rest.min(rng.int(2, 9) as usize)
                } else {
                    1
                };
                let series = (size > 1).then(|| title(&mut rng));
                for i in 0..size {
                    let id = books.len() as u64 + 1;
                    let pages = (rng.normal(median.ln(), sigma).exp().round() as u32).max(24);
                    books.push(Library3dBook {
                        language: None,
                        spine_ratio: None,
                        id: BookId(id),
                        title: title(&mut rng),
                        authors: vec![author.clone()],
                        surname: ryn_library3d::surname(&author),
                        series: series.as_ref().map(|name| SeriesRef {
                            name: name.clone(),
                            index: (i + 1) as f64,
                        }),
                        year: (!rng.chance(0.05)).then_some(year),
                        pages: (!rng.chance(0.1)).then_some(pages),
                        genre,
                        genre_chosen: false,
                        has_cover: true,
                        cover_color: None,
                        readable: true,
                        status: None,
                        percent_read: None,
                    });
                    year += rng.int(0, 3) as i32;
                }
                rest -= size;
            }
        }
    }
    let mut rng = Rng::new(7_001);
    for book in &mut books {
        let r = rng.next_f64();
        (book.status, book.percent_read) = if r < 0.004 {
            (
                Some(ReadingStatus::CurrentlyReading),
                Some(rng.range(1.0, 95.0) as f32),
            )
        } else if r < 0.024 {
            (Some(ReadingStatus::NextUp), None)
        } else if r < 0.2 {
            (Some(ReadingStatus::ToRead), None)
        } else if r < 0.22 {
            (
                Some(ReadingStatus::DidNotFinish),
                Some(rng.range(5.0, 60.0) as f32),
            )
        } else if r < 0.8 {
            (Some(ReadingStatus::Read), Some(100.0))
        } else {
            (None, None)
        };
    }
    books
}

#[cfg(not(target_os = "macos"))]
fn gpu_time_ms(command_buffer: &ryn_render3d::CommandBufferRef) -> f64 {
    command_buffer.gpu_ms()
}

#[cfg(target_os = "macos")]
fn gpu_time_ms(command_buffer: &metal::CommandBufferRef) -> f64 {
    use objc::{msg_send, sel, sel_impl};
    let start: f64 = unsafe { msg_send![command_buffer, GPUStartTime] };
    let end: f64 = unsafe { msg_send![command_buffer, GPUEndTime] };
    (end - start) * 1000.0
}

#[cfg(target_os = "macos")]
fn frame_gpu_ms(renderer: &Renderer, last: &metal::CommandBufferRef) -> f64 {
    renderer
        .frame_span()
        .map_or_else(|| gpu_time_ms(last), |s| s.gpu_ms(last))
}

#[cfg(not(target_os = "macos"))]
fn frame_gpu_ms(_: &Renderer, last: &ryn_render3d::CommandBufferRef) -> f64 {
    gpu_time_ms(last)
}

fn fade(args: &[String]) {
    let count: usize = args[0].parse().expect("COUNT");
    let out = Path::new(&args[2]);
    std::fs::create_dir_all(out).expect("OUT");
    let light = if args.iter().any(|a| a == "dusk") {
        Light::Dusk
    } else {
        Light::Day
    };
    let library = Library3d::new(sample_library(count), ryn_library3d::Tier::for_count(count));
    let pose = library.layout.view(&args[1]).expect("a view of the layout");
    let scene = library.scene(light);
    let mut renderer = Renderer::with_default_device(
        &scene,
        Settings {
            exposure: ryn_scene3d::exposure(light, None),
            ..ryn_scene3d::settings(light)
        },
    )
    .expect("renderer");
    renderer.set_light_bake(ryn_scene3d::light_bake(None));
    let camera = Camera {
        position: [pose.eye.x as f32, pose.eye.y as f32, pose.eye.z as f32],
        yaw: pose.yaw as f32,
        pitch: pose.pitch as f32,
        ..Camera::default()
    };
    let queue = renderer.device().new_command_queue();
    let mut ring = ryn_render3d::PixelBufferRing::new(800, 500).expect("ring");
    let mut ramp: Option<(f32, f32, Instant)> = None;
    let start = Instant::now();
    let mut next_shot = 0u128;
    loop {
        if ramp.is_none()
            && !matches!(
                renderer.light_status(),
                ryn_render3d::LightStatus::Baking { .. }
            )
        {
            let to = ryn_scene3d::exposure(light, renderer.light_level());
            ramp = Some((renderer.settings().exposure, to, Instant::now()));
        }
        let mut done = false;
        if let Some((from, to, t0)) = ramp {
            let t = (t0.elapsed().as_secs_f32() / 0.5).min(1.0);
            let k = t * t * (3.0 - 2.0 * t);
            renderer.set_settings(Settings {
                exposure: from + (to - from) * k,
                ..renderer.settings()
            });
            done = t0.elapsed().as_secs_f32() > 1.2;
        }
        let cb = queue.new_command_buffer();
        let target = ring.next_buffer().clone();
        renderer
            .encode_frame(
                cb,
                &target,
                &Frame {
                    camera,
                    moved_books: &[],
                },
            )
            .expect("frame");
        cb.commit();
        cb.wait_until_completed();
        let ms = start.elapsed().as_millis();
        if ms >= next_shot {
            next_shot = ms + 50;
            let image = ryn_render3d::read_pixel_buffer(&target).expect("pixels");
            image
                .save_png(&out.join(format!("fade-{ms:05}.png")))
                .expect("png");
        }
        if done {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(8));
    }
}

fn bench(args: &[String]) {
    let count: usize = args[0].parse().expect("COUNT");
    let (width, height): (u32, u32) = (args[1].parse().unwrap(), args[2].parse().unwrap());
    let light = if args.iter().any(|a| a == "dusk") {
        Light::Dusk
    } else {
        Light::Day
    };
    let open = Instant::now();
    let library = Library3d::new(sample_library(count), ryn_library3d::Tier::for_count(count));
    let layout_ms = open.elapsed().as_secs_f64() * 1e3;
    let scene = library.scene(light);
    let scene_ms = open.elapsed().as_secs_f64() * 1e3 - layout_ms;
    let mut renderer =
        Renderer::with_default_device(&scene, ryn_scene3d::settings(light)).expect("renderer");
    drop(scene);
    let cache = std::env::var_os("RENDER_LIGHT_CACHE").map(PathBuf::from);
    renderer.set_light_bake(ryn_scene3d::light_bake(cache));
    let _ = renderer.set_spine_texts(
        library.spine_texts(),
        ryn_render3d::SpineFonts::from_dir(&fonts_dir()),
        ryn_render3d::SpineAtlasConfig::default(),
    );
    let pose = args
        .iter()
        .find_map(|a| a.strip_prefix("view="))
        .and_then(|n| library.layout.view(n))
        .unwrap_or(library.entrance());
    let camera = |i: usize| {
        let t = (i % 240) as f32 / 60.0;
        let (s, c) = (pose.yaw as f32).sin_cos();
        let d = 0.5 * t;
        Camera {
            position: [
                pose.eye.x as f32 - s * d,
                pose.eye.y as f32,
                pose.eye.z as f32 - c * d,
            ],
            yaw: pose.yaw as f32 + 0.3 * (t * 0.8).sin(),
            pitch: pose.pitch as f32,
            ..Camera::default()
        }
    };
    let queue = renderer.device().new_command_queue();
    let mut ring = ryn_render3d::PixelBufferRing::new(width, height).expect("ring");
    let frame = |renderer: &mut Renderer, ring: &mut ryn_render3d::PixelBufferRing, i: usize| {
        let cb = queue.new_command_buffer();
        renderer
            .encode_frame(
                cb,
                ring.next_buffer(),
                &Frame {
                    camera: camera(i),
                    moved_books: &[],
                },
            )
            .expect("frame");
        cb.commit();
        cb.wait_until_completed();
        frame_gpu_ms(renderer, cb)
    };
    let mut first = 0;
    while matches!(
        renderer.light_status(),
        ryn_render3d::LightStatus::Baking { .. }
    ) || first < 2
    {
        frame(&mut renderer, &mut ring, 0);
        first += 1;
    }
    let open_ms = open.elapsed().as_secs_f64() * 1e3;
    let level = renderer.light_level();
    renderer.set_settings(Settings {
        exposure: ryn_scene3d::exposure(light, level),
        ambient_occlusion: !args.iter().any(|a| a == "noao"),
        ..ryn_scene3d::settings(light)
    });
    for i in 0..60 {
        frame(&mut renderer, &mut ring, i.min(1));
    }
    let mut gpu: Vec<f64> = (0..240)
        .map(|i| frame(&mut renderer, &mut ring, i))
        .collect();
    gpu.sort_by(f64::total_cmp);
    let p10 = gpu[gpu.len() / 10];
    let mb = renderer.device().current_allocated_size() as f64 / 1e6;
    println!(
        "{count} books {light:?} {width} × {height}: layout {layout_ms:.0} ms, scene {scene_ms:.0} ms, \
         opened (light {:?}) after {open_ms:.0} ms; GPU min {:.2}, p10 {p10:.2}, p50 {:.2}, p95 {:.2} ms; \
         GPU memory {mb:.0} MB",
        renderer.light_status(),
        gpu[0],
        gpu[gpu.len() / 2],
        gpu[gpu.len() * 95 / 100],
    );
}

fn walk(args: &[String]) {
    use ryn_library3d::movement::glide::Curve;
    use ryn_library3d::movement::{angle_delta, player::MAX_PITCH};
    let count: usize = args[0].parse().expect("COUNT");
    let out = Path::new(&args[1]);
    std::fs::create_dir_all(out).expect("the output folder");
    let light = if args.iter().any(|a| a == "dusk") {
        Light::Dusk
    } else {
        Light::Day
    };
    let (width, height): (u32, u32) = args
        .iter()
        .find_map(|a| {
            let (w, h) = a.strip_prefix("size=")?.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1600, 1000));
    let frames: usize = args
        .iter()
        .find_map(|a| a.strip_prefix("frames=")?.parse().ok())
        .unwrap_or(150usize)
        .max(2);
    let from: usize = args
        .iter()
        .find_map(|a| a.strip_prefix("from=")?.parse().ok())
        .unwrap_or(0usize)
        .min(frames);
    let to: usize = args
        .iter()
        .find_map(|a| a.strip_prefix("to=")?.parse().ok())
        .unwrap_or(frames)
        .clamp(from, frames);
    let library = Library3d::new(sample_library(count), ryn_library3d::Tier::for_count(count));
    let slot = args
        .iter()
        .find_map(|a| a.strip_prefix("slot=")?.parse().ok())
        .unwrap_or_else(|| walk_target(&library.layout));

    let start = Pose {
        pitch: 0.0,
        ..library.entrance()
    };
    let end = library.layout.view_of_book(slot);
    let route = library.layout.route_to_book(start.eye, slot);
    let curve = Curve::new(start.eye, &route.waypoints);
    let length = curve.length();
    let until: Option<f64> = args
        .iter()
        .find_map(|a| a.strip_prefix("until=")?.parse().ok());
    let distance: Box<dyn Fn(f64) -> f64> = match until {
        Some(m) => {
            let m = f64::min(m, length);
            Box::new(move |u: f64| {
                m * (0.5 - 0.5 * (std::f64::consts::PI * u.clamp(0.0, 1.0)).cos())
            })
        }
        None => Box::new(eased_distance(length)),
    };
    let pose_at = |u: f64| {
        let s = distance(u);
        let eye = curve.point_at(s);
        let ahead = curve.point_at((s + 4.0).min(length));
        let path_yaw = if ahead.distance(eye) > 0.05 {
            Pose::looking_at(eye, ahead).yaw
        } else {
            end.yaw
        };
        let smooth = |a: f64, b: f64, x: f64| {
            let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let mut yaw = start.yaw + angle_delta(start.yaw, path_yaw) * smooth(2.0, 8.0, s);
        let k = smooth(length - 4.0, length - 0.1, s);
        yaw += angle_delta(yaw, end.yaw) * k;
        Pose {
            eye,
            yaw,
            pitch: (start.pitch + (end.pitch - start.pitch) * k).clamp(-MAX_PITCH, MAX_PITCH),
        }
    };
    let place = library.layout.bays[library.layout.books[slot].bay]
        .place
        .map(|p| &library.layout.places[p]);
    println!(
        "{:?}, {} books, {} bays: book {slot} in {:?}, path {length:.1} m in {frames} frames",
        library.tier,
        library.len(),
        library.layout.bays.len(),
        place.map(|p| p.sign.join(" / ")),
    );

    let t = Instant::now();
    ryn_scene3d::assets::record();
    let scene = library.scene(light);
    check_assets();
    let mut renderer =
        Renderer::with_default_device(&scene, Settings::default()).expect("renderer");
    drop(scene);
    let cache = std::env::var_os("RENDER_LIGHT_CACHE").map(PathBuf::from);
    renderer.set_light_bake(ryn_scene3d::light_bake(cache));
    let status = renderer.wait_for_light();
    let exposure = ryn_scene3d::exposure(light, renderer.light_level());
    renderer.set_settings(Settings {
        exposure,
        ..ryn_scene3d::settings(light)
    });
    let _ = renderer.set_spine_texts(
        library.spine_texts(),
        ryn_render3d::SpineFonts::from_dir(&fonts_dir()),
        ryn_render3d::SpineAtlasConfig::default(),
    );
    println!(
        "opened: scene, renderer, and light ({status:?}, exposure {exposure:.2}) in {:.1} s",
        t.elapsed().as_secs_f64()
    );
    let mut total = 0.0;
    for i in from..to {
        let pose = pose_at(i as f64 / (frames - 1) as f64);
        let camera = Camera {
            position: [pose.eye.x as f32, pose.eye.y as f32, pose.eye.z as f32],
            yaw: pose.yaw as f32,
            pitch: pose.pitch as f32,
            fov_y: 55f32.to_radians(),
            ..Camera::default()
        }
        .levelled(0.4);
        let frame = Frame {
            camera,
            moved_books: &[],
        };
        let t = Instant::now();
        // The GPU of a virtual machine can fail a frame now and then.
        let mut tries = 0;
        let image = loop {
            match renderer.render_image_settled(&frame, width, height) {
                Ok(image) => break image,
                Err(e) if tries < 3 => {
                    tries += 1;
                    eprintln!("frame {i}: {e:?}, again ({tries})");
                }
                Err(e) => panic!("render: {e:?}"),
            }
        };
        let path = out.join(format!("{i:04}.png"));
        image.save_png(&path).expect("png");
        let s = t.elapsed().as_secs_f64();
        total += s;
        println!(
            "{}: eye {:.2} {:.2} {:.2}, yaw {:.3}, pitch {:.3}, {:.2} s",
            path.display(),
            pose.eye.x,
            pose.eye.y,
            pose.eye.z,
            pose.yaw,
            pose.pitch,
            s
        );
    }
    println!(
        "{} frames at {width} × {height}: {:.2} s a frame (render and PNG)",
        to - from,
        total / (to - from).max(1) as f64
    );
}

fn eased_distance(length: f64) -> impl Fn(f64) -> f64 {
    const STEPS: usize = 4096;
    let ramp = |x: f64| 0.5 - 0.5 * (std::f64::consts::PI * x.clamp(0.0, 1.0)).cos();
    let speed = |u: f64| ramp(u / 0.15) * ramp((1.0 - u) / 0.25);
    let mut sum = vec![0.0];
    for i in 0..STEPS {
        let u = (i as f64 + 0.5) / STEPS as f64;
        sum.push(sum[i] + speed(u));
    }
    let all = sum[STEPS];
    move |u: f64| {
        let x = u.clamp(0.0, 1.0) * STEPS as f64;
        let i = (x.floor() as usize).min(STEPS - 1);
        let v = sum[i] + (sum[i + 1] - sum[i]) * (x - i as f64);
        length * v / all
    }
}

fn walk_target(layout: &ryn_library3d::layout::Library3d) -> usize {
    let rooms: Vec<_> = layout
        .places
        .iter()
        .filter(|p| p.floor == 0 && p.side == 1)
        .filter(|p| p.bays.clone().any(|b| !layout.bays[b].books.is_empty()))
        .collect();
    let room = rooms[2.min(rooms.len() - 1)];
    let middle_z = |b: usize| {
        let books = &layout.bays[b].books;
        layout.book_centre((books.start + books.end) / 2).z
    };
    let bay = room
        .bays
        .clone()
        .filter(|&b| !layout.bays[b].books.is_empty())
        .min_by(|&a, &b| {
            let key = |b: usize| {
                let facing = -layout.bays[b].normal.x * f64::from(room.side);
                (-(facing.round()), (middle_z(b) - room.centre.z).abs())
            };
            key(a).partial_cmp(&key(b)).expect("no NaN")
        })
        .expect("a bay with books");
    let books = layout.bays[bay].books.clone();
    let shelf = books
        .clone()
        .min_by(|&a, &b| {
            let off = |p: usize| (layout.book_centre(p).y - 1.45).abs();
            off(a).total_cmp(&off(b))
        })
        .map(|p| layout.books[p].shelf)
        .expect("a book");
    let on_shelf: Vec<usize> = books.filter(|&p| layout.books[p].shelf == shelf).collect();
    on_shelf[on_shelf.len() / 2]
}

fn check_assets() {
    let root = ryn_scene3d::assets::root()
        .expect("no folder of the assets (tools/fetch-library3d-assets): plain materials");
    let textures = ryn_scene3d::assets::recorded();
    let models = ryn_scene3d::assets::recorded_models();
    let missing: Vec<String> = textures
        .iter()
        .map(|(path, _, _)| path.clone())
        .chain(
            models
                .iter()
                .map(|name| root.join(format!("models/{name}/{name}_1k.gltf"))),
        )
        .filter(|path| !path.is_file())
        .map(|path| path.display().to_string())
        .collect();
    assert!(
        missing.is_empty() && !textures.is_empty() && !models.is_empty(),
        "assets missing in {}: {missing:?} ({} textures, {} models asked for)",
        root.display(),
        textures.len(),
        models.len()
    );
    println!(
        "assets: {} textures and {} models asked for, every file in {}",
        textures.len(),
        models.len(),
        root.display()
    );
    println!("models: {}", models.join(", "));
}

type TierAssets = (
    ryn_library3d::Tier,
    Vec<(PathBuf, ryn_scene3d::assets::Kind, u32)>,
    Vec<String>,
);

fn record_tiers() -> Vec<TierAssets> {
    use ryn_library3d::Tier;
    ryn_scene3d::assets::record();
    Tier::ALL
        .into_iter()
        .map(|tier| {
            let counts: [usize; 3] = match tier {
                Tier::Nook => [22, 120, 200],
                Tier::Home => [201, 600, 1200],
                Tier::Gallery => [1201, 3000, 5000],
                Tier::Hall => [5001, 10000, 60000],
            };
            ryn_scene3d::assets::clear_recorded();
            let full = counts.map(|count| Library3d::new(sample_library(count), tier));
            for library in full.into_iter().chain(material_libraries::libraries(tier)) {
                for light in [Light::Day, Light::Dusk] {
                    let _ = library.scene(light);
                }
            }
            (
                tier,
                ryn_scene3d::assets::recorded(),
                ryn_scene3d::assets::recorded_models(),
            )
        })
        .collect()
}

fn pack(out: &Path) {
    pack_tiers(out, &record_tiers());
}

fn pack_tiers(out: &Path, tiers: &[TierAssets]) {
    use rayon::prelude::*;
    let source = ryn_scene3d::assets::root().expect("the assets (tools/fetch-library3d-assets)");
    let source = source.as_path();
    let mut list: Vec<_> = tiers
        .iter()
        .flat_map(|(_, t, _)| t.iter().cloned())
        .collect();
    list.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
    list.dedup();
    let work = std::env::temp_dir().join(format!("ryn-pack-{}", std::process::id()));
    std::fs::create_dir_all(&work).expect("work folder");
    let t = Instant::now();
    let sizes: Vec<u64> = list
        .par_iter()
        .map(|(path, kind, max)| {
            let name = ryn_scene3d::assets::packed_path(source, path, kind, *max);
            let file = out.join("packed").join(name.file_name().unwrap());
            if let Ok(m) = std::fs::metadata(&file) {
                return m.len();
            }
            match ryn_scene3d::assets::pack(source, out, path, kind, *max, &work) {
                Ok(n) => n,
                Err(e) => panic!("{}: {e}", path.display()),
            }
        })
        .collect();
    let _ = std::fs::remove_dir_all(&work);
    let used: std::collections::HashSet<_> = list
        .iter()
        .map(|(path, kind, max)| {
            ryn_scene3d::assets::packed_path(source, path, kind, *max)
                .file_name()
                .unwrap()
                .to_owned()
        })
        .collect();
    for entry in std::fs::read_dir(out.join("packed"))
        .into_iter()
        .flatten()
        .flatten()
    {
        if !used.contains(&entry.file_name()) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    println!(
        "{} textures, {:.0} MB, {:.1} s",
        sizes.len(),
        sizes.iter().sum::<u64>() as f64 / 1e6,
        t.elapsed().as_secs_f64()
    );
}

fn publish(out: &Path) {
    use ryn_library3d::materials::{MaterialSet, tier_bit};
    use ryn_library3d::tier::Tier;
    use std::collections::BTreeMap;

    let packed_root = Path::new("target/library3d-packed");
    let tiers = record_tiers();
    pack_tiers(packed_root, &tiers);
    let source = ryn_scene3d::assets::root().expect("the assets (tools/fetch-library3d-assets)");
    let mut sets: [BTreeMap<String, u8>; 2] = [BTreeMap::new(), BTreeMap::new()];
    for (tier, textures, models) in &tiers {
        let tier = *tier;
        for (set, packed) in sets.iter_mut().zip([true, false]) {
            let files = ryn_scene3d::assets::needed_files(&source, textures, models, packed)
                .unwrap_or_else(|e| panic!("{e}"));
            for file in files {
                *set.entry(file).or_default() |= tier_bit(tier);
            }
        }
    }
    let mut table = String::from(
        "//! The files of the materials of the 3D library on readwyn.com.\n\
         //! `cargo run --release -p ryn-scene3d --example render -- publish OUT` writes this\n\
         //! file: do not edit it.\n\n\
         use crate::materials::MaterialFile;\n\n\
         macro_rules! file {\n    \
         ($path:literal, $size:literal, $sha:literal, $tiers:literal) => {\n        \
         MaterialFile {\n            \
         path: $path,\n            \
         size: $size,\n            \
         sha256: $sha,\n            \
         tiers: $tiers,\n        \
         }\n    \
         };\n\
         }\n",
    );
    for ((set, files), name) in [MaterialSet::Mac, MaterialSet::Linux]
        .into_iter()
        .zip(&sets)
        .zip(["MAC", "LINUX"])
    {
        let dest = out.join("sets").join(set.id());
        let hosted = out.join("library3d");
        std::fs::create_dir_all(&hosted).expect("folder");
        let mut bytes = 0u64;
        table.push_str(&format!(
            "\npub(crate) const {name}: &[MaterialFile] = &[\n"
        ));
        for (path, tiers) in files {
            let from = if path.starts_with("packed/") {
                packed_root.join(path)
            } else {
                source.join(path)
            };
            let data = std::fs::read(&from).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
            let to = dest.join(path);
            std::fs::create_dir_all(to.parent().expect("a file has a folder")).expect("folder");
            let sha = ryn_hash::sha256_hex(&data);
            let key = hosted.join(&sha);
            if !key.exists() {
                std::fs::write(&key, &data).unwrap_or_else(|e| panic!("{}: {e}", key.display()));
            }
            let _ = std::fs::remove_file(&to);
            std::fs::hard_link(&key, &to).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
            bytes += data.len() as u64;
            table.push_str(&format!(
                "    file!({path:?}, {}, \"{sha}\", {tiers}),\n",
                data.len()
            ));
        }
        table.push_str("];\n");
        println!(
            "{}: {} files, {:.0} MB",
            set.id(),
            files.len(),
            bytes as f64 / 1e6
        );
        for tier in Tier::ALL {
            let (n, b) = files
                .iter()
                .filter(|(_, t)| **t & tier_bit(tier) != 0)
                .fold((0, 0u64), |(n, b), (p, _)| {
                    (
                        n + 1,
                        b + std::fs::metadata(dest.join(p))
                            .map(|m| m.len())
                            .unwrap_or(0),
                    )
                });
            println!("  {tier:?}: {n} files, {:.0} MB", b as f64 / 1e6);
        }
    }
    let path = Path::new("crates/ryn-library3d/src/materials_table.rs");
    std::fs::write(path, table).expect("the table");
    let status = std::process::Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(path)
        .status()
        .expect("rustfmt");
    assert!(status.success(), "rustfmt");
    println!("wrote {}", path.display());
    write_model_stubs(&source, &tiers);
}

fn write_model_stubs(source: &Path, tiers: &[TierAssets]) {
    let models: std::collections::BTreeSet<&String> =
        tiers.iter().flat_map(|(_, _, models)| models).collect();
    let stubs: serde_json::Map<String, serde_json::Value> = models
        .into_iter()
        .map(|name| {
            let folder = source.join("models").join(name);
            let model = ryn_scene3d::gltf::load(&folder.join(format!("{name}_1k.gltf")))
                .unwrap_or_else(|e| panic!("model {name}: {e}"));
            (name.clone(), model_stub(&folder, &model))
        })
        .collect();
    let path = Path::new("crates/ryn-scene3d/tests/fixtures/model_stubs.json");
    let mut text = serde_json::to_string_pretty(&stubs).expect("json");
    text.push('\n');
    std::fs::write(path, text).expect("the stubs of the models");
    println!("wrote {}", path.display());
}

/// Its one mesh for each material is a triangle over the diagonal of a unit cube, in `stub.bin`.
fn model_stub(folder: &Path, model: &ryn_scene3d::gltf::Model) -> serde_json::Value {
    use serde_json::json;

    let mut images = Vec::new();
    let mut texture = |path: &Option<PathBuf>| {
        let path = path.as_ref()?;
        let uri = path.strip_prefix(folder).expect("a texture of the model");
        images.push(json!({ "uri": uri }));
        Some(json!({ "index": images.len() - 1 }))
    };
    let materials: Vec<_> = model
        .materials
        .iter()
        .map(|m| {
            json!({
                "alphaMode": match (m.blend, m.alpha_cutoff) {
                    (true, _) => "BLEND",
                    (false, Some(_)) => "MASK",
                    (false, None) => "OPAQUE",
                },
                "pbrMetallicRoughness": {
                    "baseColorTexture": texture(&m.base_texture),
                    "metallicRoughnessTexture": texture(&m.metallic_roughness_texture),
                },
                "normalTexture": texture(&m.normal_texture),
                "occlusionTexture": texture(&m.occlusion_texture),
            })
        })
        .collect();
    let nodes: Vec<_> = model
        .parts
        .iter()
        .map(|part| {
            let bound = |start: f32, pick: fn(f32, f32) -> f32| -> [f32; 3] {
                std::array::from_fn(|i| part.positions.iter().map(|p| p[i]).fold(start, pick))
            };
            let (lo, hi) = (bound(f32::MAX, f32::min), bound(f32::MIN, f32::max));
            json!({
                "name": part.name,
                "mesh": part.material,
                "translation": lo,
                "scale": [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]],
            })
        })
        .collect();
    let meshes: Vec<_> = (0..materials.len())
        .map(|material| {
            json!({ "primitives": [{ "attributes": { "POSITION": 0 }, "material": material }] })
        })
        .collect();
    json!({
        "buffers": [{ "uri": "stub.bin" }],
        "bufferViews": [{ "buffer": 0 }],
        "accessors": [{ "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3" }],
        "textures": (0..images.len()).map(|i| json!({ "source": i })).collect::<Vec<_>>(),
        "images": images,
        "materials": materials,
        "meshes": meshes,
        "nodes": nodes,
    })
}
