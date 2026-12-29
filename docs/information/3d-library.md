# The 3D library and its renderer

Read this file if you change the 3D library: its rooms, books, assets, movement, or screen, or the renderer and its shaders.

The 3D library shows the books of a library in rooms that the user walks through, in one of four tiers (`Tier`). macOS, Linux, and Windows have it. Its code has these parts:

- `crates/ryn-library3d` holds the rules, with no UI and no GPU: the tiers (`src/tier.rs`), the order, the genres, the layout (`src/layout/`), and the movement (`src/movement/`).
- `crates/ryn-scene3d` turns the layout into a scene: the meshes, the assets, and the light. `src/build/` makes the rooms and the furniture. `examples/render.rs` renders views without the app.
- `crates/ryn-render3d` is the renderer, with a Metal and a wgpu backend.
- `crates/ryn-spines` reads the books, the spine images, and the covers from the store.
- `crates/ryn-view/src/library3d/` holds the state of the screen. `crates/ryn-ui/src/library3d/` draws it and takes the input.

For a change of a room, open `crates/ryn-library3d/src/layout/mod.rs` first. For a change of the screen, open `crates/ryn-ui/src/library3d/mod.rs` first.

To measure the frame rate or the GPU time, read `docs/information/performance.md`. Each function of the 3D library needs the keyboard and a screen reader: `docs/information/accessibility.md`.

## Personal data and images in git

- The 22 books and covers that `prototypes/library-3d` shows are personal data of the owner, from the owner's Kobo and calibre library. Never commit them, a copy of them, or a screenshot that shows them: the repository is public. They stay in `.design-cache/spines/data/`. `.gitignore` does not name `.design-cache/`, so a new clone does not ignore it.
- Write the trial screenshots and the trial scores of the 3D library in the app (`render -- views`, `ryn-realism score`) to `.design-cache/scene3d/`. Never commit them. Commit only a new baseline in `crates/ryn-scene3d/realism/scores.json`.

## What the 3D library is for

- The 3D library is for browsing and reading, not for editing. Do not add controls that set the status, the rating, or the shelves of a book. Those controls belong to the book screen, which the user can open from a book there.
- The 3D library makes no sound except the optional cues of the shelf navigation (`crates/ryn-ui/src/library3d/cues.rs`). Do not add other sound: it is outside the scope.
- The plan, the ceiling, the furniture, and the lamps are original. Do not model a room, a piece of furniture, or a lamp on a real building or on the work of a real designer. Do not name a real architect or designer in the app.

## Frame rate, input, and memory

- Each skipped display refresh is a defect to repair. The frame rate must match the display (60 or 120 frames per second) at every window size, up to full screen on a 5K display. This holds during each movement, a read at a table, the entry to a new room, the fill of the spine titles, and the first view of a thing.
- The smoothness target includes the slowest Mac that Readwyn supports and a 120 Hz display. A check of it covers each tier at 10,000 books or at the largest number of books of the tier, and each floor of the grand hall.
- The picture must answer mouse and key input no later than the next frame.
- A 30-minute walk must not lower the frame rate or raise the memory. The PASS of `tools/readwyn-vm 3d-soak` covers only missed frames and GPU time. Compare the memory of the two printed lines yourself.

## Change a room or its furniture

- The owner decided that the 3D library has bays only for its books and their spare space. Do not fill free walls with empty shelves: use prints, plants, and furniture.
- If you add trim or panels to the architecture (`crates/ryn-scene3d/src/build/`), run the example `render -- views` of `ryn-scene3d` and look for black faces. A new light-mapped box can turn a face that it touches black in the bake. No test finds each case: `the_light_map_of_a_hall_keeps_its_detail` covers only a light map without room for more charts.
- If you place furniture in a reading room (`reading_room` in `crates/ryn-library3d/src/layout/rooms.rs`), keep the two lines 2 m left and right of the middle of the room clear in its front part. `HallShape::room_exit` puts fixed way-points there. If a solid covers a way-point, the camera glides through the solid. `glides_pass_through_no_solid` starts glides at some of the places to read, not in each room.

## Realism scores

- `crates/ryn-scene3d/realism/scores.json` is the realism baseline of the app. Compare new scores with it: `cargo run -q --release -p ryn-realism -- check NEW.json crates/ryn-scene3d/realism/scores.json`. If a change makes the 3D library more realistic, put its new scores (3 runs for each screenshot) into this file in the same change. No automatic check compares or updates the scores.

## Books: genre, spines, and paper slips

- Do not store the automatic genre of a book in the log or the cache. Store only the choice of the user (`Event::SectionChosen`). The app computes the automatic genre at each read (`ryn_library3d::automatic_genre`, `Classifier`), so a change of `genre-terms.txt` or of the rules reaches every book at once.
- Readwyn does not download or generate spine images: `ryn-spines` uses only the chosen image, the book file, and the cover. Public cover sources offer only front covers of mainstream books. Local image models are too large (2 to 34 GB), are too slow (3 to 180 s per image on an M-series Mac), and spoil the text.
- Do not make the paper slips longer than the present 16 to 22 mm above the book (`marker_box` in `crates/ryn-render3d/shaders/scene.metal` and `crates/ryn-render3d/shaders/wgsl/scene.wgsl`). At 20 to 28 mm, the slips looked like loose tabs above the shelf, not like part of a book.

