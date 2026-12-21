use super::*;

#[test]
fn a_write_marks_the_device_until_it_ends() {
    let mount = Path::new("/Volumes/test-writing-mark");
    assert!(!is_writing(mount));
    let first = begin_write(mount);
    let second = begin_write(mount);
    assert!(is_writing(mount));
    drop(first);
    assert!(is_writing(mount));
    assert!(!wait_until_idle(mount, Duration::from_millis(20)));
    let waiter = std::thread::spawn(|| {
        wait_until_idle(
            Path::new("/Volumes/test-writing-mark"),
            Duration::from_secs(5),
        )
    });
    std::thread::sleep(Duration::from_millis(20));
    drop(second);
    assert!(waiter.join().unwrap());
    assert!(!is_writing(mount));
}
