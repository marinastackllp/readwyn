//! A comic that "Add books" adds keeps its page list once (`AddHost::keep_comic`), with the
//! content hash of its stored archive.

use ryn_host::Host;
use ryn_host::add_files::AddMode;

use crate::AddHost;
use crate::support::TestAddHost;

#[test]
fn a_new_comic_keeps_its_page_list_once_with_the_hash_of_its_blob() {
    let host = TestAddHost::new();
    let library = host.host.add_library("main");
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("the-lantern-keeper.cbz");
    std::fs::write(
        &file,
        ryn_fixtures::books::cbz("The Lantern Keeper", "Ada Brook", 3),
    )
    .unwrap();
    let add: &dyn AddHost = &host;
    let (report, reviews) = add
        .add_book_files(&library, &[(file, AddMode::Check)])
        .unwrap();
    assert!(reviews.is_empty());
    assert_eq!(report.added.len(), 1, "{:?}", report.failed);
    let store = host.store(&library).unwrap();
    let formats = ryn_host::store::lock_store(&store)
        .unwrap()
        .cache()
        .formats_of(report.added[0])
        .unwrap();
    assert_eq!(formats.len(), 1);
    assert_eq!(*host.comics.lock(), [formats[0].blob.hash.clone()]);
}
