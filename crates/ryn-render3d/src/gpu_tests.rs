use std::{collections::HashMap, mem::size_of};

use super::*;
use crate::renderer::{CullObject, CullParams, MeshArgs};

fn shader_structs() -> HashMap<String, usize> {
    let common = include_str!("../shaders/wgsl/common.wgsl");
    let mut sizes = HashMap::new();
    for source in [
        include_str!("../shaders/wgsl/scene.wgsl"),
        include_str!("../shaders/wgsl/ao.wgsl"),
        include_str!("../shaders/wgsl/cull.wgsl"),
    ] {
        let module = naga::front::wgsl::parse_str(&format!("{common}\n{source}")).unwrap();
        for (_, t) in module.types.iter() {
            if let (Some(name), naga::TypeInner::Struct { span, .. }) = (&t.name, &t.inner) {
                sizes.insert(name.clone(), *span as usize);
            }
        }
    }
    sizes
}

/// `MeshVertex` is no struct of these shaders: its fields come as vertex attributes.
#[test]
fn the_gpu_structs_have_the_sizes_of_the_shader_structs() {
    let shaders = shader_structs();
    for (name, size) in [
        ("FrameUniforms", size_of::<FrameUniforms>()),
        ("ReflProbe", size_of::<ReflProbeGpu>()),
        ("ProbeGrid", size_of::<ProbeGridGpu>()),
        ("PostUniforms", size_of::<PostUniforms>()),
        ("FilterUniforms", size_of::<FilterUniforms>()),
        ("AoUniforms", size_of::<AoUniforms>()),
        ("MaterialUniforms", size_of::<MaterialUniforms>()),
        ("Lamp", size_of::<GpuLamp>()),
        ("BookDraw", size_of::<BookDraw>()),
        ("BookUniforms", size_of::<BookUniforms>()),
        ("Book", size_of::<crate::BookInstance>()),
        (
            "BookMeshVertex",
            size_of::<crate::book_mesh::BookMeshVertex>(),
        ),
        ("CullObject", size_of::<CullObject>()),
        ("CullParams", size_of::<CullParams>()),
        ("MeshArgs", size_of::<MeshArgs>()),
    ] {
        assert_eq!(Some(&size), shaders.get(name), "{name}");
    }
}
