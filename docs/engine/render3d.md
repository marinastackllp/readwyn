# The 3D renderer

The 3D library (`docs/library/3d.md`) draws its scene natively with Metal, inside the GPUI window. On Linux, a renderer on wgpu (Vulkan) draws the scene. It has the same API ("Linux"). This document gives the design of the renderer (`crates/ryn-render3d`) and of the GPUI frame hook (`vendor/gpui/READWYN.md`).

## The flow of a frame in the app

1. At load, the app creates a `Renderer` with the device of the window and the `Scene`. The renderer uploads every mesh, material, texture, and book, and creates every pipeline state. The light bake starts with the first frame. The app shows "Opening your library…" until the bake ends, at most 1.5 s after the first frame (see "Baked light", and `docs/library/3d.md`, "The light").
2. The view keeps a `PixelBufferRing` of the size of its bounds in device pixels.
3. In its paint, the view takes the next pixel buffer of the ring and stores it with the camera of the frame. The view paints the pixel buffer with `Window::paint_surface` and asks for the next animation frame.
4. Before its own pass, the window calls its frame encoder. The encoder calls `Renderer::encode_frame` with the stored pixel buffer and camera.
5. GPUI's pass waits on the GPU for the 3D work. GPUI then draws the pixel buffer and the GPUI elements over it.

The view and the encoder share the renderer and the stored frame. The encoder runs while the window state is locked: the encoder must not call into GPUI. If the window draws a frame without a new paint (for example the presents after an input), the encoder finds no stored frame and encodes nothing. GPUI then draws the last pixel buffer again.

## The GPUI frame hook

`vendor/gpui/READWYN.md` gives the steps of the hook in GPUI, and the reasons for its own command buffer and for its `MTLEvent`.

- The encoder must not commit the command buffer.

The renderer writes opaque colour (alpha 1).

## The pixel-buffer ring

`PixelBufferRing` (`crates/ryn-render3d/src/renderer/ring.rs`) gives the ring.

## The scene description

The module doc of `crates/ryn-render3d/src/scene.rs` gives the scene description.

## Materials

The scene shader adds these techniques to the PBR material. Each technique is off by default. The doc comments of the items below give the rules of each technique.

### Tints

`Mesh::tints` (`crates/ryn-render3d/src/scene.rs`).

### Cut-out materials

`Material::alpha_cutoff` (`crates/ryn-render3d/src/scene.rs`).

### Bevelled edges

`Material::bevel` and `Mesh::edges` (`crates/ryn-render3d/src/scene.rs`). "Known traps of Metal", "Screen y", gives the sign of the tangent frame.

### Planks

`Material::planks` and `Planks` (`crates/ryn-render3d/src/scene.rs`).

### Variation

`Material::variation` (`crates/ryn-render3d/src/scene.rs`).

### Window views

`Material::view_panorama` and `Material::glow_pull` (`crates/ryn-render3d/src/scene.rs`).

### Decals

`Material::decal` (`crates/ryn-render3d/src/scene.rs`).

### Compressed textures

`Texture::compressed` and `Compressed` (`crates/ryn-render3d/src/scene.rs`).

## Books

`BookInstance` (`crates/ryn-render3d/src/scene.rs`) gives the layout of the book buffer, and `BookGroup` (`crates/ryn-render3d/src/renderer/draws.rs`) gives the draws of the books in their places.

### The book mesh

The module doc of `crates/ryn-render3d/src/book_mesh.rs`, and `book_mesh::OPEN_VERTICES`.

### The instance bits

`BookInstance` gives the owners of the bits of `style` and `flags`: `SpineStyle::bits`, `Marker::bits`, `SpineImageKind::MASK`, and `FLAG_NO_PRINT` (all in `crates/ryn-render3d/src/scene.rs`).

The caller places the book. The doc comments of `Marker` and `ribbon_length` (`crates/ryn-library3d/src/layout/mod.rs`) give the marker of a book and the length of its ribbon. The marker shader of `crates/ryn-render3d/shaders/scene.metal` (`marker_box` and the fragment of the markers) gives the rest of what the renderer draws: the place, the turn, and the light of a slip. `docs/library/3d.md`, "Markers", gives the slip of a book: its length above the head, and the items that give the rest.

