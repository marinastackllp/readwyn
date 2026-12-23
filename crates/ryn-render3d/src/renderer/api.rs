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

    pub fn set_settings(&mut self, settings: Settings) {
        self.settings = settings;
        if let Some(c) = &self.adaptive {
            let config = c.state_config();
            self.adaptive = Some(c.reconfigure(config, settings));
        }
    }

    pub fn set_adaptive_quality(&mut self, config: Option<crate::AdaptiveQuality>) {
        self.adaptive = config.map(|c| match &self.adaptive {
            Some(old) => old.reconfigure(c, self.settings),
            None => crate::quality::Controller::new(c, self.settings),
        });
    }

    /// The mean log luminance of the last metered picture without its exposure, and the exposure
    /// factor of the last frame.
    pub fn view_metering(&self) -> (Option<f32>, f32) {
        (*self.view_log.lock(), self.view_factor.map_or(1.0, |f| f.0))
    }

    pub fn quality_state(&self) -> Option<crate::QualityState> {
        self.adaptive.as_ref().map(|c| c.state())
    }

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
        // The work of the first frame is no measure of the frames to come. A frame that draws a
        // reflection probe counts: the user sees it.
        !(self.textures_need_mips || self.lighting_pending || self.shadow_pending)
    }

    pub fn last_stats(&self) -> FrameStats {
        self.stats
    }

    pub fn relight(&mut self) {
        self.lighting_pending = true;
    }

    /// Linear RGB.
    pub fn set_accent(&mut self, color: [f32; 3]) {
        self.accent = color;
    }

    /// In the order of [`Scene::books`].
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
        let old = self.atlas.take();
        if let Some(old) = &old {
            self.stale_rects.extend(old.shown_books());
            if old.slot_size() != atlas.slot_size() {
                self.worker = None;
            }
            atlas.keep_looks(old);
        }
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

    pub fn spines_busy(&self) -> bool {
        self.atlas.as_ref().is_some_and(|a| a.busy())
    }

    pub fn set_spine_images(&mut self, source: Option<std::sync::Arc<dyn crate::SpineImages>>) {
        if let Some(worker) = &self.worker {
            worker.set_source(source.clone());
        }
        if let Some(atlas) = self.atlas.as_mut() {
            self.stale_rects
                .extend(atlas.set_images(&self.device, source.is_some()));
        }
        self.spine_source = source;
    }

    pub fn has_cover_image(&self, book: u32) -> bool {
        self.covers.has_image(book)
    }

    pub fn set_cover(&mut self, book: u32, image: Option<crate::Texture>) {
        if book >= self.book_count {
            return;
        }
        let source = match image {
            Some(t) => {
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

    /// The renderer keeps the pages only while a frame moves the book.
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

    pub(crate) fn cpu_books(&self) -> &[BookInstance] {
        &self.books_cpu
    }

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

    pub fn render_image_settled(
        &mut self,
        frame: &Frame,
        width: u32,
        height: u32,
    ) -> Result<Image, Error> {
        let mut image = self.render_image(frame, width, height)?;
        // The metering reads the picture before, so render until the exposure holds.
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
