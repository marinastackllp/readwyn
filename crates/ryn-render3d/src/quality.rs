use crate::{Settings, ShadowQuality};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveQuality {
    pub frame_budget_ms: f32,
    /// GPUI draws its own frame after the 3D frame, and the GPU time of a frame varies.
    pub share: f32,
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
    pub level: u32,
    pub render_scale: f32,
    pub shadows: ShadowQuality,
    pub ambient_occlusion: bool,
    pub gpu_ms: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Level {
    shadows: ShadowQuality,
    ao: bool,
    scale: f32,
    lens: bool,
    detail: bool,
    lamps: u32,
}

const AO_COST: f32 = 0.12;
const LENS_COST: f32 = 0.15;
const DETAIL_COST: f32 = 0.08;
const LAMP_COST: f32 = 0.12;
const FEW_LAMPS: u32 = 4;
pub const FEW_LAMPS_SCALE: f32 = 0.5;

/// The GPU times of the frames in flight still show the old level.
const SETTLE: u32 = 6;
const RAISE_AFTER: u32 = 120;
/// In frames: 20 s at 120 Hz.
const RECALL: u32 = 2400;
const CUT_STEPS: usize = 2;
const RAISE_AFTER_CUT: u32 = 12;
const SCALE_STEP: f32 = 0.87;

pub(crate) struct Controller {
    config: AdaptiveQuality,
    levels: Vec<Level>,
    level: usize,
    since_change: u32,
    fast: u32,
    over: u32,
    mean: f32,
    highest_recent: usize,
    since_recent: u32,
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
        // The lens does not come back below the full render scale: its bloom costs little GPU time
        // there, but its seven small passes give the work of other processes on a busy GPU seven
        // places to come in.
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
        // At dusk the lamps of the grand hall cost a seventh of a frame at the render scale 0.5. A
        // GPU that other processes keep busy needs the steps below 0.5.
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
            highest_recent: 0,
            since_recent: 0,
            cut_levels: 0,
        }
    }

    pub fn reconfigure(&self, config: AdaptiveQuality, settings: Settings) -> Controller {
        let mut c = Controller::new(config, settings);
        c.level = self.level.min(c.levels.len() - 1);
        c.highest_recent = self.highest_recent.min(c.levels.len() - 1);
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
        if (self.level >= self.highest_recent && self.cut_levels == 0) || self.since_recent > RECALL
        {
            self.highest_recent = self.level;
            self.since_recent = 0;
        }
        let target = self.config.frame_budget_ms * self.config.share;
        self.over = if gpu_ms > target { self.over + 1 } else { 0 };
        let urgent = gpu_ms > self.config.frame_budget_ms * 0.9;
        if (urgent || self.over >= 2)
            && self.since_change >= SETTLE
            && self.level + 1 < self.levels.len()
        {
            let mut next = self.level + 1;
            let mut predicted = gpu_ms * self.cost_ratio(self.level, next);
            // At most two steps of the render scale: a single slow frame (another process on the
            // GPU) must not throw the picture far down.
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

    /// The next frame shows a view that the controller has not measured: lower the detail first, so
    /// that an expensive view does not miss the refresh.
    pub fn cut(&mut self) {
        let to = self
            .highest_recent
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
        if level >= self.highest_recent || self.since_recent > RECALL {
            self.highest_recent = level;
            self.since_recent = 0;
        }
        self.level = level;
        self.since_change = 0;
        self.fast = 0;
        self.over = 0;
    }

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
