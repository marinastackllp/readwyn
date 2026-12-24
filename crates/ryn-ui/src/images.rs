//! GPUI's app-wide image cache keeps every decoded image, and its GPU texture, for the life of the
//! app.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::path::Path;
use std::sync::Arc;

use futures::FutureExt;
use gpui::{
    App, AppContext, Asset, AssetLogger, Entity, ImageAssetLoader, ImageCache, ImageCacheError,
    ImageCacheItem, RenderImage, Resource, WeakEntity, Window,
};

use crate::picture::{Picture, PictureLoader};

pub const KEEP: usize = 150;

/// About 60 GRID thumbnails (320 x 480): the grid view at 1280 x 800 and one earlier view.
pub const BUDGET: u64 = 36 * 1024 * 1024;

pub const LOADING_BYTES: u64 = 320 * 480 * 4;

#[derive(Debug)]
struct Use {
    frame: u64,
    bytes: u64,
}

#[derive(Debug)]
pub struct Recent<K> {
    used: HashMap<K, Use>,
    frame: u64,
    keep: usize,
    budget: Option<u64>,
    total_bytes: u64,
}

impl<K: Eq + Hash + Clone> Recent<K> {
    pub fn new(keep: usize) -> Recent<K> {
        Recent {
            used: HashMap::new(),
            frame: 0,
            keep,
            budget: None,
            total_bytes: 0,
        }
    }

    pub fn with_budget(keep: usize, budget: u64) -> Recent<K> {
        Recent {
            budget: Some(budget),
            ..Recent::new(keep)
        }
    }

    pub fn len(&self) -> usize {
        self.used.len()
    }

    pub fn is_empty(&self) -> bool {
        self.used.is_empty()
    }

    pub fn contains(&self, key: &K) -> bool {
        self.used.contains_key(key)
    }

    pub fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    pub fn touch(&mut self, key: K) {
        let frame = self.frame;
        match self.used.get_mut(&key) {
            Some(entry) => entry.frame = frame,
            None => {
                self.total_bytes += LOADING_BYTES;
                self.used.insert(
                    key,
                    Use {
                        frame,
                        bytes: LOADING_BYTES,
                    },
                );
            }
        }
    }

    pub fn touch_sized(&mut self, key: K, bytes: u64) {
        self.touch(key.clone());
        self.set_size(&key, bytes);
    }

    pub fn set_size(&mut self, key: &K, bytes: u64) {
        if let Some(entry) = self.used.get_mut(key) {
            self.total_bytes = self.total_bytes - entry.bytes + bytes;
            entry.bytes = bytes;
        }
    }

    fn forget(&mut self, key: &K) {
        if let Some(entry) = self.used.remove(key) {
            self.total_bytes -= entry.bytes;
        }
    }

    pub fn next_frame(&mut self) {
        self.frame += 1;
    }

    pub fn evict(&mut self) -> Vec<K> {
        let over_bytes = self.budget.is_some_and(|budget| self.total_bytes > budget);
        if self.used.len() <= self.keep && !over_bytes {
            return Vec::new();
        }
        let mut recent_bytes: u64 = 0;
        let mut old: Vec<(u64, K)> = Vec::new();
        for (key, entry) in &self.used {
            if entry.frame + 1 < self.frame {
                old.push((entry.frame, key.clone()));
            } else {
                recent_bytes += entry.bytes;
            }
        }
        let budget = self.budget.map_or(u64::MAX, |budget| {
            budget.max(recent_bytes.saturating_mul(2))
        });
        old.sort_by_key(|(frame, _)| *frame);
        let mut gone = Vec::new();
        for (_, key) in old {
            if self.used.len() <= self.keep && self.total_bytes <= budget {
                break;
            }
            self.forget(&key);
            gone.push(key);
        }
        gone
    }
}

