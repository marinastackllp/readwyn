use std::time::Duration;

use crate::support::{Env, ended_job};
use ryn_api::BookId;
use ryn_api::calls::*;

const DUNE: BookId = BookId(1);

#[test]
fn mut_the_found_covers_name_the_job_of_their_run() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.core.set_cover_pace(Duration::ZERO);

    let first = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    ended_job(&env.core, first.id);
    let second = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    ended_job(&env.core, second.id);
    assert_ne!(first.id, second.id);

    assert_eq!(env.core.found_covers(first.id).unwrap().job, Some(first.id));
    assert_eq!(
        env.core.found_covers(second.id).unwrap().job,
        Some(second.id)
    );
}
