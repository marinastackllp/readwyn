//! Work on several threads, with results in a fixed order, so the output does not
//! depend on the timing of the threads.

pub(crate) fn threads() -> usize {
    std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(16)
}

/// Maps `f` over `items` on several threads, in order. The threads take the items in
/// small runs, so that many cheap items do not wait on each other.
pub(crate) fn parallel_map<T: Sync, U: Send>(items: &[T], f: impl Fn(&T) -> U + Sync) -> Vec<U> {
    let workers = threads().min(items.len());
    if workers <= 1 {
        return items.iter().map(f).collect();
    }
    let run = (items.len() / (workers * 16)).max(1);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let f = &f;
    let next = &next;
    let work = move || {
        let mut parts: Vec<(usize, Vec<U>)> = Vec::new();
        loop {
            let start = next.fetch_add(run, std::sync::atomic::Ordering::Relaxed);
            if start >= items.len() {
                break;
            }
            let end = (start + run).min(items.len());
            parts.push((start, items[start..end].iter().map(f).collect()));
        }
        parts
    };
    let mut parts: Vec<(usize, Vec<U>)> = std::thread::scope(|scope| {
        // If a thread does not start, the threads that run take its items.
        let handles: Vec<_> = (1..workers)
            .filter_map(|_| std::thread::Builder::new().spawn_scoped(scope, work).ok())
            .collect();
        let own = work();
        // A join fails only after a panic of `f`. The panic goes on in the caller, as it does
        // on the path of one thread.
        handles
            .into_iter()
            .flat_map(|h| {
                h.join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .chain(own)
            .collect()
    });
    parts.sort_unstable_by_key(|(start, _)| *start);
    parts.into_iter().flat_map(|(_, part)| part).collect()
}

/// Calls `f` with the index and each item of `items` on several threads, and returns
/// the results in order. Each thread takes one run of consecutive items.
pub(crate) fn parallel_map_mut<T: Send, U: Send>(
    items: &mut [T],
    f: impl Fn(usize, &mut T) -> U + Sync,
) -> Vec<U> {
    let size = items.len().div_ceil(threads()).max(1);
    let f = &f;
    std::thread::scope(|scope| {
        let handles: Vec<_> = items
            .chunks_mut(size)
            .enumerate()
            .map(|(c, chunk)| {
                scope.spawn(move || {
                    chunk
                        .iter_mut()
                        .enumerate()
                        .map(|(k, item)| f(c * size + k, item))
                        .collect::<Vec<U>>()
                })
            })
            .collect();
        // A join fails only after a panic of `f`. The panic goes on in the caller, as it does
        // on the path of one thread.
        handles
            .into_iter()
            .flat_map(|h| {
                h.join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}
