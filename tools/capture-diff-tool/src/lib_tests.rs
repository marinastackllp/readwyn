use super::*;
use image::{Rgba, RgbaImage};
use std::path::Path;

const GREY: Rgba<u8> = Rgba([120, 130, 140, 255]);

fn plain(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_pixel(width, height, GREY)
}

fn save(folder: &Path, name: &str, image: &RgbaImage) {
    std::fs::create_dir_all(folder).unwrap();
    image.save(folder.join(name)).unwrap();
}

struct Folders {
    _root: tempfile::TempDir,
    approved: PathBuf,
    new: PathBuf,
    out: PathBuf,
}

fn folders() -> Folders {
    let root = tempfile::tempdir().unwrap();
    let approved = root.path().join("approved");
    let new = root.path().join("new");
    let out = new.join("diff");
    std::fs::create_dir_all(&approved).unwrap();
    std::fs::create_dir_all(&new).unwrap();
    Folders {
        _root: root,
        approved,
        new,
        out,
    }
}

fn run(f: &Folders) -> Vec<Report> {
    compare(&f.approved, &f.new, &f.out, &Options::default()).unwrap()
}

#[test]
fn the_same_capture_is_same_and_gets_no_diff() {
    let f = folders();
    save(&f.approved, "light-library.png", &plain(20, 20));
    save(&f.new, "light-library.png", &plain(20, 20));
    let reports = run(&f);
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].name, "light-library");
    assert_eq!(reports[0].verdict, Verdict::Same);
    assert!(!f.out.join("light-library.png").exists());
    assert_eq!(line(&reports[0]), "light-library same");
}

#[test]
fn a_changed_capture_gives_its_pixels_its_area_and_a_diff() {
    let f = folders();
    save(&f.approved, "dark-reader.png", &plain(20, 20));
    let mut changed = plain(20, 20);
    for x in 3..8 {
        for y in 4..6 {
            changed.put_pixel(x, y, Rgba([250, 250, 250, 255]));
        }
    }
    save(&f.new, "dark-reader.png", &changed);
    let reports = run(&f);
    let diff = f.out.join("dark-reader.png");
    assert_eq!(
        reports[0].verdict,
        Verdict::Changed {
            pixels: 10,
            area: Area {
                x: 3,
                y: 4,
                width: 5,
                height: 2
            },
            diff: diff.clone(),
        }
    );
    assert_eq!(
        line(&reports[0]),
        format!(
            "dark-reader changed 10 pixels, area x=3 y=4 width=5 height=2, diff {}",
            diff.display()
        )
    );
    let written = image::open(&diff).unwrap().to_rgba8();
    assert_eq!(written.dimensions(), (20, 20));
    // A changed pixel is tinted red; the frame around the area is red; a pixel far from
    // the area keeps its colour.
    let tinted = written.get_pixel(4, 4);
    assert!(tinted[0] > tinted[1] && tinted[0] > tinted[2]);
    assert_ne!(*tinted, Rgba([250, 250, 250, 255]));
    assert_eq!(*written.get_pixel(0, 4), Rgba([255, 0, 0, 255]));
    assert_eq!(*written.get_pixel(19, 19), GREY);
}

#[test]
fn a_capture_without_an_approved_capture_is_new() {
    let f = folders();
    save(&f.new, "light-settings.png", &plain(20, 20));
    let reports = run(&f);
    assert_eq!(reports[0].verdict, Verdict::New);
    assert_eq!(
        line(&reports[0]),
        format!(
            "light-settings new {}",
            f.new.join("light-settings.png").display()
        )
    );
}

#[test]
fn a_capture_of_other_dimensions_is_size() {
    let f = folders();
    save(&f.approved, "light-book.png", &plain(20, 20));
    save(&f.new, "light-book.png", &plain(24, 18));
    let reports = run(&f);
    assert_eq!(
        reports[0].verdict,
        Verdict::Size {
            approved: (20, 20),
            new: (24, 18),
        }
    );
    assert_eq!(
        line(&reports[0]),
        format!(
            "light-book size 20x20 -> 24x18 {}",
            f.new.join("light-book.png").display()
        )
    );
}

#[test]
fn noise_under_the_threshold_is_same() {
    let f = folders();
    save(&f.approved, "light-library.png", &plain(20, 20));
    let mut noisy = plain(20, 20);
    for pixel in noisy.pixels_mut() {
        pixel[0] += DEFAULT_THRESHOLD;
        pixel[2] -= DEFAULT_THRESHOLD;
    }
    save(&f.new, "light-library.png", &noisy);
    assert_eq!(run(&f)[0].verdict, Verdict::Same);
}

