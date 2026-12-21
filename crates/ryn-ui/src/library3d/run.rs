//! The recorded runs of the 3D library (`docs/library/3d.md`, "Recorded runs"): a mode for
//! the checks of the frames, never visible to users. It is on only when the app starts
//! with the knob `READWYN_3D_RUN` set, in a build that reads the knobs (`ryn_knobs`):
//!
//! - `READWYN_3D_RUN`: the run file (`ryn_library3d::movement::run`).
//! - `READWYN_3D_LIBRARY`: the name of the library to enter (else the current library).
//! - `READWYN_3D_RUN_OUT`: the result file (default `/tmp/readwyn-3d-run.txt`).
//! - `READWYN_3D_RUN_MINUTES`: plays the run again and again for this long (the long
//!   session), and writes a summary of each pass.
//! - `READWYN_3D_RUN_STAY`: the app stays open at the end of the run, for a capture of its
//!   last view.
//! - `READWYN_3D_RUN_LEAVE`: the view leaves the 3D library at the end of the run (with
//!   `READWYN_3D_RUN_STAY`, for a measurement of the memory after a visit).
//!
//! The window enters the 3D library of the library at once. When the light is ready, the
//! view plays the run and measures each frame: the interval since the frame before it,
//! and the GPU time of the 3D frame. At the end it writes the results and quits the app.

use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Instant;

use ryn_knobs::Knob;
use ryn_library3d::movement::run::{Clock, Run, Summary, summary};

#[derive(Debug, Clone)]
pub struct Config {
    pub file: PathBuf,
    pub library: Option<String>,
    pub out: PathBuf,
    pub minutes: Option<f64>,
    pub stay: bool,
    pub leave: bool,
}

pub fn config() -> Option<&'static Config> {
    static CONFIG: OnceLock<Option<Config>> = OnceLock::new();
    CONFIG
        .get_or_init(|| config_of(|knob| knob.var_os()))
        .as_ref()
}

/// The configuration of a run from the knobs that `var` gives: none without
/// [`ryn_knobs::RUN_3D`], also if the other knobs of a run are set. A build that ships reads no
/// knob, so it plays no run.
fn config_of(var: impl Fn(Knob) -> Option<std::ffi::OsString>) -> Option<Config> {
    let text = |knob: Knob| var(knob).and_then(|v| v.into_string().ok());
    let file = var(ryn_knobs::RUN_3D)?;
    Some(Config {
        file: PathBuf::from(file),
        library: text(ryn_knobs::RUN_3D_LIBRARY),
        out: var(ryn_knobs::RUN_3D_OUT)
            .map_or_else(|| PathBuf::from("/tmp/readwyn-3d-run.txt"), PathBuf::from),
        minutes: text(ryn_knobs::RUN_3D_MINUTES).and_then(|m| m.parse().ok()),
        stay: var(ryn_knobs::RUN_3D_STAY).is_some(),
        leave: var(ryn_knobs::RUN_3D_LEAVE).is_some(),
    })
}

/// The longest wait for the light before the run starts anyway.
const LIGHT_WAIT: f64 = 300.0;

pub fn process_memory() -> (u64, u64) {
    #[cfg(target_os = "macos")]
    unsafe {
        let mut info: libc::rusage_info_v2 = std::mem::zeroed();
        if libc::proc_pid_rusage(
            libc::getpid(),
            libc::RUSAGE_INFO_V2,
            &mut info as *mut _ as *mut libc::rusage_info_t,
        ) == 0
        {
            return (info.ri_resident_size, info.ri_phys_footprint);
        }
    }
    (0, 0)
}

pub struct Pass {
    pub intervals: Vec<f64>,
    pub gpu: Vec<f64>,
    pub states: Vec<&'static str>,
    pub encode: Vec<f64>,
    pub hz: f64,
    pub size: (u32, u32),
    pub gpu_memory: u64,
    /// The eye at the end of the pass: x, y (the height), z.
    pub end: [f64; 3],
}

pub struct Player {
    pub run: Run,
    pub clock: Clock,
    pub config: &'static Config,
    pub started: bool,
    /// The pass of the run (from 1).
    pub pass: usize,
    waiting: Instant,
    began: Option<Instant>,
    last: Option<Instant>,
    out: Option<std::fs::File>,
}

