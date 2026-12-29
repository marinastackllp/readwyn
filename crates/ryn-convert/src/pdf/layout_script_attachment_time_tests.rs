use super::*;

#[test]
fn sec_script_attachment_is_not_quadratic_in_fragments() {
    let face = Arc::new(FontFace::default());
    let spans = |size: usize| -> Vec<TextSpan> {
        (0..size)
            .map(|k| TextSpan {
                text: "a".into(),
                x0: 50.0,
                x1: 56.0,
                baseline: 20.0 * (k as f64 + 1.0),
                size: 10.0,
                face: face.clone(),
                invisible: false,
                starts: Vec::new(),
                rotation: 0,
            })
            .collect()
    };
    ryn_test_rules::cpu::assert_linear(
        "the search of the scripts of a page of letters",
        1_000,
        spans,
        |spans| {
            let parts = fragments(&spans.iter().collect::<Vec<_>>());
            let attached = attach_scripts(parts, &mut 0usize);
            assert_eq!(attached.len(), spans.len(), "each letter stays a fragment");
        },
    );
}
