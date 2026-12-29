use std::os::unix::net::UnixStream;
use std::sync::mpsc::{Sender, channel};

use zbus::connection::Builder;
use zbus::fdo;

use super::*;

const FIELD: &str = "/org/a11y/atspi/accessible/1";

struct FakeField {
    name: fdo::Result<String>,
}

#[zbus::interface(name = "org.a11y.atspi.Accessible")]
impl FakeField {
    fn get_role(&self) -> u32 {
        let entry = ROLE_NAMES.iter().position(|name| *name == "entry").unwrap();
        u32::try_from(entry).unwrap()
    }

    fn get_state(&self) -> Vec<u32> {
        vec![0, 0]
    }

    fn get_children(&self) -> Vec<(String, OwnedObjectPath)> {
        Vec::new()
    }

    #[zbus(property)]
    fn name(&self) -> fdo::Result<String> {
        self.name.clone()
    }
}

struct FakeText(fdo::Result<String>);

#[zbus::interface(name = "org.a11y.atspi.Text")]
impl FakeText {
    fn get_text(&self, _start: i32, _end: i32) -> fdo::Result<String> {
        self.0.clone()
    }
}

/// The field has no `Description` and no bounds.
fn read_field(
    name: fdo::Result<String>,
    text: fdo::Result<String>,
) -> std::result::Result<Node, CallError> {
    let (app, probe) = UnixStream::pair().unwrap();
    let app = std::thread::spawn(move || {
        zbus::block_on(
            Builder::async_io_unix_stream(app)
                .server(zbus::Guid::generate())
                .unwrap()
                .p2p()
                .serve_at(FIELD, FakeField { name })
                .unwrap()
                .serve_at(FIELD, FakeText(text))
                .unwrap()
                .build(),
        )
        .unwrap()
    });
    let bus = zbus::block_on(Builder::async_io_unix_stream(probe).p2p().build()).unwrap();
    let _app = app.join().unwrap();
    let field = (":1.1".to_owned(), OwnedObjectPath::try_from(FIELD).unwrap());
    zbus::block_on(read_tree(&bus, field, 0, &mut Vec::new()))
}

fn no_reply() -> fdo::Result<String> {
    Err(fdo::Error::NoReply("no answer in the call limit".into()))
}

#[test]
fn a_name_or_text_with_no_answer_fails_the_snapshot_and_gives_no_empty_text() {
    let field = read_field(Ok("Search".into()), Ok("whale".into())).unwrap();
    assert_eq!((&*field.role, &*field.name), ("textfield", "Search"));
    assert_eq!((&*field.value, &*field.description), ("whale", ""));

    let name = read_field(no_reply(), Ok("whale".into()));
    assert!(name.as_ref().is_err_and(|e| !e.gone), "{name:?}");
    let text = read_field(Ok("Search".into()), no_reply());
    assert!(text.as_ref().is_err_and(|e| !e.gone), "{text:?}");
}

#[test]
fn an_empty_field_of_accesskit_stays_in_the_tree() {
    let unknown = || Err(fdo::Error::UnknownObject(FIELD.into()));
    let field = read_field(Ok("Search".into()), unknown()).unwrap();
    assert_eq!((&*field.name, &*field.value), ("Search", ""));

    let gone = read_field(unknown(), Ok(String::new()));
    assert!(gone.as_ref().is_err_and(|e| e.gone), "{gone:?}");
}

