//! The buffer and texture indices of the Metal shaders (`shaders/common.h`).

pub const VERTICES: u64 = 0;
pub const INSTANCES: u64 = 1;
pub const FRAME: u64 = 2;
pub const BOOK_DRAW: u64 = 3;
pub const MARKERS: u64 = 4;
pub const CONTACTS: u64 = 5;
pub const BOOK_MESH: u64 = 6;
pub const BOOK_LIST: u64 = 7;

pub const FRAG_FRAME: u64 = 0;
pub const FRAG_MATERIAL: u64 = 1;
pub const FRAG_LAMPS: u64 = 2;
pub const FRAG_POST: u64 = 3;
pub const FRAG_BOOKS: u64 = 4;
pub const FRAG_BOOK_DRAW: u64 = 5;
pub const FRAG_BOOK_LIGHT: u64 = 6;
pub const FRAG_PROBES: u64 = 7;
pub const FRAG_REFL: u64 = 8;

pub const TEX_BASE: u64 = 0;
pub const TEX_NORMAL: u64 = 1;
pub const TEX_EMISSIVE: u64 = 2;
pub const TEX_LIGHT_MAP: u64 = 3;
pub const TEX_SHADOW: u64 = 4;
pub const TEX_PREFILTERED: u64 = 5;
pub const TEX_IRRADIANCE: u64 = 6;
pub const TEX_SPINE_ATLAS: u64 = 7;
pub const TEX_COVER: u64 = 8;
pub const TEX_NOISE: u64 = 9;
pub const TEX_ORM: u64 = 10;
pub const TEX_AO: u64 = 11;
pub const TEX_REFL: u64 = 12;
pub const TEX_REFL_GRID: u64 = 13;
pub const TEX_PAGE: u64 = 14;
pub const TEX_SPINE_IMAGES: u64 = 15;
pub const TEX_SOURCE: u64 = 0;
