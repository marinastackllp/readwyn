//! Makes the comic test corpus in `corpus/comics/` (`corpus/comics/README.md`). The corpus
//! is in the private repository (`ryn_test_rules::private`): the tool writes into the clone
//! of the private repository, not into the folder of the private files, which is a copy of
//! one commit. The new archives reach the tests after a commit in the private repository,
//! a new commit hash in `tools/private-files.commit`, and `tools/private-files fetch`.
//!
//! The tool draws each page with ImageMagick (`magick`) and packs the archives with
//! `zip`, `tar` (bsdtar), and `7zz`. The pages are self-made and in the public domain
//! (CC0). The text on the pages uses `crates/ryn-ui/assets/fonts/Manrope-Bold.ttf` (OFL).
//!
//! The output is deterministic as far as the tools allow: the files get a fixed
//! modification time, the archives store no owner names, and 7zz runs with one thread.
//! The corrupt page of `broken-page.cbz` holds the 4096 bytes that Python's
//! `random.Random(3).randbytes(4096)` gives (MT19937), so the archive stays the same as
//! the one of the earlier Python script.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, UNIX_EPOCH};

pub type Result<T> = std::result::Result<T, String>;

/// 2024-01-01 00:00:00 UTC.
pub const MTIME: u64 = 1_704_067_200;

pub const COLOURS: [&str; 10] = [
    "#e4572e", "#29335c", "#f3a712", "#669bbc", "#a8c686", "#8e5572", "#2a9d8f", "#e9c46a",
    "#f4a261", "#264653",
];
pub const GREYS: [&str; 5] = ["#3a3a3a", "#6b6b6b", "#9a9a9a", "#c4c4c4", "#545454"];

/// A panel rectangle: x0, y0, x1, y1.
pub type Panel = (i64, i64, i64, i64);

/// The Mersenne Twister MT19937 of Matsumoto and Nishimura (mt19937ar), as Python's
/// `random` module uses it.
pub struct Mt19937 {
    state: [u32; 624],
    index: usize,
}

