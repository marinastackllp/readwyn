//! The 3D library (`docs/library/3d.md`): the user walks through the books of the
//! current library, takes a book out, and opens it.
//!
//! The view fills the window: the sidebar hides, and the window controls stay in their place
//! ([`BAR_LEFT`]). It loads the books and builds the scene on a background
//! thread, then renders one frame for each frame of the display through the Metal frame
//! encoder of the window ([`gpu`]). Over the scene it draws the top bar, the crosshair,
//! the cards, the search, and the panel of a book ([`state`] words them). The movement
//! and the glides come from `ryn_library3d::movement`; the scene, the picking, and the
//! book in the hand from `ryn_scene3d`.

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
use ryn_view::state::PrimaryAction;

use crate::assets::{Icon, icon};
use crate::background;
use crate::input::{InputEvent, TextInput};
use crate::theme::{self, Theme, shadows};
use crate::ui::{self, Kind, Size, TextStyled, c};
use native::Pointer;
use state::{Card, Line, Panel, SearchRow};

actions!(library3d, [Leave]);

/// The root folder of the light cache of the 3D library (`Paths::light_cache` of
/// `ryn-host`): the app gives it at start. Without it (the tests), each renderer bakes.
static LIGHT_CACHE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// Sets the root folder of the light cache. The app calls it before `ryn_ui::run`.
pub fn set_light_cache(root: std::path::PathBuf) {
    let _ = LIGHT_CACHE.set(root);
}

pub fn light_cache_root() -> Option<&'static std::path::Path> {
    LIGHT_CACHE.get().map(|p| p.as_path())
}

