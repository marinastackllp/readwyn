//! A peer of another local user cannot use the server of a user (`docs/security.md`). The
//! test runs as a second user of the machine, while the first user's server runs: it
//! needs two accounts, so it is ignored. On Windows: `docs/platforms/vm-windows.md`, "Another local
//! user".
//!
//! `RYN_OTHER_SOCKET` names the socket of the first user, for example
//! `C:\Users\readwyn\AppData\Local\Temp\readwyn-sockets\…`. The test passes if the connect
//! fails or the server closes the connection at once.
//!
//! In a Windows VM, run it as a second local account while the app of `readwyn` runs: make
//! the account (`New-LocalUser`) as `SYSTEM`, copy the test program to a folder that the
//! account can read, and start it from the desktop session of `readwyn` with
//! `Start-Process -Credential`. A scheduled task of a new account does not run: the account
//! has no profile and no right to log on as a batch job. Do not keep the password of the
//! account in a file after the run. The connect fails with "An attempt was made to access a
//! socket in a way forbidden by its access permissions" (os error 10013): the ACL of the
//! folder of the socket, `D:PAI(A;OICI;FA;;;<SID of readwyn>)`, holds back every other user.

use ryn_protocol::local::UnixStream;

/// The socket folder of the first user is closed to this user, so the connect fails. If a
/// connection opened anyway, the server would refuse it: the test then reads the end of
/// the stream, which comes at once because the server closes a peer of another user.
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
