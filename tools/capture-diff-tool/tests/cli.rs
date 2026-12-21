//! The exit status and the output of `ryn-capture-diff`.

use image::{Rgba, RgbaImage};
use std::path::Path;
use std::process::{Command, Output};

fn save(folder: &Path, name: &str, colour: [u8; 4]) {
    std::fs::create_dir_all(folder).unwrap();
    RgbaImage::from_pixel(10, 10, Rgba(colour))
        .save(folder.join(name))
        .unwrap();
}

fn tool(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ryn-capture-diff"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn compare_exits_with_0_if_every_screen_is_same_and_1_if_one_differs() {
    let root = tempfile::tempdir().unwrap();
    let approved = root.path().join("approved");
    let new = root.path().join("new");
    save(&approved, "light-a.png", [10, 10, 10, 255]);
    save(&new, "light-a.png", [10, 10, 10, 255]);
    let same = tool(&[Path::new("compare"), &approved, &new]);
    assert_eq!(same.status.code(), Some(0));
    let text = String::from_utf8(same.stdout).unwrap();
    assert!(text.contains("light-a same"), "{text}");

    save(&new, "light-a.png", [200, 10, 10, 255]);
    save(&new, "dark-a.png", [10, 10, 10, 255]);
    let out = root.path().join("diffs");
    let changed = tool(&[
        Path::new("compare"),
        &approved,
        &new,
        Path::new("--out"),
        &out,
    ]);
    assert_eq!(changed.status.code(), Some(1));
    let text = String::from_utf8(changed.stdout).unwrap();
    let diff = out.join("light-a.png");
    assert!(
        text.contains(&format!(
            "light-a changed 100 pixels, area x=0 y=0 width=10 height=10, diff {}",
            diff.display()
        )),
        "{text}"
    );
    assert!(text.contains("dark-a new"), "{text}");
    assert!(diff.exists());
}

#[test]
fn approve_then_compare_exits_with_0() {
    let root = tempfile::tempdir().unwrap();
    let approved = root.path().join("approved");
    let new = root.path().join("new");
    save(&new, "light-a.png", [10, 10, 10, 255]);
    let approval = tool(&[Path::new("approve"), &new, &approved]);
    assert_eq!(approval.status.code(), Some(0));
    let same = tool(&[Path::new("compare"), &approved, &new]);
    assert_eq!(same.status.code(), Some(0));
}

#[test]
fn an_error_exits_with_2() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("missing");
    let error = tool(&[Path::new("compare"), &missing, &missing]);
    assert_eq!(error.status.code(), Some(2));
    let usage = tool(&[Path::new("frobnicate")]);
    assert_eq!(usage.status.code(), Some(2));
    let bad = tool(&[
        Path::new("compare"),
        &missing,
        &missing,
        Path::new("--threshold"),
        Path::new("300"),
    ]);
    assert_eq!(bad.status.code(), Some(2));
}
