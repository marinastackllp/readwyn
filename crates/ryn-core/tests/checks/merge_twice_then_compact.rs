use crate::support::Env;
use crate::support::copies::paragraphs;
use ryn_api::calls::*;
use ryn_api::{BookId, HighlightChange, HighlightColor, LibraryId, NewHighlight, Queued};
use ryn_core::reading_time::SessionOwner;

fn added(env: &Env, lib: &LibraryId, title: &str) -> BookId {
    env.added_text(lib, title, &paragraphs(title, 1), 1)
}

#[test]
fn a_queued_highlight_reaches_the_last_kept_book_after_a_compaction() {
    let env = Env::new();
    let lib = env.home_library();
    let first = added(&env, &lib, "Persuasion");
    let second = added(&env, &lib, "Middlemarch");
    let third = added(&env, &lib, "Villette");

    let highlight = NewHighlight {
        chapter: 0,
        start: 0,
        end: 10,
        color: HighlightColor::Yellow,
        note: Some("made on the train".to_owned()),
    };
    let annotation = env.core.create_highlight(&lib, first, &highlight).unwrap();
    env.core
        .delete_highlight(&lib, first, &annotation.id)
        .unwrap();
    let queued = Queued::Highlight {
        library: lib.clone(),
        book: first,
        local_id: annotation.id.clone(),
        highlight,
        annotation: Box::new(annotation.clone()),
    };

    env.merge(&lib, second, first, None);
    env.merge(&lib, third, second, None);
    env.core.compact(&lib).unwrap();

    let macbook = SessionOwner::Mac("macbook".to_owned());
    env.core
        .send_queued_for(&macbook, "highlight", &queued)
        .expect("the library takes the highlight");
    let notes: Vec<_> = env
        .core
        .book(&lib, third)
        .unwrap()
        .annotations
        .into_iter()
        .map(|a| (a.id, a.note))
        .collect();
    assert_eq!(notes, [(annotation.id, annotation.note)]);
}

#[test]
fn an_undo_after_a_merge_puts_back_what_the_merged_book_deleted() {
    let env = Env::new();
    let lib = env.home_library();
    let first = added(&env, &lib, "Persuasion");
    let second = added(&env, &lib, "Middlemarch");
    let highlight = NewHighlight {
        chapter: 0,
        start: 0,
        end: 10,
        color: HighlightColor::Yellow,
        note: Some("Old.".to_owned()),
    };
    let old = env.core.create_highlight(&lib, first, &highlight).unwrap();
    let newer = HighlightChange::note(Some("Newer.".to_owned())).over(Some("Old."));
    env.core
        .update_highlight(&lib, first, &old.id, &newer)
        .unwrap();
    env.core.delete_highlight(&lib, first, &old.id).unwrap();
    env.merge(&lib, second, first, None);

    env.core.restore_highlight(&lib, first, &old).unwrap();
    let kept = env.core.book(&lib, second).unwrap();
    let back = kept.into_highlight(&old.id).expect("the highlight");
    assert_eq!(back.note.as_deref(), Some("Newer."));
}
