//! The business logic of the 3D library (`docs/library/3d.md`). It has no UI and no GPU
//! dependency.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod capacity;
pub mod fold;
pub mod genre;
pub mod ground;
pub mod layout;
pub mod materials;
mod materials_table;
pub mod movement;
pub mod names;
pub mod order;
pub mod physical;
pub mod rng;
pub mod search;
pub mod signs;
pub mod spine;
pub mod tier;

pub use genre::{Classifier, automatic_genre, primary_genre};
pub use layout::Library3d;
pub use names::surname;
pub use spine::cover_color;
pub use tier::{Tier, TierChoice, TierState, decide_tier};
