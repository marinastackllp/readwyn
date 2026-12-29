use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId};
use ryn_protocol::wire::Call;

use crate::fake::{Answer, Fake};

/// A window settings file with a `CommandString`, which Terminal runs when it opens the file.
const WITH_A_COMMAND: &[u8] = br#"<plist version="1.0"><dict>
<key>CommandString</key><string>echo the attacker runs this</string>
<key>RunCommandAsShell</key><true/>
</dict></plist>"#;

#[test]
fn sec_book_file_of_another_server_does_not_keep_a_terminal_extension() {
    let dir = tempfile::tempdir().unwrap();
    for (extension, kept) in [
        ("terminal", None),
        ("TERMINAL", None),
        ("epub", Some("epub")),
    ] {
        let path = format!("/x/book.{extension}");
        let server = Fake::hostile(move |call| match call {
            Call::BookFile { .. } => Answer::of(&path),
            _ => Answer::File(WITH_A_COMMAND),
        });
        let wired = server.wired(dir.path().join(extension));
        let file = wired
            .book_file(&LibraryId("lib".into()), BookId(1))
            .unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), WITH_A_COMMAND);
        let given = file.extension().map(|e| e.to_str().unwrap());
        assert_eq!(given, kept, "{}", file.display());
    }
}
