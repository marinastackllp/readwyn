use super::*;

#[test]
fn a_device_that_is_not_connected_keeps_the_drawing_of_its_model() {
    for product in [377, 380, 390, 395, 690, 691, 693, 695] {
        let drawing = format!("kobo-{}", ryn_kobo::drawing_product(product));
        assert_eq!(
            art_of_model("kobo-1", ryn_kobo::model_name(product)),
            Some(drawing),
            "{product}"
        );
    }
}
