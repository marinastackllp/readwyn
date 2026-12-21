//! The tier of a 3D library: the space that holds its books (`docs/library/3d.md`,
//! "The tiers").

use ryn_api::Library3dState;

/// The space of a 3D library. The tiers grow in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    /// 1 to 200 books: a small room with one bookcase.
    Nook,
    /// 201 to 1,200 books: a room with a whole wall of shelving.
    Home,
    /// 1,201 to 5,000 books: a long room with shelving along both walls.
    Gallery,
    /// 5,001 books and more: a tall hall with book rooms on both sides.
    Hall,
}

impl Tier {
    pub const ALL: [Tier; 4] = [Tier::Nook, Tier::Home, Tier::Gallery, Tier::Hall];

    /// The stored form of the tier. Never change it.
    pub fn id(self) -> &'static str {
        match self {
            Tier::Nook => "nook",
            Tier::Home => "home",
            Tier::Gallery => "gallery",
            Tier::Hall => "hall",
        }
    }

    pub fn from_id(id: &str) -> Option<Tier> {
        Tier::ALL.into_iter().find(|t| t.id() == id)
    }

    /// The name that the top bar and Settings show.
    pub fn label(self) -> &'static str {
        match self {
            Tier::Nook => ryn_text::text!("library3d-tier-nook"),
            Tier::Home => ryn_text::text!("library3d-tier-home"),
            Tier::Gallery => ryn_text::text!("library3d-tier-gallery"),
            Tier::Hall => ryn_text::text!("library3d-tier-hall"),
        }
    }

    pub fn lower_limit(self) -> usize {
        match self {
            Tier::Nook => 1,
            Tier::Home => 201,
            Tier::Gallery => 1_201,
            Tier::Hall => 5_001,
        }
    }

    /// The largest number of books of the range of the tier. The grand hall has no limit.
    pub fn upper_limit(self) -> Option<usize> {
        match self {
            Tier::Nook => Some(200),
            Tier::Home => Some(1_200),
            Tier::Gallery => Some(5_000),
            Tier::Hall => None,
        }
    }

    /// The tier whose range holds `count` books. A library without books gets the nook.
    pub fn for_count(count: usize) -> Tier {
        Tier::ALL
            .into_iter()
            .find(|t| t.upper_limit().is_none_or(|max| count <= max))
            .unwrap_or(Tier::Hall)
    }

    fn below(self) -> Option<Tier> {
        match self {
            Tier::Nook => None,
            Tier::Home => Some(Tier::Nook),
            Tier::Gallery => Some(Tier::Home),
            Tier::Hall => Some(Tier::Gallery),
        }
    }
}

/// The automatic tier of a library of `count` books whose automatic tier was `previous`
/// at the last visit (`None` for the first visit).
///
/// - The library moves up as soon as it has more books than its tier holds: to the tier
///   whose range holds `count`, also over more than one tier (an import of many books).
/// - The library moves down one tier while it has at least 10 % fewer books than the
///   lower limit of its tier (`count < 0.9 × lower limit`). It stops at the first tier
///   where that is not true, or at the tier whose range holds `count`.
///
/// The lower limits are 201, 1,201, and 5,001, so a library moves down from the home
/// library at 180 books, from the gallery library at 1,080, and from the grand hall at
/// 4,500. A gallery library of 1,150 books stays a gallery library.
pub fn automatic_tier(count: usize, previous: Option<Tier>) -> Tier {
    let range = Tier::for_count(count);
    let Some(mut tier) = previous else {
        return range;
    };
    if range >= tier {
        return range;
    }
    while tier > range && count * 10 < tier.lower_limit() * 9 {
        match tier.below() {
            Some(below) => tier = below,
            None => break,
        }
    }
    tier
}

/// The choice of Settings › Libraries for one library ("3D library").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TierChoice {
    #[default]
    Automatic,
    /// A tier that the user chose. The 3D library shows it only if it is larger than the
    /// automatic tier, so that it always holds every book.
    Chosen(Tier),
}