## Assets and their upload

- The owner decided that the app packages carry no asset of the 3D library, and that the app downloads the files that a library needs. The reason is size: the assets were 315 MB of an app of 467 MB.
- No script uploads the materials that `render -- publish OUT` writes. Send each file of `OUT/library3d/` with its own request: `PUT https://api.cloudflare.com/client/v4/accounts/<account>/r2/buckets/readwyn-downloads/objects/library3d/<sha256>`, with the header `Cache-Control: public, max-age=31536000, immutable`. `infrastructure/pulumi -C infrastructure/landing-page config get cloudflare:apiToken` gives the API token. Skip a key that the bucket already has.

## The renderer

`crates/ryn-render3d` draws the 3D library. It knows no GPUI and no business logic: a caller gives it a `Scene` and, for each image, a `Frame`. Start with the module doc of `crates/ryn-render3d/src/lib.rs`, then `src/renderer/` (the CPU work of both backends) and `src/light/` (the bake).

- `src/metal_backend/` is the backend on macOS. Its shaders are `shaders/*.metal`.
- `src/wgpu_backend/` is the backend on Linux (Vulkan) and Windows (DirectX 12, then Vulkan). Its shaders are `shaders/wgsl/`.

`crates/ryn-scene3d` builds the scene and reads the assets. `crates/ryn-ui/src/library3d/gpu.rs` connects the renderer to the app. `crates/ryn-render3d-demo` is a small window for the renderer alone. The tests of the image and the passes are in `crates/ryn-render3d/tests/`.

### Change a shader

- If you change a number or a formula in a Metal shader of `crates/ryn-render3d/shaders/`, make the same change in its translation in `shaders/wgsl/`, and the reverse. The test `the_shaders_of_metal_and_of_wgsl_agree_on_their_numbers` compares only the named constants that both languages have and the numbers of `book_shape`. It does not see other literals or changed logic.
- In the shaders of `crates/ryn-render3d/shaders/wgsl`, never assign to a component of a local vector or array through a computed index. FXC, the DirectX 12 shader compiler of Windows, rejects it with error X3500. Build the value with `select`. Storage and workgroup buffers accept such an assignment.
- `crates/ryn-render3d/tests/checks/wgsl.rs` checks the shaders only with naga, so it does not find an error of FXC. A bake kernel compiles at its first use in a bake, and the FXC message appears only in `LightStatus::Failed`. If you change `bake.wgsl`, only a run of `crates/ryn-render3d/tests/checks/light.rs` in the Windows VM shows such an error. The owner decides about that run (`docs/information/process.md`, "Decisions of the owner"): name it in your report.

### Check the Metal backend

- A pass in the macOS VM is no proof for three paths of `crates/ryn-render3d/src/metal_backend/`: memoryless targets, the tone map in tile memory, and the hardware tracer of the bake. The paravirtual GPU of the VM reports no Apple GPU family and no Metal ray tracing, so a run there never uses them. `the_software_tracer_gives_the_light_of_metal_ray_tracing` compares the software tracer with itself there. If you change one of these paths, run it on a real Apple GPU.
- The macOS VM uses its own Metal driver, so a run there does not check the Metal calls for a real GPU. For that check, run the example `runbench` of `ryn-scene3d` on a real Mac with `MTL_DEBUG_LAYER=1`.
- If a process in the macOS VM aborts in `-[AppleParavirtCommandBuffer endCurrentChunk]`, the crash report names the encoder of the next pass, but the pass before it is at fault: its commands ended at the edge of a 128 KB chunk of the driver. In `ryn-render3d`, check that this pass calls `FrameCommands::cut`. Any other Metal code with a pass of more than 128 KB of commands can hit the same defect. An unrelated change of the commands can start or hide the abort.

### Show the demo window in the macOS VM

`tools/readwyn-vm` has no subcommand for the window of `render3d-demo`. Do these steps:

1. Build `ryn-render3d-demo` on the Mac, and run `tools/readwyn-vm up`.
2. Copy the binary to `/tmp/render3d-demo` in the guest with `tart exec -i readwyn-vm`.
3. In a guest shell, run `chmod +x` and `codesign -f -s -` on the binary.
4. In the guest shell, run `launchctl asuser $(id -u admin) env RENDER3D_DEMO_WINDOW=1 RENDER3D_DEMO_SECONDS=20 /tmp/render3d-demo`.
5. Capture the window with `tools/readwyn-vm shot OUT.png`.

### Measure CPU cost in a test on Linux

- If a test on Linux measures CPU cost while the 3D renderer draws, use `ryn_test_rules::cpu::thread_cpu_time`, or skip the measure. Lavapipe draws on all CPUs of the guest, so a wall-clock time also counts the wait for a free CPU.
