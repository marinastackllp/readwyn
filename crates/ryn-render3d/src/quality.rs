//! The adaptive quality (docs/engine/render3d.md, "Adaptive quality"): the renderer measures the
//! GPU time of each frame and lowers the detail before the frames miss the display
//! refresh: first the shadows, then the screen-space occlusion, then the render scale to
//! 0.5, then the lamps, then the render scale below 0.5. It raises the detail again only after
//! a long run of fast frames, so that the quality does not swing.
//!
//! - The order of the levels, from the highest detail to the lowest: the `Settings` of the
//!   caller; the lens and the fine detail off; the shadows `Hard`; the shadows `Off`; the
//!   screen-space occlusion off; the render scale in steps down to 0.5
//!   ([`FEW_LAMPS_SCALE`]); the highlights of fewer lamps; and two more steps of the render
//!   scale below 0.5. Below the render scale 0.5 the upscale takes one bilinear sample.
//! - The levels below the render scale 0.5 are for a GPU that other work keeps busy. The GPU
//!   time of a frame includes the work of other processes, and the CPU and the GPU of the M5
//!   share their power.
//! - The lens does not come back below the full render scale. Its bloom costs little GPU
//!   time there, but it is seven small passes, and the view metering is a pass of compute at
//!   the end of a frame. On a GPU that another process keeps busy (a video player), each
//!   pass gives the other process a place to come in. The metering of the view runs in every
//!   fourth frame of a window (`METER_EVERY`).
//! - The detail falls one level after two frames in a row over the target. A frame over 90 %
//!   of the refresh time lowers it at once, by as many levels as the expected cost needs, but
//!   by at most two steps of the render scale: one slow frame (another process on the GPU)
//!   does not throw the picture far down.
//! - The first frame, the frames after `Renderer::relight`, and a frame that draws the
//!   shadow map again after `Renderer::update_books` do not feed the controller. The frames
//!   after the bake that draw one face of the environment or one reflection probe do feed
//!   it: the user sees them, while the baked light fades in. Without them, the recorded runs
//!   of the grand hall began at a level that no frame had measured, and the first frames
//!   missed the refresh.
//! - The detail rises one level after a long run of frames whose expected cost at the
//!   higher level stays well under the target.
//! - A cut lowers the detail before the frame. A cut is a large turn or move of the camera
//!   since the frame before (a turn in one frame, a fade; `is_cut`). The next frame shows a
//!   view that the controller has not measured. The level goes to the lowest detail of the
//!   last 20 s, and at least 2 levels lower. After a cut, a short run of fast frames raises
//!   the detail one level at a time, up to the level before the cut. Without the cut, a
//!   turn of 180° in one frame after a walk up the stair missed the refresh at the level of
//!   the stair.

use crate::{Settings, ShadowQuality};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveQuality {
    /// The time of one display refresh in milliseconds: 8.33 at 120 Hz, 16.7 at 60 Hz.
    pub frame_budget_ms: f32,
    /// The part of the budget that the 3D frame may take: GPUI draws its own frame after
    /// it, and the GPU time of a frame varies.
    pub share: f32,
    /// The lowest render scale. The frame takes the highlights of 4 lamps at
    /// [`FEW_LAMPS_SCALE`] (0.5), before the render scale goes lower.
    pub min_render_scale: f32,
}

impl AdaptiveQuality {
    pub fn for_refresh_rate(hz: f32) -> AdaptiveQuality {
        AdaptiveQuality {
            frame_budget_ms: 1000.0 / hz.max(1.0),
            ..AdaptiveQuality::default()
        }
    }
}

