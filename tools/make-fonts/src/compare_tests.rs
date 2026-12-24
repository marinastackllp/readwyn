use super::*;

#[test]
fn a_contour_that_starts_elsewhere_is_the_same_contour() {
    let a = vec![(0.0, 0.0, true), (10.0, 0.0, true), (10.0, 10.0, false)];
    let b = vec![(10.0, 0.0, true), (10.0, 10.0, false), (0.0, 0.5, true)];
    assert_eq!(contour_distance(&a, &b), Some(0.5));
}

#[test]
fn an_implied_point_made_explicit_matches() {
    let a = vec![(0.0, 0.0, true), (0.0, 10.0, false), (10.0, 10.0, false)];
    let b = vec![
        (0.0, 0.0, true),
        (0.0, 10.0, false),
        (5.0, 10.0, true),
        (10.0, 10.0, false),
    ];
    assert_eq!(contour_distance(&a, &b), Some(0.0));
}

#[test]
fn an_old_folder_without_a_ttf_file_is_an_error_that_names_it() {
    let old = tempfile::tempdir().unwrap();
    let new = tempfile::tempdir().unwrap();
    std::fs::write(old.path().join("0a1b2c3d4e5f"), "a font").unwrap();
    let error = compare_dirs(old.path(), new.path())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains(&old.path().display().to_string()) && error.contains(".ttf"),
        "{error}"
    );
}
