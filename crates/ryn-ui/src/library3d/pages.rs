//! The pages of the reader on the open book (`docs/library/3d.md`, "Reading at a table").
//!
//! "Read" prepares the reader at once: the window opens the book, lays out the spread
//! that the reader shows first, and paints its pages as print (`crate::reader::print`)
//! while the user carries the book to the table. The pages come here, and the renderer
//! shows them on the open book, at the share of the book that the user has read. If they
//! are not ready when the cover starts to open, the read waits a short moment; after
//! that, the book opens on its made-up first page, and pages that come later do not
//! change it.

use gpui::Context;
use ryn_api::BookId;
use ryn_scene3d::read::Read as ReadPlan;
use ryn_view::library3d::state::{ReadOpens, read_opens};
use ryn_view::state::PrimaryAction;

use super::{Library3dEvent, Library3dView, ReadPhase, run};

/// The longest wait of the cover for the pages: about as long as a reader takes to find
/// the page.
pub const PAGES_WAIT: f64 = 0.5;

#[derive(Clone)]
pub struct ReadPages {
    pub book: ryn_api::BookId,
    pub chapter: u32,
    pub page: usize,
    /// The share of the book before the right page (0 to 1).
    pub share: f32,
    /// The print: the left page and the right page side by side, RGBA8, rows from the
    /// top, ink on white paper.
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    /// The left half has a page.
    pub left: bool,
    pub paint_ms: f64,
}

impl std::fmt::Debug for ReadPages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReadPages")
            .field("book", &self.book)
            .field("chapter", &self.chapter)
            .field("page", &self.page)
            .field("share", &self.share)
            .field("size", &(self.width, self.height))
            .field("left", &self.left)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pages {
    /// No reader opens ("Open", a book that is not on this Mac): the made-up first page.
    None,
    /// The reader prepares the pages; `waited` is the time that the cover waited.
    Waiting {
        waited: f64,
    },
    Handed {
        share: f32,
        waited: f64,
    },
    Shown {
        share: f32,
    },
    /// The pages did not come in time: the made-up first page, for the rest of the read.
    Late,
}

impl Pages {
    pub fn of_read(reader: bool) -> Pages {
        if reader {
            Pages::Waiting { waited: 0.0 }
        } else {
            Pages::None
        }
    }

    /// The time of the read after `dt` more seconds from `time`: the cover waits for the
    /// pages (at most [`PAGES_WAIT`]) where it would start to open (`opens(t)` is true from
    /// the start of the opening on). `ready` tells whether the renderer has the texture of
    /// handed pages.
    pub fn advance(&mut self, opens: impl Fn(f64) -> bool, time: f64, dt: f64, ready: bool) -> f64 {
        if let Pages::Handed { share, .. } = *self
            && ready
        {
            *self = Pages::Shown { share };
        }
        let next = time + dt;
        let waited = match self {
            Pages::Waiting { waited } | Pages::Handed { waited, .. } => waited,
            _ => return next,
        };
        if opens(time) || !opens(next) {
            return next;
        }
        *waited += dt;
        if *waited > PAGES_WAIT {
            eprintln!(
                "3D library: the cover opens on the made-up first page: the pages of the \
                 reader did not come in {PAGES_WAIT} s"
            );
            *self = Pages::Late;
            return next;
        }
        time
    }

    /// Takes the pages of the reader, if the cover has not started to open (`opened`) and
    /// they did not come too late. True if the renderer gets them.
    pub fn give(&mut self, share: f32, opened: bool) -> bool {
        match *self {
            Pages::Waiting { waited } if !opened => {
                *self = Pages::Handed { share, waited };
                true
            }
            _ => false,
        }
    }

    pub fn fail(&mut self) {
        if matches!(self, Pages::Waiting { .. } | Pages::Handed { .. }) {
            *self = Pages::Late;
        }
    }

