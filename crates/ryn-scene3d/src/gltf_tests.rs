use super::*;

fn write_triangle(dir: &Path) -> PathBuf {
    let positions: [f32; 9] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let normals: [f32; 9] = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
    let uvs: [f32; 6] = [0.0, 1.0, 1.0, 1.0, 0.0, 0.0];
    let indices: [u16; 3] = [0, 1, 2];
    let mut bin = Vec::new();
    for v in positions.iter().chain(&normals).chain(&uvs) {
        bin.extend(v.to_le_bytes());
    }
    for i in indices {
        bin.extend(i.to_le_bytes());
    }
    std::fs::write(dir.join("t.bin"), &bin).unwrap();
    let gltf = serde_json::json!({
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"name": "parent", "translation": [1.0, 0.0, 0.0], "children": [1]},
                  {"name": "leaf", "mesh": 0, "scale": [2.0, 2.0, 2.0]}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2}, "indices": 3, "material": 0}]}],
        "materials": [{"name": "leaves", "alphaMode": "MASK", "doubleSided": true,
            "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0.0, "roughnessFactor": 0.7}}],
        "textures": [{"source": 0}],
        "images": [{"uri": "textures/leaves.jpg"}],
        "buffers": [{"byteLength": bin.len(), "uri": "t.bin"}],
        "bufferViews": [
            {"buffer": 0, "byteOffset": 0, "byteLength": 36},
            {"buffer": 0, "byteOffset": 36, "byteLength": 36},
            {"buffer": 0, "byteOffset": 72, "byteLength": 24},
            {"buffer": 0, "byteOffset": 96, "byteLength": 6}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3"},
            {"bufferView": 1, "componentType": 5126, "count": 3, "type": "VEC3"},
            {"bufferView": 2, "componentType": 5126, "count": 3, "type": "VEC2"},
            {"bufferView": 3, "componentType": 5123, "count": 3, "type": "SCALAR"}]
    });
    let path = dir.join("t.gltf");
    std::fs::write(&path, gltf.to_string()).unwrap();
    path
}

#[test]
fn a_model_reads_its_triangles_in_the_transform_of_its_nodes_and_its_material() {
    let dir = std::env::temp_dir().join(format!("ryn-gltf-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let model = load(&write_triangle(&dir)).unwrap();
    assert_eq!(model.parts.len(), 1);
    let p = &model.parts[0];
    assert_eq!(p.name, "leaf");
    assert_eq!(
        p.positions,
        vec![[1.0, 0.0, 0.0], [3.0, 0.0, 0.0], [1.0, 2.0, 0.0]]
    );
    assert_eq!(p.normals[0], [0.0, 0.0, 1.0]);
    assert_eq!(p.uvs[2], [0.0, 0.0]);
    assert_eq!(p.indices, vec![0, 1, 2]);
    let m = &model.materials[p.material];
    assert_eq!(m.alpha_cutoff, Some(0.5));
    assert!(m.double_sided);
    assert_eq!((m.roughness, m.metalness), (0.7, 0.0));
    assert_eq!(
        m.base_texture.as_deref(),
        Some(dir.join("textures/leaves.jpg").as_path())
    );
    assert_eq!(model.bounds(), ([1.0, 0.0, 0.0], [3.0, 2.0, 0.0]));
    let _ = std::fs::remove_dir_all(&dir);
}