fn image_bytes(image: &RenderImage) -> u64 {
    (0..image.frame_count())
        .map(|i| {
            let size = image.size(i);
            size.width.0.max(0) as u64 * size.height.0.max(0) as u64 * 4
        })
        .sum()
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Source {
    File(Resource),
    Picture(Picture),
}

impl Source {
    fn path(&self) -> Option<&Path> {
        match self {
            Source::File(Resource::Path(path)) => Some(path),
            Source::File(_) => None,
            Source::Picture(picture) => picture.path(),
        }
    }
}

struct Item {
    source: Source,
    image: ImageCacheItem,
}

pub struct RecentImages {
    items: HashMap<u64, Item>,
    recent: Recent<u64>,
    loading: HashSet<u64>,
    frame_pending: bool,
    this: WeakEntity<RecentImages>,
}

impl RecentImages {
    pub fn new(cx: &mut App) -> Entity<RecentImages> {
        Self::with_recent(cx, Recent::with_budget(KEEP, BUDGET))
    }

    pub fn with_keep(cx: &mut App, keep: usize) -> Entity<RecentImages> {
        Self::with_recent(cx, Recent::new(keep))
    }

    fn with_recent(cx: &mut App, recent: Recent<u64>) -> Entity<RecentImages> {
        let cache = cx.new(|cx| RecentImages {
            items: HashMap::new(),
            recent,
            loading: HashSet::new(),
            frame_pending: false,
            this: cx.weak_entity(),
        });
        cx.observe_release(&cache, |cache, cx| {
            for (_, mut item) in std::mem::take(&mut cache.items) {
                if let Some(Ok(image)) = item.image.get() {
                    cx.drop_image(image, None);
                }
            }
        })
        .detach();
        cache
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn contains(&self, path: &Path) -> bool {
        self.items
            .values()
            .any(|item| item.source.path() == Some(path))
    }

    pub fn forget_failed(&mut self, path: &Path) {
        let failed: Vec<u64> = self
            .items
            .iter_mut()
            .filter(|(_, item)| item.source.path() == Some(path))
            .filter_map(|(key, item)| matches!(item.image.get(), Some(Err(_))).then_some(*key))
            .collect();
        for key in failed {
            self.items.remove(&key);
            self.loading.remove(&key);
            self.recent.forget(&key);
        }
    }

    /// Once a frame, not in `load`: an image that decodes after its view went away is never asked
    /// for again.
    fn update_sizes(&mut self) {
        let items = &mut self.items;
        let recent = &mut self.recent;
        self.loading.retain(|key| {
            let Some(item) = items.get_mut(key) else {
                return false;
            };
            match item.image.get() {
                None => true,
                Some(Ok(image)) => {
                    recent.set_size(key, image_bytes(&image));
                    false
                }
                Some(Err(_)) => {
                    recent.set_size(key, 0);
                    false
                }
            }
        });
    }

    /// Between two frames, not in `load`: a view of new covers gives up about as many old ones, and
    /// its frame must not wait for that.
    fn evict(&mut self, window: &mut Window, cx: &mut App) {
        for old in self.recent.evict() {
            self.loading.remove(&old);
            if let Some(mut item) = self.items.remove(&old)
                && let Some(Ok(image)) = item.image.get()
            {
                cx.drop_image(image, Some(window));
            }
        }
    }
}

impl RecentImages {
    pub fn load_picture(
        &mut self,
        picture: Picture,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        self.load_source(Source::Picture(picture), window, cx)
    }

    fn load_source(
        &mut self,
        source: Source,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        if !self.frame_pending {
            self.frame_pending = true;
            let this = self.this.clone();
            window.on_next_frame(move |window, cx| {
                this.update(cx, |cache, cx| {
                    cache.frame_pending = false;
                    cache.update_sizes();
                    cache.evict(window, cx);
                    cache.recent.next_frame();
                })
                .ok();
            });
        }
        let key = gpui::hash(&source);
        self.recent.touch(key);
        if let Some(item) = self.items.get_mut(&key) {
            return item.image.get();
        }
        let task = match &source {
            Source::File(resource) => {
                let load = AssetLogger::<ImageAssetLoader>::load(resource.clone(), cx);
                cx.background_executor().spawn(load)
            }
            Source::Picture(picture) => {
                let load = AssetLogger::<PictureLoader>::load(picture.clone(), cx);
                cx.background_executor().spawn(load)
            }
        }
        .shared();
        self.items.insert(
            key,
            Item {
                source,
                image: ImageCacheItem::Loading(task.clone()),
            },
        );
        self.loading.insert(key);
        let view = window.current_view();
        window
            .spawn(cx, async move |cx| {
                _ = task.await;
                cx.on_next_frame(move |_, cx| cx.notify(view));
            })
            .detach();
        None
    }
}

impl ImageCache for RecentImages {
    fn load(
        &mut self,
        resource: &Resource,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        self.load_source(Source::File(resource.clone()), window, cx)
    }
}

#[cfg(test)]
#[path = "images_tests.rs"]
mod tests;
