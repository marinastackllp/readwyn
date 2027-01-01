mod book;
pub mod covers;
mod cues;
mod failed;
mod frame;
pub mod gpu;
mod input;
mod materials;
pub mod native;
pub mod pages;
mod parts;
pub mod run;
mod walk;
pub(crate) mod window;

pub use parts::bar_left;
pub use ryn_view::library3d::AVAILABLE;

use std::sync::Arc;
use std::time::Instant;

use gpui::{
    AnyElement, App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, KeyBinding, KeyDownEvent, KeyUpEvent, ModifiersChangedEvent, MouseButton,
    MouseDownEvent, Task, Window, actions, canvas, div, prelude::*, px,
};
use ryn_api::{Backend, BookId, Level, Library3dBook, Library3dSettings, LibraryId};
use ryn_library3d::Tier;
use ryn_library3d::layout::Pick;
use ryn_library3d::movement::{EYE, FadeFrame, Input, Player, Pose, Transition, Vec3};
pub use ryn_scene3d::read::Phase as ReadPhase;
pub use ryn_scene3d::read::ReturnPhase;
use ryn_scene3d::read::{Read as ReadPlan, ReadFrame, Return as ReturnPlan};
use ryn_scene3d::{Library3d, Light, TAKE_OUT_TIME};
use ryn_view::library3d::Library3dScreen;
use ryn_view::library3d::state;
use ryn_view::open_stores::Touched;
use ryn_view::state::PrimaryAction;

use crate::assets::{Icon, icon};
use crate::background;
use crate::input::{InputEvent, TextInput};
use crate::theme::{self, Theme, shadows};
use crate::ui::{self, Kind, Size, TextStyled, c};
use native::Pointer;
use state::{Card, Line, Panel, SearchRow};

actions!(library3d, [Leave]);

static LIGHT_CACHE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub fn set_light_cache(root: std::path::PathBuf) {
    let _ = LIGHT_CACHE.set(root);
}

pub fn light_cache_root() -> Option<&'static std::path::Path> {
    LIGHT_CACHE.get().map(|p| p.as_path())
}

