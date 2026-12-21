//! The scale of a rating (`docs/features.md`, "Reads and ratings"): the library keeps a
//! rating in quarter stars, 1 to 20. 15 is 3¾ stars. The records of the log, the protocol,
//! the cache (`books.rating`, `reads.rating`, `service_base.rating`), and the rules of the
//! smart shelves count quarter stars too; only the boundaries convert: calibre counts half
//! stars; Kobo and Kindle count whole stars. Goodreads takes and gives quarter stars (`docs/library/sync-services.md`, "Facts of the Goodreads API").
//!
//! This module is the one home of the conversions between the scales.

/// The quarter stars of one star.
pub const QUARTERS: u8 = 4;

/// The highest rating: 5 stars.
pub const MAX: u8 = 5 * QUARTERS;

/// A rating of the library: 1 to [`MAX`] quarter stars.
pub fn is_valid(quarters: u8) -> bool {
    (1..=MAX).contains(&quarters)
}

/// The quarter stars of a rating in half stars (calibre): 7 is 3½ stars, 14 quarter
/// stars.
pub fn from_half_stars(half_stars: u8) -> u8 {
    half_stars.saturating_mul(2)
}

/// The quarter stars of a rating in whole stars (a Kobo, a Kindle).
pub fn from_whole_stars(stars: u8) -> u8 {
    stars.saturating_mul(QUARTERS)
}

/// The half stars of a rating, for a scale without quarters. A quarter rounds up: 3¼ and
/// 3½ stars are 3½ stars, 3¾ stars are 4 stars.
pub fn half_stars_up(quarters: u8) -> u8 {
    quarters.div_ceil(2)
}

/// The whole stars of a rating, for a device. A part of a star rounds up: 3¼ stars are 4.
pub fn whole_stars_up(quarters: u8) -> u8 {
    quarters.div_ceil(QUARTERS)
}

/// The rating of a number of stars with a fraction ("3.75" of Goodreads, "3.5" of the
/// command line), if the number is a whole number of quarter stars from ¼ to 5.
pub fn from_stars(stars: f64) -> Option<u8> {
    let quarters = stars * f64::from(QUARTERS);
    (quarters.is_finite() && quarters.fract() == 0.0 && (1.0..=f64::from(MAX)).contains(&quarters))
        .then_some(quarters as u8)
}

/// The rating as a number of stars with a fraction, without a zero at the end: "4",
/// "3.5", "3.75". Goodreads takes this form (`review[rating]`).
pub fn stars_number(quarters: u8) -> String {
    let whole = quarters / QUARTERS;
    match quarters % QUARTERS {
        0 => whole.to_string(),
        1 => format!("{whole}.25"),
        2 => format!("{whole}.5"),
        _ => format!("{whole}.75"),
    }
}

/// The part of a star after the whole stars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    None,
    Quarter,
    Half,
    ThreeQuarters,
}

impl Part {
    /// The fraction sign: "", "¼", "½", "¾". The sign is the same in each language.
    pub fn sign(self) -> &'static str {
        match self {
            Part::None => "",
            Part::Quarter => "¼",
            Part::Half => "½",
            Part::ThreeQuarters => "¾",
        }
    }

    /// The name of the part, for the variants of a text of `locales/`: `no`, `quarter`,
    /// `half`, `three-quarters`.
    pub fn key(self) -> &'static str {
        match self {
            Part::None => "no",
            Part::Quarter => "quarter",
            Part::Half => "half",
            Part::ThreeQuarters => "three-quarters",
        }
    }
}

/// The whole stars of a rating and the part of the next star: 15 is 3 and ¾.
pub fn split(quarters: u8) -> (u8, Part) {
    let part = match quarters % QUARTERS {
        0 => Part::None,
        1 => Part::Quarter,
        2 => Part::Half,
        _ => Part::ThreeQuarters,
    };
    (quarters / QUARTERS, part)
}

/// The number of a rating with its fraction sign: "3¾", "4", "¼".
pub fn number_text(quarters: u8) -> String {
    match split(quarters) {
        (0, Part::None) => "0".to_owned(),
        (0, part) => part.sign().to_owned(),
        (whole, part) => format!("{whole}{}", part.sign()),
    }
}

/// The fill of each of the five stars of a rating, in quarters of a star: 15 gives
/// `[4, 4, 4, 3, 0]`. No rating gives five empty stars.
pub fn fills(rating: Option<u8>) -> [u8; 5] {
    let quarters = rating.unwrap_or(0).min(MAX);
    std::array::from_fn(|i| {
        let before = i as u8 * QUARTERS;
        quarters.saturating_sub(before).min(QUARTERS)
    })
}

/// The rating that a click on star `star` (1 to 5) sets, from the place of the click
/// across the star: `x` is 0.0 at the left edge and 1.0 at the right edge. The star has
/// four parts of the same width: a click in its first quarter sets ¼ of the star, in its
/// last quarter the whole star.
pub fn for_click(star: u8, x: f32) -> u8 {
    let star = star.clamp(1, 5);
    let part = if x.is_finite() {
        ((x.clamp(0.0, 1.0) * f32::from(QUARTERS)).floor() as u8 + 1).min(QUARTERS)
    } else {
        QUARTERS
    };
    (star - 1) * QUARTERS + part
}

#[cfg(test)]
#[path = "rating_tests.rs"]
mod tests;
