use super::*;

#[core::prelude::v1::test]
fn a_pressed_button_has_no_shadow_under_its_translucent_fill() {
    let normal = Theme::default_theme().shadow.ctrl;
    assert!(!normal.is_empty());
    let plain = button("stats-next", Kind::Normal);
    assert_eq!(plain.shadow_under(normal).len(), normal.len());
    let pressed = button("stats-next", Kind::Normal).pressed(true);
    assert!(pressed.shadow_under(normal).is_empty());
}

/// A disabled `.btn` of the boards (`opacity: .42`) keeps the white fill of `ctrl` inside:
/// the browser paints its shadow only outside the box. GPUI paints the shadow under the
/// whole box, and the faded fill let it show through as a grey fill (250,251,251) on the
/// Next arrow of `Stats.dc.html` in the Linux captures of 2026-12-02.
#[core::prelude::v1::test]
fn a_disabled_button_has_no_shadow_under_its_faded_fill() {
    let normal = Theme::default_theme().shadow.ctrl;
    let disabled = button("stats-next", Kind::Normal).disabled(true);
    assert!(disabled.shadow_under(normal).is_empty());
}

#[core::prelude::v1::test]
fn a_fitted_icon_keeps_the_size_of_a_small_button() {
    let small = || {
        button("close", Kind::Ghost)
            .size(Size::Small)
            .icon(Icon::Close)
    };
    assert_eq!(small().alone_icon_size(), 15.);
    assert_eq!(small().fitted_icon().alone_icon_size(), 13.);
}

/// The icon of a button without a label is 15 px on the boards, and the dots of a menu
/// button are 16 px (`Book.dc.html`, `Sync.dc.html`).
#[core::prelude::v1::test]
fn the_dots_of_a_menu_button_are_larger_than_another_icon_alone() {
    let alone = |icon| button("alone", Kind::Ghost).icon(icon).alone_icon_size();
    assert_eq!(alone(Icon::Plus), 15.);
    assert_eq!(alone(Icon::More), 16.);
}

/// `.btn svg` sets no colour: the icon beside the label is in the colour of the text, as
/// the eye of "Ignore for this book" (`HealthChecks.dc.html`). The chevron is in `icon`
/// (`.btn .chev`).
#[core::prelude::v1::test]
fn the_icon_of_a_button_takes_the_colour_of_its_text_and_the_chevron_icon() {
    let t = Theme::default_theme();
    let ink = t.colors.ink;
    assert_eq!(glyph_inks(t, Kind::Ghost, false, ink), (ink, t.colors.icon));
    assert_eq!(
        glyph_inks(t, Kind::Normal, false, ink),
        (ink, t.colors.icon)
    );
    let accent = t.colors.accent_ink;
    assert_eq!(glyph_inks(t, Kind::Normal, true, accent), (accent, accent));
    let on = t.colors.on_accent;
    assert_eq!(glyph_inks(t, Kind::Primary, false, on), (on, on));
}

/// The boards draw some icons at another size than the button gives: the eye of
/// `.btn-sm.btn-plain` and the × of a notice at 14 px.
#[core::prelude::v1::test]
fn an_icon_of_the_board_keeps_its_size() {
    let small = || {
        button("ignore", Kind::Ghost)
            .size(Size::Small)
            .icon(Icon::Ignore)
    };
    assert_eq!(small().label("Ignore").label_icon_size(13.), 13.);
    assert_eq!(small().icon_px(14.).label_icon_size(13.), 14.);
    assert_eq!(small().icon_px(14.).alone_icon_size(), 14.);
}

/// `.btn-sm` and `.btn-lg` come after `.btn-link` in `quire.css`, so the browser draws a
/// small link (`btn btn-sm btn-link`: "Clear all" and "Show all 9 shelves" of
/// `LibraryFilter.dc.html`, "+ Add a rule" of `LibrarySmartShelf.dc.html`) with 10 px at
/// each side. In the Linux captures of 2026-12-02 these links had 6 px, and stood 4 px
/// left of the boards.
#[core::prelude::v1::test]
fn a_small_link_keeps_the_side_padding_of_its_size() {
    let pad = |size: Size| side_padding(Kind::Link, size, size.metrics().1);
    assert_eq!(pad(Size::Small), 10.);
    assert_eq!(pad(Size::Medium), 6.);
    assert_eq!(pad(Size::Large), 18.);
    assert_eq!(side_padding(Kind::Ghost, Size::Medium, 13.), 13.);
}

/// A browser fades a disabled `.btn-primary` as one picture: a flat accent fill at 42 %
/// with no darker edge, and a label that is almost white on the foot of a sheet
/// (249,249,250 on `LibrarySmartShelfEmpty.dc.html`). GPUI fades each layer, so the
/// button gives faded colours itself and no opacity.
#[core::prelude::v1::test]
fn a_disabled_primary_button_fades_as_one_picture() {
    let t = Theme::default_theme();
    let (fill, edge, label) = faded_primary(&t.colors);
    assert_eq!(fill, (t.colors.accent & !0xff) | 107);
    assert_eq!(edge & 0xff, 0, "no edge darker than the fill");
    assert_eq!(label, 0xf9fafbff);
}

/// The arrow of a split button is a chevron alone in a square (`.btn-ic` in `.split`,
/// `LibraryAddMenu.dc.html`). A button with a label and a chevron keeps its padding.
#[core::prelude::v1::test]
fn a_chevron_alone_is_the_square_arrow_of_a_split_button() {
    let arrow = button("add-books-more", Kind::Primary)
        .caret()
        .joined(Joined::Left);
    assert!(arrow.chevron_alone());
    assert_eq!(arrow.joined, Some(Joined::Left));
    let sort = button("sort", Kind::Normal).label("Sort: Title").caret();
    assert!(!sort.chevron_alone());
}
