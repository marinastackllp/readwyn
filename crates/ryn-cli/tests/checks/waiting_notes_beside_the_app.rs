use std::sync::Arc;

use crate::common::{Home, moby, run_on};
use ryn_api::calls::*;
use ryn_api::{BookId, HighlightChange, HighlightColor, LibraryId, NewHighlight, WaitingNote};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::MemorySecrets;
use ryn_server::{LibraryLock, Server};

struct Mac {
    home: Home,
    server: Arc<Server>,
    library: LibraryId,
    book: BookId,
    highlight: String,
}

impl Mac {
    fn new() -> Mac {
        let home = Home::new();
        let book = BookId(home.add(&moby()));
        let core = &home.core;
        let library = core.libraries().unwrap()[0].id.clone();
        let new = NewHighlight {
            chapter: 0,
            start: 0,
            end: 5,
            color: HighlightColor::Yellow,
            note: None,
        };
        let highlight = core.create_highlight(&library, book, &new).unwrap().id;
        let app_support = &core.paths().app_support;
        let lock = LibraryLock::try_take(app_support).unwrap().unwrap();
        let clock = Arc::new(ryn_store::SystemClock);
        let server = Server::with_lock(core.clone(), clock, lock, "A Mac".into()).unwrap();
        Mac {
            home,
            server,
            library,
            book,
            highlight,
        }
    }

    /// Each process has its own client on the one app folder.
    fn client(&self) -> Client {
        let core = self.home.core.clone();
        let identity = Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "A Mac".into(),
        };
        Client::new(
            core,
            Host::InProcess(self.server.clone()),
            identity,
            Arc::new(MemorySecrets::default()),
            Arc::new(NoAgent),
        )
    }

    fn page_of(&self, app: &Client) -> Option<String> {
        let highlights = app.book(&self.library, self.book).unwrap().annotations;
        let mut highlights = highlights.into_iter();
        highlights.find(|a| a.id == self.highlight).unwrap().note
    }

    /// The library gives pages but takes no write.
    fn page_of_a_start_that_stores_nothing(&self, app: &Client) -> Option<String> {
        let folder = self.home.core.libraries().unwrap()[0].data_folder.clone();
        let away = folder.with_extension("away");
        std::fs::rename(&folder, &away).unwrap();
        app.store_notes_of_last_run().unwrap();
        let page = self.page_of(app);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::rename(&away, &folder).unwrap();
        page
    }
}

#[test]
fn a_command_stores_no_waiting_note_below_a_page_of_the_app() {
    let commands: [&[&str]; 3] = [
        &["book", "show", "ID"],
        &["book", "text", "ID", "--all"],
        &["highlights", "--book", "ID"],
    ];
    for command in commands {
        let mac = Mac::new();
        let waiting = [WaitingNote {
            computer: ryn_api::Computer::default(),
            library: mac.library.clone(),
            book: mac.book,
            highlight: Some(mac.highlight.clone()),
            text: Some("Read this again".into()),
            replaces: vec![None],
            joined: Vec::new(),
        }];
        let app = mac.client();
        app.waiting_notes_come_first().unwrap();
        app.keep_waiting_notes(&waiting, &[]).unwrap();
        assert_eq!(mac.page_of_a_start_that_stores_nothing(&app), None);

        let id = mac.book.0.to_string();
        let args: Vec<&str> = command
            .iter()
            .map(|arg| if *arg == "ID" { id.as_str() } else { arg })
            .collect();
        let run = run_on(&mac.client(), &ryn_cli::Env::default(), &args);
        assert_eq!(run.code, 0, "{command:?}: {}", run.stderr);

        let another = HighlightChange::note(Some("Another".into()));
        app.update_highlight(&mac.library, mac.book, &mac.highlight, &another)
            .unwrap();
        let next = mac.client();
        next.waiting_notes_come_first().unwrap();
        next.store_notes_of_last_run().unwrap();
        let note = mac.page_of(&next);
        assert_eq!(
            note.as_deref(),
            Some("Another\n\nRead this again"),
            "{command:?}"
        );
    }
}
