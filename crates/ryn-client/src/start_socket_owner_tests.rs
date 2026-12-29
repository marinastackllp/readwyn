use super::*;

/// Another user can make a link or a socket at the path first.
#[test]
fn a_link_to_a_server_is_not_the_server_of_this_mac() {
    use ryn_protocol::wire::{Admission, Greeting, Hello, Opening, read_frame, write_frame};
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("server.sock");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut read = stream.try_clone().unwrap();
            let _ = read_frame::<Hello>(&mut read);
            let greeting = Greeting {
                local: true,
                ..crate::conn::fake::greeting("a", "Mac A")
            };
            let _ = write_frame(&mut stream, &greeting, &[]);
            let _ = read_frame::<Opening>(&mut read);
            let level = ryn_api::Level::Admin;
            let _ = write_frame(&mut stream, &Admission::Welcome { level }, &[]);
        }
    });
    let identity = crate::conn::fake::identity();
    let link = dir.path().join("link.sock");
    std::os::unix::fs::symlink(&socket, &link).unwrap();

    assert!(matches!(background(&link, &identity), Ok(None)));
    assert!(matches!(background(&socket, &identity), Ok(Some(_))));
}
