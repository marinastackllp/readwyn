//! The public API of the renderer that is the same on both backends.

use std::time::{Duration, Instant};

use crate::{
    BookInstance, Camera, Error, Image, Scene, Settings, SpineText,
    atlas::{Atlas, CoverSource, SpineAtlasConfig, SpineStatus, Worker},
    backend::{self, Device, buffer_with},
    text::SpineFonts,
};

use super::{
    BOOK_CHUNK, Capabilities, Frame, FrameStats, LOD_CHUNK, OpenPages, Renderer, WORKER_MADE,
    is_cut, setup::chunk_bounds,
};

impl Renderer {
    pub fn with_default_device(scene: &Scene, settings: Settings) -> Result<Self, Error> {
        let device = backend::default_device()?;
        Self::new(&device, scene, settings)
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    pub fn capabilities(&self) -> &Capabilities {
        &self.caps
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    /// Changes the quality. A new sample count makes new render targets at the next frame.
    /// A new render scale makes no new texture.
    pub fn set_settings(&mut self, settings: Settings) {
        self.settings = settings;
        if let Some(c) = &self.adaptive {
            let config = c.state_config();
            self.adaptive = Some(c.reconfigure(config, settings));
        }
    }

    /// Turns the adaptive quality on or off (docs/engine/render3d.md, "Adaptive quality"). With it,
    /// the renderer measures the GPU time of each frame and lowers the detail of
    /// [`Settings`], level by level, before the frames miss the display refresh; it raises
    /// the detail again after a long run of fast frames.
    /// A new budget (another display) keeps the level of detail of the last frames.
    pub fn set_adaptive_quality(&mut self, config: Option<crate::AdaptiveQuality>) {
        self.adaptive = config.map(|c| match &self.adaptive {
            Some(old) => old.reconfigure(c, self.settings),
            None => crate::quality::Controller::new(c, self.settings),
        });
    }

    /// The metering of the view: the centre-weighted mean log luminance of the last metered
    /// picture (without its exposure), and the factor of the exposure of the last frame.
    pub fn view_metering(&self) -> (Option<f32>, f32) {
        (*self.view_log.lock(), self.view_factor.map_or(1.0, |f| f.0))
    }

    pub fn quality_state(&self) -> Option<crate::QualityState> {
        self.adaptive.as_ref().map(|c| c.state())
    }

    /// Feeds the GPU times of the completed frames to the adaptive quality. Gives true if the
    /// GPU time of this frame goes to the adaptive quality.
    pub(crate) fn measure_frame(&mut self, camera: &Camera) -> bool {
        let last = self.last_camera.replace(*camera);
        let Some(controller) = self.adaptive.as_mut() else {
            self.active = self.settings;
            return false;
        };
        let times: Vec<f32> = std::mem::take(&mut *self.gpu_times.lock());
        for t in times {
            controller.frame(t);
        }
        if last.is_some_and(|l| is_cut(&l, camera)) {
            controller.cut();
        }
        self.active = controller.apply(self.settings);
        // A frame with the work of the first frame (textures, the shadow map, the
        // environment) is not a measure of the frames to come. The frames that draw a face
        // of the environment or a reflection probe after the bake are: the user sees them.
        !(self.textures_need_mips || self.lighting_pending || self.shadow_pending)
    }

    pub fn last_stats(&self) -> FrameStats {
        self.stats
    }

    /// Draws the shadow map and the environment again with the next frame, for example
    /// after a change of the scheme.
    pub fn relight(&mut self) {
        self.lighting_pending = true;
    }

    /// Sets the accent colour of the slips of Next up books (linear RGB). It follows
    /// Settings › Appearance.
    pub fn set_accent(&mut self, color: [f32; 3]) {
        self.accent = color;
    }

    /// Gives the spine text of every book, in the order of [`Scene::books`], and starts the
    /// spine-title atlas (docs/engine/render3d.md, "The spine-title atlas"). A book with an empty
    /// title gets no title. Each frame then gives slots to the nearest books.
    pub fn set_spine_texts(
        &mut self,
        texts: Vec<SpineText>,
        fonts: SpineFonts,
        config: SpineAtlasConfig,
    ) -> Result<(), Error> {
        if texts.len() != self.book_count as usize {
            return Err(Error(format!(
                "{} spine texts for {} books",
                texts.len(),
                self.book_count
            )));
        }
        let books = self.cpu_books();
        let images = self.spine_source.is_some();
        let mut atlas = Atlas::new(&self.device, config, books, texts, images);
        // A new atlas has no titles: the next frame clears the old rectangles on the GPU.
        let old = self.atlas.take();
        if let Some(old) = &old {
            self.stale_rects.extend(old.shown_books());
            if old.slot_size() != atlas.slot_size() {
                self.worker = None;
            }
            atlas.keep_looks(old);
        }
        // The books whose spine shows no text get FLAG_NO_PRINT on the GPU, and the others
        // lose it.
        for i in 0..self.book_count {
            if atlas.is_blank(i) != old.as_ref().is_some_and(|o| o.is_blank(i)) {
                let b = atlas.on_gpu(i, self.books_cpu[i as usize]);
                self.pending_books.push((i, b));
            }
        }
        let source = self.spine_source.clone();
        let worker = self
            .worker
            .get_or_insert_with(|| Worker::new(&self.device, atlas.slot_size(), source));
        Atlas::send_fonts(worker, fonts);
        self.atlas = Some(atlas);
        Ok(())
    }

    pub fn spine_status(&self) -> SpineStatus {
        self.atlas
            .as_ref()
            .map_or_else(SpineStatus::default, |a| a.status())
    }

    /// Whether the atlas still draws or uploads titles for the last camera.
    pub fn spines_busy(&self) -> bool {
        self.atlas.as_ref().is_some_and(|a| a.busy())
    }

    /// Gives the source of the spine images (`SpineImage`, the module doc of `src/atlas.rs`).
    /// The worker thread of the spines asks it for each book that it draws. `None`: no
    /// book has an image.
    pub fn set_spine_images(&mut self, source: Option<std::sync::Arc<dyn crate::SpineImages>>) {
        if let Some(worker) = &self.worker {
            worker.set_source(source.clone());
        }
        if let Some(atlas) = self.atlas.as_mut() {
            // Every spine draws again with the images of the new source.
            self.stale_rects
                .extend(atlas.set_images(&self.device, source.is_some()));
        }
        self.spine_source = source;
    }

    /// True if the renderer keeps a cover image (not the plain cover) of `book` from
    /// [`Renderer::set_cover`]: a new take-out of the book needs no new image.
    pub fn has_cover_image(&self, book: u32) -> bool {
        self.covers.has_image(book)
    }

    /// Sets the cover image of a book (RGBA8, rows from the top) for the time when the book
    /// is moved. The renderer crops it to the front board (`crop_to_aspect` of
    /// `src/spine_image.rs`). `None`: a plain cover with the title and the author
    /// (`cover_text` in `src/spine_layout.rs`), from the worker. Without a call, a moved book
    /// gets the plain cover.
    ///
    /// A moved book shows the cover on its front (+x): the face whose texture coordinate u
    /// runs from the spine (left) to the fore-edge (right). The caller turns the book so
    /// that its front faces the camera.
    pub fn set_cover(&mut self, book: u32, image: Option<crate::Texture>) {
        if book >= self.book_count {
            return;
        }
        let source = match image {
            Some(t) => {
                // The front board: from the spine to the fore-edge, and the height.
                let size = self.cpu_books()[book as usize].size;
                CoverSource::Image(t, size[2] / size[1].max(1e-3))
            }
            None => self.plain_cover(book, &self.cpu_books()[book as usize]),
        };
        let now = self.frame_number;
        self.ensure_worker();
        self.covers
            .request(self.worker.as_ref().expect(WORKER_MADE), book, source, now);
    }

    /// Gives the pages of the reader for the open book `book` (docs/engine/render3d.md, "The open
    /// book"): the worker makes the texture, and the next frames show them on the book open
    /// at [`MovedBook::share`](crate::MovedBook::share) instead of its first printed page.
    /// `None` takes them away. The renderer keeps them only while a frame moves the book.
    pub fn set_open_pages(&mut self, book: u32, pages: Option<OpenPages>) {
        if book >= self.book_count {
            return;
        }
        match pages {
            Some(pages) => {
                let now = self.frame_number;
                self.ensure_worker();
                self.covers.request(
                    self.worker.as_ref().expect(WORKER_MADE),
                    book,
                    CoverSource::Spread(pages),
                    now,
                );
            }
            None => self.covers.keep_pages(|b| b != book),
        }
    }

    pub fn has_open_pages(&self, book: u32) -> bool {
        self.covers.spread(book).is_some()
    }

    pub(crate) fn plain_cover(&self, book: u32, b: &BookInstance) -> CoverSource {
        CoverSource::Plain {
            text: self.atlas.as_ref().and_then(|a| a.text(book)),
            style: b.style,
            color: b.color,
            band: b.band_color,
            size: b.size,
        }
    }

    pub(crate) fn ensure_worker(&mut self) {
        let slot = self.atlas.as_ref().map_or((128, 1024), |a| a.slot_size());
        let source = self.spine_source.clone();
        self.worker
            .get_or_insert_with(|| Worker::new(&self.device, slot, source));
    }

    /// The books with the changes of [`Renderer::update_books`].
    pub(crate) fn cpu_books(&self) -> &[BookInstance] {
        &self.books_cpu
    }

    /// Changes books in place, for example the marker after the reader, a new look, or a
    /// new place (docs/engine/render3d.md, "Changing books"). A status or a progress change
    /// after the reader needs no new renderer. The culling chunks of a moved book get new
    /// bounds. A new marker kind makes a new marker list (a new buffer; the frames in flight
    /// keep the old one). The next frame copies the changes
    /// into the book buffer on the GPU timeline, so that a frame in flight never reads a
    /// half-written buffer. The atlas rectangle stays the renderer's. A new style or size
    /// draws the title again; a new place, rotation, or size draws the shadow map again.
    /// The baked light of a book stays: a book that moves far needs a new renderer.
    pub fn update_books(&mut self, changes: &[(u32, BookInstance)]) -> Result<(), Error> {
        if let Some((i, _)) = changes.iter().find(|(i, _)| *i >= self.book_count) {
            return Err(Error(format!("no book {i} to update")));
        }
        let mut markers_changed = false;
        let mut chunks = Vec::new();
        for &(i, b) in changes {
            let old = self.books_cpu[i as usize];
            let new = BookInstance {
                atlas_rect: old.atlas_rect,
                ..b
            };
            markers_changed |= (old.flags & 3 != 0) != (new.flags & 3 != 0);
            if old.position != new.position || old.rotation != new.rotation || old.size != new.size
            {
                self.shadow_pending = true;
                chunks.push(i as usize / BOOK_CHUNK);
            }
            if let Some(atlas) = self.atlas.as_mut()
                && atlas.update_book(i, &new)
            {
                self.stale_rects.push(i);
            }
            self.books_cpu[i as usize] = new;
            // The GPU keeps the look of the spine image and FLAG_NO_PRINT.
            let on_gpu = self.atlas.as_ref().map_or(new, |a| a.on_gpu(i, new));
            self.pending_books.push((i, on_gpu));
        }
        chunks.dedup();
        let per = BOOK_CHUNK / LOD_CHUNK;
        for c in chunks {
            let lods = self.lod_chunks.iter_mut().skip(c * per).take(per);
            for chunk in std::iter::once(&mut self.book_chunks[c]).chain(lods) {
                chunk.bounds = chunk_bounds(
                    &self.books_cpu[chunk.start as usize..(chunk.start + chunk.count) as usize],
                );
            }
        }
        if markers_changed {
            let markers: Vec<u32> = (0..self.book_count)
                .filter(|&i| self.books_cpu[i as usize].flags & 3 != 0)
                .collect();
            // A new buffer: the frames in flight keep the old one.
            self.marker_buffer = (!markers.is_empty()).then(|| buffer_with(&self.device, &markers));
            self.marker_count = markers.len() as u32;
            self.marker_books = markers;
        }
        Ok(())
    }

    /// Renders `frame` offscreen until the spine-title atlas has every title for its camera,
    /// and gives the last image. For tests and screenshots: it waits for the worker.
    pub fn render_image_settled(
        &mut self,
        frame: &Frame,
        width: u32,
        height: u32,
    ) -> Result<Image, Error> {
        let mut image = self.render_image(frame, width, height)?;
        // The metering of the view meters the picture before: render again until the
        // exposure holds.
        if self.active.view_metering > 0.0 {
            for _ in 0..4 {
                let before = self.view_factor.map_or(1.0, |f| f.0);
                // A pause makes the next factor take its target at once.
                if let Some((f, _)) = self.view_factor {
                    self.view_factor = Some((f, Instant::now() - Duration::from_secs(2)));
                }
                image = self.render_image(frame, width, height)?;
                let after = self.view_factor.map_or(1.0, |f| f.0);
                if (after / before - 1.0).abs() < 0.02 {
                    break;
                }
            }
        }
        let start = std::time::Instant::now();
        while self.spines_busy() || self.covers_busy(frame) {
            if start.elapsed() > backend::SETTLE_TIME {
                return Err(Error("the spine atlas does not settle".into()));
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            image = self.render_image(frame, width, height)?;
        }
        Ok(image)
    }

    pub(crate) fn covers_busy(&self, frame: &Frame) -> bool {
        frame.moved_books.iter().any(|m| {
            !self.covers.is_ready(m.index, false)
                || (m.pages && !self.covers.is_ready(m.index, true))
        })
    }
}