/// An app that holds its answers until so many questions of a round wait, and then gives the last
/// answer first.
async fn answer_in_rounds(app: Connection, rounds: &[usize], listens: Sender<()>) {
    let mut questions = zbus::MessageStream::from(&app);
    listens.send(()).unwrap();
    for round in rounds {
        let mut waiting = Vec::new();
        while waiting.len() < *round {
            waiting.push(questions.next().await.unwrap().unwrap());
        }
        for question in waiting.iter().rev() {
            let header = question.header();
            let path = header.path().unwrap().as_str();
            let node = path.rsplit('/').next().unwrap();
            let member = header.member().unwrap().as_str();
            let sent = match member {
                "GetRole" => app.reply(&header, &0u32).await,
                "GetState" => app.reply(&header, &vec![0u32, 0]).await,
                "GetExtents" => app.reply(&header, &(1i32, 2i32, 3i32, 4i32)).await,
                "Get" => {
                    let (_, name): (String, String) = question.body().deserialize().unwrap();
                    let text = format!("{name} {node}");
                    app.reply(&header, &zbus::zvariant::Value::from(text)).await
                }
                "GetChildren" => {
                    let children: Vec<Handle> = if node == "0" {
                        ["1", "2", "3"].map(handle_of).to_vec()
                    } else {
                        Vec::new()
                    };
                    app.reply(&header, &children).await
                }
                other => panic!("the snapshot asks for {other}"),
            };
            sent.unwrap();
        }
    }
}

fn handle_of(node: &str) -> Handle {
    let path = format!("/org/a11y/atspi/accessible/{node}");
    (":1.1".to_owned(), OwnedObjectPath::try_from(path).unwrap())
}

#[test]
fn a_snapshot_asks_for_the_facts_of_a_node_and_for_its_children_together() {
    let (app, probe) = UnixStream::pair().unwrap();
    let (listens, app_listens) = channel();
    let app = std::thread::spawn(move || {
        zbus::block_on(async {
            let app = Builder::async_io_unix_stream(app)
                .server(zbus::Guid::generate())
                .unwrap()
                .p2p()
                .build()
                .await
                .unwrap();
            answer_in_rounds(app, &[5, 1, 15, 3], listens).await;
        });
    });
    let bus = zbus::block_on(
        Builder::async_io_unix_stream(probe)
            .p2p()
            .method_timeout(Duration::from_secs(30))
            .build(),
    )
    .unwrap();
    // zbus drops a question that comes before the app has its stream.
    app_listens.recv().unwrap();
    let mut handles = Vec::new();
    let tree = zbus::block_on(read_tree(&bus, handle_of("0"), 0, &mut handles)).unwrap();
    app.join().unwrap();

    let nodes = tree.each();
    let facts: Vec<(usize, &str, &str)> = nodes
        .iter()
        .map(|n| (n.id, &*n.name, &*n.description))
        .collect();
    assert_eq!(
        facts,
        [
            (0, "Name 0", "Description 0"),
            (1, "Name 1", "Description 1"),
            (2, "Name 2", "Description 2"),
            (3, "Name 3", "Description 3"),
        ]
    );
    assert_eq!(handles, ["0", "1", "2", "3"].map(handle_of));
}

#[test]
fn a_key_with_modifiers_gives_the_codes_of_the_us_layout() {
    assert_eq!(parse_key("ctrl-q"), Ok((vec![37], 24)));
    assert_eq!(parse_key("shift-tab"), Ok((vec![50], 23)));
    assert_eq!(parse_key("right"), Ok((vec![], 114)));
    assert_eq!(parse_key("ctrl-="), Ok((vec![37], 21)));
    assert_eq!(parse_key("ctrl--"), Ok((vec![37], 20)));
    assert_eq!(parse_key("-"), Ok((vec![], 20)));
    assert_eq!(parse_key("1"), Ok((vec![], 10)));
    assert_eq!(parse_key("0"), Ok((vec![], 19)));
    assert_eq!(parse_key("m"), Ok((vec![], 58)));
    assert_eq!(parse_key("a"), Ok((vec![], 38)));
}

#[test]
fn an_unknown_key_or_modifier_is_an_error() {
    assert!(parse_key("hyper-q").is_err());
    assert!(parse_key("ctrl-nokey").is_err());
}

#[test]
fn a_role_number_gives_its_atspi_name() {
    assert_eq!(role_name(43), "push button");
    assert_eq!(role_name(75), "application");
    assert_eq!(role_name(82), "document frame");
    assert_eq!(role_name(130), "switch");
    assert_eq!(role_name(9999), "unknown");
}
