use super::*;
use std::time::Duration;

fn gone(path: &Path) -> bool {
    let end = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < end {
        if !path.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn stopped_process() -> u32 {
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    pid
}

fn moved_copy(copies: &Path, name: &str) -> PathBuf {
    let folder = copies.join(name);
    fs::create_dir_all(folder.join("1-0a1b/documents")).unwrap();
    fs::write(folder.join("1-0a1b/documents/Book.mobi"), b"book").unwrap();
    folder
}

#[test]
fn a_removal_that_a_stop_interrupted_goes_at_the_next_copy() {
    let copies = tempfile::tempdir().unwrap();
    let stopped = moved_copy(
        copies.path(),
        &format!(".removing-{}-1-0a1b-00112233", stopped_process()),
    );
    let name = ryn_server::removal::removal_name(Path::new("2-0c1d")).unwrap();
    let running = moved_copy(copies.path(), &name);

    remove_stopped_copies(copies.path());

    assert!(gone(&stopped), "the folder of a stopped removal stays");
    assert!(
        running.exists(),
        "the folder of a removal that runs went away"
    );
}
