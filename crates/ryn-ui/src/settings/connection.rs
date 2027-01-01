use ryn_view::settings::devices as actions;

use super::*;
use crate::background;

impl SettingsWindow {
    fn switch(
        &mut self,
        tried: impl Into<Try>,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<Connection> + Send + 'static,
        done: impl FnOnce(&mut Self, Option<Connection>, &mut Context<Self>) + 'static,
    ) {
        self.state.message = None;
        cx.notify();
        let work = |backend: &dyn Backend| {
            work(backend).map_err(not_done(|reason| {
                ryn_text::text!("server-connection-not-changed", reason = reason)
            }))
        };
        let store = shared::open_stores(cx).begin_switch(work);
        let tried = self.begin_try(tried);
        let closed = tried.clone();
        background::run_past_close(
            &self.backend,
            cx,
            move |backend| store.run(backend),
            |_| true,
            move |view, switched, cx| {
                switched.show(|connection| {
                    let connection = view.take_result(&tried, already_said, connection);
                    done(view, connection, cx);
                    cx.notify();
                });
            },
            move |switched| {
                switched.show(|connection| {
                    after_close(&closed, already_said, connection, |connection| {
                        Some(Change::Connection(connection.clone()))
                    })
                })
            },
        );
    }

    fn switched(&mut self, connection: Option<Connection>, cx: &mut Context<Self>) {
        if let Some(connection) = connection {
            self.connection_changed(connection, cx);
        }
    }

    pub(super) fn connection_changed(&mut self, connection: Connection, cx: &mut Context<Self>) {
        self.begin_try(Setting::ConnectionCheck).saved();
        self.set_connection(connection.clone(), cx);
        shared::publish(Change::Connection(connection), cx);
        self.load_devices(cx);
    }

    pub(super) fn connect_to_address(&mut self, cx: &mut Context<Self>) {
        let Some(address) = actions::typed_address(&self.address_input.read(cx).text()) else {
            return;
        };
        if !crate::switch_may_go_on(cx) {
            return;
        }
        self.state.running_connects += 1;
        let held = crate::held_before_switch(cx);
        self.switch(
            Setting::Connection,
            cx,
            move |backend| held.run_then(backend, |b| actions::connect_to(b, &address)),
            |view, connection, cx| {
                view.state.running_connects -= 1;
                view.switched(connection, cx);
            },
        );
    }

    pub(super) fn pair_with_code(&mut self, cx: &mut Context<Self>) {
        let typed = self.code_input.read(cx).text();
        if !self.state.can_pair(&typed) || !crate::switch_may_go_on(cx) {
            return;
        }
        let Some(code) = self.state.begin_pair_with_code(&typed) else {
            return;
        };
        self.code_input
            .update(cx, |input, cx| input.set_text("", cx));
        let held = crate::held_before_switch(cx);
        self.switch(
            Setting::Pairing,
            cx,
            move |backend| held.run_then(backend, |b| actions::pair_with_code(b, &code)),
            |view, connection, cx| {
                view.state.pairing_runs = false;
                view.switched(connection, cx);
            },
        );
    }

    pub(super) fn ask_to_pair(&mut self, cx: &mut Context<Self>) {
        self.switch(Setting::Pairing, cx, actions::ask_to_pair, Self::switched);
    }

    pub(super) fn ask_for_level(&mut self, level: Level, cx: &mut Context<Self>) {
        let ask = move |backend: &dyn Backend| {
            actions::ask_for_level(backend, level).map_err(not_done(|reason| {
                ryn_text::text!("server-request-not-sent", reason = reason)
            }))
        };
        let store = shared::open_stores(cx).begin_change(Touched::default(), ask);
        let told = |connection: &Connection| Some(Change::Connection(connection.clone()));
        self.run_store(
            Setting::LevelAsked,
            store,
            cx,
            Self::connection_changed,
            told,
        );
    }

    pub(super) fn forget_server(&mut self, id: String, cx: &mut Context<Self>) {
        self.switch(
            Setting::ServerForgotten(&id.clone()),
            cx,
            move |backend| actions::forget_server(backend, &id),
            Self::switched,
        );
    }

    pub(super) fn choose_this_mac(&mut self, cx: &mut Context<Self>) {
        match self.state.choose_this_mac() {
            actions::ThisMacChoice::Confirm(confirm) => self.ask(confirm, cx),
            actions::ThisMacChoice::UseThisMac => self.use_this_mac(cx),
            actions::ThisMacChoice::Chosen => cx.notify(),
        }
    }

    pub(super) fn use_this_mac(&mut self, cx: &mut Context<Self>) {
        if !crate::switch_may_go_on(cx) {
            return;
        }
        self.state.choosing_another = false;
        let unread = self.state.connection_unread();
        let held = crate::held_before_switch(cx);
        self.switch(
            Setting::Connection,
            cx,
            move |backend| held.run_then(backend, actions::use_this_mac),
            move |view, connection, cx| {
                let is_done = connection.is_some();
                view.switched(connection, cx);
                if unread && is_done {
                    shared::publish(Change::Libraries, cx);
                }
            },
        );
    }
}