impl Player {
    pub fn new() -> Option<Player> {
        let config = config()?;
        let text = match std::fs::read_to_string(&config.file) {
            Ok(text) => text,
            Err(e) => {
                eprintln!("3D run: {}: {e}", config.file.display());
                return None;
            }
        };
        let run = match Run::parse(&text) {
            Ok(run) => run,
            Err(e) => {
                eprintln!("3D run: {}: {e}", config.file.display());
                return None;
            }
        };
        Some(Player {
            run,
            clock: Clock::default(),
            config,
            started: false,
            pass: 0,
            waiting: Instant::now(),
            began: None,
            last: None,
            out: None,
        })
    }

    pub fn ready(&self, light_ready: bool) -> bool {
        light_ready || self.waiting.elapsed().as_secs_f64() > LIGHT_WAIT
    }

    pub fn dt(&mut self) -> f64 {
        let now = Instant::now();
        let dt = self
            .last
            .map_or(0.0, |t| now.duration_since(t).as_secs_f64())
            .min(0.25);
        self.last = Some(now);
        dt
    }

    pub fn begin_pass(&mut self, header: &str) {
        self.started = true;
        self.pass += 1;
        self.clock = Clock::default();
        self.last = None;
        if self.began.is_none() {
            self.began = Some(Instant::now());
            match std::fs::File::create(&self.config.out) {
                Ok(mut f) => {
                    let _ = writeln!(f, "{header}");
                    self.out = Some(f);
                }
                Err(e) => eprintln!("3D run: {}: {e}", self.config.out.display()),
            }
        }
        eprintln!("3D run: pass {} starts", self.pass);
    }

    /// Writes the results of a pass. True if the run goes on with another pass.
    pub fn end_pass(&mut self, pass: &Pass) -> bool {
        let s = summary(&pass.intervals, &pass.gpu, pass.hz);
        let (rss, footprint) = process_memory();
        let elapsed = self.began.map_or(0.0, |b| b.elapsed().as_secs_f64());
        let line = summary_line(self.pass, elapsed, &s, pass, rss, footprint);
        eprintln!("3D run: {line}");
        let soak = self.config.minutes;
        if let Some(f) = &mut self.out {
            // The frames of each pass of a single run; the long session writes only the
            // summary of each pass, and the frames of a failing pass.
            if soak.is_none() || !s.passes() || self.pass == 1 {
                for (i, interval) in pass.intervals.iter().enumerate() {
                    let gpu = pass.gpu.get(i).copied().unwrap_or(0.0);
                    let state = pass.states.get(i).copied().unwrap_or("");
                    let encode = pass.encode.get(i).copied().unwrap_or(0.0);
                    let _ = writeln!(
                        f,
                        // Not UI text: a line of the log of a run.
                        "frame {} {i} {interval:.2} {gpu:.2} {state} {encode:.2}",
                        self.pass
                    );
                }
            }
            let _ = writeln!(f, "{line}");
            let _ = f.flush();
        }
        soak.is_some_and(|m| elapsed < m * 60.0)
    }

    pub fn finish(&mut self) {
        if let Some(f) = &mut self.out {
            let _ = writeln!(f, "end");
            let _ = f.flush();
        }
        eprintln!("3D run: end");
    }
}

fn summary_line(
    pass: usize,
    elapsed: f64,
    s: &Summary,
    p: &Pass,
    rss: u64,
    footprint: u64,
) -> String {
    let mb = |b: u64| b as f64 / 1_048_576.0;
    format!(
        // Not UI text: a line of the log of a run.
        "pass {pass} at {elapsed:.0} s: {} frames, {:.1} fps, missed {}, gpu over {}, \
         interval p50 {:.2} p95 {:.2} p99 {:.2} max {:.2} ms, gpu p50 {:.2} p95 {:.2} \
         p99 {:.2} max {:.2} ms, {}x{} px at {} Hz, rss {:.0} MB, footprint {:.0} MB, \
         gpu memory {:.0} MB, ends at eye {:.2} {:.2} {:.2}, {}",
        s.frames,
        s.fps,
        s.missed,
        s.gpu_over,
        s.interval[0],
        s.interval[1],
        s.interval[2],
        s.interval[3],
        s.gpu[0],
        s.gpu[1],
        s.gpu[2],
        s.gpu[3],
        p.size.0,
        p.size.1,
        p.hz,
        mb(rss),
        mb(footprint),
        mb(p.gpu_memory),
        p.end[0],
        p.end[1],
        p.end[2],
        if s.passes() { "PASS" } else { "FAIL" },
    )
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
