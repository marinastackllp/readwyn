# Performance with large libraries

`docs/engine/performance-targets.md` gives the targets. This file holds the measurements of the latest run and the method to repeat them.

## How to measure again

`tools/readwyn-vm` gives what each command does and its settings (`docs/platforms/vm-macos.md`, "Wrapper script").

1. `tools/readwyn-vm perf-libraries`
2. `tools/readwyn-vm perf OUT`
3. `cargo run --release -p ryn-perf-table -- OUT`
4. To compare two runs: `cargo run --release -p ryn-perf-table -- compare A B`

## Method

- The VM is the macOS VM `readwyn-vm` with macOS 27.2, 6 CPUs, and 12 GB of memory. The window is 1280 x 800 points. The build is the release build.
- `crates/ryn-app/tests/perf.rs` states what each row measures: its module doc and the docs of `Driver::timed`, `Driver::record_window`, `Driver::idle`, `Driver::scroll`, `Driver::visit_all`, `FRAMES`, `WAITS`, and `Results::peak_rss_mb`. The comment of Stats in `Driver::visit_all` states the two Stats rows.
- The module doc of `tools/perf-table` states when a row passes. `tools/readwyn-vm perf` states the warm-up run, `MallocLargeCache=0`, and the deletion of the Keychain items.
- One run is not a measure. In two runs of one build, single time rows can differ by a factor of 2. The first visit of a row is the least stable. Compare a build with the older build in the same hour, on a host without other load. Do not compare a build with the table below. Make two runs of each build. A row counts as clearly changed if both runs of one build are outside both runs of the other build, by more than 10 % and 5 ms, or by more than 3 % for RSS.
- A build with another schema version of the cache deletes the cache of each library that it opens, and rebuilds the cache. After a change between two such builds, make one run with `LIBRARIES=10` and discard it. That run opens every library, because it switches to each other library.

## Results

The results are of the code of 2026-12-15. Every measurement meets its target.