impl Mt19937 {
    fn from_seed(seed: u32) -> Self {
        let mut state = [0u32; 624];
        state[0] = seed;
        for i in 1..624 {
            let prev = state[i - 1];
            state[i] = 1_812_433_253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        Mt19937 { state, index: 624 }
    }

    /// The generator of `init_by_array`.
    pub fn from_key(key: &[u32]) -> Self {
        let mut mt = Self::from_seed(19_650_218);
        let s = &mut mt.state;
        let (mut i, mut j) = (1usize, 0usize);
        for _ in 0..624.max(key.len()) {
            let prev = s[i - 1];
            s[i] = (s[i] ^ (prev ^ (prev >> 30)).wrapping_mul(1_664_525))
                .wrapping_add(key[j])
                .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= 624 {
                s[0] = s[623];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
        }
        for _ in 0..623 {
            let prev = s[i - 1];
            s[i] =
                (s[i] ^ (prev ^ (prev >> 30)).wrapping_mul(1_566_083_941)).wrapping_sub(i as u32);
            i += 1;
            if i >= 624 {
                s[0] = s[623];
                i = 1;
            }
        }
        s[0] = 0x8000_0000;
        mt
    }

    pub fn next_u32(&mut self) -> u32 {
        if self.index >= 624 {
            for k in 0..624 {
                let y = (self.state[k] & 0x8000_0000) | (self.state[(k + 1) % 624] & 0x7fff_ffff);
                let mut next = self.state[(k + 397) % 624] ^ (y >> 1);
                if y & 1 == 1 {
                    next ^= 0x9908_b0df;
                }
                self.state[k] = next;
            }
            self.index = 0;
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }
}

/// What Python's `random.Random(seed).randbytes(n)` gives for a small seed and a length
/// that is a multiple of 4: the words of the generator, little-endian.
pub fn random_bytes(seed: u32, n: usize) -> Vec<u8> {
    let mut mt = Mt19937::from_key(&[seed]);
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        out.extend_from_slice(&mt.next_u32().to_le_bytes());
    }
    out.truncate(n);
    out
}

pub fn layout(width: i64, height: i64, index: i64, footer: i64) -> Vec<Panel> {
    let (margin, gutter) = (50, 30);
    let (x0, y0, x1, y1) = (margin, margin, width - margin, height - margin - footer);
    let (w, h) = (x1 - x0, y1 - y0);
    if width > height {
        // A spread: one tall panel at each side and three panels in the middle.
        let third = (w - 2 * gutter) / 4;
        let mid_x0 = x0 + third + gutter;
        let mid_x1 = x1 - third - gutter;
        let row = (h - 2 * gutter) / 3;
        let mut panels = vec![(x0, y0, x0 + third, y1)];
        for r in 0..3 {
            let top = y0 + r * (row + gutter);
            panels.push((mid_x0, top, mid_x1, top + row));
        }
        panels.push((x1 - third, y0, x1, y1));
        return panels;
    }
    match index % 3 {
        0 => {
            let row = (h - 2 * gutter) / 3;
            let half = (w - gutter) / 2;
            vec![
                (x0, y0, x1, y0 + row),
                (x0, y0 + row + gutter, x0 + half, y0 + 2 * row + gutter),
                (x1 - half, y0 + row + gutter, x1, y0 + 2 * row + gutter),
                (x0, y1 - row, x1, y1),
            ]
        }
        1 => {
            let row = (h - 2 * gutter) / 3;
            let half = (w - gutter) / 2;
            let mut panels = Vec::new();
            for r in 0..3 {
                let top = y0 + r * (row + gutter);
                panels.push((x0, top, x0 + half, top + row));
                panels.push((x1 - half, top, x1, top + row));
            }
            panels
        }
        _ => {
            let top_h = (h - gutter) * 3 / 5;
            let left_w = (w - gutter) * 2 / 5;
            vec![
                (x0, y0, x0 + left_w, y0 + top_h),
                (x0 + left_w + gutter, y0, x1, y0 + top_h),
                (x0, y0 + top_h + gutter, x1, y1),
            ]
        }
    }
}

/// A draw command for a flat-coloured shape in the middle of a panel: a circle (kind
/// 0), a square (1), or a triangle (2).
pub fn shape(panel: Panel, colour: &str, kind: i64) -> String {
    let (x0, y0, x1, y1) = panel;
    let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2 + (y1 - y0) / 10);
    let r = (x1 - x0).min(y1 - y0) / 4;
    match kind {
        0 => format!("fill {colour} stroke none circle {cx},{cy} {},{cy}", cx + r),
        1 => format!(
            "fill {colour} stroke none rectangle {},{} {},{}",
            cx - r,
            cy - r,
            cx + r,
            cy + r
        ),
        _ => format!(
            "fill {colour} stroke none polygon {cx},{} {},{} {},{}",
            cy - r,
            cx + r,
            cy + r,
            cx - r,
            cy + r
        ),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Ltr,
    Rtl,
}

pub struct Page<'a> {
    pub width: i64,
    pub height: i64,
    pub number: i64,
    pub title: &'a str,
    pub bubble: &'a str,
    pub direction: Direction,
    pub palette: &'a [&'a str],
    pub quality: u32,
}

