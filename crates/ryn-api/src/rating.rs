//! A rating is in quarter stars, 1 to 20, in the log, the protocol, the cache, and the rules of the
//! smart shelves. Only the boundaries (calibre, Kobo, Kindle, Goodreads) convert, with the
//! functions of this module.

pub const QUARTERS: u8 = 4;

pub const MAX: u8 = 5 * QUARTERS;

pub fn is_valid(quarters: u8) -> bool {
    (1..=MAX).contains(&quarters)
}

pub fn from_half_stars(half_stars: u8) -> u8 {
    half_stars.saturating_mul(2)
}

pub fn from_whole_stars(stars: u8) -> u8 {
    stars.saturating_mul(QUARTERS)
}

pub fn half_stars_up(quarters: u8) -> u8 {
    quarters.div_ceil(2)
}

pub fn whole_stars_up(quarters: u8) -> u8 {
    quarters.div_ceil(QUARTERS)
}

pub fn from_stars(stars: f64) -> Option<u8> {
    let quarters = stars * f64::from(QUARTERS);
    (quarters.is_finite() && quarters.fract() == 0.0 && (1.0..=f64::from(MAX)).contains(&quarters))
        .then_some(quarters as u8)
}

/// Goodreads takes this form (`review[rating]`): "4", "3.5", "3.75".
pub fn stars_number(quarters: u8) -> String {
    let whole = quarters / QUARTERS;
    match quarters % QUARTERS {
        0 => whole.to_string(),
        1 => format!("{whole}.25"),
        2 => format!("{whole}.5"),
        _ => format!("{whole}.75"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    None,
    Quarter,
    Half,
    ThreeQuarters,
}

impl Part {
    pub fn sign(self) -> &'static str {
        match self {
            Part::None => "",
            Part::Quarter => "¼",
            Part::Half => "½",
            Part::ThreeQuarters => "¾",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Part::None => "no",
            Part::Quarter => "quarter",
            Part::Half => "half",
            Part::ThreeQuarters => "three-quarters",
        }
    }
}

pub fn split(quarters: u8) -> (u8, Part) {
    let part = match quarters % QUARTERS {
        0 => Part::None,
        1 => Part::Quarter,
        2 => Part::Half,
        _ => Part::ThreeQuarters,
    };
    (quarters / QUARTERS, part)
}

pub fn number_text(quarters: u8) -> String {
    match split(quarters) {
        (0, Part::None) => "0".to_owned(),
        (0, part) => part.sign().to_owned(),
        (whole, part) => format!("{whole}{}", part.sign()),
    }
}

pub fn fills(rating: Option<u8>) -> [u8; 5] {
    let quarters = rating.unwrap_or(0).min(MAX);
    std::array::from_fn(|i| {
        let before = i as u8 * QUARTERS;
        quarters.saturating_sub(before).min(QUARTERS)
    })
}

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