impl Default for AdaptiveQuality {
    fn default() -> Self {
        AdaptiveQuality {
            frame_budget_ms: 1000.0 / 120.0,
            share: 0.75,
            min_render_scale: 0.38,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QualityState {
    /// 0: the full quality of [`Settings`]; each step lowers the detail.
    pub level: u32,
    pub render_scale: f32,
    pub shadows: ShadowQuality,
    pub ambient_occlusion: bool,
    /// The mean GPU time of the last frames in milliseconds.
    pub gpu_ms: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Level {
    shadows: ShadowQuality,
    ao: bool,
    scale: f32,
    /// The lens of the grade (docs/engine/render3d.md, "Lens"): the bloom, the colour fringes, the
    /// distortion, and the softness. Only the full detail has it.
    lens: bool,
    detail: bool,
    lamps: u32,
}

/// The share of the GPU time of a frame that the screen-space occlusion takes.
const AO_COST: f32 = 0.12;
/// The share of the GPU time of a frame at the full render scale that the pass of the lens
/// takes (docs/engine/render3d.md, "Lens").
const LENS_COST: f32 = 0.15;
/// The share of the GPU time of a frame that the fine detail takes.
const DETAIL_COST: f32 = 0.08;
/// The share of the GPU time of a frame that the highlights of 8 lamps take (at dusk; by
/// day there are no lamps).
const LAMP_COST: f32 = 0.12;
const FEW_LAMPS: u32 = 4;
/// The render scale at which a frame takes the highlights of `FEW_LAMPS` lamps, before
/// the render scale goes lower.
pub const FEW_LAMPS_SCALE: f32 = 0.5;

/// The frames after a change before the next decision: the GPU times of the frames in
/// flight still show the old level.
const SETTLE: u32 = 6;
/// The fast frames in a row before the detail rises.
const RAISE_AFTER: u32 = 120;
/// The frames for which a cut remembers the lowest detail of the views before it (20 s at
/// 120 Hz).
const RECALL: u32 = 2400;
/// The levels that a cut lowers the detail at least.
const CUT_STEPS: usize = 2;
/// The fast frames in a row before the detail rises again to its level before a cut.
const RAISE_AFTER_CUT: u32 = 12;
/// A step of the render scale: about 0.76 × the pixels.
const SCALE_STEP: f32 = 0.87;

pub(crate) struct Controller {
    config: AdaptiveQuality,
    levels: Vec<Level>,
    level: usize,
    since_change: u32,
    fast: u32,
    over: u32,
    mean: f32,
    /// The highest level of the last [`RECALL`] frames, and the frames since it.
    recent: usize,
    since_recent: u32,
    /// The levels that the last cut lowered and that fast frames have not raised yet.
    cut_levels: usize,
}

fn last_level(levels: &[Level]) -> Level {
    *levels
        .last()
        .expect("Controller::new starts the list with the level of the settings")
}

impl Controller {
    pub fn new(config: AdaptiveQuality, settings: Settings) -> Controller {
        let lens = settings.grade.lens();
        let lamps = settings.max_lamps.min(crate::MAX_LAMPS as u32);
        let mut levels = vec![Level {
            shadows: settings.shadows,
            ao: settings.ambient_occlusion,
            scale: settings.render_scale,
            lens,
            detail: settings.fine_detail,
            lamps,
        }];
        // First the lens and the fine detail, then the shadows, then the occlusion, then the
        // render scale. The lens does not come back below the full render scale: its bloom
        // costs little GPU time there, but its seven small passes give the work of other
        // processes on a busy GPU seven places to come in (docs/engine/render3d.md, "Adaptive
        // quality").
        if lens || settings.fine_detail {
            levels.push(Level {
                lens: false,
                detail: false,
                ..levels[0]
            });
        }
        for shadows in [ShadowQuality::Hard, ShadowQuality::Off] {
            let last = last_level(&levels);
            if rank(shadows) < rank(last.shadows) {
                levels.push(Level { shadows, ..last });
            }
        }
        if settings.ambient_occlusion {
            let last = last_level(&levels);
            levels.push(Level { ao: false, ..last });
        }
        // The render scale down to FEW_LAMPS_SCALE, then the highlights of fewer lamps (at
        // dusk the lamps of the grand hall cost a seventh of a frame at the render scale
        // 0.5), then the render scale down to the minimum: a GPU that other processes keep
        // busy needs the steps below 0.5 (docs/engine/render3d.md, "Adaptive quality").
        let min = config.min_render_scale.clamp(0.25, 1.0);
        let steps_to = |levels: &mut Vec<Level>, floor: f32| loop {
            let last = last_level(levels);
            if last.scale <= floor + 1e-3 {
                break;
            }
            levels.push(Level {
                scale: (last.scale * SCALE_STEP).max(floor),
                ..last
            });
        };
        steps_to(&mut levels, min.max(FEW_LAMPS_SCALE));
        if lamps > FEW_LAMPS {
            let last = last_level(&levels);
            levels.push(Level {
                lamps: FEW_LAMPS,
                ..last
            });
        }
        steps_to(&mut levels, min);
        Controller {
            config,
            levels,
            level: 0,
            since_change: SETTLE,
            fast: 0,
            over: 0,
            mean: 0.0,
            recent: 0,
            since_recent: 0,
            cut_levels: 0,
        }
    }

    /// The same controller for new settings or a new budget: it keeps its level.
    pub fn reconfigure(&self, config: AdaptiveQuality, settings: Settings) -> Controller {
        let mut c = Controller::new(config, settings);
        c.level = self.level.min(c.levels.len() - 1);
        c.recent = self.recent.min(c.levels.len() - 1);
        c.since_recent = self.since_recent;
        c.mean = self.mean;
        c
    }

    pub fn state_config(&self) -> AdaptiveQuality {
        self.config
    }

    pub fn apply(&self, settings: Settings) -> Settings {
        let l = self.levels[self.level];
        let mut grade = settings.grade;
        let fine_detail = settings.fine_detail && l.detail;
        if !l.lens {
            grade.bloom = 0.0;
            grade.chromatic_aberration = 0.0;
            grade.distortion = 0.0;
            grade.softness = 0.0;
        }
        Settings {
            shadows: l.shadows,
            ambient_occlusion: l.ao,
            render_scale: l.scale,
            grade,
            fine_detail,
            max_lamps: l.lamps,
            ..settings
        }
    }

    pub fn state(&self) -> QualityState {
        let l = self.levels[self.level];
        QualityState {
            level: self.level as u32,
            render_scale: l.scale,
            shadows: l.shadows,
            ambient_occlusion: l.ao,
            gpu_ms: self.mean,
        }
    }

    pub fn frame(&mut self, gpu_ms: f32) {
        self.mean = if self.mean == 0.0 {
            gpu_ms
        } else {
            self.mean * 0.9 + gpu_ms * 0.1
        };
        self.since_change = self.since_change.saturating_add(1);
        self.since_recent = self.since_recent.saturating_add(1);
        if (self.level >= self.recent && self.cut_levels == 0) || self.since_recent > RECALL {
            self.recent = self.level;
            self.since_recent = 0;
        }
        let target = self.config.frame_budget_ms * self.config.share;
        // Lower at once when a frame comes near the whole budget, or when two frames in a
        // row pass the share: before a frame misses the refresh.
        self.over = if gpu_ms > target { self.over + 1 } else { 0 };
        let urgent = gpu_ms > self.config.frame_budget_ms * 0.9;
        if (urgent || self.over >= 2)
            && self.since_change >= SETTLE
            && self.level + 1 < self.levels.len()
        {
            // A frame far over the target skips levels: the cost falls with the pixels.
            let mut next = self.level + 1;
            let mut predicted = gpu_ms * self.cost_ratio(self.level, next);
            // At most two steps of the render scale at once: a single slow frame (another
            // process on the GPU) must not throw the picture far down.
            let scale_steps = |to: usize| {
                (self.level..to)
                    .filter(|&l| self.levels[l + 1].scale < self.levels[l].scale)
                    .count()
            };
            while predicted > target
                && next + 1 < self.levels.len()
                && scale_steps(next + 1) <= 2
                && urgent
            {
                predicted *= self.cost_ratio(next, next + 1);
                next += 1;
            }
            self.set_level(next);
            return;
        }
        // Raise after a long run of frames that the higher level would also keep under
        // the target, with a margin.
        if self.level > 0 {
            let up = self.level - 1;
            let predicted = gpu_ms * self.cost_ratio(self.level, up);
            if predicted < target * 0.8 {
                self.fast += 1;
            } else {
                self.fast = 0;
            }
            let after = if self.cut_levels > 0 {
                RAISE_AFTER_CUT
            } else {
                RAISE_AFTER
            };
            if self.fast >= after && self.since_change >= SETTLE {
                let cut = self.cut_levels.saturating_sub(1);
                self.set_level(up);
                self.cut_levels = cut;
            }
        }
    }

    /// The view changed at once (a turn or a move in one frame, a fade): the next frame
    /// shows a view that the controller has not measured. It takes the lowest detail of
    /// the recent frames, so that the first frame of an expensive view does not miss the
    /// refresh; the detail then rises again after fast frames.
    pub fn cut(&mut self) {
        let to = self
            .recent
            .max(self.level + CUT_STEPS)
            .min(self.levels.len() - 1);
        if to > self.level {
            // Not through `set_level`: the level of a cut is not a level that a frame needed.
            self.cut_levels = to - self.level;
            self.level = to;
            self.since_change = 0;
            self.fast = 0;
            self.over = 0;
        }
    }

    fn set_level(&mut self, level: usize) {
        self.cut_levels = 0;
        if level >= self.recent || self.since_recent > RECALL {
            self.recent = level;
            self.since_recent = 0;
        }
        self.level = level;
        self.since_change = 0;
        self.fast = 0;
        self.over = 0;
    }

    /// The expected GPU time at level `to` relative to level `from`: the pixels for the
    /// render scale, a tenth for each step of the shadows, and [`AO_COST`] for the
    /// occlusion.
    fn cost_ratio(&self, from: usize, to: usize) -> f32 {
        let (a, b) = (self.levels[from], self.levels[to]);
        let pixels = (b.scale / a.scale).powi(2);
        let shadows = 1.0 + 0.1 * (rank(b.shadows) - rank(a.shadows)) as f32;
        let ao = (1.0 + AO_COST * b.ao as u32 as f32) / (1.0 + AO_COST * a.ao as u32 as f32);
        let lens_pass = |l: Level| {
            1.0 + LENS_COST * (l.lens && l.scale >= 0.999) as u32 as f32
                + DETAIL_COST * l.detail as u32 as f32
        };
        let lamps = |l: Level| 1.0 + LAMP_COST * l.lamps as f32 / crate::MAX_LAMPS as f32;
        let ao = ao * lens_pass(b) / lens_pass(a) * lamps(b) / lamps(a);
        // The fixed cost of a frame does not scale with the pixels.
        (0.15 + 0.85 * pixels) * shadows * ao
    }
}

fn rank(s: ShadowQuality) -> i32 {
    match s {
        ShadowQuality::Soft => 2,
        ShadowQuality::Hard => 1,
        ShadowQuality::Off => 0,
    }
}

#[cfg(test)]
#[path = "quality_tests.rs"]
mod tests;
