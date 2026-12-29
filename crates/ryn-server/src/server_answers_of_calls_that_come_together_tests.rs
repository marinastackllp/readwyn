use super::server_upload_space_and_cleanup_tests::server;
use super::*;
use std::io::Cursor;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

use ryn_protocol::wire::read_frame;

const CALLS: usize = 1_000;

struct Input(Cursor<Vec<u8>>);

impl Read for Input {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl Timeout for Input {
    fn set_read_timeout(&self, _timeout: Option<Duration>) -> std::io::Result<()> {
        Ok(())
    }
}

#[derive(Clone, Default)]
struct Output {
    bytes: Arc<Mutex<Vec<u8>>>,
    writes: Arc<AtomicUsize>,
}

impl Timeout for Output {
    fn set_read_timeout(&self, _timeout: Option<Duration>) -> std::io::Result<()> {
        Ok(())
    }
}

impl Write for Output {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        self.bytes.lock().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn session(calls: &[Call]) -> Vec<u8> {
    let mut input = Vec::new();
    let hello = Hello {
        protocol: PROTOCOL,
        mac_id: "app".into(),
        mac_name: "Mac A".into(),
        ..Default::default()
    };
    write_frame(&mut input, &hello, &[]).unwrap();
    write_frame(&mut input, &Opening::Local, &[]).unwrap();
    for call in calls {
        write_frame(&mut input, call, &[]).unwrap();
    }
    input
}

fn answers(bytes: Vec<u8>) -> Vec<Reply> {
    let mut read = Cursor::new(bytes);
    read_frame::<Greeting>(&mut read).unwrap();
    let (admission, _) = read_frame::<Admission>(&mut read).unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Admin
        }
    );
    let mut replies = Vec::new();
    while (read.position() as usize) < read.get_ref().len() {
        replies.push(read_frame::<Reply>(&mut read).unwrap().0);
    }
    replies
}

#[test]
fn sec_answers_of_calls_that_come_together_go_out_together() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let calls: Vec<Call> = (0..CALLS).map(|_| Call::Ping).collect();
    let input = session(&calls);
    let output = Output::default();
    server.serve(
        Input(Cursor::new(input)),
        output.clone(),
        Peer::Local { same_user: true },
    );
    let replies = answers(output.bytes.lock().clone());
    assert_eq!(replies.len(), CALLS);
    assert!(replies.iter().all(|r| matches!(r, Reply::Ok(_))));
    let writes = output.writes.load(Ordering::SeqCst);
    assert!(writes < 50, "{writes} writes for {CALLS} answers");
}

#[test]
fn the_answers_before_a_frame_that_does_not_read_go_out() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut input = session(&[Call::Ping, Call::Ping, Call::Ping]);
    input.extend_from_slice(&4u32.to_be_bytes());
    input.extend_from_slice(b"oops");
    input.extend_from_slice(&0u64.to_be_bytes());
    let output = Output::default();
    server.serve(
        Input(Cursor::new(input)),
        output.clone(),
        Peer::Local { same_user: true },
    );
    let replies = answers(output.bytes.lock().clone());
    assert_eq!(replies.len(), 3);
}

#[test]
fn sec_a_call_of_more_values_than_the_limit_is_not_decoded() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut json = b"{\"call\":\"words_saved\",\"terms\":[".to_vec();
    json.extend_from_slice(&b",".repeat(ryn_protocol::wire::MAX_VALUES));
    let mut input = session(&[]);
    input.extend_from_slice(&(json.len() as u32).to_be_bytes());
    input.extend_from_slice(&json);
    input.extend_from_slice(&0u64.to_be_bytes());
    write_frame(&mut input, &Call::Ping, &[]).unwrap();
    let output = Output::default();
    server.serve(
        Input(Cursor::new(input)),
        output.clone(),
        Peer::Local { same_user: true },
    );
    match &answers(output.bytes.lock().clone())[..] {
        [Reply::Err(error), Reply::Ok(_)] => assert_eq!(error.kind, ErrorKind::Invalid),
        other => panic!("the call was decoded, or the next one had no answer: {other:?}"),
    }
}
