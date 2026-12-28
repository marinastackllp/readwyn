use ryn_api::{
    ReadingStatus, ServiceBookState, ServiceDirection, ServiceField, ServiceLink, Timestamp,
    same_shelf,
};

use crate::{BookState, RemoteBook};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncPlan {
    pub to_service: Vec<ServiceField>,
    pub from_service: Vec<ServiceField>,
}

impl SyncPlan {
    pub fn is_empty(&self) -> bool {
        self.to_service.is_empty() && self.from_service.is_empty()
    }

    pub fn fields(&self, direction: ServiceDirection) -> &[ServiceField] {
        match direction {
            ServiceDirection::ToService => &self.to_service,
            ServiceDirection::FromService => &self.from_service,
        }
    }
}

/// `last_synced` is the last sync of this book with nothing left out.
pub fn plan(
    local: &BookState,
    local_changed_at: Option<Timestamp>,
    remote: Option<&RemoteBook>,
    last_synced: Option<Timestamp>,
    base: Option<&ServiceBookState>,
) -> SyncPlan {
    let l = local.shown();
    let Some(remote) = remote else {
        let has_data =
            l.status.is_some() || !l.shelves.is_empty() || l.rating.is_some() || l.review.is_some();
        if !has_data {
            return SyncPlan::default();
        }
        return SyncPlan {
            to_service: ServiceBookState::default().fields_that_differ(&l),
            from_service: Vec::new(),
        };
    };
    let r = remote.state.shown();
    let local_wins = local_changed_at >= remote.updated_at;
    // The service can give only the start of a long review, so a change after that start shows only
    // against the base.
    // If the service no longer has the review of the base and the library did not change later, the
    // service already got the review of the library: no change.
    let mut differ = l.fields_that_differ_on_service(&r, remote.review_cut);
    if let Some(base) = base
        && !differ.contains(&ServiceField::Review)
        && !l.same(base, &ServiceField::Review)
        && !l.same(&r, &ServiceField::Review)
        && (local_wins || base.same_on_service(&r, &ServiceField::Review, remote.review_cut))
    {
        let at = differ
            .iter()
            .position(|f| matches!(f, ServiceField::Spoilers | ServiceField::DateRead))
            .unwrap_or(differ.len());
        differ.insert(at, ServiceField::Review);
    }
    let mut out = SyncPlan::default();
    match (base, last_synced) {
        (Some(base), _) => {
            for field in differ {
                let to_service = if l.same(base, &field) {
                    false
                } else if base.same_on_service(&r, &field, remote.review_cut) {
                    true
                } else {
                    local_wins
                };
                out.push(field, to_service);
            }
        }
        (None, None) => {
            for field in differ {
                let local_has = match &field {
                    ServiceField::Edition => false,
                    ServiceField::Status => l.status.is_some(),
                    ServiceField::Shelf(name) => l.has_shelf(name),
                    ServiceField::Rating => l.rating.is_some(),
                    ServiceField::Review => l.review.is_some(),
                    ServiceField::Spoilers => l.review.is_some() || r.review.is_none(),
                    ServiceField::DateRead => l.read_at.is_some(),
                };
                out.push(field, local_has);
            }
        }
        (None, Some(last_synced)) => {
            let local_new = local_changed_at.is_some_and(|t| t > last_synced);
            let remote_new = remote.updated_at.is_some_and(|t| t > last_synced);
            let to_service = match (local_new, remote_new) {
                (false, false) => return out,
                (true, false) => true,
                (false, true) => false,
                (true, true) => local_wins,
            };
            for field in differ {
                out.push(field, to_service);
            }
        }
    }
    if l.status.is_none() {
        out.to_service.retain(|f| *f != ServiceField::Status);
    }
    let taken = if out.from_service.contains(&ServiceField::Status) {
        r.status
    } else {
        l.status
    };
    let goes = |direction, status| date_read_goes(&l, status, direction);
    if !goes(ServiceDirection::FromService, taken) {
        out.from_service.retain(|f| *f != ServiceField::DateRead);
    }
    if !goes(ServiceDirection::ToService, l.status) {
        out.to_service.retain(|f| *f != ServiceField::DateRead);
    }
    out
}

