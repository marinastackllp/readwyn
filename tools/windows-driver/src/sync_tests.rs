use super::*;

fn sums(items: &[(&str, &str)]) -> Sums {
    items
        .iter()
        .map(|(p, s)| (p.to_string(), s.repeat(64)))
        .collect()
}

#[test]
fn the_plan_sends_new_and_changed_files_and_removes_the_gone_ones() {
    let old = sums(&[("a.rs", "1"), ("b.rs", "2"), ("gone.rs", "3")]);
    let new = sums(&[("a.rs", "1"), ("b.rs", "9"), ("new.rs", "4")]);
    assert_eq!(
        plan(&old, &new),
        Plan {
            send: vec!["b.rs".into(), "new.rs".into()],
            remove: vec!["gone.rs".into()],
        }
    );
}

#[test]
fn an_empty_list_of_the_vm_sends_everything() {
    let new = sums(&[("a.rs", "1"), ("dir/b.rs", "2")]);
    let p = plan(&Sums::new(), &new);
    assert_eq!(p.send, vec!["a.rs".to_string(), "dir/b.rs".to_string()]);
    assert!(p.remove.is_empty());
}

#[test]
fn the_list_of_sums_reads_back_what_it_writes() {
    let s = sums(&[("a b.rs", "a"), ("dir/c.rs", "f")]);
    assert_eq!(parse_sums(&render_sums(&s)), s);
}

#[test]
fn a_damaged_line_of_the_list_is_left_out() {
    let text = format!(
        "{} ok.rs\nnot a sum line\nzz{} bad.rs\n{}\n",
        "a".repeat(64),
        "a".repeat(62),
        "b".repeat(64)
    );
    let parsed = parse_sums(&text);
    assert_eq!(parsed.len(), 1);
    assert!(parsed.contains_key("ok.rs"));
}

#[test]
fn the_tree_leaves_out_a_listed_file_that_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("here.rs"), b"x").unwrap();
    let list = b"here.rs\0gone.rs\0\0";
    assert_eq!(tree_files(dir.path(), list), vec!["here.rs".to_string()]);
}

#[test]
fn the_sum_of_a_file_is_its_sha256() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f");
    std::fs::write(&path, b"abc").unwrap();
    assert_eq!(
        file_sum(&path).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn the_files_of_a_folder_are_relative_to_the_root() {
    let root = tempfile::tempdir().unwrap();
    let cache = root.path().join("target/ryn-convert-cache/sub");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("b.txt"), "b").unwrap();
    std::fs::write(cache.parent().unwrap().join("a.txt"), "a").unwrap();
    assert_eq!(
        folder_files(root.path(), "target/ryn-convert-cache"),
        [
            "target/ryn-convert-cache/a.txt",
            "target/ryn-convert-cache/sub/b.txt"
        ]
    );
    assert!(folder_files(root.path(), "missing").is_empty());
}

#[test]
fn only_the_results_of_the_tools_of_the_mac_go_from_the_cache() {
    let root = tempfile::tempdir().unwrap();
    let cache = root.path().join("target/ryn-convert-cache");
    std::fs::create_dir_all(cache.join("runs")).unwrap();
    for name in [
        "writer-1.mobi",
        "writer-version-Calibre.txt",
        "epubcheck-5.4.0-2.txt",
        "out-3.epub",
        "kepub-4.epub",
        "runs/a.tsv",
    ] {
        std::fs::write(cache.join(name), "x").unwrap();
    }
    assert_eq!(
        cache_files(root.path()),
        [
            "target/ryn-convert-cache/epubcheck-5.4.0-2.txt",
            "target/ryn-convert-cache/writer-1.mobi",
            "target/ryn-convert-cache/writer-version-Calibre.txt",
        ]
    );
}
