//! The WGSL shaders of the renderer of Linux (shaders/wgsl, docs/engine/render3d.md, "Linux")
//! parse and validate with naga, the shader compiler of wgpu. The test needs no GPU, so it
//! runs on macOS too, where the renderer itself uses the Metal shaders.

const COMMON: &str = include_str!("../shaders/wgsl/common.wgsl");

fn check(name: &str, source: &str) {
    let full = format!("{COMMON}\n{source}");
    let module = match naga::front::wgsl::parse_str(&full) {
        Ok(m) => m,
        Err(e) => panic!("{name}.wgsl does not parse:\n{}", e.emit_to_string(&full)),
    };
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::CUBE_ARRAY_TEXTURES,
    );
    if let Err(e) = validator.validate(&module) {
        panic!(
            "{name}.wgsl does not validate:\n{}",
            e.emit_to_string(&full)
        );
    }
}

#[test]
fn every_wgsl_shader_parses_and_validates() {
    for (name, source) in [
        ("scene", include_str!("../shaders/wgsl/scene.wgsl")),
        ("post", include_str!("../shaders/wgsl/post.wgsl")),
        ("meter", include_str!("../shaders/wgsl/meter.wgsl")),
        ("ao", include_str!("../shaders/wgsl/ao.wgsl")),
        (
            "environment",
            include_str!("../shaders/wgsl/environment.wgsl"),
        ),
        ("cull", include_str!("../shaders/wgsl/cull.wgsl")),
        ("mips", include_str!("../shaders/wgsl/mips.wgsl")),
        ("bake", include_str!("../shaders/wgsl/bake.wgsl")),
    ] {
        check(name, source);
    }
}
