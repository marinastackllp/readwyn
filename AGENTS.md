# Readwyn

Readwyn is an e-book app in Rust, with a GPUI interface, for macOS, Linux, and Windows. The crates are in `crates/`, the tools in `tools/`.

Each commit moves the repository toward the five rules of `north-star.md`, or keeps it as near to them as it was. Read them before you start.

Before you finish: `cargo fmt --all`, `cargo clippy` of each crate that you changed gives no warning, and the tests of each crate that you changed pass. Never set `RYN_WINDOW_TESTS` or `RYN_CAPTURE` on the host: those targets open windows.

One home for each helper: before you write a helper, find its home (`docs/architecture.md`). Do not write a private copy.

To find the code of a feature, read `docs/map.md`: it names the places of each feature in each layer, and the search of the production code. `docs/architecture.md`, "The crates", gives the job and the dependencies of each crate.

A fault that a person finds gets a test and a note in the change of its fix: `docs/process.md`, "A fault that a person finds".

This repository is public, or becomes public: treat each commit as public. `docs/process.md`, "Before a commit", gives what never goes into a commit. The private files are in the private repository (`docs/build-and-test.md`, "The private files").