### The spine

The spine shader of `crates/ryn-render3d/shaders/scene.metal` gives the surface of a book, and `detail` the fade of the fine detail.

### The spine-title atlas

The module doc of `crates/ryn-render3d/src/atlas.rs`, `SpineAtlasConfig`, and `Worker` give the atlas. `SpineDirection` (`crates/ryn-render3d/src/scene.rs`) gives how the text runs, and `THIN_SPINE_MM` and `SpineLayout` (`crates/ryn-render3d/src/spine_layout.rs`) give the arrangements of `TopToBottom` and `BottomToTop`.

### The spine image atlas

`SpineImage` (`crates/ryn-render3d/src/scene.rs`), the module doc of `crates/ryn-render3d/src/atlas.rs`, and the comment "The spine image" of the spine fragment in `crates/ryn-render3d/shaders/scene.metal` (the fade into the far colour).

### The book taken out

`Renderer::set_cover` (`crates/ryn-render3d/src/renderer/api.rs`).

### Moved books

`MovedBook` (`crates/ryn-render3d/src/scene.rs`) and `MAX_MOVED_BOOKS` (`crates/ryn-render3d/src/renderer/mod.rs`).

### The open book

`MovedBook` (`open`, `pages`, `share`, and `lying`, in `crates/ryn-render3d/src/scene.rs`), `OpenPages` (`crates/ryn-render3d/src/renderer/mod.rs`), `Renderer::surface_under` (`crates/ryn-render3d/src/renderer/light.rs`, the light of a book that lies on a surface), `title_page_text` (`crates/ryn-render3d/src/spine_layout.rs`), and `held_sun_visibility` (`crates/ryn-render3d/shaders/common.h`, the shadow of the sun on a book in the air). "Read" in the 3D library lays the book on a table and opens it (`docs/library/3d.md`, "Reading at a table").

## Passes

Each frame first copies the books of `Renderer::update_books` (see "Changing books"). The first frame, the first frame after `Renderer::relight`, and, in an offscreen render, the frame at the end of a bake encode the work that the renderer does once: the mipmaps of the textures (first frame only), the shadow map of the sun (see "Shadows"), and the environment (see "Environment").

Each frame then encodes the uploads of the spine-title atlas and the mipmaps of a new cover, and the passes of the screen-space occlusion if `Settings::ambient_occlusion` is on. The frame then encodes two passes:

1. The scene pass: the opaque meshes, the cut-out meshes, the books, and then the decals and the contact shadows of the books, into an HDR colour target with a depth target, with 4× MSAA.
2. The tone map into the BGRA8 texture of the pixel buffer.

On an Apple GPU with 4× MSAA, the last draw of the scene pass is the tone map in tile memory, into a second colour attachment. The pass resolves the tone-mapped samples into the output texture. The HDR samples, the depth, and the output samples are memoryless: they never leave the tile memory. An edge between a bright and a dark surface resolves after the tone map, so that it stays smooth.

On another GPU (the VM), or with 1× MSAA, the scene pass resolves the HDR samples into a texture, and a tone-map pass samples it into the output.

### The command buffers of a frame

`FrameCommands` and `Renderer::set_split_long_passes` of `crates/ryn-render3d/src/metal_backend/` give the command buffers of a frame on the paravirtual Metal driver of a VM, the rule for a new pass, and the GPU time of a split frame (`Renderer::frame_span`).

### The render scale

`Settings::render_scale` (`crates/ryn-render3d/src/lib.rs`) and `Targets` (`crates/ryn-render3d/src/renderer/mod.rs`).

### Depth

`Mat4::perspective_reverse_z` (`crates/ryn-render3d/src/math.rs`).

### Culling

The renderer culls each mesh and each chunk of books by the view frustum (`scene_meshes` and `book_ranges` in `crates/ryn-render3d/src/renderer/draws.rs`, `BOOK_CHUNK` in `crates/ryn-render3d/src/renderer/mod.rs`). `SMALL_DETAIL` (`crates/ryn-render3d/src/renderer/mod.rs`) gives the reach of the markers and the contact shadows. The shadow pass draws everything (`shadow_meshes`, `crates/ryn-render3d/src/renderer/draws.rs`).

