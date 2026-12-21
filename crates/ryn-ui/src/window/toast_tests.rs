use super::*;

#[test]
fn the_toast_never_covers_the_foot_of_an_open_sheet() {
    assert_eq!(toast_spot(true, None), ToastSpot::Top(TOAST_OVER_SHEET_TOP));
    assert_eq!(
        toast_spot(true, Some(44.)),
        ToastSpot::Top(TOAST_OVER_SHEET_TOP)
    );
    assert_eq!(toast_spot(false, None), ToastSpot::Bottom(24.));
    assert_eq!(
        toast_spot(false, Some(crate::many::sheet::BAR_HEIGHT)),
        ToastSpot::Bottom(crate::many::sheet::BAR_BOTTOM + crate::many::sheet::BAR_HEIGHT + 12.)
    );
    // A selection bar of two rows (a translation): the toast stands over its top row.
    assert_eq!(
        toast_spot(false, Some(78.)),
        ToastSpot::Bottom(crate::many::sheet::BAR_BOTTOM + 78. + 12.)
    );
}
