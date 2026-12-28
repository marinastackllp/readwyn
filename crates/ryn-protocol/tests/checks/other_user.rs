//! Start it with `Start-Process -Credential` from the desktop session of the first user.
//! A scheduled task of a new account does not run: the account has no profile and no right to log
//! on as a batch job.

use ryn_protocol::local::UnixStream;

#[test]
#[ignore = "on request, Windows: needs a second local user; run as that user with RYN_OTHER_SOCKET"]
fn a_peer_of_another_user_cannot_use_the_server() {
    use std::io::Read;

    let socket = std::env::var_os("RYN_OTHER_SOCKET").expect("RYN_OTHER_SOCKET");
    match UnixStream::connect(&socket) {
        Err(e) => {
            println!("refused at the connect: {e}");
        }
        Ok(mut stream) => {
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            let mut byte = [0u8; 1];
            let read = stream.read(&mut byte);
            assert!(
                matches!(read, Ok(0)),
                "the server must close a peer of another user at once: {read:?}"
            );
            println!("refused by the server");
        }
    }
}
