use super::*;

#[test]
fn the_drawings_are_the_committed_files() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let devices = root.join("crates/ryn-ui/assets/devices");
    let drawings = drawings();
    let committed = std::fs::read_dir(&devices).unwrap().count();
    assert_eq!(drawings.len(), committed);
    for (name, content) in drawings {
        let file = std::fs::read_to_string(devices.join(&name)).unwrap();
        assert_eq!(content, file, "{name}");
    }
}

#[test]
fn a_whole_size_has_no_decimal_point() {
    assert_eq!(size(114.0), "114");
    assert_eq!(size(177.7), "177.7");
    assert_eq!(size(134.6), "134.6");
}
