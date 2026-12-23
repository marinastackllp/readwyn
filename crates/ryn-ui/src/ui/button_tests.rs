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

#[core::prelude::v1::test]
fn the_dots_of_a_menu_button_are_larger_than_another_icon_alone() {
    let alone = |icon| button("alone", Kind::Ghost).icon(icon).alone_icon_size();
    assert_eq!(alone(Icon::Plus), 15.);
    assert_eq!(alone(Icon::More), 16.);
}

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

#[core::prelude::v1::test]
fn a_small_link_keeps_the_side_padding_of_its_size() {
    let pad = |size: Size| side_padding(Kind::Link, size, size.metrics().1);
    assert_eq!(pad(Size::Small), 10.);
    assert_eq!(pad(Size::Medium), 6.);
    assert_eq!(pad(Size::Large), 18.);
    assert_eq!(side_padding(Kind::Ghost, Size::Medium, 13.), 13.);
}

#[core::prelude::v1::test]
fn a_disabled_primary_button_fades_as_one_picture() {
    let t = Theme::default_theme();
    let (fill, edge, label) = faded_primary(&t.colors);
    assert_eq!(fill, (t.colors.accent & !0xff) | 107);
    assert_eq!(edge & 0xff, 0, "no edge darker than the fill");
    assert_eq!(label, 0xf9fafbff);
}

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
