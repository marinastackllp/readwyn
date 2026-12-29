use super::*;

#[test]
fn only_a_script_over_the_largest_download_drops_the_medium_weight() {
    assert_eq!(kept_weights(0), [400, 500, 600]);
    assert_eq!(kept_weights(LARGEST), [400, 500, 600]);
    assert_eq!(kept_weights(LARGEST + 1), [400, 600]);
}

#[test]
fn a_face_is_named_by_its_family_and_weight() {
    assert_eq!(
        file_name("Noto Sans JP", 400).expect("name"),
        "NotoSansJP-Regular.ttf"
    );
    assert_eq!(
        file_name("Noto Serif Tamil", 500).expect("name"),
        "NotoSerifTamil-Medium.ttf"
    );
    assert_eq!(
        file_name("Noto Sans KR", 600).expect("name"),
        "NotoSansKR-SemiBold.ttf"
    );
}
