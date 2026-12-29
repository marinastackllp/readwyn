use std::fs;

use ryn_fixtures::books::{self, BookSpec};
use ryn_fixtures::calibre;

use crate::support::import_written;

#[test]
fn sec_import_copies_no_file_from_outside_the_library() {
    let imported = import_written(|source| {
        calibre::write_standard_books(source, &[1, 3]);
        let outside = source.parent().unwrap().join("outside");
        fs::create_dir(&outside).unwrap();
        let private = books::epub(&BookSpec::new("A Private Diary", "Anne Lister"));
        for name in ["diary.epub", "letters.epub"] {
            fs::write(outside.join(name), &private).unwrap();
        }
        ryn_fixtures::sqlite::execute(
            &source.join("metadata.db"),
            &format!(
                "UPDATE books SET path = '{}', has_cover = 0 WHERE id = 1;
                 UPDATE data SET name = 'diary' WHERE book = 1;",
                outside.display()
            ),
        );
        #[cfg(unix)]
        {
            let emma = source.join("Jane Austen/Emma (3)/Emma - Jane Austen.epub");
            fs::remove_file(&emma).unwrap();
            std::os::unix::fs::symlink(outside.join("letters.epub"), &emma).unwrap();
        }
    });

    for (id, file) in [(1, "diary.epub"), (3, "Emma - Jane Austen.epub")] {
        if id == 3 && !cfg!(unix) {
            continue;
        }
        assert_eq!(imported.book(id).files, [], "{file}");
        assert!(
            imported.summary.warnings.iter().any(|w| w.contains(file)),
            "no warning names {file}: {:?}",
            imported.summary.warnings
        );
    }
}
