use ryn_api::{
    ReadingStatus, ServiceBookState, ServiceDirection, ServiceField, ServiceLink, Timestamp,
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

/// Decides the direction of each field of one book that differs between the library and the
/// service. The fields are those of [`ServiceBookState`]: the status, each shelf, the rating,
/// the review, the spoiler flag, and the date read (by its UTC date). The progress is no
/// field: the sync never sends it.
///
/// - `local`: the book's reading data in the library.
/// - `local_changed_at`: the time of the last local change to that data.
/// - `remote`: the book on the service. `None` if the book is on no shelf.
/// - `last_synced`: the time of the last sync of this book with nothing left out. `None`
///   before the first sync.
/// - `base`: the value of each field that the last sync sent or took. `None` before
///   the first sync that kept one.
///
/// Rules:
///
/// 1. If `remote` is `None`: if `local` has a status, a shelf, a rating, or a review, each
///    field that `local` has goes to the service. Nothing comes from it.
/// 2. With a base: a field whose local value is the base value comes from the service. A
///    field whose value on the service is the base value goes to the service. A review on
///    the service that can be cut ([`RemoteBook::review_cut`]) and is the start of a review is
///    that review (`ryn_api::same_review_on_service`): it never comes from the service, also
///    if the base has another review. A field that changed on both sides goes from the newer
///    side: to the service if `local_changed_at` is not before the time of the last change
///    on the service, else from the service.
/// 3. Without a base and before the first sync: merge. A field that the library has goes to
///    the service; a field that only the service has comes from it. A shelf goes to the side
///    that does not have it, so both sides get the union of the shelves. The spoiler flag
///    comes with a review that comes from the service.
/// 4. Without a base after an earlier sync: the local side is new if
///    `local_changed_at > last_synced`; the service side is new if its last change is after
///    `last_synced`. Each field that differs goes from the new side. If both sides are new,
///    the newer side wins; if the times are equal, the local side wins. If neither side is
///    new, nothing goes.
///
/// After each rule, a date read goes only where [`date_read_goes`] allows it.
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
            ServiceField::Status => {
                self.status = from.status;
                self.started_at = from.started_at;
            }
            ServiceField::Shelf(name) => {
                self.shelves.retain(|s| s != name);
                if from.shelves.iter().any(|s| s == name) {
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