### The far detail of the models

The module doc of `crates/ryn-render3d/src/lod.rs`, `far_levels` (`crates/ryn-render3d/src/renderer/setup.rs`), and `FAR_CELLS`, `FAR_PART`, and `FAR_PIXELS` (`crates/ryn-render3d/src/renderer/mod.rs`).

### Occlusion culling

`Culling` (`crates/ryn-render3d/src/renderer/mod.rs`), `Settings::occlusion_culling` (`crates/ryn-render3d/src/lib.rs`), and `crates/ryn-render3d/shaders/cull.metal`.

## Screen-space occlusion

`Settings::ambient_occlusion` (`crates/ryn-render3d/src/lib.rs`) gives what the occlusion adds. `ao_plan` (`crates/ryn-render3d/src/renderer/draws.rs`) and the constants `AO_*` of `crates/ryn-render3d/src/renderer/mod.rs` give the passes. `ssao_apply` and `ao_multi_bounce` (`crates/ryn-render3d/shaders/common.h`) and the fragments of the books and the markers (`crates/ryn-render3d/shaders/scene.metal`) give which surfaces take how much of it. The fences `ao_ready` and `ao_read` of the Metal renderer (`crates/ryn-render3d/src/metal_backend/renderer.rs`) give the synchronisation.

## Lighting

`shade`, `shade_one`, and `sun_visibility` (`crates/ryn-render3d/shaders/common.h`) give the light of a fragment with and without the baked light. `light_map_sample` and the mesh fragment (`crates/ryn-render3d/shaders/scene.metal`) give the filter of the light map and the normal maps. `BookInstance::occlusion` and `Mesh::colors` (`crates/ryn-render3d/src/scene.rs`) give the occlusion of the caller.

## Baked light

The module doc of `crates/ryn-render3d/src/light/mod.rs` gives what the bake makes and what a frame takes from it.

### What the bake makes

The module doc of `crates/ryn-render3d/src/light/mod.rs`, `BOOK_SAMPLES`, and `smooth_book_samples`.

### The unwrap

The module doc of `crates/ryn-render3d/src/light/unwrap.rs`.

### The passes of the bake

The module doc of `crates/ryn-render3d/src/light/baker.rs`. `light_bake` (`crates/ryn-scene3d/src/lib.rs`) gives the number of steps of the edge-aware filter of the 3D library.

### The ray tracer

`HardTracer` in `crates/ryn-render3d/shaders/bake.metal` gives the Metal ray tracing.

### Beside the frames

`LightState` (`crates/ryn-render3d/src/renderer/mod.rs`) and `Environment::probe` (`crates/ryn-render3d/src/scene.rs`).

### The cache

`cache_path` (`crates/ryn-render3d/src/light/mod.rs`).

### Exposure

`Renderer::light_level` (`crates/ryn-render3d/src/renderer/light.rs`) gives the light level, and `ryn_scene3d::exposure` the exposure of the 3D library. `Settings::view_metering` (`crates/ryn-render3d/src/lib.rs`) and `Renderer::render_image_settled` (`crates/ryn-render3d/src/renderer/api.rs`) give the metering of the view.

The 3D library uses a `Settings::room_metering` of 0.5 by day and 0.3 at dusk (`ryn_scene3d::ROOM_METERING`, `ROOM_METERING_DUSK`): a lit reading room stays brighter than the dark hall around it, and a dim hall in daylight is not exposed for the bright rooms off it.

### Contact shadows of the books

`BookPlan::contacts` (`crates/ryn-render3d/src/renderer/draws.rs`), `BakedData::contacts` (`crates/ryn-render3d/src/light/mod.rs`), and `MovedBook` (`crates/ryn-render3d/src/scene.rs`). The shader is `contact_vertex` and its fragment in `crates/ryn-render3d/shaders/scene.metal`.

## Lamps

`Scene::lamps` (`crates/ryn-render3d/src/scene.rs`), `Settings::max_lamps` (`crates/ryn-render3d/src/lib.rs`), `choose_lamps` (`crates/ryn-render3d/src/renderer/light.rs`), and `shade_one` (`crates/ryn-render3d/shaders/common.h`).

## Changing books

