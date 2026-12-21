# gpui_media 0.2.2 with the Readwyn patch

This folder is gpui_media 0.2.2 from crates.io (Apache-2.0, see `LICENSE-APACHE`) with one change. The workspace uses it through `[patch.crates-io]` in the root `Cargo.toml`. GPUI 0.2.2 (`vendor/gpui`) takes it on macOS.

## The change: core-foundation 0.10 without a fixed patch version

gpui_media 0.2.2 takes `core-foundation` as `=0.10.0` on macOS. `nusb` 0.2.5, the USB library of `mtp-rs` (`crates/ryn-mtp`, the MTP e-readers), needs `^0.10.1`. Cargo resolves the dependencies of every system in one `Cargo.lock`, so no version satisfied both. The patch takes `0.10` (`Cargo.toml`), and the workspace builds `core-foundation` 0.10.1, a patch release of 0.10.0 with the same API. `vendor/gpui/READWYN.md` has the same change for GPUI.

The changed file is `Cargo.toml`. The change carries a comment that starts with "Readwyn:".