/// The choices that Settings offers for a library whose automatic tier is `automatic`:
/// that tier and each larger one.
pub fn tier_choices(automatic: Tier) -> impl Iterator<Item = Tier> {
    Tier::ALL.into_iter().filter(move |t| *t >= automatic)
}

/// What the app keeps for each library between visits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierState {
    /// The automatic tier, which the next visit needs for the move down.
    pub automatic: Tier,
    pub shown: Tier,
}

/// A change of tier that the number of books caused, for the card of the first visit
/// after the change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierChange {
    pub from: Tier,
    pub to: Tier,
}

impl TierChange {
    pub fn grew(&self) -> bool {
        self.to > self.from
    }

    pub fn message(&self) -> String {
        if self.grew() {
            ryn_text::text!(
                "library3d-tier-grew",
                from = self.from.id(),
                to = self.to.id()
            )
        } else {
            ryn_text::text!("library3d-tier-shrank", to = self.to.id())
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierDecision {
    /// What the app keeps for the next visit. `state.shown` is the tier to show.
    pub state: TierState,
    /// The change since the last visit, if the number of books changed the tier that the
    /// 3D library shows. A change of the user's choice gives no card.
    pub change: Option<TierChange>,
}

/// The tier to show for a library of `count` books. `previous` is the state of the last
/// visit (`None` for the first visit); `choice` is the choice of Settings.
pub fn decide_tier(count: usize, previous: Option<TierState>, choice: TierChoice) -> TierDecision {
    let automatic = automatic_tier(count, previous.map(|p| p.automatic));
    let shown = match choice {
        TierChoice::Automatic => automatic,
        TierChoice::Chosen(chosen) => chosen.max(automatic),
    };
    let change = previous.and_then(|p| {
        (p.shown != shown && p.automatic != automatic).then_some(TierChange {
            from: p.shown,
            to: shown,
        })
    });
    TierDecision {
        state: TierState { automatic, shown },
        change,
    }
}

/// What one visit of the 3D library of a library shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visit {
    pub tier: Tier,
    pub stored: Library3dState,
    pub change: Option<TierChange>,
}

pub fn tier_choice(stored: &Library3dState) -> TierChoice {
    stored
        .chosen
        .as_deref()
        .and_then(Tier::from_id)
        .map_or(TierChoice::Automatic, TierChoice::Chosen)
}

/// The visit of a library of `books` books, whose stored state is `stored`
/// (`docs/library/3d.md`, "The tier of a library").
pub fn visit(books: usize, stored: &Library3dState) -> Visit {
    let previous = match (
        stored.automatic.as_deref().and_then(Tier::from_id),
        stored.shown.as_deref().and_then(Tier::from_id),
    ) {
        (Some(automatic), Some(shown)) => Some(TierState { automatic, shown }),
        _ => None,
    };
    let decision = decide_tier(books, previous, tier_choice(stored));
    Visit {
        tier: decision.state.shown,
        stored: Library3dState {
            chosen: stored.chosen.clone(),
            automatic: Some(decision.state.automatic.id().to_owned()),
            shown: Some(decision.state.shown.id().to_owned()),
        },
        change: decision.change,
    }
}

pub fn automatic_of(books: usize, stored: &Library3dState) -> Tier {
    visit(books, stored)
        .stored
        .automatic
        .as_deref()
        .and_then(Tier::from_id)
        .unwrap_or(Tier::Nook)
}

/// The tier that the user chose, if it is larger than the automatic tier `automatic`: a
/// smaller tier would not hold every book.
pub fn chosen_larger(stored: &Library3dState, automatic: Tier) -> Option<Tier> {
    match tier_choice(stored) {
        TierChoice::Chosen(tier) if tier > automatic => Some(tier),
        _ => None,
    }
}

#[cfg(test)]
#[path = "tier_tests.rs"]
mod tests;