`Renderer::update_books` (`crates/ryn-render3d/src/renderer/api.rs`).

## Shadows

`SunShadow` (`crates/ryn-render3d/src/scene.rs`), `ShadowQuality` (`crates/ryn-render3d/src/lib.rs`), and `sun_visibility` (`crates/ryn-render3d/shaders/common.h`). The adaptive quality turns the 16 taps into one, then off (see "Adaptive quality").

## Environment

`Environment::probe` (`crates/ryn-render3d/src/scene.rs`).

## Reflection probes

`ReflectionProbe` (`crates/ryn-render3d/src/scene.rs`), the comment of the lit shades in `scene_meshes` (`crates/ryn-render3d/src/renderer/draws.rs`), and `local_reflection` (`crates/ryn-render3d/shaders/common.h`).

## Tone map

`Settings::exposure`, `Settings::tone_map`, and `Settings::grade` (`Grade`), in `crates/ryn-render3d/src/lib.rs`.

## Lens

`Grade::lens` and the fields of `Grade` (`crates/ryn-render3d/src/lib.rs`). `Camera::shift` and `Camera::levelled` (`crates/ryn-render3d/src/math.rs`) give the shift of the lens.

## Quality

### Adaptive quality

The module doc of `crates/ryn-render3d/src/quality.rs`. `Renderer::set_adaptive_quality(Some(AdaptiveQuality::for_refresh_rate(hz)))` (`crates/ryn-render3d/src/renderer/api.rs`) turns it on.

## Measurements

### Pass times

`Renderer::set_pass_timing` of the Metal renderer (`crates/ryn-render3d/src/metal_backend/renderer.rs`).

### Metal in the VM

The paravirtualized GPU supports everything that the renderer uses: RGBA16Float render targets, Depth32Float, 4× MSAA with resolve, cube-map render targets, `MTLEvent`, textures of an IOSurface, and compute kernels. It is not an Apple GPU family, so the renderer uses private textures instead of memoryless ones and the tone-map pass instead of the tone map in tile memory. It has no Metal ray tracing: the bake uses the software tracer.

## The demo in the VM

`crates/ryn-render3d-demo` opens a GPUI window with the demo room. The window opens only with `RENDER3D_DEMO_WINDOW=1`. It never runs on the host. `crates/ryn-render3d-demo/src/main.rs` gives the commands that open no window and the variables that change the demo.

```bash
cargo build -p ryn-render3d-demo
tools/readwyn-vm up
<target/debug/render3d-demo tart exec -i readwyn-vm bash -lc 'cat > /tmp/render3d-demo && chmod +x /tmp/render3d-demo && codesign -f -s - /tmp/render3d-demo'
tart exec readwyn-vm bash -lc 'launchctl asuser $(id -u admin) env RENDER3D_DEMO_WINDOW=1 RENDER3D_DEMO_SECONDS=20 /tmp/render3d-demo >/tmp/render3d-demo.log 2>&1 &'
tools/readwyn-vm shot OUT.png
tart exec readwyn-vm bash -lc 'cat /tmp/render3d-demo.log'
```

Compare the checksums of the binary on the host and in the guest, as `tools/readwyn-vm` does in `push`. Write the PNG files of `--shots` to `target/render3d-out/`.

## Linux

On Linux (every system except macOS), `crates/ryn-render3d/src/wgpu_backend/` is the backend of the renderer. The public API is the same as on macOS. All CPU work of the frames, of the bake, and of the atlas is the shared code of the crate, and the backends hold only the GPU parts. Metal-shaped types (`Device`, `PixelBuffer`, `PixelBufferRing`, and others) let the tests and the examples run unchanged.

### The GPU

- The renderer uses wgpu with the Vulkan backend only, with the same naga version as GPUI's renderer of Linux. The process has one wgpu device: a discrete GPU before an integrated one, before a virtual one, before the CPU (lavapipe of Mesa).
- On Windows, the same backend asks wgpu for DirectX 12 first, then Vulkan (`docs/platforms/windows.md`, "The 3D library"). Every Windows 11 PC has DirectX 12, and a Snapdragon PC has no Vulkan driver. A computer without a GPU, a test VM among them, draws with WARP, the software renderer of DirectX 12.
- The device keeps each pipeline that a renderer made, for every later renderer of the process. `Renderer::new` makes the pipelines of the scene passes, so that a frame never meets a pipeline for the first time.
- A validation error of wgpu fails the call that caused it (`Error`). An error without a scope goes to the log.