| Measurement | Target | Result |
|---|---|---|
| **Start** | | |
| Cold start to the first drawn library frame (ms) | – |  |
| **Screen switches: the slowest of 3 visits (ms)** | | |
| Library: grid to list | ≤ 100 | pass |
| Library: list to grid | ≤ 100 | pass |
| Open book | ≤ 100 | pass |
| Book: Highlights tab | ≤ 100 | pass |
| Book: Details tab | ≤ 100 | pass |
| Book: Overview tab | ≤ 100 | pass |
| Open reader | ≤ 100 | pass |
| Close reader | ≤ 100 | pass |
| Back to library | ≤ 100 | pass |
| Rail: Notebook | ≤ 100 | pass |
| Rail: Stats | ≤ 100 | pass |
| Rail: Stats (new count) | ≤ 100 | pass |
| Stats: Week | ≤ 100 | pass |
| Stats: Year | ≤ 100 | pass |
| Stats: All time | ≤ 100 | pass |
| Stats: Month | ≤ 100 | pass |
| Rail: Sync | ≤ 100 | pass |
| Settings | ≤ 100 | pass |
| About Readwyn | ≤ 100 | pass |
| Rail: Library | ≤ 100 | pass |
| **Filters, sorts, and status tabs: the slowest of 3 runs (ms)** | | |
| Filter: Author off | ≤ 100 | pass |
| Filter: Author on | ≤ 100 | pass |
| Filter: Language off | ≤ 100 | pass |
| Filter: Language on | ≤ 100 | pass |
| Filter: Series off | ≤ 100 | pass |
| Filter: Series on | ≤ 100 | pass |
| Filter: Shelf off | ≤ 100 | pass |
| Filter: Shelf on | ≤ 100 | pass |
| Search: "the" | ≤ 100 | pass |
| Search: cleared | ≤ 100 | pass |
| Sort: Author | ≤ 100 | pass |
| Sort: Date added | ≤ 100 | pass |
| Sort: Date added (back) | ≤ 100 | pass |
| Sort: Last read | ≤ 100 | pass |
| Sort: Percent read | ≤ 100 | pass |
| Sort: Rating | ≤ 100 | pass |
| Sort: Recent | ≤ 100 | pass |
| Sort: Title | ≤ 100 | pass |
| Status tab: All | ≤ 100 | pass |
| Status tab: All (back) | ≤ 100 | pass |
| Status tab: Did not finish | ≤ 100 | pass |
| Status tab: Next up | ≤ 100 | pass |
| Status tab: Read | ≤ 100 | pass |
| Status tab: Reading | ≤ 100 | pass |
| Status tab: To read | ≤ 100 | pass |
| **Find in the book: the slowest of 3 runs, from the call to the frame that shows the result (ms)** | | |
| Find in the book: "and the" | ≤ 100 | pass |
| Find in the book: "and" | ≤ 100 | pass |
| Find in the book: "it was in the" | ≤ 100 | pass |
| Find in the book: "it was the best of times, it was the worst of times" | ≤ 100 | pass |
| Find in the book: "of and" | ≤ 100 | pass |
| Find in the book: "of the" | ≤ 100 | pass |
| Find in the book: "of" | ≤ 100 | pass |
| Find in the book: "sherlock holmes" | ≤ 100 | pass |
| Find in the book: "the the" | ≤ 100 | pass |
| Find in the book: "the" | ≤ 100 | pass |
| Find in the book: "whale" | ≤ 100 | pass |
| Find in the book: "xyzzy" | ≤ 100 | pass |
| Find in the book: "வந்தியத்தேவன்" | ≤ 100 | pass |
| Find in the book: "中" | ≤ 100 | pass |
| **Library switches: from each library to the library of the row (ms)** | | |
| To 10 books | ≤ 100 | pass |
| To 100 books | ≤ 100 | pass |
| To 1,000 books | ≤ 100 | pass |
| To 10,000 books | ≤ 100 | pass |
| **Scrolling: one wheel event each frame for 5 s** | | |
| Grid: slowest frame (ms) | ≤ 16.7 | pass |
| Grid: 95th-percentile frame (ms) | – |  |
| Grid: frames over 16.7 ms | 0 | pass |
| Grid: slowest frame with the drawable wait (ms) | – |  |
| Grid: slowest wait for a drawable (ms) | – |  |
| Grid: CPU (% of one core) | – |  |
| List: slowest frame (ms) | ≤ 16.7 | pass |
| List: 95th-percentile frame (ms) | – |  |
| List: frames over 16.7 ms | 0 | pass |
| List: slowest frame with the drawable wait (ms) | – |  |
| List: slowest wait for a drawable (ms) | – |  |
| List: CPU (% of one core) | – |  |
| Reader, view Scroll: slowest frame (ms) | ≤ 16.7 | pass |
| Reader, view Scroll: 95th-percentile frame (ms) | – |  |
| Reader, view Scroll: frames over 16.7 ms | 0 | pass |
| Reader, view Scroll: slowest frame with the drawable wait (ms) | – |  |
| Reader, view Scroll: slowest wait for a drawable (ms) | – |  |
| Reader, view Scroll: CPU (% of one core) | – |  |
| **Page turns in the reader: 12 turns with each animation** | | |
| Slide: slowest frame (ms) | ≤ 16.7 | pass |
| Slide: frames over 16.7 ms | 0 | pass |
| Slide: slowest frame with the drawable wait (ms) | – |  |
| Slide: CPU (% of one core) | – |  |
| Cover: slowest frame (ms) | ≤ 16.7 | pass |
| Cover: frames over 16.7 ms | 0 | pass |
| Cover: slowest frame with the drawable wait (ms) | – |  |
| Cover: CPU (% of one core) | – |  |
| Fade: slowest frame (ms) | ≤ 16.7 | pass |
| Fade: frames over 16.7 ms | 0 | pass |
| Fade: slowest frame with the drawable wait (ms) | – |  |
| Fade: CPU (% of one core) | – |  |
| Curl: slowest frame (ms) | ≤ 16.7 | pass |
| Curl: frames over 16.7 ms | 0 | pass |
| Curl: slowest frame with the drawable wait (ms) | – |  |
| Curl: CPU (% of one core) | – |  |
| Flip: slowest frame (ms) | ≤ 16.7 | pass |
| Flip: frames over 16.7 ms | 0 | pass |
| Flip: slowest frame with the drawable wait (ms) | – |  |
| Flip: CPU (% of one core) | – |  |
| **Idle: 5 s on each screen after it settles** | | |
| Reader: count of the pages before the idle (ms) | – |  |
| Library (grid): CPU (%) | < 1 | pass |
| Library (grid): frames drawn | 0 | pass |
| Library (list): CPU (%) | < 1 | pass |
| Library (list): frames drawn | 0 | pass |
| Book: Overview: CPU (%) | < 1 | pass |
| Book: Overview: frames drawn | 0 | pass |
| Book: Highlights: CPU (%) | < 1 | pass |
| Book: Highlights: frames drawn | 0 | pass |
| Book: Details: CPU (%) | < 1 | pass |
| Book: Details: frames drawn | 0 | pass |
| Reader: CPU (%) | < 1 | pass |
| Reader: frames drawn | 0 | pass |
| Reader: find: CPU (%) | < 1 | pass |
| Reader: find: frames drawn | 0 | pass |
| Notebook: CPU (%) | < 1 | pass |
| Notebook: frames drawn | 0 | pass |
| Stats: CPU (%) | < 1 | pass |
| Stats: frames drawn | 0 | pass |
| Sync: CPU (%) | < 1 | pass |
| Sync: frames drawn | 0 | pass |
| Settings: CPU (%) | < 1 | pass |
| Settings: frames drawn | 0 | pass |
| About Readwyn: CPU (%) | < 1 | pass |
| About Readwyn: frames drawn | 0 | pass |
| **Memory (MB): at most 1.5 × the value of the library of 100 books** | | |
| Library (grid): RSS | ≤ 213 | pass |
| Library (list): RSS | ≤ 213 | pass |
| Book: Overview: RSS | ≤ 228 | pass |
| Book: Highlights: RSS | ≤ 231 | pass |
| Book: Details: RSS | ≤ 231 | pass |
| Reader: RSS | ≤ 259 | pass |
| Reader: find: RSS | ≤ 315 | pass |
| Notebook: RSS | ≤ 293 | pass |
| Stats: RSS | ≤ 304 | pass |
| Sync: RSS | ≤ 304 | pass |
| Settings: RSS | ≤ 307 | pass |
| About Readwyn: RSS | ≤ 309 | pass |
| Peak RSS | ≤ 487 | pass |
| **Memory after visiting every screen 3 times** | | |
| RSS after the first visit (MB) | – |  |
| RSS after the third visit (MB) | – |  |
| Growth from the first to the third visit (%) | ≤ 5 | pass |

## Known misses

- The cover cache makes some status tabs and sorts at 1,000 books 6 to 8 ms slower. The owner keeps the cover cache for its memory gain.
