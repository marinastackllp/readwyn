use std::cmp::Reverse;

/// Two changes with the same effect can hide the wrong order of a change between them: put them
/// beside each other.
pub fn groups(count: usize, together: impl Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
    let row = |one: usize| {
        let with = |other: usize| one != other && together(one.min(other), one.max(other));
        (0..count).map(with).collect()
    };
    let together: Vec<Vec<bool>> = (0..count).map(row).collect();
    let mut left = together.clone();
    let mut groups = Vec::new();
    for one in 0..count {
        while let Some(other) = left[one].iter().position(|is_left| *is_left) {
            let mut group = vec![one, other];
            let mut free: Vec<usize> = (0..count)
                .filter(|new| together[one][*new] && together[other][*new])
                .collect();
            loop {
                let new_pairs = |new: usize| group.iter().filter(|of| left[**of][new]).count();
                let most = free
                    .iter()
                    .max_by_key(|new| (new_pairs(**new), Reverse(**new)));
                let Some(next) = most.copied().filter(|new| new_pairs(*new) > 0) else {
                    break;
                };
                group.push(next);
                free.retain(|new| together[next][*new]);
            }
            group.sort_unstable();
            for [one, other] in pairs_of(&group) {
                left[one][other] = false;
                left[other][one] = false;
            }
            groups.push(group);
        }
    }
    groups
}

pub fn pairs_of(group: &[usize]) -> impl Iterator<Item = [usize; 2]> + '_ {
    let each = group.iter().enumerate();
    each.flat_map(|(at, one)| group[at + 1..].iter().map(|other| [*one, *other]))
}