### The shaders

- `crates/ryn-render3d/shaders/wgsl/` holds the WGSL translation of the Metal shaders. Each file has the same passes and kernels as its Metal file. A change to a constant of a shader goes into both languages.
- The small values of a draw (the `set*Bytes` of Metal) go into an arena of the pass, which the queue writes before the submission.
- The state of a Metal encoder (the cull mode, the winding of the faces of a cube map, the depth state, the blend) is part of the pipeline in wgpu. A pipeline exists for each combination that a pass uses.

### Differences from Metal

Where wgpu has no feature of Metal, the renderer of Linux uses the nearest equivalent:

| Metal | Linux |
|---|---|
| The tone map in tile memory: each sample is tone-mapped, then resolved. | With MSAA, the tone-map pass reads the samples, tone-maps each, and writes their mean, so that an edge stays as smooth as on an Apple GPU. A resolve of the HDR samples before the tone map drew edges harder. |
| The levels of the bloom are RG11B10Float. | RGBA16Float: WebGPU renders into RG11B10Float only with a feature. |
| A grey texture is R8 with a swizzle to grey. | RGBA8: wgpu has no swizzle of the channels. A grey texture takes four times the memory. |
| ASTC 4 × 4 textures (`packed/`). | ASTC if the GPU has it. Most GPUs of Linux do not: `ryn-scene3d` reads no packed file on Linux and decodes the source images into RGBA8. A compressed texture on a GPU without ASTC is its mean colour. |
| Metal ray tracing in the bake, or the software tracer. | The software tracer only: wgpu has no ray queries on every GPU of Linux. The tables of the bake are one table, because WebGPU allows 8 storage buffers in one stage. The hierarchy and the tables are textures, not storage buffers: a storage binding of lavapipe holds 128 MiB, and the primitives of 60,000 books take about 280 MB. |
| The vertex shader of a mesh reads its vertex from a buffer. | The meshes read their vertices as vertex attributes: the vertices of 60,000 books take more than a storage binding of lavapipe. |
| The GPU time of a command buffer (`GPUStartTime`, `GPUEndTime`). | The time from the submission to the completion. It also counts the waits of the queue. The adaptive quality uses it. |
| The pass times (`set_pass_timing`). | None: `set_pass_timing` gives false. |
| The memory of a texture (`allocatedSize`). | The bytes of the mip levels, computed: wgpu gives no allocated size. |
| Memoryless targets, `MTLEvent`, IOSurface pixel buffers. | Private textures. A `PixelBuffer` is a BGRA8 texture with a buffer for its read. |
| The normal of the screen-space occlusion takes, on each axis, the neighbour with the smaller step. | The same, except at the edge of the area: there the normal takes the neighbour inside. The neighbour outside is the pixel itself, its step is zero, and the normal of a zero step is NaN. On Vulkan the NaN took the light from pixels at the edge: a dark band at the top and the left of the picture. |

### The frame in the app

GPUI 0.2.2 on Linux has no frame hook and no `paint_surface`.

- In its paint, the view of the 3D library renders the frame into the next `PixelBuffer` of its own ring of three. It submits the frame and starts the read of the target.
- The view paints the last frame that the GPU completed as an image (`Window::paint_image`). It drops the image before it from the sprite atlas.
- While a target has a frame in work, the view takes the next one. If all three have a frame in work, the view renders no new frame and paints the last one again.
- The picture is one to three frames late. Each frame costs a copy of the picture to the CPU and an upload into the atlas of GPUI.

### Lavapipe

The tests and the checks of Linux run in the tart guests, which have no GPU: Vulkan runs on the CPU with lavapipe of Mesa. Lavapipe draws the same pictures.

- A frame of lavapipe takes every CPU of the guest, also the CPUs that the encoder needs. A test that measures wall time on the CPU measures the waits for a CPU. Measure the CPU time of the thread, or do not measure on Linux.

## Windows

