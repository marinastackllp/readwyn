//! The frames of the 3D library: the pose, the tick, the scene, and the recorded runs.

use super::*;

impl Library3dView {
    pub fn place(&self) -> Option<(Tier, Pose)> {
        // During a read, in the reader, and on the way back: where the user stood when they
        // clicked "Read".
        if let Some(r) = &self.reading {
            return Some((self.screen.tier?, r.plan.from));
        }
        if let Some(r) = &self.returning {
            return Some((self.screen.tier?, r.plan.from));
        }
        Some((self.screen.tier?, self.pose()?))
    }

    /// True once the first frames of the scene are on the screen with their light, or
    /// the light takes long (`state::opening_ends`).
    pub fn shown(&self) -> bool {
        self.library.is_some() && self.gpu.borrow_mut().opening_ends()
    }

    pub fn pose(&self) -> Option<Pose> {
        if let Some(frame) = self.return_frame() {
            return Some(frame.pose);
        }
        if let Some(frame) = self.read_frame() {
            return Some(frame.pose);
        }
        if let Some(m) = &self.moving {
            return Some(match &m.transition {
                Transition::Glide(g) => g.pose_at(m.time),
                Transition::Fade(f) => f.at(m.time).pose,
            });
        }
        self.player.as_ref().map(Player::pose)
    }

    pub fn panel(&self) -> Option<Panel> {
        let library = self.library.as_ref()?;
        let slot = self.screen.panel_slot?;
        Some(state::panel(
            library.book(slot),
            library.section(slot),
            self.screen.level,
        ))
    }

    pub fn card(&self) -> Option<&Card> {
        self.screen.card()
    }

    pub(super) fn light_cache_dir(&self) -> Option<std::path::PathBuf> {
        light_cache_root().map(|root| {
            ryn_scene3d::light_cache::folder(root, &self.screen.library_id.0, self.light)
        })
    }

    /// Makes the scene again in a new light. Day and dusk are two scenes with their own
    /// bake: the encoder makes a new renderer with it at the next frame.
    pub(super) fn rebuild_scene(&mut self) {
        if self.screen.failed.is_some() {
            return;
        }
        if let Some(library) = &self.library {
            let dir = self.light_cache_dir();
            let mut gpu = self.gpu.borrow_mut();
            gpu.scene = Some(library.scene(self.light));
            gpu.texts = Some(library.spine_texts());
            gpu.light = Some(self.light);
            gpu.cache_dir = dir;
            gpu.asked = Some(std::time::Instant::now());
        }
    }

    pub fn take_focus(&mut self) {
        self.focus_next = true;
    }

    /// The colour of the reader over the frame: 0 none, 1 all. While the reader loads (after
    /// the read asked for it), the colour stays.
    pub(super) fn wash(&self) -> f32 {
        if self.returning.is_some() {
            return self.return_frame().map_or(0.0, |f| f.wash as f32);
        }
        if let Some(r) = &self.reading {
            return if r.sent {
                1.0
            } else {
                self.read_frame().map_or(0.0, |f| f.wash as f32)
            };
        }
        self.unwash
            .map_or(0.0, |t| 1.0 - (t / UNWASH_TIME).clamp(0.0, 1.0) as f32)
    }

    pub(super) fn stop_moving(&mut self) {
        // The pose of the glide, before the glide goes.
        let pose = self.pose();
        if let (Some(_), Some(pose), Some(library)) = (self.moving.take(), pose, &self.library) {
            self.player = Some(Player::take_over(library.world(), pose));
        }
    }

    /// What can change the picture at the next frame (`state::Motion`).
    pub fn motion(&self) -> state::Motion {
        let opening = !self.shown();
        let gpu = self.gpu.borrow();
        let taking = self.take.is_some_and(|t| t.back || t.time < TAKE_OUT_TIME);
        state::Motion {
            opening,
            renderer: gpu.busy(),
            animation: self.moving.is_some()
                || taking
                || self.reading.is_some()
                || self.returning.is_some()
                || self.unwash.is_some(),
            keys: self.keys.moves(),
            camera: self.camera_moved,
            run: self.run.is_some(),
        }
    }

    /// Takes the camera of this frame: it moved if it is not the camera of the frame
    /// before.
    pub(super) fn follow_camera(&mut self) {
        let pose = self.pose();
        self.camera_moved = match (&self.last_pose, &pose) {
            (Some(before), Some(after)) => state::camera_moved(before, after),
            (None, Some(_)) => true,
            _ => false,
        };
        self.last_pose = pose;
    }

