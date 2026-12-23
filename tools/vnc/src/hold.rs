//! A new VNC connection can stop a tart VM, so several commands share one.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::time::Duration;

use crate::actions::{self, Failure};
use crate::rfb::Client;

const SEPARATOR: char = '\u{1f}';

pub fn serve(mut client: Client, socket: &Path) -> io::Result<()> {
    if socket.exists() {
        std::fs::remove_file(socket)?;
    }
    let listener = UnixListener::bind(socket)?;
    println!("ready");
    io::stdout().flush()?;
    let result = (|| -> io::Result<()> {
        for conn in listener.incoming() {
            let mut conn = conn?;
            let mut line = String::new();
            BufReader::new(&conn).read_line(&mut line)?;
            let words: Vec<&str> = line
                .trim_end_matches('\n')
                .split(SEPARATOR)
                .filter(|w| !w.is_empty())
                .collect();
            match actions::parse(&words) {
                Err(message) => reply(&mut conn, &format!("error: {message}")),
                Ok(list) => match actions::run(&mut client, &list) {
                    Ok(()) => reply(&mut conn, "ok"),
                    Err(Failure::File(error)) => reply(&mut conn, &format!("error: {error}")),
                    Err(Failure::Connection(error)) => {
                        reply(
                            &mut conn,
                            &format!("error: the VNC connection failed: {error}"),
                        );
                        return Err(error);
                    }
                },
            }
        }
        Ok(())
    })();
    let _ = std::fs::remove_file(socket);
    result
}

fn reply(conn: &mut UnixStream, answer: &str) {
    let _ = conn.write_all(format!("{answer}\n").as_bytes());
}

/// 10 minutes: a capture of a screen that is off waits until the screen shows again.
pub fn send<S: AsRef<str>>(socket: &Path, words: &[S]) -> io::Result<String> {
    let mut conn = UnixStream::connect(socket)?;
    conn.set_read_timeout(Some(Duration::from_secs(600)))?;
    let joined: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    conn.write_all(format!("{}\n", joined.join(&SEPARATOR.to_string())).as_bytes())?;
    let mut answer = String::new();
    BufReader::new(&conn).read_line(&mut answer)?;
    Ok(answer.trim().to_string())
}
