//! A test binary of its own: the choice of the folder holds for the whole process.

use std::process::Command;

use ryn_scene3d::assets::{Kind, Textures, model, root, use_folder};

#[test]
fn the_folder_that_the_app_chooses_is_the_root_and_none_is_plain() {
    if ryn_knobs::LIBRARY3D_ASSETS.var_os().is_some() {
        ryn_test_rules::skip(
            "READWYN_LIBRARY3D_ASSETS is set and chooses the folder: the test does not run",
        );
        return;
    }
    let dir = tempfile::tempdir().expect("temp");
    use_folder(Some(dir.path().to_path_buf()));
    assert_eq!(root(), Some(dir.path().to_path_buf()));
    use_folder(None);
    assert_eq!(root(), None);
}

const CHILD: &str = "RYN_RELATIVE_ASSET_FOLDER_CHILD";

#[test]
fn a_relative_folder_of_the_knob_gives_the_textures_of_a_model() {
    if std::env::var_os(CHILD).is_some() {
        let model = model("m").expect("the model reads");
        let mut textures = Textures::default();
        let path = model.materials[0].base_texture.as_ref().expect("a texture");
        textures.file(path, Kind::Color, 1024);
        let texture = &textures.finish()[0];
        assert_eq!((texture.width, texture.height), (4, 4));
        assert_eq!(texture.rgba[..4], [255, 0, 0, 255]);
        return;
    }
    let dir = tempfile::tempdir().expect("temp");
    let folder = dir.path().join("assets/models/m");
    std::fs::create_dir_all(&folder).expect("the folder of the model");
    image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255]))
        .save(folder.join("red.png"))
        .expect("the texture");
    let gltf = r#"{
        "images": [{ "uri": "red.png" }],
        "textures": [{ "source": 0 }],
        "materials": [{ "pbrMetallicRoughness": { "baseColorTexture": { "index": 0 } } }]
    }"#;
    std::fs::write(folder.join("m_1k.gltf"), gltf).expect("the model");
    let child = Command::new(std::env::current_exe().expect("the test binary"))
        .args([
            "--exact",
            "a_relative_folder_of_the_knob_gives_the_textures_of_a_model",
        ])
        .env(CHILD, "1")
        .env(ryn_knobs::LIBRARY3D_ASSETS.name(), "assets")
        .current_dir(dir.path())
        .output()
        .expect("the child starts");
    let output = String::from_utf8_lossy(&child.stdout);
    assert!(child.status.success(), "{output}");
    assert!(output.contains("1 passed"), "{output}");
}