    /// The share of the book where the open book opens: the share of the pages of the
    /// reader once the renderer shows them, else the start.
    pub fn share(&self) -> f32 {
        match *self {
            Pages::Handed { share, .. } | Pages::Shown { share } => share,
            _ => 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PagesInfo {
    pub book: ryn_api::BookId,
    pub chapter: u32,
    pub page: usize,
    pub share: f32,
    pub left: bool,
    pub width: usize,
    pub height: usize,
}

impl ReadPages {
    pub fn info(&self) -> PagesInfo {
        PagesInfo {
            book: self.book,
            chapter: self.chapter,
            page: self.page,
            share: self.share,
            left: self.left,
            width: self.width,
            height: self.height,
        }
    }

    fn open_pages(self) -> ryn_render3d::OpenPages {
        ryn_render3d::OpenPages {
            image: ryn_render3d::Texture::rgba(
                self.width as u32,
                self.height as u32,
                self.rgba,
                ryn_render3d::ColorSpace::Srgb,
            ),
            left: self.left,
        }
    }
}

pub(super) fn opens(plan: &ReadPlan, t: f64) -> bool {
    matches!(
        plan.phase(t),
        ReadPhase::Open | ReadPhase::Enter | ReadPhase::Done
    )
}

impl Library3dView {
    pub(super) fn prepare_pages(
        &mut self,
        slot: usize,
        action: PrimaryAction,
        cx: &mut Context<Self>,
    ) {
        let opens = read_opens(action);
        self.pages = Pages::of_read(opens != ReadOpens::OtherApp);
        self.read_pages = None;
        let Some(library) = &self.library else { return };
        if let ReadOpens::Reader { private } = opens {
            cx.emit(Library3dEvent::Prepare {
                book: library.book(slot).id,
                private,
                leaf: leaf_size(library, slot),
            });
        }
    }

    pub fn reading_book(&self) -> Option<BookId> {
        let (library, r) = (self.library.as_ref()?, self.reading.as_ref()?);
        Some(library.book(r.plan.slot).id)
    }

    pub fn leaf_of(&self, book: BookId) -> Option<[f32; 2]> {
        let library = self.library.as_ref()?;
        Some(leaf_size(library, library.slot_of(book)?))
    }

    pub fn set_read_pages(&mut self, pages: ReadPages, cx: &mut Context<Self>) {
        let (Some(library), Some(r)) = (&self.library, &self.reading) else {
            return;
        };
        let slot = r.plan.slot;
        if library.book(slot).id != pages.book {
            return;
        }
        let opened = opens(&r.plan, r.time);
        let info = pages.info();
        dump(&pages, "read");
        if run::config().is_some() {
            eprintln!(
                "3D run: read: the pages of the reader in {:.0} ms ({}): {}",
                pages.paint_ms,
                if opened { "too late" } else { "in time" },
                describe(&info),
            );
        }
        if self.pages.give(pages.share, opened) {
            self.read_pages = Some(info);
            self.hand_pages(slot, pages);
        }
        cx.notify();
    }

    pub fn no_read_pages(&mut self, cx: &mut Context<Self>) {
        self.pages.fail();
        cx.notify();
    }

    pub fn read_pages(&self) -> Option<PagesInfo> {
        self.read_pages
    }

    /// The pages where the user stopped reading, after "‹ Back": the open book of the
    /// way back from the table shows them, at their share (the return waits a short moment
    /// for them under the colour of the reader). The renderer gets them while the book is
    /// out of its shelf; it drops them when the book is back.
    pub fn set_back_pages(&mut self, pages: ReadPages, cx: &mut Context<Self>) {
        let Some(slot) = self.library.as_ref().and_then(|l| l.slot_of(pages.book)) else {
            return;
        };
        self.back_pages = Some(pages.info());
        dump(&pages, "back");
        let share = pages.share;
        if self.moves(slot) {
            self.hand_pages(slot, pages);
            if let Some(r) = self.returning.as_mut().filter(|r| r.plan.slot == slot) {
                r.share = share;
                r.handed = true;
            }
        }
        cx.notify();
    }

    pub fn back_pages(&self) -> Option<PagesInfo> {
        self.back_pages
    }

    fn moves(&self, slot: usize) -> bool {
        self.reading.as_ref().is_some_and(|r| r.plan.slot == slot)
            || self.returning.as_ref().is_some_and(|r| r.plan.slot == slot)
            || self.take.is_some_and(|t| t.slot == slot)
    }

    fn hand_pages(&mut self, slot: usize, pages: ReadPages) {
        self.gpu
            .borrow_mut()
            .open_pages
            .push((slot as u32, Some(pages.open_pages())));
    }

    /// True if the view renders with a GPU. Without one (a Linux container), no pages wait
    /// to show: [`Self::pages_ready`] is true at once.
    pub fn has_renderer(&self) -> bool {
        self.gpu
            .try_borrow()
            .is_ok_and(|gpu| gpu.renderer.is_some())
    }

    pub(super) fn pages_ready(&self, slot: usize) -> bool {
        let Ok(gpu) = self.gpu.try_borrow() else {
            return false;
        };
        gpu.open_pages.is_empty()
            && gpu
                .renderer
                .as_ref()
                .is_none_or(|r| r.has_open_pages(slot as u32))
    }
}

fn leaf_size(library: &ryn_scene3d::Library3d, slot: usize) -> [f32; 2] {
    let instance = library.instance(slot);
    ryn_scene3d::leaf_size(instance.style, instance.size)
}

/// Writes the print of `pages` as a PNG file into the folder of the knob `READWYN_3D_PAGES_OUT`
/// ([`ryn_knobs::PAGES_OUT_3D`]), if the app has it: for the checks of the open book
/// (`render -- seats ... pages=FILE`).
fn dump(pages: &ReadPages, kind: &str) {
    if let Some(dir) = ryn_knobs::PAGES_OUT_3D.var_os() {
        let path = std::path::PathBuf::from(dir).join(format!(
            "{kind}-{}-{}-{}.png",
            pages.book.0, pages.chapter, pages.page
        ));
        let image = ryn_render3d::Image {
            width: pages.width as u32,
            height: pages.height as u32,
            rgba: pages.rgba.clone(),
        };
        std::thread::spawn(move || match image.save_png(&path) {
            Ok(()) => eprintln!("3D library: the print {}", path.display()),
            Err(e) => eprintln!("3D library: the print {}: {e}", path.display()),
        });
    }
}

pub fn describe(info: &PagesInfo) -> String {
    format!(
        // Not UI text: a description for the tests.
        "spread {}:{}, share {:.2}, {} page{}, {} × {} px",
        info.chapter,
        info.page,
        info.share,
        if info.left { 2 } else { 1 },
        if info.left { "s" } else { "" },
        info.width,
        info.height
    )
}

#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;