impl Page<'_> {
    /// The arguments of `magick` that draw the page, without the output path. `ext` is the
    /// extension of the output in lower case.
    pub fn args(&self, font: &Path, ext: &str) -> Vec<String> {
        let (width, height, number) = (self.width, self.height, self.number);
        let palette = self.palette;
        let n = palette.len() as i64;
        let footer = 130;
        let panels = layout(width, height, number, footer);
        let mut draws = Vec::new();
        for (i, &panel) in panels.iter().enumerate() {
            let i = i as i64;
            let (x0, y0, x1, y1) = panel;
            let ground = y1 - (y1 - y0) / 5;
            draws.push(format!(
                "fill #f6f1e7 stroke none rectangle {x0},{y0} {x1},{y1}"
            ));
            draws.push(format!(
                "fill {} stroke none rectangle {x0},{ground} {x1},{y1}",
                palette[((number + i + 3) % n) as usize]
            ));
            draws.push(shape(
                panel,
                palette[((number * 3 + i) % n) as usize],
                (number + i) % 3,
            ));
            draws.push(format!(
                "fill none stroke black stroke-width 8 rectangle {x0},{y0} {x1},{y1}"
            ));
        }
        let (x0, y0, x1, _) = panels[0];
        let (bw, bh) = (380.min((x1 - x0) * 3 / 4), 110);
        let ltr = self.direction == Direction::Ltr;
        let bx = if ltr { x0 + 30 } else { x1 - 30 - bw };
        let by = y0 + 30;
        let (cx, cy) = (bx + bw / 2, by + bh / 2);
        let tip = if ltr { cx + 50 } else { cx - 50 };
        let tail = format!(
            "{},{} {},{} {tip},{}",
            cx - 20,
            by + bh - 6,
            cx + 20,
            by + bh - 6,
            by + bh + 50
        );
        draws.push(format!(
            "fill white stroke black stroke-width 5 polygon {tail}"
        ));
        draws.push(format!(
            "fill white stroke black stroke-width 5 ellipse {cx},{cy} {},{} 0,360",
            bw / 2,
            bh / 2
        ));
        // The tail again without a stroke hides the outline of the ellipse at its base.
        draws.push(format!("fill white stroke none polygon {tail}"));
        let fy = height - 50 - footer + 30;
        let ay = fy + 50;
        let (ax, s) = if ltr {
            (width - 50 - 360, 1)
        } else {
            (50 + 360, -1)
        };
        let arrow = format!(
            "{ax},{} {},{} {},{} {},{ay} {},{} {},{} {ax},{}",
            ay - 18,
            ax + s * 90,
            ay - 18,
            ax + s * 90,
            ay - 40,
            ax + s * 140,
            ax + s * 90,
            ay + 40,
            ax + s * 90,
            ay + 18,
            ay + 18
        );
        let (num_gravity, title_gravity) = if ltr {
            ("SouthEast", "SouthWest")
        } else {
            ("SouthWest", "SouthEast")
        };
        draws.push(format!("fill black stroke none polygon {arrow}"));
        let mut args: Vec<String> = vec![
            "-size".into(),
            format!("{width}x{height}"),
            "xc:white".into(),
            "-font".into(),
            font.display().to_string(),
        ];
        for d in draws {
            args.push("-draw".into());
            args.push(d);
        }
        let annotate = |args: &mut Vec<String>, size: &str, gravity: &str, at: String, text| {
            args.extend(
                ["-pointsize", size, "-gravity", gravity, "-annotate"]
                    .map(String::from)
                    .into_iter()
                    .chain([at, text]),
            );
        };
        args.extend(["-fill".into(), "black".into()]);
        annotate(
            &mut args,
            "34",
            "NorthWest",
            format!("+{}+{}", bx + 30, by + 32),
            self.bubble.to_string(),
        );
        annotate(
            &mut args,
            "120",
            num_gravity,
            "+50+20".into(),
            number.to_string(),
        );
        annotate(
            &mut args,
            "30",
            title_gravity,
            "+50+60".into(),
            self.title.to_string(),
        );
        args.push("-strip".into());
        let quality = self.quality.to_string();
        let format: &[&str] = match ext {
            "jpg" | "jpeg" => &["-sampling-factor", "4:2:0", "-quality", &quality],
            "png" => &["-colors", "64", "-define", "png:exclude-chunks=date,time"],
            "webp" => &["-quality", &quality],
            "gif" => &["-colors", "32"],
            _ => &[],
        };
        args.extend(format.iter().map(|s| s.to_string()));
        args
    }
}

/// An AppleDouble file as a Mac archiver writes it: not a page.
pub fn apple_double() -> Vec<u8> {
    let mut bytes = b"\x00\x05\x16\x07\x00\x02\x00\x00Mac OS X        ".to_vec();
    bytes.extend_from_slice(&[0; 64]);
    bytes
}

