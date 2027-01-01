use gpui::{
    AnyElement, ClickEvent, Context, ParentElement, SharedString, Styled, div, prelude::*, px,
};
use ryn_api::{Library3dSettings, LibraryId};
use ryn_library3d::Tier;
use ryn_view::failure::Place;
use ryn_view::failure::Try;
use ryn_view::library3d::state;
use ryn_view::open_stores::Touched;
use ryn_view::settings::actions as settings_actions;
use ryn_view::settings::notices::Setting;
use ryn_view::settings::state::{
    Confirm, ConfirmCall, MaterialsLine, look_speed_note, materials_line, materials_note,
    moving_note, tier_items,
};

use super::stored_fields::stored_fields;
use super::{
    Rows, SettingsMenu, SettingsWindow, SlidBy, Slider, anchor, chosen_item, list, list_row,
    menu_button, row_text, small_button, tile,
};
use crate::assets::{Icon, icon};
use crate::shared::{self, Change};
use crate::theme::Theme;
use crate::ui::{self, Kind, TextStyled, c};

pub(crate) fn library3d_try(before: &Library3dSettings, now: &Library3dSettings) -> Try {
    Try::of_fields(
        "library-3d",
        Place::App,
        &stored_fields(before),
        stored_fields(now),
    )
}

impl SettingsWindow {
    pub(super) fn render_library3d(&mut self, t: &Theme, cx: &mut Context<Self>) -> Rows {
        let mut rows = Rows::new(self.one_column);
        if !self.state.libraries.is_empty() {
            let row = self.library3d_row(t, cx);
            rows.add(
                t,
                ryn_text::text!("settings-library3d-space"),
                Some(ryn_text::text!("settings-libraries-space-each-library").to_owned()),
                row,
            );
        }
        let share = state::look_speed_share(self.state.library3d.look_speed);
        rows.add_control(
            t,
            ryn_text::text!("settings-library3d-look-speed"),
            None,
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .pt(px(4.))
                .child(
                    div()
                        .debug_selector(|| "look-speed".into())
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .max_w(px(420.))
                        .child(
                            ui::sm(t)
                                .a11y_hidden()
                                .child(ryn_text::text!("settings-library3d-slower")),
                        )
                        .child(self.slider(t, Slider::LookSpeed, share, cx))
                        .child(
                            ui::sm(t)
                                .a11y_hidden()
                                .child(ryn_text::text!("settings-library3d-faster")),
                        ),
                )
                .child(
                    ui::sm(t)
                        .a11y_hidden()
                        .child(look_speed_note(ryn_api::system::MAC)),
                ),
        );
        rows.add(
            t,
            ryn_text::text!("settings-library3d-moving"),
            None,
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(ryn_view::library3d::state::settings_moving())
                .child(ui::sm(t).child(moving_note(ryn_api::system::NAME))),
        );
        if let Some(row) = self.materials_row(t, cx) {
            rows.add(
                t,
                ryn_text::text!("settings-library3d-materials"),
                None,
                row,
            );
        }
        rows.foot = Some(
            ui::sm(t)
                .pt(px(8.))
                .text_right()
                .child(ryn_text::text!(
                    "settings-library3d-changes-apply-right-away"
                ))
                .into_any_element(),
        );
        rows
    }

