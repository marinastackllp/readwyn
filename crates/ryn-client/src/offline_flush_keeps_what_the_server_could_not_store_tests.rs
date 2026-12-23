use super::*;
use ryn_api::HighlightColor;

fn library() -> LibraryId {
    LibraryId("library".into())
}

fn highlight(local_id: &str) -> Queued {
    Queued::Highlight {
        library: library(),
        book: BookId(1),
        local_id: local_id.into(),
        highlight: NewHighlight {
            chapter: 0,
            start: 0,
            end: 5,
            color: HighlightColor::Yellow,
            note: Some("Remember this.".into()),
        },
        annotation: Box::new(Annotation {
            id: local_id.into(),
            source: SOURCE_MAC.into(),
            color: HighlightColor::Yellow,
            kind: AnnotationKind::Note,
            text: "Fear.".into(),
            note: Some("Remember this.".into()),
            chapter_title: None,
            chapter_index: Some(0),
            chapter_progress: 0.0,
            created: None,
            modified: None,
            context: None,
            anchor: None,
            location: None,
            page: None,
        }),
    }
}

#[test]
fn a_highlight_stays_queued_while_the_other_mac_cannot_store_it() {
    let dir = tempfile::tempdir().unwrap();
    let offline = Offline::new(dir.path().to_owned());
    offline.set_server(Some("server"));
    let made_offline = highlight("local-1");
    offline.push(&made_offline).unwrap();

    let _ = offline.flush_with(&|_, _, _| {
        Err(ApiError::new(
            ErrorKind::Io,
            "/Volumes/RYNDRIVE/Library/log/000007.jsonl: No space left on device (os error 28)",
        ))
    });

    assert_eq!(
        offline.queued(),
        vec![made_offline],
        "the flush threw away the highlight and note made offline, although the other Mac \
         did not store it: an error of its disk is not a refusal of the change"
    );
    assert!(
        offline.has_queued(),
        "the sidebar would say that nothing waits for the other Mac"
    );
}
