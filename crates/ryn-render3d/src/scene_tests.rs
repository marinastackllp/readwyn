use super::*;

#[test]
fn spine_styles_and_markers_round_trip_through_their_bits() {
    let style = SpineStyle {
        bands: Bands::Raised,
        material: CoverMaterial::Leather,
        hardcover: true,
        jacket: false,
        foil: true,
        ink: Ink::Gold,
        typeface: Typeface::SerifLight,
        caps: true,
        flat_back: true,
        wear: 9,
        fade: 4,
        seed: 201,
    };
    assert_eq!(SpineStyle::from_bits(style.bits()), style);
    assert_eq!(SpineStyle::default().bits(), 0);
    // The kind of the spine image takes bits 3 and 15, beside the bands (0 to 5).
    for kind in [
        None,
        Some(SpineImageKind::Ground),
        Some(SpineImageKind::Printed),
    ] {
        let bits = style.bits() | SpineImageKind::bits(kind);
        assert_eq!(SpineImageKind::from_bits(bits), kind);
        assert_eq!(SpineStyle::from_bits(bits), style);
        assert_eq!(bits & !SpineImageKind::MASK, style.bits());
    }
    assert_eq!(SpineImageKind::MASK, 1 << 3 | 1 << 15);
    let ribbon = Marker::Ribbon {
        progress: 1.0,
        lead: 0.017,
    };
    assert_eq!(Marker::from_bits(ribbon.bits()), ribbon);
    for m in [Marker::None, Marker::AccentSlip, Marker::PaperSlip] {
        assert_eq!(Marker::from_bits(m.bits()), m);
    }
}