    fn materials_row(&mut self, t: &Theme, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let materials = self.state.materials.clone()?;
        let remove = |size: u64, cx: &mut Context<Self>| {
            small_button(
                "materials-remove",
                Kind::Normal,
                ryn_text::text!("settings-library3d-remove"),
            )
            .build(t)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.ask(Confirm::RemoveMaterials { size }, cx)
            }))
        };
        let line = match materials_line(&materials) {
            MaterialsLine::Kept(text) => div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(div().tnum().child(text))
                .child(remove(materials.kept, cx)),
            MaterialsLine::Progress(share, text) => div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(crate::job_notice::progress_line(
                    t,
                    120.,
                    share * 100.,
                    text.clone(),
                    text,
                ))
                .child(
                    small_button(
                        "materials-stop",
                        Kind::Normal,
                        ryn_text::text!("settings-library3d-stop"),
                    )
                    .build(t)
                    .min_w(px(84.))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.call(
                            Setting::MaterialsStop,
                            |reason| {
                                ryn_text::text!("shared-download-not-stopped", reason = reason)
                            },
                            cx,
                            settings_actions::stop_materials,
                            |view, (), cx| view.load_materials(cx),
                        );
                    })),
                ),
            MaterialsLine::None(text) => div().child(text),
            MaterialsLine::Agreed(text) => div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(div().min_w_0().child(text))
                .child(
                    small_button(
                        "materials-ask-first",
                        Kind::Normal,
                        ryn_text::text!("settings-library3d-ask-first"),
                    )
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.run_confirmed(ConfirmCall::RemoveMaterials, cx);
                    })),
                ),
            MaterialsLine::Error(text) => div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(ui::sm(t).text_color(c(t.colors.negative)).child(text))
                .when(materials.kept > 0, |d| d.child(remove(materials.kept, cx))),
        };
        Some(
            div()
                .debug_selector(|| "materials".into())
                .flex()
                .flex_col()
                .gap(px(6.))
                .pt(px(4.))
                .child(line)
                .child(ui::sm(t).child(materials_note())),
        )
    }

    pub(super) fn set_look_speed(&mut self, speed: f64, by: SlidBy, cx: &mut Context<Self>) {
        let again = by.stores_again(&shared::store_orders(cx).library3d);
        if let Some(settings) = self.state.look_speed_settings(speed, again) {
            self.set_library3d(settings, cx);
        }
    }

    fn set_library3d(&mut self, settings: Library3dSettings, cx: &mut Context<Self>) {
        if !self.state.library3d_read {
            self.load_library3d(cx);
            return;
        }
        let tried = library3d_try(&self.state.library3d, &settings);
        self.state.apply_library3d(settings.clone());
        shared::publish(Change::Library3d(settings.clone()), cx);
        let turn = shared::store_orders(cx).library3d.next();
        self.save(
            tried,
            Touched::default(),
            turn,
            None,
            cx,
            move |backend| settings_actions::set_library3d(backend, &settings),
            |_, _| {},
        );
        cx.notify();
    }

    /// `None` is Automatic.
    fn choose_tier(&mut self, library: LibraryId, tier: Option<Tier>, cx: &mut Context<Self>) {
        self.menu = None;
        let settings = self.state.tier_settings(&library, tier);
        self.set_library3d(settings, cx);
    }

    fn library3d_row(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let current = shared::hub(cx).read(cx).current_library.clone();
        let mut lst = list(t);
        for (index, library) in self.state.libraries.clone().into_iter().enumerate() {
            let books = self
                .state
                .stats
                .get(&library.id)
                .map_or(0, |s| s.books as usize);
            let stored = self.state.library3d.library(&library.id);
            let logo = if current.as_ref() == Some(&library.id) {
                tile(t.colors.well, t.colors.ink_2).child(icon(Icon::Enter, 15., c(t.colors.ink_2)))
            } else {
                tile(t.colors.well, t.colors.ink_2).child(ryn_view::state::initials(&library.name))
            };
            let menu_key = SettingsMenu::Library3dTier(library.id.clone());
            let open = self.menu.as_ref() == Some(&menu_key);
            let tier = state::tier_button(&stored, books);
            let spoken = ryn_text::text!(
                "settings-library3d-tier-spoken",
                name = library.name.as_str(),
                tier = tier.as_str()
            );
            let button = small_button(
                SharedString::from(format!("library3d-tier-{}", library.id.0)),
                Kind::Normal,
                &tier,
            )
            .caret()
            .pressed(open)
            .build(t);
            let button = menu_button(button, spoken.clone(), open)
                .debug_selector(move || format!("library3d-tier-{index}"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.toggle_menu(menu_key.clone(), cx)
                }));
            let menu = open.then(|| {
                let mut m = ui::menu(
                    t,
                    SharedString::from(format!("library3d-tier-menu-{index}")),
                )
                .a11y(gpui::A11y::labeled(gpui::Role::Menu, spoken));
                for (i, item) in tier_items(&stored, books).into_iter().enumerate() {
                    let tier = item.tier;
                    let id = library.id.clone();
                    m = m.child(
                        chosen_item(
                            ui::menu_item(t, ("library3d-tier-item", i), &item.label, item.chosen),
                            item.chosen,
                            &self.menu_focus,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.choose_tier(id.clone(), tier, cx)
                            },
                        )),
                    );
                }
                m.into_any_element()
            });
            lst = lst.child(
                list_row(t, index == 0)
                    .child(logo)
                    .child(
                        row_text().child(library.name.clone()).child(
                            match self.state.stats_unread.get(&library.id) {
                                Some(message) => ui::sm(t)
                                    .text_color(c(t.colors.negative))
                                    .child(message.clone()),
                                None => ui::sm(t).tnum().child(state::tier_line(&stored, books)),
                            },
                        ),
                    )
                    .child(anchor(button, menu, 32.)),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(lst)
            .child(ui::sm(t).child(ryn_text::text!(
                "settings-library3d-automatic-chooses-space-from-number"
            )))
            .into_any_element()
    }
}
