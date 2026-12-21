use std::io::Write;

use super::*;

#[test]
fn the_log_appends_and_moves_a_full_log_aside() {
    let dir = tempfile::tempdir().unwrap();
    let path = file(dir.path());
    writeln!(open(&path).unwrap(), "first").unwrap();
    writeln!(open(&path).unwrap(), "second").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "first\nsecond\n");
    fs::write(&path, vec![b'x'; LIMIT as usize + 1]).unwrap();
    writeln!(open(&path).unwrap(), "third").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "third\n");
    let old = dir.path().join("server.log.1");
    assert_eq!(fs::metadata(old).unwrap().len(), LIMIT + 1);
}
