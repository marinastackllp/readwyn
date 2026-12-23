use super::*;

fn tolino() -> (tempfile::TempDir, AndroidTolino) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("tolino");
    std::fs::create_dir_all(mount.join(".tolino")).unwrap();
    std::fs::create_dir_all(mount.join("Books/Herbert")).unwrap();
    std::fs::write(mount.join("Books/Dune.epub"), b"book").unwrap();
    std::fs::write(mount.join("Books/Herbert/Dune Messiah.epub"), b"book").unwrap();
    std::fs::write(
        mount.join("notes.txt"),
        "Dune Messiah (Herbert, Frank)\nHighlight\u{a0}on page\u{a0}4: \n\"Spice.\"\n\
         Added on\u{a0}03/05/2014 | 22:43\n\n-----------------------------------\n\n",
    )
    .unwrap();
    let tolino = AndroidTolino::at(&mount).unwrap();
    (root, tolino)
}

#[test]
fn a_sync_stops_when_a_folder_of_books_does_not_read() {
    let (_root, tolino) = tolino();
    let owners = |state: TolinoState| -> Vec<String> {
        state.annotations.into_iter().map(|a| a.book_path).collect()
    };
    {
        let folder = tolino.mount.join("Books/Herbert");
        let _fault = ryn_device::files::test_faults::fail_reads_of(&folder);
        let read = read_state(&tolino).map(owners);
        assert!(read.is_err(), "the highlight went to {read:?}");
    }
    assert_eq!(
        owners(read_state(&tolino).unwrap()),
        ["Books/Herbert/Dune Messiah.epub"]
    );
}
