// The occlusion culling (docs/engine/render3d.md, "Occlusion culling"): each box that passed the
// frustum test of the CPU is tested against the depth of the occluders. The translation of
// shaders/cull.metal.

// One box to test. kind 0: a mesh, `a` is its indirect draw; kind 1: a chunk of books, `a`
// is its first book and `b` the number of books.
struct CullObject {
  lo: vec4<f32>,
  hi: vec4<f32>,
  kind: u32,
  a: u32,
  b: u32,
  pad: u32,
}

struct CullParams {
  view_proj: mat4x4<f32>,
  size: vec2<u32>, // the texels of the occluder depth
  count: u32,
  pad: u32,
}

// The arguments of an indexed indirect draw, padded to 32 bytes.
struct MeshArgs {
  index_count: u32,
  instance_count: u32,
  index_start: u32,
  base_vertex: i32,
  base_instance: u32,
  pad0: u32,
  pad1: u32,
  pad2: u32,
}

@group(0) @binding(0) var<storage, read> objects: array<CullObject>;
@group(0) @binding(1) var<uniform> p: CullParams;
@group(0) @binding(2) var<storage, read_write> mesh_args: array<MeshArgs>;
@group(0) @binding(3) var<storage, read_write> book_args: array<atomic<u32>>;
@group(0) @binding(4) var<storage, read_write> list: array<u32>;
@group(0) @binding(5) var occ: texture_depth_2d;

// The largest rectangle (in texels) that the test reads; a larger box is drawn.
const CULL_MAX_TEXELS: u32 = 1024u;

fn cull_visible(lo: vec3<f32>, hi: vec3<f32>) -> bool {
  var zmax = 0.0;
  var mn = vec2<f32>(1e9);
  var mx = vec2<f32>(-1e9);
  for (var k = 0u; k < 8u; k++) {
    let c = vec3<f32>(select(lo.x, hi.x, (k & 1u) != 0u), select(lo.y, hi.y, (k & 2u) != 0u),
                      select(lo.z, hi.z, (k & 4u) != 0u));
    let q = p.view_proj * vec4<f32>(c, 1.0);
    if (q.w < 1e-3) {
      return true;
    }
    let ndc = q.xyz / q.w;
    zmax = max(zmax, ndc.z);
    mn = min(mn, ndc.xy);
    mx = max(mx, ndc.xy);
  }
  mn = clamp(mn, vec2<f32>(-1.0), vec2<f32>(1.0));
  mx = clamp(mx, vec2<f32>(-1.0), vec2<f32>(1.0));
  let size = vec2<f32>(p.size);
  var a = vec2<i32>(floor(vec2<f32>(mn.x * 0.5 + 0.5, 0.5 - mx.y * 0.5) * size)) - 1;
  var b = vec2<i32>(floor(vec2<f32>(mx.x * 0.5 + 0.5, 0.5 - mn.y * 0.5) * size)) + 1;
  a = clamp(a, vec2<i32>(0), vec2<i32>(p.size) - 1);
  b = clamp(b, vec2<i32>(0), vec2<i32>(p.size) - 1);
  if (u32(b.x - a.x + 1) * u32(b.y - a.y + 1) > CULL_MAX_TEXELS) {
    return true;
  }
  // Reverse Z: a larger depth is nearer. The farthest occluder over the rectangle.
  var far_depth = 1.0;
  for (var y = a.y; y <= b.y; y++) {
    for (var x = a.x; x <= b.x; x++) {
      far_depth = min(far_depth, textureLoad(occ, vec2<i32>(x, y), 0));
    }
  }
  return zmax >= far_depth;
}

@compute @workgroup_size(64)
fn cull_kernel(@builtin(global_invocation_id) gid: vec3<u32>) {
  let id = gid.x;
  if (id >= p.count) {
    return;
  }
  let o = objects[id];
  let visible = cull_visible(o.lo.xyz, o.hi.xyz);
  if (o.kind == 0u) {
    mesh_args[o.a].instance_count = select(0u, 1u, visible);
  } else if (visible) {
    // The spine draw and the body draw (4 words each) draw the same list.
    let base = atomicAdd(&book_args[1], o.b);
    _ = atomicAdd(&book_args[5], o.b);
    for (var k = 0u; k < o.b; k++) {
      list[base + k] = o.a + k;
    }
  }
}