- wgpu compiles the WGSL shaders for DirectX 12 through naga (HLSL) and FXC, the compiler of Shader Model 5.1 that comes with Windows. FXC refuses a write to a component of a local vector or array by a dynamic index ("error X3500: array reference cannot be used as an l-value; not natively addressable"). Write such a value with `select` instead. A write by a dynamic index into a storage or workgroup buffer is fine.
- The pipeline of a kernel compiles only when the bake creates it, so an FXC error shows as a failed bake: `LightStatus::Failed` with the text of FXC. The light tests (`crates/ryn-render3d/tests/light.rs`) run on WARP in a Windows VM.
- A buffer or a texture that the GPU cannot make ("Not enough memory left") is an error of wgpu, not a panic. The bake ends with the first failure: the bake is `LightStatus::Failed`, and the renderer draws without it. A read of a frame whose map failed unmaps the buffer too, so the next map of it does not panic.
- The owner accepted these limits of WARP in the build VM as limits of a VM without a GPU: the bakes of `frames_go_on_while_the_light_bakes` (`tests/light.rs`) and `the_frames_of_a_window_that_draw_the_probes_feed_the_adaptive_quality` (`tests/reflections.rs`) do not end in their 60 s, also alone; `the_floor_is_darker_at_the_foot_of_each_thing` (`crates/ryn-scene3d/tests/realism.rs`) fails, also alone; and `crates/ryn-ui-layout/tests/checks/library3d.rs` runs out of the memory of WARP with 4 tests at once. The other tests of the 3D crates pass on WARP; together they take about 7 hours.

## Limits

- One worker thread draws the spine images and the plain covers.
- The scene is uploaded once. `Renderer::update_books` changes books in place. Other changes need a new renderer.
- Upright spine text (`SpineDirection::Upright`) stacks each character in a square cell. It has no vertical forms of punctuation, and Latin letters in it stand upright too.
- The renderer draws only opaque surfaces, cut-outs, and multiplying decals. The glass of a window is opaque: an emissive view with a reflection. Other transparent surfaces need a sorted pass after the opaque pass.
- The reflection probes are boxes. An object in the middle of a room (a table, a pendant) shows in a reflection where the box puts it, not where it stands. Two reflection probes of one room blend near their border (`PROBE_BLEND`). Between two rooms, the reflections change at the border.
- The direct lamps of a frame cast no shadows. The baked light of the lamps has soft shadows, and it limits the highlights of the lamps (see "Lamps").
- The baked light is for a static scene. A book that moves far, or a new mesh, needs a new renderer and a new bake (or the cache).
- The contact shadows of objects come from the light map (a texel of 4 to 6 cm), the decals that the scene puts under them, and the screen-space occlusion. The occlusion is at a fifth to a half of the resolution: a gap narrower than its texel darkens only a little. It sees only what is on the screen, and nothing farther than `AO_DISTANCE`.
- The glass of a window reflects the reflection probe of its room, not the room as the window sees it.
- The software tracer is about 5 times slower than Metal ray tracing on the M5. Every Apple-silicon Mac has Metal ray tracing. The software tracer serves the VM and the tests.
- The shadow map covers one sphere. The grand hall needs cascades or one map per room.

## Known traps of Metal

These traps apply to work on the renderer and to measurements of it.