static NO_SCENE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn draw_no_scene() {
    NO_SCENE.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn draws_scene() -> bool {
    !NO_SCENE.load(std::sync::atomic::Ordering::Relaxed)
}

struct Drawing {
    scene: ryn_render3d::Scene,
    texts: Vec<ryn_render3d::SpineText>,
}

fn drawing(library: &Library3d, light: Light) -> Option<Drawing> {
    draws_scene().then(|| Drawing {
        scene: library.scene(light),
        texts: library.spine_texts(),
    })
}

pub const CONTEXT: &str = "Library3d";

pub fn bindings() -> Vec<KeyBinding> {
    vec![crate::keys::binding("cmd-[", Leave, Some(CONTEXT))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
}

pub const BAR_LEFT: f32 = 92.;
pub const BAR_LEFT_LINUX: f32 = 20.;
pub const WINDOW_PANEL_RIGHT: f32 = 20.;
pub const WINDOW_PANEL_PADDING: f32 = 5.;

pub const BAR_TOP: f32 = 9.;
pub const BAR_HEIGHT: f32 = 34.;
const FOV_DEGREES: f32 = ryn_library3d::movement::VIEW_FOV_DEGREES as f32;
const PUT_BACK_TIME: f64 = 0.45;
const UNWASH_TIME: f64 = 0.24;
const READER_WAIT: f64 = 8.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Library3dEvent {
    Leave,
    Read {
        book: BookId,
        private: bool,
    },
    /// `leaf` is in millimetres.
    Prepare {
        book: BookId,
        private: bool,
        leaf: [f32; 2],
    },
    Open(BookId),
    Details(BookId),
    Settings(Library3dSettings),
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct TakeOut {
    slot: usize,
    time: f64,
    back: bool,
    relock: bool,
    from: Option<ReadFrame>,
}

struct Reading {
    plan: ReadPlan,
    time: f64,
    action: PrimaryAction,
    sent: bool,
    relock: bool,
}

struct Returning {
    plan: ReturnPlan,
    time: f64,
    relock: bool,
    share: f32,
    waited: Option<f64>,
    handed: bool,
}

/// The pages come about 30 to 40 ms after the reader closes.
pub const BACK_PAGES_WAIT: f64 = 0.25;

struct Moving {
    transition: Transition,
    time: f64,
    then: Option<usize>,
}

impl Moving {
    fn end(&self) -> Pose {
        match &self.transition {
            Transition::Glide(g) => g.pose_at(g.duration()),
            Transition::Fade(f) => f.to,
        }
    }
}

struct Loaded {
    library: Library3d,
    drawing: Option<Drawing>,
    settings: Library3dSettings,
    settings_unread: bool,
    visit: state::Visit,
    materials: Option<ryn_api::Library3dMaterials>,
}

pub struct Library3dView {
    backend: Arc<dyn Backend>,
    pub screen: Library3dScreen,
    focus: FocusHandle,
    search_input: Entity<TextInput>,
    pub library: Option<Library3d>,
    pointer: Pointer,
    window_active: bool,
    keys: Input,
    player: Option<Player>,
    moving: Option<Moving>,
    take: Option<TakeOut>,
    reading: Option<Reading>,
    returning: Option<Returning>,
    pages: pages::Pages,
    read_pages: Option<pages::PagesInfo>,
    back_pages: Option<pages::PagesInfo>,
    unwash: Option<f64>,
    last_tick: Option<Instant>,
    last_pose: Option<Pose>,
    camera_moved: bool,
    restore: Option<(Tier, Pose)>,
    light: Light,
    accent: u32,
    gpu: std::rc::Rc<std::cell::RefCell<gpu::Gpu>>,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    encoder_set: bool,
    focus_next: bool,
    cues: cues::Cues,
    panel_focus: FocusHandle,
    focus_panel: bool,
    arrival: Option<String>,
    greeted: bool,
    failed_focus: FocusHandle,
    focus_failed: bool,
    run: Option<run::Player>,
    _tasks: Vec<Task<()>>,
    _subscriptions: Vec<gpui::Subscription>,
}

impl EventEmitter<Library3dEvent> for Library3dView {}

impl Focusable for Library3dView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn camera(pose: &Pose) -> ryn_render3d::Camera {
    ryn_render3d::Camera {
        position: [pose.eye.x as f32, pose.eye.y as f32, pose.eye.z as f32],
        yaw: pose.yaw as f32,
        pitch: pose.pitch as f32,
        fov_y: FOV_DEGREES.to_radians(),
        ..ryn_render3d::Camera::default()
    }
}

fn linear(rgba: u32) -> [f32; 3] {
    ryn_scene3d::look::linear(rgba >> 8)
}

impl Library3dView {
    pub fn new(
        backend: Arc<dyn Backend>,
        library: LibraryId,
        level: Level,
        count: usize,
        restore: Option<(Tier, Pose)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Library3dView {
        let search_input = cx.new(|cx| {
            TextInput::new(ryn_text::text!("library3d-search-placeholder"), cx)
                .bare()
                .passes_arrows()
        });
        let t = theme::active(cx);
        let light = if t.dark { Light::Dusk } else { Light::Day };
        let accent = t.colors.accent;
        let mut subscriptions = vec![cx.subscribe(
            &search_input,
            |this: &mut Self, _, event: &InputEvent, cx| match event {
                InputEvent::Changed(text) => this.search(text, cx),
                InputEvent::Submitted(_) => this.go_to_match(None, cx),
            },
        )];
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            this.window_active = window.is_window_active();
            if !window.is_window_active() {
                this.pointer.unlock();
                this.keys = Input::default();
                cx.notify();
            }
        }));
        subscriptions.push(cx.on_focus_lost(window, |_, window, cx| {
            // GPUI calls this inside the draw, where a notify asks for no frame.
            cx.defer_in(window, |this, _, cx| {
                this.take_focus();
                cx.notify();
            });
        }));
        let focus = cx.focus_handle().tab_stop(true);
        window.focus(&focus);
        let mut pointer = Pointer::default();
        let mut moves = pointer.wake_on_move();
        let wake = cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while moves.next().await.is_some() {
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        let mut view = Library3dView {
            backend,
            screen: Library3dScreen::new(library, level, count),
            focus,
            search_input,
            library: None,
            pointer,
            window_active: window.is_window_active(),
            keys: Input::default(),
            player: None,
            moving: None,
            take: None,
            reading: None,
            returning: None,
            pages: pages::Pages::None,
            read_pages: None,
            back_pages: None,
            unwash: None,
            last_tick: None,
            last_pose: None,
            camera_moved: false,
            restore,
            light,
            accent,
            gpu: Default::default(),
            encoder_set: false,
            focus_next: false,
            cues: cues::Cues::default(),
            panel_focus: cx.focus_handle().tab_stop(true),
            focus_panel: false,
            arrival: None,
            greeted: false,
            failed_focus: cx.focus_handle().tab_stop(true),
            focus_failed: false,
            run: run::Player::new(),
            _tasks: vec![wake],
            _subscriptions: subscriptions,
        };
        view.gpu.borrow_mut().asked = Some(std::time::Instant::now());
        view.load(cx);
        view
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let library = self.screen.library_id.clone();
        let light = self.light;
        let order = crate::shared::store_orders(cx).library3d.clone();
        let task = background::run(
            &self.backend,
            cx,
            move |backend| {
                let visited = ryn_view::library3d::actions::load(backend, &library, &order)?;
                let library = Library3d::new(visited.books, visited.visit.tier);
                let materials = ryn_view::library3d::actions::materials(backend, library.tier).ok();
                ryn_scene3d::assets::use_folder(
                    materials
                        .as_ref()
                        .and_then(ryn_view::library3d::materials::scene_folder)
                        .map(std::path::PathBuf::from),
                );
                ryn_scene3d::plates::set_fonts(gpu::fonts());
                let drawing = drawing(&library, light);
                ryn_api::ApiResult::Ok(Loaded {
                    library,
                    drawing,
                    settings: visited.settings,
                    settings_unread: visited.settings_unread,
                    visit: visited.visit,
                    materials,
                })
            },
            |view, loaded, cx| match loaded {
                Ok(loaded) => view.loaded(loaded, cx),
                Err(error) => {
                    view.load_failed(&error.message);
                    cx.notify();
                }
            },
        );
        self._tasks.push(task);
    }

    fn loaded(&mut self, loaded: Loaded, cx: &mut Context<Self>) {
        let library = loaded.library;
        // Not the tier of the visit: the layout takes a larger one if the books do not fit.
        self.screen.apply_loaded(
            library.len(),
            library.tier,
            loaded.visit.change,
            loaded.settings,
            loaded.settings_unread,
        );
        let start = match ryn_view::library3d::restored_pose(self.restore.take(), library.tier) {
            Some(pose) => Player::take_over(library.world(), pose),
            None => {
                let entrance = library.entrance();
                Player::new(
                    library.world(),
                    entrance.eye - Vec3::new(0.0, EYE, 0.0),
                    entrance.yaw,
                )
            }
        };
        self.player = Some(start);
        {
            let mut gpu = self.gpu.borrow_mut();
            gpu.spines = Some(Arc::new(covers::Spines::new(
                self.backend.clone(),
                self.screen.library_id.clone(),
                (0..library.len())
                    .map(|slot| library.book(slot).id)
                    .collect(),
            )));
            gpu.set_drawing(loaded.drawing);
            gpu.light = Some(self.light);
            gpu.cache_dir = self.light_cache_dir();
        }
        self.library = Some(library);
        self.share_settings(cx);
        if let Some(m) = &loaded.materials {
            let step = self.screen.apply_materials(m);
            self.materials_step(step, false, cx);
        }
        cx.notify();
    }
}

impl Render for Library3dView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme::active(cx);
        self.follow_theme(t);
        self.follow_renderer();
        if std::mem::take(&mut self.focus_next) {
            window.focus(&self.focus);
        }
        if std::mem::take(&mut self.focus_failed) {
            window.focus(&self.failed_focus);
            window.set_focus_visible(true);
        }
        if self.focus_panel && self.screen.panel_slot.is_some() {
            self.focus_panel = false;
            window.focus(&self.panel_focus);
            window.set_focus_visible(true);
        }
        self.play_run(cx);
        self.tick(cx.background_executor().now());
        self.follow_camera();
        self.greet();
        self.ask_covers(cx);
        if self
            .reading
            .as_ref()
            .is_some_and(|r| !r.sent && r.time >= r.plan.duration())
        {
            self.finish_read(cx);
        }
        if self.library.is_some()
            && self.screen.failed.is_none()
            && self.motion().draws_next_frame()
        {
            window.request_animation_frame();
        } else {
            // The time of a wait is not a step of the movement.
            self.last_tick = None;
        }
        let scene = self.render_scene(window, cx);
        let chrome = crate::chrome::Chrome::of(window, cx);
        let body = &t.text.body;
        let root = div()
            .id("library3d")
            .key_context(CONTEXT)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_key_up(cx.listener(Self::on_key_up))
            .on_modifiers_changed(cx.listener(Self::on_modifiers))
            .on_action(cx.listener(|this, _: &Leave, _, cx| this.leave(cx)))
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(c(if t.dark { 0x141a26ff } else { 0xcfc5b6ff }))
            .text_color(c(t.colors.ink))
            .font_family(body.family)
            .text_size(px(13.5))
            .line_height(px(20.))
            .child(scene);
        if let Some(failure) = self.screen.failed {
            return root
                .child(self.render_failed(t, failure, cx))
                .children(Self::render_window_panel(t, chrome));
        }
        let bar = self.render_bar(t, chrome, cx);
        let window_panel = Self::render_window_panel(t, chrome);
        let locked = self.pointer.is_locked();
        let card = self
            .card()
            .cloned()
            .map(|card| self.render_card(t, &card, cx));
        let search = self
            .screen
            .search_open
            .then(|| self.render_search(t, window, cx));
        let panel = self.panel().map(|p| self.render_panel(t, p, cx));
        let question = self.render_materials_question(t, cx);
        let progress = self.render_materials_progress(t, cx);
        let cover = self.fade_cover();
        let wash = self.wash();
        let opening = self
            .screen
            .shows_opening(self.shown())
            .then(|| self.render_opening(t));
        let strong = crate::a11y::stronger_contrast(cx);
        let outline = self.render_outline(t, strong, window);
        let caption = self.render_caption(t, strong);
        root.children(outline)
            .when(cover > 0.0, |d| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .bg(c(0x000000ff))
                        .opacity(cover),
                )
            })
            .when(wash > 0.0, |d| {
                d.child(
                    div()
                        .debug_selector(|| "library3d-wash".into())
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .bg(c(t.colors.reader_ground))
                        .opacity(wash),
                )
            })
            .when(
                locked && !self.screen.keyboard && panel.is_none() && search.is_none(),
                |d| d.child(self.render_cross()),
            )
            .children(opening)
            .child(bar)
            .children(window_panel)
            .children(card)
            .children(question)
            .children(progress)
            .children(search)
            .children(panel)
            .child(caption)
    }
}

#[cfg(test)]
#[path = "settings_order_tests.rs"]
mod settings_order_tests;

#[cfg(test)]
#[path = "settings_unread_tests.rs"]
mod settings_unread_tests;
