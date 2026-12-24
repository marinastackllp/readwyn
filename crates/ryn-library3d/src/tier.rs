use ryn_api::Library3dState;

/// The tiers grow in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    Nook,
    Home,
    Gallery,
    Hall,
}

impl Tier {
    pub const ALL: [Tier; 4] = [Tier::Nook, Tier::Home, Tier::Gallery, Tier::Hall];

    /// The stored form. Never change it.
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

    pub fn upper_limit(self) -> Option<usize> {
        match self {
            Tier::Nook => Some(200),
            Tier::Home => Some(1_200),
            Tier::Gallery => Some(5_000),
            Tier::Hall => None,
        }
    }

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

/// `previous` is the automatic tier of the last visit, `None` for the first visit.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TierChoice {
    #[default]
    Automatic,
    /// Shown only if it is larger than the automatic tier, so that the 3D library always holds
    /// every book.
    Chosen(Tier),
}

pub fn tier_choices(automatic: Tier) -> impl Iterator<Item = Tier> {
    Tier::ALL.into_iter().filter(move |t| *t >= automatic)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierState {
    pub automatic: Tier,
    pub shown: Tier,
}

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
    pub state: TierState,
    pub change: Option<TierChange>,
}

pub fn decide_tier(count: usize, previous: Option<TierState>, choice: TierChoice) -> TierDecision {
    let automatic = automatic_tier(count, previous.map(|p| p.automatic));
    let shown = match choice {
        TierChoice::Automatic => automatic,
        TierChoice::Chosen(chosen) => chosen.max(automatic),
    };
    let change = previous.and_then(|p| {
        let outgrown = automatic > p.shown;
        // A shown tier above the automatic one is a choice, so fewer books do not end it.
        let shrank = p.shown == p.automatic && shown < p.shown;
        (outgrown || shrank).then_some(TierChange {
            from: p.shown,
            to: shown,
        })
    });
    TierDecision {
        state: TierState { automatic, shown },
        change,
    }
}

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

pub fn chosen_larger(stored: &Library3dState, automatic: Tier) -> Option<Tier> {
    match tier_choice(stored) {
        TierChoice::Chosen(tier) if tier > automatic => Some(tier),
        _ => None,
    }
}

#[cfg(test)]
#[path = "tier_tests.rs"]
mod tests;
