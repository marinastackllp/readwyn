use super::*;

#[test]
fn a_write_marks_the_device_until_it_ends() {
    let mount = Path::new("/Volumes/test-writing-mark");
    assert!(!is_writing(mount));
    let first = begin_write(mount);
    let second = begin_write(mount);
    drop(first);
    assert!(is_writing(mount));
    let waiter = std::thread::spawn(move || {
        wait_until_idle(mount);
        assert!(!is_writing(mount), "the wait ended before the write");
    });
    test_waits::until_a_thread_waits();
    drop(second);
    waiter.join().unwrap();
}
