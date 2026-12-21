# xattr 0.2.3 with the Readwyn patch

This folder is xattr 0.2.3 from crates.io (MIT OR Apache-2.0, see `LICENSE-MIT` and `LICENSE-APACHE`) with one change. The workspace uses it through `[patch.crates-io]` in the root `Cargo.toml`. GPUI reaches it through `gpui_http_client` and `zed-async-tar`, which asks for xattr 0.2.

## The change: the error of a missing attribute on Linux

xattr 0.2.3 takes `ENOATTR` from libc on Linux, Android, and macOS. Linux has no `ENOATTR`: the error of a missing attribute is `ENODATA`. libc 0.2.190 has no alias of `ENOATTR` for Linux, so xattr 0.2.3 does not build for Linux (`docs/platforms/linux.md`).

The patch takes `ENODATA` on Linux and Android, and `ENOATTR` on the other systems. macOS builds the same code as before.

The changed file is `src/sys/mod.rs`. The change carries a comment that starts with "Readwyn:".

`src/sys/linux_macos/macos.rs` also writes `u32` for the deprecated alias `libc::uint32_t`. A dependency from the registry builds with its warnings capped; a path dependency does not, and the compiler warned about the alias.