/// The library keeps a date read only for a finished read; the service keeps it on each shelf.
/// So an unread book without a date sends none: "no date" would clear the date there.
pub fn date_read_goes(
    local: &ServiceBookState,
    status: Option<ReadingStatus>,
    direction: ServiceDirection,
) -> bool {
    status == Some(ReadingStatus::Read)
        || (direction == ServiceDirection::ToService && local.read_at.is_some())
}

impl SyncPlan {
    fn push(&mut self, field: ServiceField, to_service: bool) {
        if to_service {
            self.to_service.push(field);
        } else {
            self.from_service.push(field);
        }
    }
}

const NEW_REVIEW: [ServiceField; 4] = [
    ServiceField::Rating,
    ServiceField::Review,
    ServiceField::Spoilers,
    ServiceField::DateRead,
];

pub fn status_of_new_book(sent: &[ServiceField]) -> Option<ReadingStatus> {
    sent.iter()
        .any(|f| NEW_REVIEW.contains(f))
        .then_some(ReadingStatus::Read)
}

/// When a book goes onto "read", Goodreads sets the date read if it has none. A new review puts the
/// book on "read".
pub fn links(plan: &SyncPlan, on_service: bool) -> Vec<ServiceLink> {
    let mut out = Vec::new();
    for direction in [ServiceDirection::ToService, ServiceDirection::FromService] {
        let fields = plan.fields(direction);
        let has = |f: &ServiceField| fields.contains(f);
        let mut groups: Vec<Vec<ServiceField>> = Vec::new();
        let mut join = |a: ServiceField, b: ServiceField| {
            if !has(&a) || !has(&b) {
                return;
            }
            let ia = groups.iter().position(|g| g.contains(&a));
            let ib = groups.iter().position(|g| g.contains(&b));
            match (ia, ib) {
                (Some(i), Some(j)) if i != j => {
                    let other = groups.remove(i.max(j));
                    groups[i.min(j)].extend(other);
                }
                (Some(_), Some(_)) => {}
                (Some(i), None) => groups[i].push(b),
                (None, Some(j)) => groups[j].push(a),
                (None, None) => groups.push(vec![a, b]),
            }
        };
        join(ServiceField::Status, ServiceField::DateRead);
        join(ServiceField::Review, ServiceField::Spoilers);
        if direction == ServiceDirection::ToService && !on_service {
            for field in NEW_REVIEW {
                join(ServiceField::Status, field);
            }
        }
        for mut group in groups {
            group.sort_by_key(|f| fields.iter().position(|g| g == f));
            out.push(ServiceLink {
                direction,
                fields: group,
            });
        }
    }
    out
}

impl BookState {
    pub fn take(&mut self, field: &ServiceField, from: &BookState) {
        match field {
            ServiceField::Edition => {}
            ServiceField::Status => {
                self.status = from.status;
                self.started_at = from.started_at;
            }
            ServiceField::Shelf(name) => {
                self.shelves.retain(|s| !same_shelf(s, name));
                if from.shelves.iter().any(|s| same_shelf(s, name)) {
                    self.shelves.push(name.clone());
                }
                self.shelves.sort();
                self.shelves.dedup();
            }
            ServiceField::Rating => self.rating = from.rating,
            ServiceField::Review => self.review = from.review.clone(),
            ServiceField::Spoilers => self.review_spoilers = from.review_spoilers,
            ServiceField::DateRead => self.read_at = from.read_at,
        }
    }

    pub fn with(&self, fields: &[ServiceField], from: &BookState) -> BookState {
        let mut out = self.normalized();
        for field in fields {
            out.take(field, from);
        }
        out
    }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "plan_review_on_both_sides_tests.rs"]
mod plan_review_on_both_sides_tests;