/// The 3D library draws no scene: it never asks the GPU for a frame (`draw_no_scene`).
static NO_SCENE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Makes the 3D library draw no scene in this process, and so never fail on the GPU. The
/// headless layout tests call it before they open a window: the parts over the scene then
/// show the same on a computer with a GPU and without one (`docs/library/3d.md`, "When
/// the 3D library cannot open").
pub fn draw_no_scene() {
    NO_SCENE.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn draws_scene() -> bool {
    !NO_SCENE.load(std::sync::atomic::Ordering::Relaxed)
}

pub const CONTEXT: &str = "Library3d";

pub fn bindings() -> Vec<KeyBinding> {
    vec![crate::keys::binding("cmd-[", Leave, Some(CONTEXT))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
}

/// The left edge of the top bar on macOS: right of the window controls (`.l3bar`).
pub const BAR_LEFT: f32 = 92.;
/// The left edge of the top bar on Linux, which has no window controls there
/// (`LinuxLibrary3d.dc.html`).
pub const BAR_LEFT_LINUX: f32 = 20.;
/// The space between the panel of the window controls of Linux and the right edge of
/// the window (`.l3win`).
pub const WINDOW_PANEL_RIGHT: f32 = 20.;
/// The padding at each side of the window controls in their panel (`.l3win`).
pub const WINDOW_PANEL_PADDING: f32 = 5.;

/// The top of the top bar, so that its middle is at the middle of the 52 px strip.
pub const BAR_TOP: f32 = 9.;
pub const BAR_HEIGHT: f32 = 34.;
const FOV_DEGREES: f32 = ryn_library3d::movement::VIEW_FOV_DEGREES as f32;
const PUT_BACK_TIME: f64 = 0.45;
/// The time of the wash of the colour of the reader going away: after "Open" (the book
/// opens in another app) the view comes back to where the user stood.
const UNWASH_TIME: f64 = 0.24;
/// If the reader has not opened this long after a read (an error), the view comes back.
const READER_WAIT: f64 = 8.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Library3dEvent {
    Leave,
    Read {
        book: BookId,
        private: bool,
    },
    /// The main button of a book that opens the reader, at the click: the window opens the
    /// book in the background and paints the pages that the reader shows first for the
    /// open book, whose leaves are `leaf` millimetres (`pages`).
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
    /// The pointer was locked before the take-out: the put-back locks it again.
    relock: bool,
    /// A book that a stopped read left out of the hand: it goes back to its shelf from
    /// there (`Library3d::returning_moved`).
    from: Option<ReadFrame>,
}

/// "Read" on the panel of a book (`docs/library/3d.md`, "Reading at a table"): the walk to
/// a table, the book laid down and opened, then the reader.
struct Reading {
    plan: ReadPlan,
    time: f64,
    action: PrimaryAction,
    sent: bool,
    /// The pointer was locked before the take-out: a stopped read puts the book back and
    /// locks it again.
    relock: bool,
}

/// "‹ Back" from the reader after a read (`docs/library/3d.md`, "Reading at a table"): the
/// read in reverse, to the place of the click with the book on its shelf.
struct Returning {
    plan: ReturnPlan,
    time: f64,
    /// The pointer was locked before the take-out: the end of the return locks it again.
    relock: bool,
    /// The share of the book that the open book shows: of the pages of the read, then of
    /// the pages where the user stopped (`set_back_pages`).
    share: f32,
    /// The time that the return waited under the colour of the reader for the pages where
    /// the user stopped, while it waits (at most [`BACK_PAGES_WAIT`]).
    waited: Option<f64>,
    handed: bool,
}

/// "‹ Back": the longest wait under the colour of the reader for the pages where the user
/// stopped. They come about 30 to 40 ms after the reader closes; after the wait, the open
/// book shows the pages of the read.
pub const BACK_PAGES_WAIT: f64 = 0.25;

struct Moving {
    transition: Transition,
    time: f64,
    then: Option<usize>,
}

struct Loaded {
    library: Library3d,
    scene: ryn_render3d::Scene,
    texts: Vec<ryn_render3d::SpineText>,
    settings: Library3dSettings,
    settings_unread: bool,
    visit: state::Visit,
    /// The materials of this computer for the tier of the layout (`materials`).
    materials: Option<ryn_api::Library3dMaterials>,
}

pub struct Library3dView {
    backend: Arc<dyn Backend>,
    /// The state that every front end shares.
    pub screen: Library3dScreen,
    focus: FocusHandle,
    search_input: Entity<TextInput>,
    /// The plan of the scene. It stays here, and not in `screen`: it is a type of
    /// `ryn_scene3d`, which depends on the renderer.
    pub library: Option<Library3d>,
    pointer: Pointer,
    /// The window is the key window: the pointer can lock.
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
    /// The camera of the last frame, and whether it moved from the frame before
    /// (`state::Motion::camera`).
    last_pose: Option<Pose>,
    camera_moved: bool,
    restore: Option<(Tier, Pose)>,
    light: Light,
    accent: u32,
    gpu: std::rc::Rc<std::cell::RefCell<gpu::Gpu>>,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    encoder_set: bool,
    focus_next: bool,
    /// The sound cues of the shelf navigation (`cues`).
    cues: cues::Cues,
    /// The main button of the panel of a book: a take-out with the keys gives it the focus.
    panel_focus: FocusHandle,
    focus_panel: bool,
    /// What a screen reader says when the glide that goes on ends: the place of the book
    /// of a search, or the place of a sign.
    arrival: Option<String>,
    /// The 3D library opened: a screen reader said where the user is and the keys.
    greeted: bool,
    /// The button "Back to the library" of the state "failed" (`failed`): it takes the
    /// focus when the state comes.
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
        // The pointer is free when the window is not the key window.
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            this.window_active = window.is_window_active();
            if !window.is_window_active() {
                this.pointer.unlock();
                this.keys = Input::default();
                cx.notify();
            }
        }));
        let focus = cx.focus_handle().tab_stop(true);
        window.focus(&focus);
        // A view where nothing moves draws no frame: a movement of the mouse asks for one.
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
        let task = background::run(
            &self.backend,
            cx,
            move |backend| {
                let visited = ryn_view::library3d::actions::load(backend, &library)?;
                let library = Library3d::new(visited.books, visited.visit.tier);
                // The downloaded materials if the tier has every file, else plain materials
                // (`docs/library/3d.md`, "Assets").
                let materials = ryn_view::library3d::actions::materials(backend, library.tier).ok();
                ryn_scene3d::assets::use_folder(
                    materials
                        .as_ref()
                        .and_then(ryn_view::library3d::materials::scene_folder)
                        .map(std::path::PathBuf::from),
                );
                // The engraved plates use the faces of the spine titles.
                ryn_scene3d::plates::set_fonts(gpu::fonts());
                let (scene, texts) = (library.scene(light), library.spine_texts());
                ryn_api::ApiResult::Ok(Loaded {
                    library,
                    scene,
                    texts,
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
        // The layout takes a larger tier if the books do not fit in the tier of the visit.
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
            gpu.scene = Some(loaded.scene);
            gpu.texts = Some(loaded.texts);
            gpu.light = Some(self.light);
            gpu.cache_dir = self.light_cache_dir();
        }
        self.library = Some(library);
        self.share_settings(cx);
        if let Some(m) = &loaded.materials {
            let step = self.screen.apply_materials(m);
            self.materials_step(step, cx);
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
        // A take-out with the keys gives the focus to the main button once the panel shows.
        if self.focus_panel && self.screen.panel_slot.is_some() {
            self.focus_panel = false;
            window.focus(&self.panel_focus);
            window.set_focus_visible(true);
        }
        self.play_run(cx);
        self.tick();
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
        // A scene where nothing moves draws no new frame (`docs/library/3d.md`, "The
        // frames"). The keys, the mouse, and the work of the renderer ask for the next one.
        if self.library.is_some()
            && self.screen.failed.is_none()
            && self.motion().draws_next_frame()
        {
            window.request_animation_frame();
        } else {
            // The time of the wait is not a step of the movement: the frame that ends the
            // wait moves nothing yet.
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
        // The state "failed": the alert alone, with the window controls of Linux
        // (`Library3dFailed.dc.html`, `LinuxLibrary3dFailed.dc.html`).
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
        let card = if question.is_some() { None } else { card };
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
#[path = "settings_unread_tests.rs"]
mod settings_unread_tests;
