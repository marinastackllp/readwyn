use super::*;
use std::time::Duration;

#[test]
fn a_write_marks_the_device_until_it_ends() {
    let mount = Path::new("/Volumes/test-writing-mark");
    assert!(!is_writing(mount));
    let first = begin_write(mount);
    let second = begin_write(mount);
    assert!(is_writing(mount));
    drop(first);
    assert!(is_writing(mount));
    let waiter = std::thread::spawn(|| wait_until_idle(Path::new("/Volumes/test-writing-mark")));
    std::thread::sleep(Duration::from_millis(20));
    assert!(!waiter.is_finished());
    drop(second);
    waiter.join().unwrap();
    assert!(!is_writing(mount));
}