pub struct Maker {
    pub out: PathBuf,
    pub font: PathBuf,
    pub magick: PathBuf,
    pub sevenzip: PathBuf,
}

fn find_tool(name: &str, fallback: &str) -> PathBuf {
    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from(fallback))
}

fn write(path: &Path, data: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

fn touch_tree(folder: &Path) -> Result<()> {
    let time = UNIX_EPOCH + Duration::from_secs(MTIME);
    let entries = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        let is_dir = path.is_dir();
        if is_dir {
            touch_tree(&path)?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if is_dir { 0o755 } else { 0o644 };
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))
                .map_err(|e| e.to_string())?;
        }
        std::fs::File::open(&path)
            .and_then(|f| {
                f.set_times(
                    std::fs::FileTimes::new()
                        .set_accessed(time)
                        .set_modified(time),
                )
            })
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn remove_old(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("{}: {e}", path.display()))
        }
        _ => Ok(()),
    }
}

fn run(program: &Path, args: &[String], cwd: Option<&Path>) -> Result<()> {
    let mut command = Command::new(program);
    command
        .args(args)
        .env("TZ", "UTC")
        .env("COPYFILE_DISABLE", "1")
        .env("LC_ALL", "C");
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let status = command
        .status()
        .map_err(|e| format!("{}: {e}", program.display()))?;
    if !status.success() {
        return Err(format!(
            "{} {}: {status}",
            program.display(),
            args.join(" ")
        ));
    }
    Ok(())
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

impl Maker {
    /// The maker for the tree `root`, which writes into `clone`, the clone of the private
    /// repository.
    pub fn new(root: &Path, clone: &Path) -> Self {
        Maker {
            out: clone.join("corpus/comics"),
            font: root.join("crates/ryn-ui/assets/fonts/Manrope-Bold.ttf"),
            magick: find_tool("magick", "/opt/homebrew/bin/magick"),
            sevenzip: find_tool("7zz", "/opt/homebrew/bin/7zz"),
        }
    }

    fn draw(&self, path: &Path, page: &Page) -> Result<()> {
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let mut args = page.args(&self.font, &ext);
        args.push(path.display().to_string());
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        run(&self.magick, &args, None)
    }

    /// Packs `names` (paths relative to `folder`) in this order, without extra fields.
    fn zip(&self, out: &Path, folder: &Path, names: &[String], store: bool) -> Result<()> {
        remove_old(out)?;
        touch_tree(folder)?;
        let mut args = strings(&["-q", "-X", "-D", if store { "-0" } else { "-9" }]);
        args.push(out.display().to_string());
        args.extend(names.iter().cloned());
        run(Path::new("zip"), &args, Some(folder))
    }

    fn lantern(&self, work: &Path) -> Result<()> {
        let folder = work.join("lantern");
        let mut names = Vec::new();
        for i in 0..10 {
            let number = i + 1;
            let ext = if i == 9 { "png" } else { "jpg" };
            let name = format!("p{number:02}.{ext}");
            let spread = i == 5;
            let title = format!(
                "The Lantern Keeper #1{}",
                if spread { " - double-page spread" } else { "" }
            );
            let bubble = format!("Page {number} of 10");
            self.draw(
                &folder.join(&name),
                &Page {
                    width: if spread { 2000 } else { 1000 },
                    height: 1500,
                    number,
                    title: &title,
                    bubble: &bubble,
                    direction: Direction::Ltr,
                    palette: &COLOURS,
                    quality: 80,
                },
            )?;
            names.push(name);
        }
        write(&folder.join("ComicInfo.xml"), LANTERN_INFO.as_bytes())?;
        // ComicInfo.xml first, then the pages in reverse order: the reader sorts them.
        let mut order = vec!["ComicInfo.xml".to_string()];
        order.extend(names.into_iter().rev());
        self.zip(
            &self.out.join("the-lantern-keeper-1.cbz"),
            &folder,
            &order,
            false,
        )
    }

    fn night_train(&self, work: &Path) -> Result<()> {
        let folder = work.join("night");
        let sub = "Night Train to Kyoto";
        for i in 0..12 {
            let number = i + 1;
            let ext = if i == 11 { "webp" } else { "jpg" };
            let spread = i == 4;
            let title = format!(
                "Night Train to Kyoto 1{}",
                if spread { " - spread" } else { "" }
            );
            let bubble = format!("<- Page {number}");
            self.draw(
                &folder.join(sub).join(format!("{number:03}.{ext}")),
                &Page {
                    width: if spread { 2000 } else { 1000 },
                    height: 1500,
                    number,
                    title: &title,
                    bubble: &bubble,
                    direction: Direction::Rtl,
                    palette: &COLOURS,
                    quality: 80,
                },
            )?;
        }
        write(
            &folder.join(sub).join("ComicInfo.xml"),
            NIGHT_TRAIN_INFO.as_bytes(),
        )?;
        touch_tree(&folder)?;
        let out = self.out.join("night-train-to-kyoto-1.cb7");
        remove_old(&out)?;
        let mut args = strings(&[
            "a",
            "-bd",
            "-bso0",
            "-t7z",
            "-m0=lzma2",
            "-mx=5",
            "-mmt=1",
            "-mtm=off",
            "-mtc=off",
            "-mta=off",
        ]);
        args.push(out.display().to_string());
        args.push(sub.into());
        run(&self.sevenzip, &args, Some(&folder))
    }

    fn harbour(&self, work: &Path) -> Result<()> {
        let folder = work.join("harbour");
        let sub = "Harbour Sketches";
        for number in 1..=12 {
            let bubble = format!("Sketch {number}");
            self.draw(
                &folder.join(sub).join(format!("page{number}.jpg")),
                &Page {
                    width: 1000,
                    height: 1500,
                    number,
                    title: "Harbour Sketches",
                    bubble: &bubble,
                    direction: Direction::Ltr,
                    palette: &GREYS,
                    quality: 75,
                },
            )?;
        }
        write(
            &folder.join(sub).join("notes.txt"),
            b"Harbour Sketches: twelve pages drawn for the Readwyn comic tests.\n",
        )?;
        write(
            &folder.join("__MACOSX").join(sub).join("._page1.jpg"),
            &apple_double(),
        )?;
        let mut names: Vec<String> = [10, 1, 12, 2, 11, 3, 4, 5, 6, 7, 8, 9]
            .iter()
            .map(|n| format!("{sub}/page{n}.jpg"))
            .collect();
        names.push(format!("{sub}/notes.txt"));
        names.push(format!("__MACOSX/{sub}/._page1.jpg"));
        touch_tree(&folder)?;
        let mut args = strings(&[
            "--format", "ustar", "--uid", "0", "--gid", "0", "--uname", "", "--gname", "", "-cf",
        ]);
        args.push(self.out.join("harbour-sketches.cbt").display().to_string());
        args.extend(names);
        run(Path::new("tar"), &args, Some(&folder))
    }

    fn broken(&self, work: &Path) -> Result<()> {
        let folder = work.join("broken");
        let mut names = Vec::new();
        for number in 1..=5 {
            let ext = if number == 4 { "gif" } else { "jpg" };
            let name = format!("p{number:02}.{ext}");
            let path = folder.join(&name);
            if number == 3 {
                // Garbage bytes with the name of a JPEG: a corrupt page.
                write(&path, &random_bytes(3, 4096))?;
            } else {
                let bubble = format!("Page {number}");
                self.draw(
                    &path,
                    &Page {
                        width: 600,
                        height: 900,
                        number,
                        title: "Broken Page",
                        bubble: &bubble,
                        direction: Direction::Ltr,
                        palette: &COLOURS,
                        quality: 80,
                    },
                )?;
            }
            names.push(name);
        }
        write(&folder.join("ComicInfo.xml"), BROKEN_INFO.as_bytes())?;
        names.push("ComicInfo.xml".into());
        self.zip(&self.out.join("broken-page.cbz"), &folder, &names, true)
    }

    fn no_pages(&self, work: &Path) -> Result<()> {
        let folder = work.join("empty");
        write(
            &folder.join("ComicInfo.xml"),
            b"<?xml version=\"1.0\"?>\n<ComicInfo>\n  <Title>No Pages</Title>\n</ComicInfo>\n",
        )?;
        write(
            &folder.join("readme.txt"),
            b"This archive holds no page image.\n",
        )?;
        self.zip(
            &self.out.join("no-pages.cbz"),
            &folder,
            &strings(&["ComicInfo.xml", "readme.txt"]),
            false,
        )
    }

    pub fn make(&self, work: &Path) -> Result<()> {
        for tool in [&self.magick, &self.sevenzip] {
            if !tool.exists() {
                return Err(format!("{} is missing", tool.display()));
            }
        }
        std::fs::create_dir_all(&self.out).map_err(|e| format!("{}: {e}", self.out.display()))?;
        self.lantern(work)?;
        self.night_train(work)?;
        self.harbour(work)?;
        self.broken(work)?;
        self.no_pages(work)
    }
}

pub const LANTERN_INFO: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<ComicInfo xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema">
  <Title>The Lantern Keeper</Title>
  <Series>The Lantern Keeper</Series>
  <Number>1</Number>
  <Count>4</Count>
  <Volume>1</Volume>
  <Summary>A girl inherits the old lighthouse at the edge of the harbour. On her first night, the lantern shows her a ship that sank a hundred years ago.</Summary>
  <Year>2024</Year>
  <Month>3</Month>
  <Day>15</Day>
  <Writer>Mira Okafor</Writer>
  <Penciller>Tomas Lindqvist</Penciller>
  <Inker>Ines Duarte</Inker>
  <Colorist>Kenji Arakawa, Lea Novak</Colorist>
  <Letterer>Sam Whitlock</Letterer>
  <CoverArtist>Tomas Lindqvist</CoverArtist>
  <Editor>Priya Raman</Editor>
  <Publisher>Harbour Light Press</Publisher>
  <Imprint>Beacon</Imprint>
  <Genre>Adventure, Fantasy</Genre>
  <Tags>lighthouse, sea, ghosts</Tags>
  <Web>https://example.com/the-lantern-keeper/1</Web>
  <PageCount>10</PageCount>
  <LanguageISO>en</LanguageISO>
  <BlackAndWhite>No</BlackAndWhite>
  <Manga>No</Manga>
  <AgeRating>Everyone 10+</AgeRating>
  <Pages>
    <Page Image="0" Type="FrontCover" ImageWidth="1000" ImageHeight="1500" />
    <Page Image="1" ImageWidth="1000" ImageHeight="1500" />
    <Page Image="5" DoublePage="true" ImageWidth="2000" ImageHeight="1500" />
    <Page Image="9" Type="BackCover" ImageWidth="1000" ImageHeight="1500" />
  </Pages>
  <GTIN>978-0-306-40615-7</GTIN>
</ComicInfo>
"#;

pub const NIGHT_TRAIN_INFO: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<ComicInfo xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema">
  <Title>Night Train to Kyoto</Title>
  <Series>Night Train to Kyoto</Series>
  <Number>1</Number>
  <Summary>A conductor finds a letter that nobody on the last train will claim.</Summary>
  <Year>2023</Year>
  <Writer>Aiko Tanabe</Writer>
  <Penciller>Aiko Tanabe</Penciller>
  <Genre>Mystery, Slice of life</Genre>
  <PageCount>12</PageCount>
  <LanguageISO>ja</LanguageISO>
  <Manga>YesAndRightToLeft</Manga>
</ComicInfo>
"#;

pub const BROKEN_INFO: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<ComicInfo>
  <Title>Broken Page</Title>
  <Writer>Test Writer</Writer>
  <PageCount>5</PageCount>
</ComicInfo>
"#;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
