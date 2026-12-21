//! The occlusion culling (docs/engine/render3d.md, "Occlusion culling"): the books and the models
//! behind a wall are not drawn, those that a doorway shows are, and the picture does not
//! change. Offscreen renders open no window, so these tests run on the host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use ryn_render3d::{
    BookInstance, Camera, Frame, Image, LightBake, Material, Mesh, MeshLighting, Occlusion,
    Renderer, Scene, Settings,
};

const W: u32 = 480;
const H: u32 = 300;

fn scene(doorway: bool) -> Scene {
    let mut meshes = vec![Mesh::cuboid([0.0, -0.05, -6.0], [20.0, 0.1, 20.0], 0)];
    if doorway {
        meshes.push(Mesh::cuboid([-3.25, 1.5, -4.0], [5.5, 3.0, 0.2], 0));
        meshes.push(Mesh::cuboid([3.25, 1.5, -4.0], [5.5, 3.0, 0.2], 0));
        meshes.push(Mesh::cuboid([0.0, 2.6, -4.0], [1.0, 0.8, 0.2], 0));
    } else {
        meshes.push(Mesh::cuboid([0.0, 1.5, -4.0], [12.0, 3.0, 0.2], 0));
    }
    let mut model = Mesh {
        material: 1,
        lighting: MeshLighting::Probes,
        ..Mesh::default()
    };
    for i in 0..40u32 {
        for j in 0..50u32 {
            let (x, y) = (-1.0 + 0.02 * j as f32, 0.5 + 0.02 * i as f32);
            let base = model.positions.len() as u32;
            for (dx, dy) in [(0.0, 0.0), (0.02, 0.0), (0.02, 0.02), (0.0, 0.02)] {
                model.positions.push([x + dx, y + dy, -7.0]);
                model.normals.push([0.0, 0.0, 1.0]);
            }
            model
                .indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    meshes.push(model);
    let books = (0..1000)
        .map(|i| BookInstance {
            position: [-2.5 + 0.005 * i as f32, 1.2, -8.5],
            size: [0.004, 0.22, 0.15],
            color: [0.6, 0.2, 0.1],
            ..BookInstance::default()
        })
        .collect();
    Scene {
        meshes,
        materials: vec![
            Material {
                base_color: [0.7; 3],
                roughness: 1.0,
                ..Material::default()
            },
            Material {
                base_color: [0.2, 0.5, 0.2],
                ..Material::default()
            },
        ],
        books,
        environment: ryn_render3d::Environment {
            ambient: [0.6; 3],
            ..Default::default()
        },
        background: [0.3, 0.4, 0.5],
        ..Scene::default()
    }
}

fn camera() -> Camera {
    Camera {
        position: [0.0, 1.5, 0.0],
        ..Camera::default()
    }
}

fn render(scene: &Scene, culling: bool, name: &str) -> (Image, Option<Occlusion>) {
    let settings = Settings {
        occlusion_culling: culling,
        ..Settings::default()
    };
    let mut renderer = Renderer::with_default_device(scene, settings).expect("renderer");
    renderer.set_light_bake(LightBake {
        enabled: false,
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
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("culling-{name}.png")))
            .unwrap();
    }
    (image, renderer.last_occlusion())
}

fn same(a: &Image, b: &Image) -> usize {
    (0..a.height)
        .flat_map(|y| (0..a.width).map(move |x| (x, y)))
        .filter(|&(x, y)| a.pixel(x, y) != b.pixel(x, y))
        .count()
}

#[test]
fn books_and_models_behind_a_wall_are_not_drawn() {
    let (culled, occlusion) = render(&scene(false), true, "wall");
    let o = occlusion.expect("the occlusion of the frame");
    assert!(o.tested_books >= 1000, "{o:?}");
    assert_eq!(o.drawn_books, 0, "{o:?}");
    assert_eq!(o.tested_meshes, 1, "{o:?}");
    assert_eq!(o.drawn_meshes, 0, "{o:?}");
    let (all, none) = render(&scene(false), false, "wall-all");
    assert!(none.is_none());
    assert_eq!(same(&culled, &all), 0);
}

#[test]
fn a_doorway_shows_the_books_behind_it_and_the_picture_does_not_change() {
    let (culled, occlusion) = render(&scene(true), true, "doorway");
    let o = occlusion.expect("the occlusion of the frame");
    assert!(o.drawn_books > 0 && o.drawn_books < o.tested_books, "{o:?}");
    assert_eq!(o.drawn_meshes, 1, "{o:?}");
    let (all, _) = render(&scene(true), false, "doorway-all");
    assert_eq!(same(&culled, &all), 0);
}
