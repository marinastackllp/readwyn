# Performance and its measurement

Read this file if you measure or improve speed, memory, size, or idle CPU, or if you write a claim about them.

This area covers the targets for speed, memory, size, and idle CPU, and the tools that measure them.

- `crates/ryn-app/tests/perf.rs` measures the app with one test library: the cold start, the switches of screens, the frame times, the idle CPU, and the memory. It opens a window, so it runs only in the macOS VM, through `tools/readwyn-vm perf`. `tools/perf-table` makes the table from its results.
- `crates/ryn-ui/tests/window.rs` checks the CPU time of a window at rest. It opens a window, so it runs only in the macOS VM: in the daily run of `tools/repair`, and through `tools/readwyn-vm test`.
- `crates/ryn-scene3d/examples/runbench.rs` plays a recorded run of the 3D library offscreen and gives the GPU time of each frame. The runs are in `crates/ryn-library3d/tests/runs/`. `tools/readwyn-vm 3d-runs` plays them in the app.
- `crates/ryn-client/src/bin/ryn-check.rs` times calls of the engine without a window.

The smoothness targets of the 3D library are in `docs/information/3d-library.md`, "Frame rate, input, and memory". `tools/readwyn-vm` needs the lease of the macOS VM: `docs/information/vm-macos.md`.

## Targets and what is not measured

- The size target of the Mac app is 50 MB installed.
- The smoothness of the 3D library was measured only on an Apple M5. No recorded run was measured on the slowest supported Mac or on a real 120 Hz display. Do not claim that the frame rate target holds there.
- The Windows VMs have no GPU, so they draw GPUI and the 3D library on the CPU (WARP). A frame time from such a VM says nothing about a real PC, and Readwyn has no measured frame times for Windows.
- The idle target of less than 1 % of a CPU also applies to Windows. To check it in the Windows VM, wait until the screen settles, then compare the `TotalProcessorTime` of the process `readwyn` at the start and the end of at least 60 s. If a new book is open, wait first until the reader has counted its pages, because that work is not idle time.

## Measure the GPU time of the 3D library

- Measure on an idle Mac. Check "Device Utilization %" of `ioreg -r -d 1 -c IOAccelerator` and the CPU load of `ps -Ao pcpu,comm -r`, and run no build meanwhile: the CPU and the GPU share their power. Report the minimum and the median. Compare only with the older build, with the runs of both builds alternated in the same hour, never with a recorded number. If a run shows a single slow frame, repeat the run before you treat it as a defect.
- For a measurement on macOS, set `READWYN_LIBRARY3D_ASSETS` to a folder that directly holds `models` and `packed`. `render -- pack OUT` of `ryn-scene3d` writes `OUT/packed/`. The checkout folder `.tools/library3d` has no `packed/` folder: a scene that reads it silently decodes the source images to RGBA8 and uses more GPU time and memory than the app.

## Measure the app and the engine

- If a screen that `crates/ryn-app/tests/perf.rs` measures uses a new `Backend` call, forward that call to `core` in `FirstLibrary`. Without the forward, the code compiles, but the screen gets the fake answer or an error and never shows its content. The measurement then ends after 60 s with `no frame showed it`.
- If you start a macOS binary directly for a measurement of memory (`cargo run`, a test binary), set `MallocLargeCache=0`. Only a launch through LaunchServices applies the `LSEnvironment` of `macos/Info.plist`. Without the variable, freed large blocks still count as memory of the process.
- Before you measure with `ryn-check health` or `ryn-check check-files`, make sure that no other `ryn-check`, app, or server runs on the same home. The first process holds the libraries, and a later `ryn-check` becomes its client: the time then includes the socket and can come from a count that the first process kept.

## Targets

The constants of `tools/perf-table/src/main.rs` decide a miss. A test compares them with this list.

- Every frame takes 16.7 ms or less while scrolling or turning pages.
- Every screen switch, filter, sort, library switch, and find finishes in 100 ms or less, also with 10,000 books.
- Idle CPU is below 1 % on every screen.
- Memory does not grow with the number of books: a value over 1.5 times the value with 100 books is a miss.
- RSS after 3 visits of every screen is within 5 % of RSS after the first visit.
