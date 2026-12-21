//! The materials of the 3D library as a download (`docs/library/3d.md`, "Assets"): the
//! textures and the models that the scenes of each tier use. The app downloads the files of
//! the tier of a library from downloads.readwyn.com, each file by the SHA-256 of its data. A
//! larger or a smaller library later downloads only its files that are not on this computer
//! yet.

use crate::tier::Tier;

/// The version of the layout of the downloaded folder (`<app support>/3D Library/<version>/`).
/// The server names each file by its hash ([`MaterialFile::url`]), so a new file never
/// replaces an old one there.
pub const VERSION: &str = "1";

/// One file of a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialFile {
    /// The path under the folder of the assets, with `/`.
    pub path: &'static str,
    pub size: u64,
    pub sha256: &'static str,
    /// The tiers whose scenes use the file: one bit for each tier ([`tier_bit`]).
    pub tiers: u8,
}

impl MaterialFile {
    /// The address of the file: the server names each file by the SHA-256 of its data. The
    /// address of a file never changes, so the cache keeps it for a year
    /// (`docs/website/site.md`, "Hosting").
    pub fn url(&self) -> String {
        format!("https://downloads.readwyn.com/library3d/{}", self.sha256)
    }

    pub fn used_by(&self, tier: Tier) -> bool {
        self.tiers & tier_bit(tier) != 0
    }
}

/// The bit of `tier` in [`MaterialFile::tiers`]: the nook 1, the home library 2, the gallery
/// 4, the hall 8.
pub fn tier_bit(tier: Tier) -> u8 {
    let index = Tier::ALL.iter().position(|t| *t == tier).unwrap_or(0);
    1 << index
}

/// A set of files: macOS reads the textures compressed for the GPU, Linux the source images
/// (`docs/engine/render3d.md`, "Linux").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialSet {
    Mac,
    Linux,
}

impl MaterialSet {
    /// The name of the set on the server and in the folder of the downloads.
    pub fn id(self) -> &'static str {
        match self {
            MaterialSet::Mac => "macos",
            MaterialSet::Linux => "linux",
        }
    }

    /// Every file of the set.
    pub fn files(self) -> &'static [MaterialFile] {
        match self {
            MaterialSet::Mac => crate::materials_table::MAC,
            MaterialSet::Linux => crate::materials_table::LINUX,
        }
    }

    /// The files that the scenes of `tier` use.
    pub fn tier_files(self, tier: Tier) -> impl Iterator<Item = &'static MaterialFile> {
        self.files().iter().filter(move |f| f.used_by(tier))
    }
}

#[cfg(test)]
#[path = "materials_tests.rs"]
mod tests;
