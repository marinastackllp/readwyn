use crate::tier::Tier;

/// The version of the layout of the downloaded folder. The server names each file by its hash, so a
/// new file never replaces an old one there.
pub const VERSION: &str = "1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialFile {
    pub path: &'static str,
    pub size: u64,
    pub sha256: &'static str,
    pub tiers: u8,
}

impl MaterialFile {
    pub fn url(&self) -> String {
        format!("https://downloads.readwyn.com/library3d/{}", self.sha256)
    }

    pub fn used_by(&self, tier: Tier) -> bool {
        self.tiers & tier_bit(tier) != 0
    }
}

pub fn tier_bit(tier: Tier) -> u8 {
    let index = Tier::ALL.iter().position(|t| *t == tier).unwrap_or(0);
    1 << index
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialSet {
    Mac,
    Linux,
}

impl MaterialSet {
    pub fn id(self) -> &'static str {
        match self {
            MaterialSet::Mac => "macos",
            MaterialSet::Linux => "linux",
        }
    }

    pub fn files(self) -> &'static [MaterialFile] {
        match self {
            MaterialSet::Mac => crate::materials_table::MAC,
            MaterialSet::Linux => crate::materials_table::LINUX,
        }
    }

    pub fn tier_files(self, tier: Tier) -> impl Iterator<Item = &'static MaterialFile> {
        self.files().iter().filter(move |f| f.used_by(tier))
    }
}

#[cfg(test)]
#[path = "materials_tests.rs"]
mod tests;
