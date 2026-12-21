//! The accent icons on readwyn.com (`docs/storage.md`, "Accent icons"): the `Assets.car`
//! of each accent but Cobalt. Each icon is about 1.6 MB.
//! `cargo run --release -p ryn-make-brand -- publish-icons OUT` writes this file: do not edit it.

use crate::accent_icons::IconFile;

pub(crate) const ICONS: &[IconFile] = &[
    IconFile {
        accent: "mint",
        size: 1672920,
        sha256: "558856c780945ee2ed757ffd7e0cd19f3475597e52b371e8da7cb4ea08b415e9",
    },
    IconFile {
        accent: "ember",
        size: 1620472,
        sha256: "b3736f5c24695ee41c6f3514c4aeff73009307e7c00cf5fd12f2475da5213885",
    },
    IconFile {
        accent: "lime",
        size: 1606680,
        sha256: "6ddafe8e205782a458ae5ed5b374556ce1d5c9c12254c37ec38f8803f55b70cc",
    },
    IconFile {
        accent: "magenta",
        size: 1608152,
        sha256: "1d9038c66ddca3d9aa2998667eb35d75f58b646b278ac2f9b696353e58002f2e",
    },
];
