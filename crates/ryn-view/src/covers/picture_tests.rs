use std::path::PathBuf;

use ryn_api::BookRow;

use super::*;
use crate::book::tests::middlemarch;
use crate::omnibus::MergeBook;

#[test]
fn a_cover_without_a_thumbnail_is_never_drawn() {
    for (cover, thumb) in [
        (Some("/blobs/c.jpg"), Some("/thumbs/c.jpg")),
        (Some("/blobs/c.gif"), None),
        (None, None),
    ] {
        let book = BookRow {
            cover_path: cover.map(Into::into),
            thumb_path: thumb.map(Into::into),
            ..middlemarch().row
        };
        let drawn = thumb.map(PathBuf::from);
        assert_eq!(picture(&book), drawn.as_ref(), "{cover:?}");
        let merged = MergeBook::of(&book, None).cover;
        assert_eq!(merged, drawn, "{cover:?} in a merge");
    }
}
