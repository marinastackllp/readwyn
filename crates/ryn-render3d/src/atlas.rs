//! The spine-title atlas.
//!
//! The nearest books get a slot in one R8 texture (`R8Unorm` coverage) with mipmaps. The
//! shader colours the coverage with the ink of the book. A worker thread draws the
//! spine text of a book into an upload buffer. The thread that encodes the frames then
//! writes the image from that buffer into the slot, and the new `atlas_rect` of the book
//! (and of the book that lost the slot) into the book buffer. The CPU never writes into the
//! atlas or the book buffer while the GPU can read them: all changes run in the order of
//! the command queue, so a frame that the GPU has not drawn yet still sees the slots of the
//! time when it was encoded.
//!
//! The spine images come from a second texture beside the title atlas: RGBA8 sRGB with mipmaps,
//! with each slot at the place of the title slot of the same number, at half the size. A slot of
//! the image atlas and the slot of the title atlas with the same number belong to the same book, so
//! `atlas_rect` addresses both. The shader samples the image a quarter of a texel inside the edges
//! of the slot, so that a neighbour slot does not bleed in. A book with an image and no slot shows
//! the far colour (its mean colour).
//!
//! Both renderers use this code. `atlas` of each backend gives the textures, the upload
//! buffers, and the copies.

use std::{
    collections::VecDeque,
    sync::{
        Arc,
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
    thread::{JoinHandle, ThreadId},
    time::Instant,
};

use crate::{
    BookInstance, Error, FLAG_NO_PRINT, SpineDirection, SpineImageKind, SpineImages, SpineStyle,
    SpineText,
    backend::{
        Buffer, Commands, Device, Texture,
        atlas::{
            UploadBuffer, Uploads, WorkerDevice, cover_mips, cover_texture, image_atlas,
            title_atlas, upload_buffer, worker_device,
        },
    },
    math::{Aabb, Frustum, Vec3, rotate},
    spine_draw::{FontSet, draw_cover, draw_spine, draw_title_page},
    spine_image::{SlotImage, crop_to_aspect, layout_size, mip_layout, write_slot_image},
    text::SpineFonts,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpineAtlasConfig {
    /// The pixels of one slot across the spine. A power of two of at least 32.
    pub slot_width: u32,
    /// The pixels of one slot along the spine. A multiple of `slot_width / 4`.
    pub slot_height: u32,
    /// The number of slots. The nearest books take all but a few, so that a slot is always
    /// free for the next book that comes near.
    pub slots: u32,
    /// Books farther than this from the camera, in metres, get no title.
    pub max_distance: f32,
    /// The most spine images that one frame copies into the atlas, with a blit pass before
    /// the scene pass on the thread that encodes the frames. A spine with an image copies
    /// into both atlases and counts twice. With one count, the frames of a long glide past
    /// 60,000 books missed the refresh more often than without the images.
    pub uploads_per_frame: u32,
}

impl Default for SpineAtlasConfig {
    fn default() -> Self {
        SpineAtlasConfig {
            slot_width: 128,
            slot_height: 1024,
            slots: 384,
            max_distance: 6.0,
            uploads_per_frame: 12,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpineStatus {
    /// The books that the last choice wants in the atlas.
    pub wanted: u32,
    /// The books whose title the atlas shows.
    pub shown: u32,
    /// Spine images that the worker draws or that wait for an upload.
    pub in_flight: u32,
    /// Spine images that the worker drew, in total.
    pub drawn: u64,
    /// Spine images that a frame copied into the atlas, in total.
    pub uploaded: u64,
    /// Spine images that were drawn on the thread that encodes the frames. Always 0.
    pub drawn_on_render_thread: u64,
    /// The time of the worker to draw the spine images, in total, in ms.
    pub draw_ms: f64,
    /// The time of the encoding thread for the uploads, in total, in ms.
    pub upload_ms: f64,
    /// Spine images of the source (`Renderer::set_spine_images`) that a frame copied into
    /// the spine image atlas, in total.
    pub images_uploaded: u64,
    /// The calls of the source by the worker, in total: one for each batch of jobs.
    pub image_batches: u64,
    /// The largest batch of books in one call of the source.
    pub largest_batch: u32,
    /// The upload passes that copied nothing, in total. It stays 0: the paravirtual Metal
    /// driver of a VM aborts on a blit encoder without a command.
    pub empty_upload_passes: u64,
    /// The bytes of the GPU memory of the spine-title atlas, with its mip levels.
    pub title_atlas_bytes: u64,
    /// The bytes of the GPU memory of the spine image atlas, with its mip levels. 0: no
    /// source of spine images.
    pub image_atlas_bytes: u64,
}

const NONE: u32 = u32::MAX;
/// The most spine images that wait for the worker at a time, and the most books of one call
/// of the source of spine images.
const MAX_IN_FLIGHT: usize = 32;
/// The bytes of a book from its `color` to the end of its `band_color`: the part of the
/// instance that the image of a book changes (docs/engine/render3d.md, "The spine image atlas").
pub(crate) const LOOK_BYTES: u64 = 28;

/// The look that the spine image gives a book: the kind of the image, its mean colour (the
/// far colour), and the ink of the title.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Look {
    kind: SpineImageKind,
    mean: [f32; 3],
    ink: [f32; 3],
}

impl Look {
    /// `b` with this look: the mean colour, the kind bits, and over a ground the ink as the
    /// band colour with `Ink::Band` and no foil.
    pub(crate) fn apply(&self, b: BookInstance) -> BookInstance {
        const INK_FOIL: u32 = 1 << 8 | 3 << 9;
        BookInstance {
            color: self.mean,
            style: (b.style & !(SpineImageKind::MASK | INK_FOIL))
                | SpineImageKind::bits(Some(self.kind)),
            band_color: match self.kind {
                SpineImageKind::Ground => self.ink,
                SpineImageKind::Printed => b.band_color,
            },
            ..b
        }
    }
}
pub(crate) enum CoverSource {
    /// A cover image, and the aspect ratio (width / height) of the front board: the worker
    /// crops the image at its centre to it.
    Image(crate::Texture, f32),
    Plain {
        text: Option<Arc<SpineText>>,
        style: u32,
        color: [f32; 3],
        band: [f32; 3],
        size: [f32; 3],
    },
    /// The first printed page (docs/engine/render3d.md, "The open book"): a half-title or a title
    /// page with the title and the author.
    Page {
        text: Option<Arc<SpineText>>,
        style: u32,
        size: [f32; 3],
    },
    /// The pages of the reader (`crate::OpenPages`): the left page and the right page side
    /// by side.
    Spread(crate::OpenPages),
}

impl CoverSource {
    fn is_page(&self) -> bool {
        matches!(self, CoverSource::Page { .. } | CoverSource::Spread(_))
    }

    /// For the pages of the reader: whether the left half has a page.
    fn spread(&self) -> Option<bool> {
        match self {
            CoverSource::Spread(pages) => Some(pages.left),
            _ => None,
        }
    }
}

struct SpineJob {
    atlas: u32,
    book: u32,
    slot: u32,
    generation: u32,
    text: Arc<SpineText>,
    style: u32,
    size: [f32; 3],
}

enum Job {
    Fonts(Box<SpineFonts>),
    Source(Option<Arc<dyn SpineImages>>),
    Spine(SpineJob),
    Cover {
        book: u32,
        request: u64,
        source: CoverSource,
    },
}

enum Done {
    Spine {
        atlas: u32,
        book: u32,
        slot: u32,
        generation: u32,
        buffer: UploadBuffer,
        /// The spine image in the layout of the image atlas, if the source gave one.
        image: Option<(UploadBuffer, SlotImage)>,
        /// The books of the call of the source, on the first job of each call; else 0.
        batch: u32,
        thread: ThreadId,
        ms: f64,
    },
    Cover {
        book: u32,
        request: u64,
        page: bool,
        texture: Texture,
    },
}

/// The worker thread of the spines (`ryn-render3d spines`). It takes the chosen books
/// without a slot as one batch, nearest first, and asks the source of spine images once for
/// the batch. It draws each spine into a new shared buffer, with its mip levels, and sends
/// the buffer back. It also draws the plain covers and the first printed pages.
pub(crate) struct Worker {
    jobs: Option<Sender<Job>>,
    done: Receiver<Done>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    /// A worker for title slots of `slot` pixels (the image slots are half as large) that
    /// asks `source` for the spine images.
    pub(crate) fn new(
        device: &Device,
        slot: (u32, u32),
        source: Option<Arc<dyn SpineImages>>,
    ) -> Worker {
        let (job_tx, job_rx) = channel::<Job>();
        let (done_tx, done_rx) = channel::<Done>();
        let device = worker_device(device);
        let spawned = std::thread::Builder::new()
            .name("ryn-render3d spines".into())
            .spawn(move || worker_main(device, slot, source, job_rx, done_tx));
        // The system refuses a thread when it is out of resources. The library then stays
        // usable: the books show no titles, and a job that is sent does nothing.
        let thread = match spawned {
            Ok(thread) => Some(thread),
            Err(e) => {
                eprintln!("render3d: the spine thread does not start: {e}");
                None
            }
        };
        Worker {
            jobs: thread.is_some().then_some(job_tx),
            done: done_rx,
            thread,
        }
    }

    fn send(&self, job: Job) {
        if let Some(tx) = &self.jobs {
            let _ = tx.send(job);
        }
    }

    pub(crate) fn set_source(&self, source: Option<Arc<dyn SpineImages>>) {
        self.send(Job::Source(source));
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.jobs.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn worker_main(
    device: WorkerDevice,
    slot: (u32, u32),
    mut source: Option<Arc<dyn SpineImages>>,
    jobs: Receiver<Job>,
    done: Sender<Done>,
) {
    let mut fonts: Option<FontSet> = None;
    let levels = mip_layout(slot.0, slot.1, 1);
    let size = layout_size(&levels, 1);
    let image_levels = mip_layout(slot.0 / 2, slot.1 / 2, 4);
    let image_size = layout_size(&image_levels, 4);
    let mut next: Option<Job> = None;
    loop {
        let job = match next.take() {
            Some(job) => job,
            None => match jobs.recv() {
                Ok(job) => job,
                Err(_) => break,
            },
        };
        match job {
            Job::Fonts(f) => fonts = Some(FontSet::new(&f)),
            Job::Source(s) => source = s,
            Job::Spine(first) => {
                // The jobs that wait (at most MAX_IN_FLIGHT) make one batch: one call of
                // the source for all of them.
                let mut batch = vec![first];
                while batch.len() < MAX_IN_FLIGHT {
                    match jobs.try_recv() {
                        Ok(Job::Spine(job)) => batch.push(job),
                        Ok(other) => {
                            next = Some(other);
                            break;
                        }
                        Err(_) => break,
                    }
                }
                let start = Instant::now();
                let (mut images, asked) = match &source {
                    Some(s) => {
                        let books: Vec<u32> = batch.iter().map(|j| j.book).collect();
                        (s.images(&books), batch.len() as u32)
                    }
                    None => (Vec::new(), 0),
                };
                images.resize(batch.len(), None);
                let ask_ms = start.elapsed().as_secs_f64() * 1000.0 / batch.len() as f64;
                let fonts = fonts.get_or_insert_with(|| FontSet::new(&SpineFonts::default()));
                for (k, (job, image)) in batch.into_iter().zip(images).enumerate() {
                    let start = Instant::now();
                    let (w, h) = (levels[0].1 as usize, levels[0].2 as usize);
                    let mut base = vec![0u8; w * h];
                    // A printed spine has its own title.
                    if !matches!(&image, Some(i) if i.kind == SpineImageKind::Printed) {
                        draw_spine(
                            fonts,
                            &job.text,
                            SpineStyle::from_bits(job.style),
                            job.size,
                            &mut base,
                            w,
                            h,
                            w,
                        );
                    }
                    let (buffer, ()) =
                        upload_buffer(&device, size, |all| write_mips(&base, &levels, all));
                    let image = image.and_then(|image| {
                        let coverage = Some((&base[..], w, h));
                        let height_mm = job.size[1] * 1000.0;
                        let (buffer, slot) = upload_buffer(&device, image_size, |out| {
                            write_slot_image(&image, coverage, height_mm, &image_levels, out)
                        });
                        slot.map(|s| (buffer, s))
                    });
                    let _ = done.send(Done::Spine {
                        atlas: job.atlas,
                        book: job.book,
                        slot: job.slot,
                        generation: job.generation,
                        buffer,
                        image,
                        batch: if k == 0 { asked } else { 0 },
                        thread: std::thread::current().id(),
                        ms: ask_ms + start.elapsed().as_secs_f64() * 1000.0,
                    });
                }
            }
            Job::Cover {
                book,
                request,
                source,
            } => {
                let fonts = fonts.get_or_insert_with(|| FontSet::new(&SpineFonts::default()));
                let page = source.is_page();
                let (w, h, rgba, srgb) = match source {
                    CoverSource::Image(t, aspect) => {
                        let t = crop_to_aspect(t, aspect);
                        let srgb = t.color_space == crate::ColorSpace::Srgb;
                        (t.width as usize, t.height as usize, t.rgba, srgb)
                    }
                    CoverSource::Spread(crate::OpenPages { image: t, .. }) => {
                        let srgb = t.color_space == crate::ColorSpace::Srgb;
                        (t.width as usize, t.height as usize, t.rgba, srgb)
                    }
                    CoverSource::Plain {
                        text,
                        style,
                        color,
                        band,
                        size,
                    } => {
                        let w = 512usize;
                        let h = ((w as f32 * size[1] / size[2].max(0.01)).round() as usize)
                            .clamp(64, 2048);
                        let text = text.map(|t| (*t).clone()).unwrap_or_default();
                        let rgba = draw_cover(
                            fonts,
                            &text,
                            SpineStyle::from_bits(style),
                            color,
                            band,
                            w,
                            h,
                        );
                        (w, h, rgba, true)
                    }
                    CoverSource::Page { text, style, size } => {
                        // The page under the front board: the page block less the overhang
                        // at the fore-edge and the joint at the spine.
                        let shape = crate::book_mesh::BookShape::of(style, size);
                        let pw = size[2] * 1000.0 - shape.overhang - shape.round - shape.corner;
                        let ph = size[1] * 1000.0 - 2.0 * shape.overhang;
                        let w = 512usize;
                        let h = ((w as f32 * ph / pw.max(1.0)).round() as usize).clamp(64, 2048);
                        let text = text.map(|t| (*t).clone()).unwrap_or_default();
                        let rgba =
                            draw_title_page(fonts, &text, SpineStyle::from_bits(style), w, h);
                        (w, h, rgba, true)
                    }
                };
                if w == 0 || h == 0 || rgba.len() != w * h * 4 {
                    continue;
                }
                let texture = cover_texture(&device, w, h, &rgba, srgb);
                let _ = done.send(Done::Cover {
                    book,
                    request,
                    page,
                    texture,
                });
            }
        }
    }
}

/// Writes level 0 and its box-filtered mip levels into the buffer of a spine image.
fn write_mips(base: &[u8], levels: &[(u64, u32, u32)], out: &mut [u8]) {
    let mut current = base.to_vec();
    for (k, &(offset, w, h)) in levels.iter().enumerate() {
        let (w, h) = (w as usize, h as usize);
        if k > 0 {
            let pw = w * 2;
            let mut next = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    let s = current[2 * y * pw + 2 * x] as u32
                        + current[2 * y * pw + 2 * x + 1] as u32
                        + current[(2 * y + 1) * pw + 2 * x] as u32
                        + current[(2 * y + 1) * pw + 2 * x + 1] as u32;
                    next[y * w + x] = ((s + 2) / 4) as u8;
                }
            }
            current = next;
        }
        out[offset as usize..][..w * h].copy_from_slice(&current);
    }
}

#[derive(Clone, Copy, Default)]
struct Slot {
    /// The book whose title the slot shows on the GPU timeline after the last encoded frame.
    shown: Option<u32>,
    /// The book whose image the worker draws for this slot, and the generation of the job.
    reserved: Option<u32>,
    generation: u32,
}

/// The books of one culling chunk, for the choice of the nearest books.
pub(crate) struct ChunkRef {
    pub start: u32,
    pub count: u32,
    pub bounds: Aabb,
}

pub(crate) struct Atlas {
    /// A number of this atlas: the work of an atlas that a new one replaced is dropped.
    id: u32,
    config: SpineAtlasConfig,
    cols: u32,
    rows: u32,
    pub(crate) texture: Texture,
    levels: Vec<(u64, u32, u32)>,
    /// The spine image atlas (docs/engine/render3d.md, "The spine image atlas"): RGBA8 sRGB,
    /// slots of half the size of the title slots at the same places. `None`: no source.
    pub(crate) images: Option<Texture>,
    image_levels: Vec<(u64, u32, u32)>,
    slots: Vec<Slot>,
    /// For each book: the slot whose image the GPU shows, or NONE.
    book_slot: Vec<u32>,
    reserved: Vec<bool>,
    texts: Vec<Option<Arc<SpineText>>>,
    /// The books whose spine shows no text ([`SpineDirection::Blank`]).
    blank: Vec<bool>,
    /// Centre, spine direction, style, size, colour, and band colour of each book, as the
    /// caller gave them.
    centres: Vec<Vec3>,
    spines: Vec<Vec3>,
    styles: Vec<u32>,
    sizes: Vec<[f32; 3]>,
    colors: Vec<[f32; 3]>,
    band_colors: Vec<[f32; 3]>,
    /// The look that the spine image of each book gives it, on the GPU timeline after the
    /// last encoded frame. It stays when the book loses its slot.
    looks: Vec<Option<Look>>,
    /// The books whose look the next frame writes into the book buffer.
    dirty_looks: Vec<u32>,
    bounds: Vec<Aabb>,
    wanted: Vec<bool>,
    wanted_count: u32,
    queue: VecDeque<u32>,
    in_flight: usize,
    ready: VecDeque<Done>,
    last_choice: Option<([f32; 3], f32, f32)>,
    frames: u64,
    status: SpineStatus,
}

impl Atlas {
    pub(crate) fn new(
        device: &Device,
        config: SpineAtlasConfig,
        books: &[BookInstance],
        texts: Vec<SpineText>,
        images: bool,
    ) -> Atlas {
        let sw = config.slot_width.clamp(32, 1024).next_power_of_two();
        let sh = config.slot_height.clamp(sw, 8192).div_ceil(sw / 4) * (sw / 4);
        let config = SpineAtlasConfig {
            slot_width: sw,
            slot_height: sh,
            slots: config.slots.max(1),
            ..config
        };
        let max_size = 16384u32;
        let cols = (max_size / sw).min(config.slots).max(1);
        let cols = cols.min(8192 / sw).max(1).min(config.slots);
        let rows = config.slots.div_ceil(cols);
        let levels = mip_layout(sw, sh, 1);
        let (texture, title_atlas_bytes) = title_atlas(device, cols * sw, rows * sh, levels.len());
        let n = books.len();
        let mut blank: Vec<bool> = texts
            .iter()
            .map(|t| t.direction == SpineDirection::Blank)
            .collect();
        blank.resize(n, false);
        let mut texts: Vec<Option<Arc<SpineText>>> = texts
            .into_iter()
            .map(|t| (!t.title.trim().is_empty()).then(|| Arc::new(t)))
            .collect();
        texts.resize(n, None);
        static NEXT_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        let mut atlas = Atlas {
            id: NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            config,
            cols,
            rows,
            texture,
            levels,
            images: None,
            image_levels: mip_layout(sw / 2, sh / 2, 4),
            slots: vec![Slot::default(); (cols * rows) as usize],
            book_slot: vec![NONE; n],
            reserved: vec![false; n],
            texts,
            blank,
            centres: books.iter().map(|b| b.position.into()).collect(),
            spines: books
                .iter()
                .map(|b| rotate(b.rotation, Vec3::new(0.0, 0.0, 1.0)))
                .collect(),
            styles: books.iter().map(|b| b.style).collect(),
            sizes: books.iter().map(|b| b.size).collect(),
            colors: books.iter().map(|b| b.color).collect(),
            band_colors: books.iter().map(|b| b.band_color).collect(),
            looks: vec![None; n],
            dirty_looks: Vec::new(),
            bounds: books
                .iter()
                .map(|b| Aabb::of_rotated_box(b.position.into(), b.rotation, b.size.into()))
                .collect(),
            wanted: vec![false; n],
            wanted_count: 0,
            queue: VecDeque::new(),
            in_flight: 0,
            ready: VecDeque::new(),
            last_choice: None,
            frames: 0,
            status: SpineStatus {
                title_atlas_bytes,
                ..SpineStatus::default()
            },
        };
        atlas.set_images(device, images);
        atlas
    }

    pub(crate) fn slot_size(&self) -> (u32, u32) {
        (self.config.slot_width, self.config.slot_height)
    }

    /// The largest distance of a title and of a spine image, in metres.
    pub(crate) fn max_distance(&self) -> f32 {
        self.config.max_distance
    }

    /// Creates (`on`) or drops the spine image atlas, for a new source of spine images.
    /// Every book loses its slot, so that the next frames draw each spine again with the
    /// images of the new source, and its look: the next frame writes the colours of the
    /// caller back. Gives the books that lost a slot: the caller clears their rectangles on
    /// the GPU.
    pub(crate) fn set_images(&mut self, device: &Device, on: bool) -> Vec<u32> {
        let images = on.then(|| {
            let (sw, sh) = (self.config.slot_width / 2, self.config.slot_height / 2);
            image_atlas(
                device,
                self.cols * sw,
                self.rows * sh,
                self.image_levels.len(),
            )
        });
        self.status.image_atlas_bytes = images.as_ref().map_or(0, |i| i.1);
        self.images = images.map(|i| i.0);
        let shown = self.shown_books();
        for s in self.slots.iter_mut() {
            if s.reserved.is_some() {
                // The image in work comes from the old source: a new generation drops it.
                s.generation = s.generation.wrapping_add(1);
            }
            *s = Slot {
                generation: s.generation,
                ..Slot::default()
            };
        }
        self.book_slot.fill(NONE);
        self.reserved.fill(false);
        self.queue.clear();
        self.last_choice = None;
        for (i, look) in self.looks.iter_mut().enumerate() {
            if look.take().is_some() {
                self.dirty_looks.push(i as u32);
            }
        }
        shown
    }

    /// Takes the looks of the books from the atlas that this one replaces: the book buffer
    /// keeps them until a new image comes.
    pub(crate) fn keep_looks(&mut self, old: &Atlas) {
        if old.looks.len() == self.looks.len() {
            self.looks.clone_from(&old.looks);
        }
    }

    /// `b` (as the caller gives it) as the GPU has it: with the look of its spine image, and
    /// with [`FLAG_NO_PRINT`] if its spine shows no text.
    pub(crate) fn on_gpu(&self, book: u32, mut b: BookInstance) -> BookInstance {
        let i = book as usize;
        if self.blank.get(i) == Some(&true) {
            b.flags |= FLAG_NO_PRINT;
        }
        match self.looks.get(i) {
            Some(Some(look)) => look.apply(b),
            _ => b,
        }
    }

    pub(crate) fn is_blank(&self, book: u32) -> bool {
        self.blank.get(book as usize) == Some(&true)
    }

    pub(crate) fn status(&self) -> SpineStatus {
        let mut s = self.status;
        s.wanted = self.wanted_count;
        s.shown = self.slots.iter().filter(|s| s.shown.is_some()).count() as u32;
        s.in_flight = (self.in_flight + self.ready.len()) as u32;
        s
    }

    /// Whether the atlas still has work for the last choice.
    pub(crate) fn busy(&self) -> bool {
        self.in_flight > 0 || !self.ready.is_empty() || !self.queue.is_empty()
    }

    /// Takes the new place and look of a book. A new style or size makes its title image
    /// stale: the book loses its slot (true: the caller clears its rectangle on the GPU),
    /// and the next choice draws it again.
    pub(crate) fn update_book(&mut self, book: u32, b: &BookInstance) -> bool {
        let i = book as usize;
        let redraw = self.styles[i] != b.style || self.sizes[i] != b.size;
        self.centres[i] = b.position.into();
        self.spines[i] = rotate(b.rotation, Vec3::new(0.0, 0.0, 1.0));
        self.styles[i] = b.style;
        self.sizes[i] = b.size;
        self.colors[i] = b.color;
        self.band_colors[i] = b.band_color;
        self.bounds[i] = Aabb::of_rotated_box(b.position.into(), b.rotation, b.size.into());
        self.last_choice = None;
        if !redraw {
            return false;
        }
        for s in self.slots.iter_mut() {
            if s.reserved == Some(book) {
                // The image in work shows the old look: a new generation drops it.
                s.reserved = None;
                s.generation = s.generation.wrapping_add(1);
            }
        }
        self.reserved[i] = false;
        let slot = self.book_slot[i];
        if slot == NONE {
            return false;
        }
        self.slots[slot as usize].shown = None;
        self.book_slot[i] = NONE;
        true
    }

    pub(crate) fn shown_books(&self) -> Vec<u32> {
        self.slots.iter().filter_map(|s| s.shown).collect()
    }

    pub(crate) fn text(&self, book: u32) -> Option<Arc<SpineText>> {
        self.texts.get(book as usize).cloned().flatten()
    }

    pub(crate) fn rect(&self, book: u32) -> [f32; 4] {
        match self.book_slot.get(book as usize) {
            Some(&s) if s != NONE => self.slot_rect(s),
            _ => [-1.0; 4],
        }
    }

    fn slot_rect(&self, slot: u32) -> [f32; 4] {
        let (sw, sh) = (
            self.config.slot_width as f32,
            self.config.slot_height as f32,
        );
        let (aw, ah) = (self.cols as f32 * sw, self.rows as f32 * sh);
        let x = (slot % self.cols) as f32 * sw;
        let y = (slot / self.cols) as f32 * sh;
        [
            (x + 0.5) / aw,
            (y + 0.5) / ah,
            (x + sw - 0.5) / aw,
            (y + sh - 0.5) / ah,
        ]
    }

    /// Chooses the books that get a slot: the nearest books whose spine faces the camera,
    /// in the view, nearer than `max_distance`.
    fn choose(&mut self, camera: Vec3, frustum: &Frustum, chunks: &[ChunkRef]) {
        let reserve = (self.slots.len() / 8).clamp(1, 16);
        let want = self.slots.len().saturating_sub(reserve).max(1);
        let max_d = self.config.max_distance;
        let mut near_chunks: Vec<(f32, usize)> = chunks
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                let d = distance_to_box(camera, &c.bounds);
                (d <= max_d && frustum.intersects(&c.bounds)).then_some((d, i))
            })
            .collect();
        near_chunks.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut candidates: Vec<(f32, u32)> = Vec::new();
        for &(d, ci) in &near_chunks {
            // Enough candidates, and the next chunks are all farther than the farthest one.
            if candidates.len() >= want * 2
                && candidates.iter().map(|c| c.0).fold(0.0, f32::max) < d * d
            {
                break;
            }
            let c = &chunks[ci];
            for i in c.start..c.start + c.count {
                let iu = i as usize;
                // A spine without text needs a slot only for its image.
                if self.texts[iu].is_none() || self.blank[iu] && self.images.is_none() {
                    continue;
                }
                let to_camera = camera - self.centres[iu];
                let d2 = to_camera.dot(to_camera);
                if d2 > max_d * max_d || self.spines[iu].dot(to_camera) <= 0.0 {
                    continue;
                }
                if !frustum.intersects(&self.bounds[iu]) {
                    continue;
                }
                candidates.push((d2, i));
            }
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        candidates.truncate(want);
        self.wanted.iter_mut().for_each(|w| *w = false);
        for &(_, i) in &candidates {
            self.wanted[i as usize] = true;
        }
        self.wanted_count = candidates.len() as u32;
        self.queue = candidates
            .iter()
            .map(|&(_, i)| i)
            .filter(|&i| self.book_slot[i as usize] == NONE && !self.reserved[i as usize])
            .collect();
    }

    /// A slot for a new image: a free one, else one whose book is no longer wanted.
    fn free_slot(&self) -> Option<u32> {
        let free = self
            .slots
            .iter()
            .position(|s| s.shown.is_none() && s.reserved.is_none());
        free.or_else(|| {
            self.slots.iter().position(|s| {
                s.reserved.is_none() && s.shown.is_some_and(|b| !self.wanted[b as usize])
            })
        })
        .map(|s| s as u32)
    }

    /// The work of one frame: chooses the books, sends drawing jobs to the worker, and
    /// encodes the uploads of the images that the worker drew. `book_buffer` gets the new
    /// rectangles of the books that got or lost a slot.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn update(
        &mut self,
        device: &Device,
        worker: &Worker,
        commands: &mut Commands<'_>,
        book_buffer: &Buffer,
        camera: Vec3,
        yaw_pitch: (f32, f32),
        frustum: &Frustum,
        chunks: &[ChunkRef],
        covers: &mut Covers,
    ) {
        let start = Instant::now();
        self.frames += 1;
        self.receive(worker, covers);
        let moved = match self.last_choice {
            None => true,
            Some((p, yaw, pitch)) => {
                let d = Vec3::from(p) - camera;
                d.dot(d) > 0.05 * 0.05
                    || (yaw - yaw_pitch.0).abs() > 0.03
                    || (pitch - yaw_pitch.1).abs() > 0.03
            }
        };
        if moved || self.frames.is_multiple_of(8) {
            self.choose(camera, frustum, chunks);
            self.last_choice = Some((camera.to_array(), yaw_pitch.0, yaw_pitch.1));
        }
        while self.in_flight < MAX_IN_FLIGHT {
            let Some(book) = self.queue.pop_front() else {
                break;
            };
            let b = book as usize;
            if self.book_slot[b] != NONE || self.reserved[b] {
                continue;
            }
            let Some(slot) = self.free_slot() else {
                self.queue.push_front(book);
                break;
            };
            let s = &mut self.slots[slot as usize];
            s.generation = s.generation.wrapping_add(1);
            s.reserved = Some(book);
            self.reserved[b] = true;
            self.in_flight += 1;
            worker.send(Job::Spine(SpineJob {
                atlas: self.id,
                book,
                slot,
                generation: s.generation,
                text: self.texts[b]
                    .clone()
                    .expect("choose queues only the books that have a text"),
                style: self.styles[b],
                size: self.sizes[b],
            }));
        }
        let mut rects: Vec<(u32, [f32; 4])> = Vec::new();
        let mut uploads = 0;
        self.drop_stale_jobs();
        if self.ready.is_empty() && self.dirty_looks.is_empty() {
            self.status.upload_ms += start.elapsed().as_secs_f64() * 1000.0;
            return;
        }
        let copies = Uploads::begin(device, commands);
        let render_thread = std::thread::current().id();
        while uploads < self.config.uploads_per_frame {
            let Some(done) = self.ready.pop_front() else {
                break;
            };
            let Done::Spine {
                atlas: _,
                book,
                slot,
                generation,
                buffer,
                image,
                batch: _,
                thread,
                ms,
            } = done
            else {
                continue;
            };
            self.status.drawn += 1;
            self.status.draw_ms += ms;
            if thread == render_thread {
                self.status.drawn_on_render_thread += 1;
            }
            let s = self.slots[slot as usize];
            self.reserved[book as usize] = false;
            if s.reserved != Some(book) || s.generation != generation {
                continue;
            }
            let x = (slot % self.cols) * self.config.slot_width;
            let y = (slot / self.cols) * self.config.slot_height;
            copies.levels(&buffer, &self.levels, 1, &self.texture, (x, y));
            // The spine image goes into the same place of the image atlas, at half the size.
            let look = match (image, &self.images) {
                (Some((buffer, slot_image)), Some(images)) => {
                    copies.levels(&buffer, &self.image_levels, 4, images, (x / 2, y / 2));
                    self.status.images_uploaded += 1;
                    Some(Look {
                        kind: slot_image.kind,
                        mean: slot_image.mean,
                        ink: slot_image.ink,
                    })
                }
                _ => None,
            };
            // A spine with an image copies into both atlases.
            let cost = if look.is_some() { 2 } else { 1 };
            if self.looks[book as usize] != look {
                self.looks[book as usize] = look;
                self.dirty_looks.push(book);
            }
            if let Some(old) = s.shown {
                self.book_slot[old as usize] = NONE;
                rects.push((old, [-1.0; 4]));
            }
            let s = &mut self.slots[slot as usize];
            s.shown = Some(book);
            s.reserved = None;
            self.book_slot[book as usize] = slot;
            rects.push((book, self.slot_rect(slot)));
            uploads += cost;
            self.status.uploaded += 1;
        }
        if rects.is_empty() && self.dirty_looks.is_empty() {
            self.status.empty_upload_passes += 1;
        }
        if !rects.is_empty() {
            copies.rects(book_buffer, &rects);
        }
        // The colour, the style, and the band colour of the books whose look changed: one
        // copy each, from a whole instance of the book as the GPU has it.
        if !self.dirty_looks.is_empty() {
            let books: Vec<BookInstance> = self
                .dirty_looks
                .iter()
                .map(|&b| self.on_gpu(b, self.caller_instance(b)))
                .collect();
            copies.looks(book_buffer, &self.dirty_looks, &books);
            self.dirty_looks.clear();
        }
        copies.finish(commands);
        self.status.upload_ms += start.elapsed().as_secs_f64() * 1000.0;
    }

    /// Takes the finished jobs at the front of the queue that have nothing to copy: their
    /// book lost the slot, or a new source cleared it. A job that stays at the front has a
    /// copy to make, so an upload pass is never empty (`SpineStatus::empty_upload_passes`).
    fn drop_stale_jobs(&mut self) {
        let render_thread = std::thread::current().id();
        while let Some(done) = self.ready.front() {
            let Done::Spine {
                book,
                slot,
                generation,
                thread,
                ms,
                ..
            } = done
            else {
                self.ready.pop_front();
                continue;
            };
            let (book, thread, ms) = (*book, *thread, *ms);
            let s = self.slots[*slot as usize];
            if s.reserved == Some(book) && s.generation == *generation {
                break;
            }
            self.status.drawn += 1;
            self.status.draw_ms += ms;
            if thread == render_thread {
                self.status.drawn_on_render_thread += 1;
            }
            self.reserved[book as usize] = false;
            self.ready.pop_front();
        }
    }

    /// The colour, the style, and the band colour of a book as the caller gave them, in an
    /// instance with the other fields at their defaults.
    fn caller_instance(&self, book: u32) -> BookInstance {
        let i = book as usize;
        BookInstance {
            color: self.colors[i],
            style: self.styles[i],
            band_color: self.band_colors[i],
            ..BookInstance::default()
        }
    }

    fn receive(&mut self, worker: &Worker, covers: &mut Covers) {
        loop {
            match worker.done.try_recv() {
                Ok(d @ Done::Spine { .. }) => {
                    if let Done::Spine { atlas, batch, .. } = d
                        && atlas == self.id
                    {
                        self.in_flight = self.in_flight.saturating_sub(1);
                        if batch > 0 {
                            self.status.image_batches += 1;
                            self.status.largest_batch = self.status.largest_batch.max(batch);
                        }
                        self.ready.push_back(d);
                    }
                }
                Ok(Done::Cover {
                    book,
                    request,
                    page,
                    texture,
                }) => covers.ready(book, page, request, texture),
                Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => break,
            }
        }
    }

    pub(crate) fn send_fonts(worker: &Worker, fonts: SpineFonts) {
        worker.send(Job::Fonts(Box::new(fonts)));
    }
}

fn distance_to_box(p: Vec3, b: &Aabb) -> f32 {
    let c = b.center();
    let e = b.half_extent();
    let d = (p - c).abs() - e;
    let o = Vec3::new(d.x.max(0.0), d.y.max(0.0), d.z.max(0.0));
    o.length()
}

/// The cover textures of the moved books: at most a few, the last used kept. And the pages
/// of the open books (a first printed page, or the pages of the reader): only while the
/// book is moved (`Covers::keep_pages`).
#[derive(Default)]
pub(crate) struct Covers {
    entries: Vec<CoverEntry>,
    next_request: u64,
}

struct CoverEntry {
    book: u32,
    /// The pages of an open book, not the cover.
    page: bool,
    /// The pages of the reader, and whether their left half has a page.
    spread: Option<bool>,
    /// A cover image of the caller, not the plain cover.
    image: bool,
    request: u64,
    texture: Option<Texture>,
    needs_mips: bool,
    used: u64,
}

/// The most cover textures of moved books that the renderer keeps, and apart from them the
/// most page textures of open books. A new request over the limit removes the texture of
/// its kind that was used longest ago. The renderer keeps the covers of the last few
/// books, so a new take-out of a book needs no new image (`docs/engine/render3d.md`, "Moved
/// books").
const MAX_COVERS: usize = 4;

impl Covers {
    /// Asks the worker for the cover (or the first page) of a book. A new request replaces
    /// the old one.
    pub(crate) fn request(&mut self, worker: &Worker, book: u32, source: CoverSource, now: u64) {
        let page = source.is_page();
        let spread = source.spread();
        let image = matches!(source, CoverSource::Image(..));
        self.entries.retain(|e| e.book != book || e.page != page);
        while self.entries.iter().filter(|e| e.page == page).count() >= MAX_COVERS {
            let oldest = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.page == page)
                .min_by_key(|(_, e)| e.used)
                .map(|(i, _)| i)
                .expect("the loop condition counted at least MAX_COVERS entries of this page");
            self.entries.remove(oldest);
        }
        self.next_request += 1;
        self.entries.push(CoverEntry {
            book,
            page,
            spread,
            image,
            request: self.next_request,
            texture: None,
            needs_mips: false,
            used: now,
        });
        worker.send(Job::Cover {
            book,
            request: self.next_request,
            source,
        });
    }

    pub(crate) fn has(&self, book: u32, page: bool) -> bool {
        self.entries
            .iter()
            .any(|e| e.book == book && e.page == page)
    }

    /// True if the covers hold a cover image of the caller for the book (asked or ready).
    pub(crate) fn has_image(&self, book: u32) -> bool {
        self.entries
            .iter()
            .any(|e| e.book == book && !e.page && e.image)
    }

    pub(crate) fn is_ready(&self, book: u32, page: bool) -> bool {
        self.entries
            .iter()
            .any(|e| e.book == book && e.page == page && e.texture.is_some())
    }

    /// The pages of the reader of a book, if they are ready: whether their left half has
    /// a page.
    pub(crate) fn spread(&self, book: u32) -> Option<bool> {
        self.entries
            .iter()
            .find(|e| e.book == book && e.page && e.texture.is_some())
            .and_then(|e| e.spread)
    }

    /// True if the pages of the reader of a book wait for the worker or are ready.
    pub(crate) fn has_spread(&self, book: u32) -> bool {
        self.entries
            .iter()
            .any(|e| e.book == book && e.page && e.spread.is_some())
    }

    /// Drops the pages of the books that no frame moves: the book went back to its shelf.
    pub(crate) fn keep_pages(&mut self, moved: impl Fn(u32) -> bool) {
        self.entries.retain(|e| !e.page || moved(e.book));
    }

    fn ready(&mut self, book: u32, page: bool, request: u64, texture: Texture) {
        if let Some(e) = self
            .entries
            .iter_mut()
            .find(|e| e.book == book && e.page == page && e.request == request)
        {
            e.texture = Some(texture);
            e.needs_mips = true;
        }
    }

    /// The texture of the cover (or the first page) of a book, if it is ready. Encodes its
    /// mipmaps the first time.
    pub(crate) fn texture(
        &mut self,
        device: &Device,
        book: u32,
        page: bool,
        commands: &mut Commands<'_>,
        now: u64,
    ) -> Result<Option<Texture>, Error> {
        let Some(e) = self
            .entries
            .iter_mut()
            .find(|e| e.book == book && e.page == page)
        else {
            return Ok(None);
        };
        e.used = now;
        let Some(t) = e.texture.clone() else {
            return Ok(None);
        };
        if e.needs_mips {
            cover_mips(device, commands, &t)?;
            e.needs_mips = false;
        }
        Ok(Some(t))
    }
}

/// Receives the covers when no atlas exists.
pub(crate) fn receive_covers(worker: &Worker, covers: &mut Covers) {
    while let Ok(d) = worker.done.try_recv() {
        if let Done::Cover {
            book,
            request,
            page,
            texture,
        } = d
        {
            covers.ready(book, page, request, texture);
        }
    }
}

#[cfg(test)]
#[path = "atlas_tests.rs"]
mod tests;
