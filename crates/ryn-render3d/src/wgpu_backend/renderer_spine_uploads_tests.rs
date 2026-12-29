use std::sync::{
    Arc, Mutex,
    mpsc::{Receiver, Sender, channel},
};

use super::{out_of_memory_tests::draw, *};
use crate::{
    LightBake, Scene, SpineAtlasConfig, SpineFonts, SpineImage, SpineImageKind, SpineImages,
    SpineText,
};

const BOOKS: u32 = 6;

fn renderer_with_books(device: &Device, source: Arc<dyn SpineImages>) -> Renderer {
    let [x, y, z] = Camera::default().position;
    let books = (0..BOOKS)
        .map(|i| BookInstance {
            position: [x + (i as f32 - 2.5) * 0.031, y, z - 0.5],
            size: [0.03, 0.2, 0.15],
            ..BookInstance::default()
        })
        .collect();
    let scene = Scene {
        books,
        ..Scene::default()
    };
    let mut renderer = Renderer::new(device, &scene, Settings::default()).unwrap();
    renderer.set_light_bake(LightBake {
        enabled: false,
        ..LightBake::default()
    });
    renderer.set_spine_images(Some(source));
    let text = SpineText {
        title: "Dune".into(),
        ..SpineText::default()
    };
    let config = SpineAtlasConfig {
        slot_width: 32,
        slot_height: 256,
        slots: 8,
        uploads_per_frame: 4,
        ..SpineAtlasConfig::default()
    };
    let texts = vec![text; BOOKS as usize];
    renderer
        .set_spine_texts(texts, SpineFonts::default(), config)
        .unwrap();
    renderer
}

/// It tells of each call, and gives no image until the test lets it go on.
struct Held {
    asked: Mutex<Sender<()>>,
    go_on: Mutex<Receiver<()>>,
}

impl SpineImages for Held {
    fn images(&self, books: &[u32]) -> Vec<Option<SpineImage>> {
        let _ = self.asked.lock().unwrap().send(());
        let _ = self.go_on.lock().unwrap().recv();
        vec![None; books.len()]
    }
}

fn held() -> (Arc<Held>, Receiver<()>, Sender<()>) {
    let (asked, was_asked) = channel();
    let (go_on, wait) = channel();
    let source = Held {
        asked: Mutex::new(asked),
        go_on: Mutex::new(wait),
    };
    (Arc::new(source), was_asked, go_on)
}

#[test]
fn a_pass_of_only_stale_spines_encodes_no_upload() {
    let device = Device::without_gpu(|_| ());
    let (first, _asked_first, go_on_first) = held();
    let mut renderer = renderer_with_books(&device, first);
    draw(&mut renderer, &device).unwrap();
    assert_eq!(renderer.spine_status().in_flight, BOOKS);

    // The worker asks the second source when it has sent all spines of the first one.
    let (second, asked_second, _go_on_second) = held();
    renderer.set_spine_images(Some(second));
    draw(&mut renderer, &device).unwrap();
    drop(go_on_first);
    asked_second.recv().unwrap();
    draw(&mut renderer, &device).unwrap();
    let status = renderer.spine_status();
    assert_eq!(status.drawn, BOOKS as u64, "the stale spines: {status:?}");
    assert_eq!(status.uploaded, 0, "{status:?}");
    assert_eq!(status.empty_upload_passes, 0, "{status:?}");
}

struct Grey;

impl SpineImages for Grey {
    fn images(&self, books: &[u32]) -> Vec<Option<SpineImage>> {
        let image = SpineImage {
            kind: SpineImageKind::Ground,
            image: crate::Texture::rgba(16, 128, vec![128; 16 * 128 * 4], ColorSpace::Srgb),
            ink: [0.0; 3],
            panel: None,
        };
        vec![Some(image); books.len()]
    }
}

/// Its drop tells that the worker did all jobs before it.
struct Marker(#[allow(dead_code)] Sender<()>);

impl SpineImages for Marker {
    fn images(&self, books: &[u32]) -> Vec<Option<SpineImage>> {
        vec![None; books.len()]
    }
}

#[test]
fn a_spine_with_an_image_counts_twice_against_the_uploads_of_a_frame() {
    let device = Device::without_gpu(|_| ());
    let mut renderer = renderer_with_books(&device, Arc::new(Grey));
    draw(&mut renderer, &device).unwrap();
    assert_eq!(renderer.spine_status().in_flight, BOOKS);

    let (alive, dropped) = channel();
    let worker = renderer.worker.as_ref().unwrap();
    worker.set_source(Some(Arc::new(Marker(alive))));
    worker.set_source(None);
    assert!(dropped.recv().is_err());
    draw(&mut renderer, &device).unwrap();
    let status = renderer.spine_status();
    assert_eq!(
        (status.uploaded, status.images_uploaded),
        (2, 2),
        "{status:?}"
    );
}