#[test]
fn a_few_changed_pixels_are_same_and_one_more_is_changed() {
    let f = folders();
    save(&f.approved, "light-library.png", &plain(20, 20));
    let mut few = plain(20, 20);
    for x in 0..DEFAULT_MIN_PIXELS as u32 {
        few.put_pixel(x, 0, Rgba([0, 0, 0, 255]));
    }
    save(&f.new, "light-library.png", &few);
    assert_eq!(run(&f)[0].verdict, Verdict::Same);
    few.put_pixel(0, 1, Rgba([0, 0, 0, 255]));
    save(&f.new, "light-library.png", &few);
    assert!(matches!(
        run(&f)[0].verdict,
        Verdict::Changed {
            pixels,
            ..
        } if pixels == DEFAULT_MIN_PIXELS + 1
    ));
}

#[test]
fn the_options_set_the_threshold_and_the_count() {
    let approved = plain(4, 4);
    let mut new = plain(4, 4);
    new.put_pixel(1, 2, Rgba([130, 130, 140, 255]));
    let strict = Options {
        threshold: 5,
        min_pixels: 0,
    };
    let change = changes(&approved, &new, strict.threshold);
    assert_eq!(change.pixels, 1);
    assert_eq!(
        change.area,
        Some(Area {
            x: 1,
            y: 2,
            width: 1,
            height: 1
        })
    );
    assert_eq!(changes(&approved, &new, 10).pixels, 0);
}

#[test]
fn only_the_png_files_of_new_count_and_the_names_are_sorted() {
    let f = folders();
    save(&f.new, "light-b.png", &plain(4, 4));
    save(&f.new, "light-a.png", &plain(4, 4));
    std::fs::write(f.new.join("notes.txt"), "not a capture").unwrap();
    save(&f.out, "light-old.png", &plain(4, 4));
    let names: Vec<_> = run(&f).into_iter().map(|r| r.name).collect();
    assert_eq!(names, ["light-a", "light-b"]);
}

#[test]
fn a_screen_that_is_same_again_loses_its_old_diff() {
    let f = folders();
    save(&f.approved, "light-library.png", &plain(20, 20));
    save(&f.new, "light-library.png", &plain(20, 20));
    save(&f.out, "light-library.png", &plain(20, 20));
    run(&f);
    assert!(!f.out.join("light-library.png").exists());
}

#[test]
fn a_damaged_capture_is_an_error() {
    let f = folders();
    std::fs::write(f.new.join("light-library.png"), b"not a png").unwrap();
    save(&f.approved, "light-library.png", &plain(4, 4));
    let error = compare(&f.approved, &f.new, &f.out, &Options::default()).unwrap_err();
    assert!(error.contains("light-library.png"), "{error}");
}

#[test]
fn a_folder_without_captures_is_an_error() {
    let f = folders();
    assert!(compare(&f.approved, &f.new, &f.out, &Options::default()).is_err());
}

#[test]
fn approve_copies_every_capture_without_names() {
    let f = folders();
    save(&f.new, "light-a.png", &plain(4, 4));
    save(&f.new, "dark-a.png", &plain(4, 4));
    let target = f.approved.join("fresh");
    let names = approve(&f.new, &target, &[]).unwrap();
    assert_eq!(names, ["dark-a", "light-a"]);
    assert!(target.join("light-a.png").exists());
    assert!(target.join("dark-a.png").exists());
}

#[test]
fn approve_copies_only_the_named_captures_and_replaces_the_old_one() {
    let f = folders();
    save(&f.approved, "light-a.png", &plain(4, 4));
    save(&f.new, "light-a.png", &plain(6, 6));
    save(&f.new, "dark-a.png", &plain(4, 4));
    let names = approve(&f.new, &f.approved, &["light-a.png".to_string()]).unwrap();
    assert_eq!(names, ["light-a"]);
    assert_eq!(
        image::image_dimensions(f.approved.join("light-a.png")).unwrap(),
        (6, 6)
    );
    assert!(!f.approved.join("dark-a.png").exists());
    // After the approval, the comparison finds the approved screen the same, and the other
    // screen new.
    let reports = compare(&f.approved, &f.new, &f.out, &Options::default()).unwrap();
    assert_eq!(reports[0].name, "dark-a");
    assert_eq!(reports[0].verdict, Verdict::New);
    assert_eq!(reports[1].name, "light-a");
    assert_eq!(reports[1].verdict, Verdict::Same);
}

#[test]
fn approve_of_an_unknown_name_is_an_error_and_copies_nothing() {
    let f = folders();
    save(&f.new, "light-a.png", &plain(4, 4));
    let error = approve(
        &f.new,
        &f.approved,
        &["light-a".to_string(), "light-z".to_string()],
    )
    .unwrap_err();
    assert!(error.contains("light-z"), "{error}");
    assert!(!f.approved.join("light-a.png").exists());
}
