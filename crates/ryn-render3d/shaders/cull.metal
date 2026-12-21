// The occlusion culling (docs/engine/render3d.md, "Occlusion culling"): each box that passed the
// frustum test of the CPU is tested against the depth of the occluders (the walls, the
// floors, and the furniture of the light map), drawn at an eighth of the output. A box
// whose nearest point lies behind the farthest occluder over its rectangle (one texel wider
// on each side) is not drawn: a model gets an instance count of 0, a chunk of books does not
// go into the list of the visible books.

#include "common.h"

// One box to test. kind 0: a mesh, `a` is its indirect draw; kind 1: a chunk of books, `a`
// is its first book and `b` the number of books.
struct CullObject {
  float4 lo;
  float4 hi;
  uint kind;
  uint a;
  uint b;
  uint pad;
};

struct CullParams {
  float4x4 view_proj;
  uint2 size; // the texels of the occluder depth
  uint count; // the boxes
  uint pad;
};

// The arguments of an indexed indirect draw (MTLDrawIndexedPrimitivesIndirectArguments),
// padded to 32 bytes.
struct MeshArgs {
  uint index_count;
  uint instance_count;
  uint index_start;
  int base_vertex;
  uint base_instance;
  uint pad[3];
};

// The largest rectangle (in texels) that the test reads; a larger box is drawn.
#define CULL_MAX_TEXELS 1024u

inline bool cull_visible(float3 lo, float3 hi, constant CullParams &p, depth2d<float, access::read> occ) {
  float zmax = 0.0;
  float2 mn = float2(1e9);
  float2 mx = float2(-1e9);
  for (uint k = 0; k < 8u; k++) {
    float3 c = float3((k & 1u) ? hi.x : lo.x, (k & 2u) ? hi.y : lo.y, (k & 4u) ? hi.z : lo.z);
    float4 q = p.view_proj * float4(c, 1.0);
    // A corner at or behind the camera: the box reaches the camera, draw it.
    if (q.w < 1e-3) {
      return true;
    }
    float3 ndc = q.xyz / q.w;
    zmax = max(zmax, ndc.z);
    mn = min(mn, ndc.xy);
    mx = max(mx, ndc.xy);
  }
  mn = clamp(mn, -1.0, 1.0);
  mx = clamp(mx, -1.0, 1.0);
  float2 size = float2(p.size);
  // Screen y points down: the top of the box (mx.y) is the smaller row.
  int2 a = int2(floor(float2(mn.x * 0.5 + 0.5, 0.5 - mx.y * 0.5) * size)) - 1;
  int2 b = int2(floor(float2(mx.x * 0.5 + 0.5, 0.5 - mn.y * 0.5) * size)) + 1;
  a = clamp(a, int2(0), int2(p.size) - 1);
  b = clamp(b, int2(0), int2(p.size) - 1);
  if (uint(b.x - a.x + 1) * uint(b.y - a.y + 1) > CULL_MAX_TEXELS) {
    return true;
  }
  // Reverse Z: a larger depth is nearer. The farthest occluder over the rectangle.
  float far_depth = 1.0;
  for (int y = a.y; y <= b.y; y++) {
    for (int x = a.x; x <= b.x; x++) {
      far_depth = min(far_depth, occ.read(uint2(x, y)));
    }
  }
  return zmax >= far_depth;
}

kernel void cull_kernel(device const CullObject *objects [[buffer(0)]], constant CullParams &p [[buffer(1)]],
                        device MeshArgs *mesh_args [[buffer(2)]], device atomic_uint *book_args [[buffer(3)]],
                        device uint *list [[buffer(4)]], depth2d<float, access::read> occ [[texture(0)]],
                        uint id [[thread_position_in_grid]]) {
  if (id >= p.count) {
    return;
  }
  CullObject o = objects[id];
  bool visible = cull_visible(o.lo.xyz, o.hi.xyz, p, occ);
  if (o.kind == 0u) {
    mesh_args[o.a].instance_count = visible ? 1u : 0u;
  } else if (visible) {
    // The spine draw and the body draw (MTLDrawPrimitivesIndirectArguments, 4 words each)
    // draw the same list.
    uint base = atomic_fetch_add_explicit(&book_args[1], o.b, memory_order_relaxed);
    atomic_fetch_add_explicit(&book_args[5], o.b, memory_order_relaxed);
    for (uint k = 0; k < o.b; k++) {
      list[base + k] = o.a + k;
    }
  }
}