    pub(super) fn tick(&mut self) {
        let now = Instant::now();
        let dt = self
            .last_tick
            .map_or(0.0, |t| now.duration_since(t).as_secs_f64())
            .min(0.25);
        self.last_tick = Some(now);
        let Some(library) = &self.library else {
            return;
        };
        let (dx, dy) = self.pointer.take();
        // The mouse takes over from the shelf navigation: the caption and the outline go.
        if (dx, dy) != (0.0, 0.0) && self.pointer.is_locked() && self.screen.keyboard {
            self.screen.free_walk();
        }
        if let Some(t) = &mut self.unwash {
            *t += dt;
            if *t >= UNWASH_TIME {
                self.unwash = None;
            }
        }
        let back_ready = self
            .returning
            .as_ref()
            .is_some_and(|r| r.handed && self.pages_ready(r.plan.slot));
        if let Some(r) = &mut self.returning {
            // The colour of the reader stays until the pages where the user stopped show,
            // a short moment at most.
            if let Some(waited) = &mut r.waited {
                *waited += dt;
                if back_ready || *waited > BACK_PAGES_WAIT {
                    r.waited = None;
                }
                return;
            }
            r.time += dt;
            if r.time >= r.plan.duration() {
                self.end_return();
            }
            return;
        }
        let ready = self
            .reading
            .as_ref()
            .is_some_and(|r| self.pages_ready(r.plan.slot));
        if let Some(r) = &mut self.reading {
            // The cover waits a moment for the pages of the reader (`pages`).
            r.time = self
                .pages
                .advance(|t| pages::opens(&r.plan, t), r.time, dt, ready);
            if r.sent && r.time > r.plan.duration() + READER_WAIT {
                self.end_read();
                self.unwash = Some(0.0);
            }
            return;
        }
        if let Some(m) = &mut self.moving {
            m.time += dt;
            if m.time >= m.transition.duration() {
                let end = match &m.transition {
                    Transition::Glide(g) => g.pose_at(g.duration()),
                    Transition::Fade(f) => f.to,
                };
                let then = m.then;
                self.moving = None;
                if let Some(words) = self.arrival.take() {
                    self.screen.say(words);
                }
                self.player = Some(Player::take_over(library.world(), end));
                if let Some(slot) = then {
                    self.log_panel(slot);
                    self.pointer.unlock();
                    self.take = Some(TakeOut {
                        slot,
                        time: 0.0,
                        back: false,
                        relock: false,
                        from: None,
                    });
                    self.screen.panel_slot = Some(slot);
                }
            }
        } else if let Some(player) = &mut self.player {
            if self.pointer.is_locked() && self.screen.panel_slot.is_none() {
                player.look(dx, dy, self.screen.settings.look_speed);
            }
            let keys = if self.screen.panel_slot.is_some() || self.screen.search_open {
                Input::default()
            } else {
                self.keys
            };
            player.update(library.world(), &keys, dt);
            // A press of C or V counts once.
            (self.keys.crouch, self.keys.tiptoe) = (false, false);
        }
        if let Some(take) = &mut self.take {
            take.time += dt;
            if take.back && take.time >= PUT_BACK_TIME {
                self.take = None;
            }
        }
    }

    fn moved_books(&self, pose: &Pose) -> Vec<ryn_render3d::MovedBook> {
        if let (Some(library), Some(r)) = (&self.library, &self.reading) {
            let t = r.time.min(r.plan.duration());
            return vec![library.read_moved(&r.plan, t).at_share(self.pages.share())];
        }
        if let (Some(library), Some(r)) = (&self.library, &self.returning) {
            let t = r.time.min(r.plan.duration());
            return vec![library.return_moved(&r.plan, t).at_share(r.share)];
        }
        let (Some(library), Some(take)) = (&self.library, &self.take) else {
            return Vec::new();
        };
        if let (true, Some(from)) = (take.back, &take.from) {
            let u = (take.time / PUT_BACK_TIME).min(1.0);
            return vec![
                library
                    .returning_moved(take.slot, from, pose, u)
                    .at_share(self.pages.share()),
            ];
        }
        let t = if take.back {
            (1.0 - take.time / PUT_BACK_TIME).max(0.0) * TAKE_OUT_TIME
        } else {
            take.time
        };
        vec![library.moved_book(take.slot, pose, t)]
    }

    /// The cover of the fade of Reduce Motion: 0 (none) to 1 (black).
    pub(super) fn fade_cover(&self) -> f32 {
        if self.reading.is_some() {
            return self.read_frame().map_or(0.0, |f| f.black as f32);
        }
        if self.returning.is_some() {
            return self.return_frame().map_or(0.0, |f| f.black as f32);
        }
        match &self.moving {
            Some(Moving {
                transition: Transition::Fade(f),
                time,
                ..
            }) => {
                let FadeFrame { cover, .. } = f.at(*time);
                cover as f32
            }
            _ => 0.0,
        }
    }

