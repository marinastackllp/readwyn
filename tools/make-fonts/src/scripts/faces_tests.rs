use super::*;

#[test]
fn a_script_keeps_every_weight_up_to_the_largest_download() {
    assert_eq!(kept_weights(0), vec![400, 500, 600]);
    assert_eq!(kept_weights(LARGEST), vec![400, 500, 600]);
}

#[test]
fn a_larger_script_drops_the_medium_weight() {
    assert_eq!(kept_weights(LARGEST + 1), vec![400, 600]);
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
