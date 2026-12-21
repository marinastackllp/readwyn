use std::io::{BufReader, BufWriter, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::Level;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_client::files::FileCache;
use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};

/// The body length that the server announces: `MAX_BODY` of the wire, 4 GiB.
const S38_5_ANNOUNCED: u64 = 4 << 30;
/// The bytes of the body that the server really sends before it stops.
const S38_5_SENT: usize = 64 << 20;

/// Serves one connection as a malicious server: the handshake, then a `GetFile` answer
/// with a body of 4 GiB that never ends. A check of a stalled connection (a greeting
/// only) also comes here; it closes after the greeting.
fn s38_5_serve(stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let (read, write) = crate::fake::tls(stream, "evil")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = crate::fake::greeting("evil", "Evil Mac");
    write_frame(&mut write, &greeting, &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: Level::Admin,
        },
        &[],
    )?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        match call {
            Call::GetFile { .. } => {
                // The frame by hand: the header, then a body length of 4 GiB, then only
                // part of the body.
                let json = serde_json::to_vec(&Reply::Ok(serde_json::Value::Null))
                    .map_err(std::io::Error::other)?;
                write.write_all(&(json.len() as u32).to_be_bytes())?;
                write.write_all(&json)?;
                write.write_all(&S38_5_ANNOUNCED.to_be_bytes())?;
                let chunk = vec![0u8; 1 << 20];
                let mut sent = 0;
                while sent < S38_5_SENT {
                    write.write_all(&chunk)?;
                    sent += chunk.len();
                }
                write.flush()?;
                std::thread::sleep(Duration::from_secs(60));
                return Ok(());
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

#[test]
fn sec_thumbnail_fetch_refuses_a_body_of_4_gib() {
    let base = std::env::temp_dir().join(format!(
        "ryn-sec-s38-5-{}-thumbnail-body",
        std::process::id()
    ));
    let cache = base.join("files");
    std::fs::create_dir_all(&cache).unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            std::thread::spawn(move || {
                let _ = s38_5_serve(stream);
            });
        }
    });

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let pool = Pool::new(
            Endpoint::Tcp(address),
            Identity {
                mac_id: "mac-v".into(),
                mac_name: "Mac V".into(),
            },
            Some(crate::fake::paired("evil")),
        );
        let files = FileCache::new(cache);
        let mut thumb: Option<PathBuf> = Some(PathBuf::from(
            "/server/library/thumbs/ab/abcdef0123456789.jpg",
        ));
        files.localize(&pool, vec![&mut thumb]);
        let _ = tx.send(thumb);
    });

    let thumb = rx
        .recv_timeout(Duration::from_secs(10))
        .unwrap_or_else(|_| {
            panic!(
                "localize did not return within 10 s: the client accepted a thumbnail body \
             that the server announced as {S38_5_ANNOUNCED} bytes, and it keeps reading \
             it into memory ({S38_5_SENT} bytes so far)"
            )
        });
    assert!(
        thumb.is_none(),
        "the client took a thumbnail whose body the server announced as \
         {S38_5_ANNOUNCED} bytes: {thumb:?}"
    );
}