    pub(super) fn follow_theme(&mut self, t: &Theme) {
        let light = if t.dark { Light::Dusk } else { Light::Day };
        if light != self.light {
            self.light = light;
            self.rebuild_scene();
        }
        self.accent = t.colors.accent;
        self.gpu.borrow_mut().accent = linear(self.accent);
    }

    /// What the view did in this frame, for the record of a recorded run: `read`,
    /// `return`, `glide`, `fade`, `back`, `take`, `walk`, or `stand`.
    fn frame_state(&self) -> &'static str {
        if self.reading.is_some() {
            return "read";
        }
        if self.returning.is_some() {
            return "return";
        }
        match (&self.moving, &self.take) {
            (
                Some(Moving {
                    transition: Transition::Glide(_),
                    ..
                }),
                _,
            ) => "glide",
            (Some(_), _) => "fade",
            (None, Some(t)) if t.back => "back",
            (None, Some(_)) => "take",
            (None, None) if self.keys.moves() => "walk",
            _ => "stand",
        }
    }

    pub(super) fn play_run(&mut self, cx: &mut Context<Self>) {
        let Some(mut player) = self.run.take() else {
            return;
        };
        if self.play_run_frame(&mut player, cx) {
            self.run = Some(player);
        }
    }

    /// One frame of the run. False when the run is over.
    fn play_run_frame(&mut self, player: &mut run::Player, cx: &mut Context<Self>) -> bool {
        // A run never waits for a 3D library that could not open.
        if self.screen.failed.is_some() {
            eprintln!("3D run: the 3D library could not open");
            if !player.config.stay {
                cx.quit();
            }
            return false;
        }
        if self.library.is_none() {
            return true;
        }
        if !player.started {
            let ready = self.gpu.borrow().steady();
            if player.ready(ready) {
                self.start_pass(player, cx);
            }
            return true;
        }
        let dt = player.dt();
        let held =
            self.moving.is_some() || self.take.is_some_and(|t| t.back || t.time < TAKE_OUT_TIME);
        let tick = player.clock.tick(&player.run, dt, held);
        for action in tick.actions {
            self.run_action(action, cx);
        }
        if tick.look != (0.0, 0.0)
            && self.moving.is_none()
            && let Some(p) = &mut self.player
        {
            p.look(tick.look.0, tick.look.1, self.screen.settings.look_speed);
        }
        if !tick.done {
            return true;
        }
        let mut pass = self.take_pass();
        if let Some(pose) = self.pose() {
            pass.end = [pose.eye.x, pose.eye.y, pose.eye.z];
        }
        if player.end_pass(&pass) {
            self.start_pass(player, cx);
            true
        } else {
            player.finish();
            if player.config.leave {
                self.leave(cx);
            }
            if !player.config.stay {
                cx.quit();
            }
            false
        }
    }

    fn start_pass(&mut self, player: &mut run::Player, cx: &App) {
        let Some(library) = &self.library else {
            return;
        };
        let entrance = library.entrance();
        let pose = match &player.run.start {
            ryn_library3d::movement::run::Start::Entrance => entrance,
            ryn_library3d::movement::run::Start::View(name) => {
                library.layout.view(name).unwrap_or_else(|| {
                    eprintln!("3D run: no view {name}; the run starts at the entrance");
                    entrance
                })
            }
        };
        self.player = Some(Player::take_over(library.world(), pose));
        self.moving = None;
        self.take = None;
        self.screen.panel_slot = None;
        self.keys = Input::default();
        self.screen.cards.clear();
        self.screen.search_open = false;
        self.pointer.unlock();
        use ryn_library3d::layout::Marker;
        let markers = library.layout.books.iter().fold([0; 4], |mut n, b| {
            match b.marker {
                Marker::Ribbon { .. } if b.pull > 0.0 => n[0] += 1,
                Marker::Ribbon { .. } => n[1] += 1,
                Marker::Slip { accent: true } => n[2] += 1,
                Marker::Slip { accent: false } => n[3] += 1,
                Marker::None => {}
            }
            n
        });
        let header = format!(
            // Not UI text: a line of the log of a run.
            "run {} tier {:?} books {} floors {} light {:?} reduce-motion {} level {:?} \
             markers: {} forward with a ribbon, {} ribbons in line, {} accent slips, {} plain slips",
            player.config.file.display(),
            library.tier,
            library.len(),
            library.layout.floors(),
            self.light,
            crate::a11y::less_motion(cx),
            self.screen.level,
            markers[0],
            markers[1],
            markers[2],
            markers[3],
        );
        player.begin_pass(&header);
        self.gpu.borrow_mut().times = Some(gpu::FrameTimes::default());
    }

    fn take_pass(&mut self) -> run::Pass {
        let mut g = self.gpu.borrow_mut();
        let hz = f64::from(g.refresh_hz.unwrap_or(gpu::DEFAULT_REFRESH));
        let times = g
            .times
            .replace(gpu::FrameTimes::default())
            .unwrap_or_default();
        run::Pass {
            gpu: times.gpu_times(),
            intervals: times.intervals,
            states: times.states,
            encode: times.encode,
            hz,
            size: times.size,
            gpu_memory: times.gpu_memory,
            end: [0.0; 3],
        }
    }

    fn run_action(&mut self, action: ryn_library3d::movement::run::Action, cx: &mut Context<Self>) {
        use ryn_library3d::movement::run::{Action, index_at};
        let Some(library) = &self.library else {
            return;
        };
        match action {
            Action::Down(keys) => {
                keys.iter().for_each(|k| k.apply(&mut self.keys, true));
                if self.keys.moves() {
                    if self.moving.is_some() {
                        self.stop_moving();
                    }
                    if self.screen.panel_slot.is_some() {
                        self.put_back(cx);
                    }
                }
            }
            Action::Up(keys) => keys.iter().for_each(|k| k.apply(&mut self.keys, false)),
            Action::Look(dx, dy) => {
                if let Some(p) = &mut self.player {
                    p.look(dx, dy, self.screen.settings.look_speed);
                }
            }
            Action::Sweep { .. } => {}
            Action::Glide(share) => {
                if library.is_empty() {
                    eprintln!("3D run: no books in this library");
                } else {
                    let slot = index_at(share, library.len());
                    self.glide_to(slot, crate::a11y::less_motion(cx), cx);
                }
            }
            Action::Place(share) => {
                let place = index_at(share, library.layout.places.len());
                if library.layout.places.is_empty() {
                    eprintln!("3D run: no places in this tier");
                } else {
                    self.glide_to_place(place, crate::a11y::less_motion(cx), cx);
                }
            }
            Action::Take => {
                let Some(pose) = self.pose() else { return };
                match library.pick(pose.eye, pose.direction()) {
                    Some(Pick::Book(slot)) => self.take_out(slot, cx),
                    other => eprintln!("3D run: take: no book under the crosshair ({other:?})"),
                }
            }
            Action::Back => self.put_back(cx),
            Action::Read => {
                if self.screen.panel_slot.is_some() {
                    self.read(cx);
                } else {
                    eprintln!("3D run: read: no book in the hand");
                }
            }
            Action::Snapshot(name) => {
                if let Some(config) = run::config() {
                    let dir = config.out.parent().unwrap_or(std::path::Path::new("/tmp"));
                    self.gpu.borrow_mut().snapshot = Some(dir.join(format!("{name}.png")));
                }
            }
            Action::Click => {
                let Some(pose) = self.pose() else { return };
                let pick = library.pick(pose.eye, pose.direction());
                eprintln!("3D run: click on {pick:?}");
                match pick {
                    Some(Pick::Book(slot)) => self.take_out(slot, cx),
                    Some(Pick::Sign(place)) | Some(Pick::DirectoryLine { place, .. }) => {
                        self.glide_to_place(place, crate::a11y::less_motion(cx), cx)
                    }
                    None => {}
                }
            }
            Action::Search(text) => {
                self.set_search_text(&text, cx);
                let rows = self.search_rows();
                eprintln!(
                    "3D run: search \"{text}\": {}; {}",
                    state::matches_text(&self.screen.search_results),
                    rows.iter()
                        .take(3)
                        .map(|r| format!("{} ({}; {})", r.title, r.sub, r.section))
                        .collect::<Vec<_>>()
                        .join(" | ")
                );
                if let Some(m) = self.screen.search_results.matches.first() {
                    eprintln!("3D run: the search glides to book {}", m.position);
                }
                self.go_to_match(Some(0), cx);
            }
            Action::Aim(aim) => match library.layout.aim_point(aim) {
                Some(aim) => {
                    eprintln!("3D run: aim at {}", aim.log);
                    self.moving = None;
                    self.player = Some(Player::take_over(
                        library.world(),
                        Pose::looking_at(aim.eye, aim.point),
                    ));
                }
                None => eprintln!("3D run: nothing to aim at in this tier"),
            },
        }
    }

    pub(super) fn render_scene(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The state "failed" and the layout tests draw no scene: the view is only the stop
        // of the focus and the node of the screen reader.
        let draws = draws_scene() && self.screen.failed.is_none();
        #[cfg(target_os = "macos")]
        if draws && !self.encoder_set {
            window.set_metal_frame_encoder(Some(gpu::encoder(self.gpu.clone())));
            self.encoder_set = true;
        }
        // On Linux, the lock of the pointer needs the window.
        self.pointer.apply(window);
        self.gpu.borrow_mut().refresh_hz = native::refresh_rate(window);
        let pose = self.pose();
        let frame = pose.map(|p| (camera(&p), self.moved_books(&p), self.frame_state()));
        let gpu = self.gpu.clone();
        let paint = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let scale = window.scale_factor();
                let w = (f32::from(bounds.size.width) * scale).round() as u32;
                let h = (f32::from(bounds.size.height) * scale).round() as u32;
                let mut g = gpu.borrow_mut();
                if !draws || w == 0 || h == 0 || (g.renderer.is_none() && g.scene.is_none()) {
                    return;
                }
                // On Linux the view renders the frame itself and paints the last frame that
                // the GPU completed (`gpu`).
                #[cfg(not(target_os = "macos"))]
                g.collect(window);
                if let Some((camera, moved, state)) = frame
                    && let Some(buffer) = g.next_buffer(w, h)
                {
                    g.pending = Some(gpu::Pending {
                        buffer: buffer.clone(),
                        camera,
                        moved,
                        state,
                    });
                    #[cfg(target_os = "macos")]
                    window.paint_surface(bounds, buffer);
                    #[cfg(not(target_os = "macos"))]
                    g.encode_linux();
                }
                #[cfg(not(target_os = "macos"))]
                {
                    if let Some(picture) = g.shown() {
                        window
                            .paint_image(bounds, gpui::Corners::default(), picture, 0, false)
                            .ok();
                    }
                    // The frames in work come back in a later paint.
                    if g.in_work() {
                        window.request_animation_frame();
                    }
                }
            },
        )
        .size_full();
        div()
            .id("library3d-scene")
            .debug_selector(|| "library3d-scene".into())
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            // The 3D view is a Tab stop and a node of its own, beside the bar and the
            // cards: Full Keyboard Access stops only on a node that holds no control
            // (docs/ui/accessibility.md, "Full Keyboard Access").
            .track_focus(&self.focus)
            .a11y(gpui::A11y::labeled(gpui::Role::Group, state::screen_name()))
            .child(paint)
            .when(self.screen.failed.is_none(), |d| {
                d.on_mouse_down(MouseButton::Left, cx.listener(Self::on_scene_down))
            })
            .into_any_element()
    }

    /// The crosshair while the pointer is locked (`.cross`).
    pub(super) fn render_cross(&self) -> Div {
        let bar = |w: f32, h: f32| {
            div()
                .absolute()
                .w(px(w))
                .h(px(h))
                .rounded(px(1.))
                .bg(c(0xffffffff))
                .shadow(shadows(&[theme::Shadow::new(0., 0., 0., 1., 0x0d101759)]))
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .debug_selector(|| "library3d-cross".into())
                    .relative()
                    .size(px(14.))
                    .child(bar(2., 14.).left(px(6.)).top_0())
                    .child(bar(14., 2.).left_0().top(px(6.))),
            )
    }

    /// "Opening your library…" over the first frame (`Library3dOpening.dc.html`). It is a
    /// live status: the opening can take seconds, and Orca would say only "3D library
    /// panel" while the words show (`docs/ui/accessibility.md`, "The robots").
    pub(super) fn render_opening(&self, t: &Theme) -> Div {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(c(0x0d10172e))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .debug_selector(|| "library3d-opening".into())
                    .a11y(
                        gpui::A11y::labeled(gpui::Role::Status, state::opening())
                            .live(gpui::Live::Polite),
                    )
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .px(px(20.))
                    .py(px(14.))
                    .rounded(px(12.))
                    .bg(c(t.colors.panel))
                    .shadow(shadows(t.shadow.sheet))
                    .font_weight(FontWeight(500.))
                    .child(
                        div()
                            .size(px(18.))
                            .rounded_full()
                            .border_2()
                            .border_color(c(t.colors.line))
                            .border_t_2()
                            .child(
                                div()
                                    .size_full()
                                    .rounded_full()
                                    .border_t_2()
                                    .border_color(c(t.colors.accent)),
                            ),
                    )
                    // The status has the words as its name.
                    .child(div().a11y_hidden().child(state::opening())),
            )
    }
}
