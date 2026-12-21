use super::*;
use std::mem::size_of;

#[test]
fn the_gpu_structs_have_the_sizes_of_the_shader_structs() {
    assert_eq!(size_of::<MeshVertex>(), 64);
    assert_eq!(size_of::<FrameUniforms>(), 336);
    assert_eq!(size_of::<ReflProbeGpu>(), 48);
    assert_eq!(size_of::<PostUniforms>(), 96);
    assert_eq!(size_of::<AoUniforms>(), 80);
    assert_eq!(size_of::<MaterialUniforms>(), 112);
    assert_eq!(size_of::<GpuLamp>(), 64);
    assert_eq!(size_of::<BookDraw>(), 112);
    assert_eq!(size_of::<BookUniforms>(), 32);
    assert_eq!(size_of::<crate::BookInstance>(), 96);
    assert_eq!(size_of::<crate::book_mesh::BookMeshVertex>(), 64);
}