- **Discard:** Do not put a `discard` in a fragment shader that the opaque meshes share. `Material::alpha_cutoff` (`crates/ryn-render3d/src/scene.rs`) gives the effect on an Apple GPU and the pipeline of a cut-out mesh.
- **Screen y:** Metal's screen y points down. The bevel negates the cotangent frame of the screen-space derivatives, so that the normal turns out of the face, not into it (`bevel_normal` in `crates/ryn-render3d/shaders/scene.metal`). Each tangent frame from screen-space derivatives (normal maps, bevels) needs the sign that `crates/ryn-render3d/tests/materials.rs` checks.
- **Black faces after new trim:** a new box of the light map can make a face that it touches come out black in the bake. Two cases are known: oak mouldings on the face of the fascia of a gallery, and an oak wainscot panel at a lower light-map density than the stiles over it. One cause is known: the light map has no room for more charts (`the_light_map_of_a_hall_keeps_its_detail`, `crates/ryn-scene3d/tests/scene.rs`). After you add trim or panels to the architecture, render the views (`render -- views`) and look for black faces.
- **ASTC from `sips`:** `sips -s format astc` writes the rows from the bottom up. Flip the image before the encode (`crates/ryn-scene3d/src/assets.rs`, `pack`).
- **GPU times on the host:** other work on the GPU (a browser, a scorer) makes frame times noisy.
  - Check `ioreg -r -d 1 -c IOAccelerator` ("Device Utilization %") before a measurement, and report the minimum and the median.
  - The GPU time of a command buffer includes the time that the GPU spends on the work of other processes. At high load, single slow frames come and go at random. Run a recorded run again before you take a single slow frame for a defect of the frame.
  - The load of the host changes within an hour. Do not compare a run with a number in a document. Compare it with the older build, run in turn in the same hour (a `git worktree` with its own `CARGO_TARGET_DIR`).
  - Do not compile or run other CPU work during a measurement, and check the CPU of other processes too (`ps -Ao pcpu,comm -r`). The CPU and the GPU of the M5 share their power: a `cargo build` during a run makes the frames slower.
- **Pass times:** Read the doc comment of `Renderer::set_pass_timing` of the Metal renderer (`crates/ryn-render3d/src/metal_backend/renderer.rs`) before you compare two runs. It tells which times of a render pass you can compare.
- **Packed assets in a measurement:** the knob `READWYN_LIBRARY3D_ASSETS=.tools/library3d` (`docs/build-and-test.md`, "The developer knobs": the examples of `ryn-scene3d` read it in every profile, the app only with the knobs) has no `packed/` folder. The scene then decodes the source images into RGBA8, and the runs take more GPU time and memory than the app. To measure as the app draws, pack the textures (`cargo run --release -p ryn-scene3d --example render -- pack target/library3d-packed`) and give a folder with `models` and `packed` (`target/l3d-bundle` links both). `render -- pack OUT` writes the files into `OUT/packed/`: link `packed` to that folder, not to `OUT`. With the link one level too high, the scene finds no packed file.
- **The cache of large blocks in a measurement of memory:** the app runs with `MallocLargeCache=0` from the `LSEnvironment` of `macos/Info.plist`. Only a launch through LaunchServices (`open`, the Dock, Finder) applies it. A binary started directly (a test binary, `cargo run`) keeps freed large blocks, unless the caller sets the variable (`tools/readwyn-vm` passes it itself). The doc comment of `the_app_starts_without_the_cache_of_large_blocks` (`crates/ryn-app/tests/bundle.rs`) gives the figures. Set `MallocLargeCache=0` for a measurement of memory.
- **Swizzle:** a texture descriptor with a swizzle (`setSwizzle:`) must not have `MTLTextureUsageRenderTarget`: the validation of the descriptor aborts the process. The blit that makes the mipmaps does not need it.
- **The paravirtual driver after a full chunk:** the Metal driver of a VM (`AppleParavirtGPUMetalIOGPUFamily`) writes the commands of a pass to chunks of 128 KB.
  - It aborts with "Assertion failed: (_currentStorage[APVResourceClassCommandBuffer].currentOffset), function -[AppleParavirtCommandBuffer endCurrentChunk]" if a pass ends with fewer than 8 bytes left in its chunk and another pass (render, compute, or blit) follows in the same command buffer.
  - The cause is proved. `commitEncoder` keeps the write offset of the old chunk. The first request of the next pass (8 bytes) tests the new empty chunk against that old offset. `split` then ends the empty chunk.
  - `crates/ryn-render3d/tests/frame_commands.rs` shows it: 0 and 4 bytes left abort, 8 bytes left do not, and a new command buffer never does.
  - The report shows the abort in the next `new_render_command_encoder`, so the pass at fault is the one before it.
  - The abort depends only on the length of the command stream, so any change of the commands moves it.
  - "The command buffers of a frame" gives what the renderer does on this driver and the rule for a new pass.
  - The same defect can reach any other Metal code in a VM with a pass of more than 128 KB of commands.
  - A real GPU does not use this driver: `runbench` with `MTL_DEBUG_LAYER=1` is the check there.
  - If a recorded run in the VM has no `pass` line, read the end of `OUT/<run>-<size>.log` first.
