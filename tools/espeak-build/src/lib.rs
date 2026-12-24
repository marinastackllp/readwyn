//! Builds espeak-ng and its data from the pinned source.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub mod pronunciation;

pub const VERSION: &str = "1.52.0";
pub const SOURCE_URL: &str =
    "https://github.com/espeak-ng/espeak-ng/archive/refs/tags/1.52.0.tar.gz";
pub const SOURCE_SHA256: &str = "bb4338102ff3b49a81423da8a1a158b420124b055b60fa76cfb4b18677130a23";
/// The Corresponding Source of the program that Readwyn ships. Its branch `readwyn` is the tag
/// [`VERSION`] of espeak-ng, without changes, with a copy of `tools/espeak-build/` and of
/// `crates/ryn-hash/` in the folder `readwyn/`.
pub const SOURCE_REPOSITORY: &str = "https://github.com/marinastackllp/espeak-ng";
/// A change of [`VERSION`], or a change of this tool that changes a program of a release, gets a
/// new tag before the release: `readwyn-<VERSION>-<n>`. Copy the two folders into the branch
/// `readwyn`, and push the tag.
/// A tag never moves: a copy of the program names it ([`source_note`]). `/acknowledgements/` of
/// readwyn.com links to it.
pub const SOURCE_TAG: &str = "readwyn-1.52.0-1";

const LIBRARY: &[&str] = &[
    "common.c",
    "mnemonics.c",
    "error.c",
    "ieee80.c",
    "compiledata.c",
    "compiledict.c",
    "dictionary.c",
    "encoding.c",
    "intonation.c",
    "langopts.c",
    "numbers.c",
    "phoneme.c",
    "phonemelist.c",
    "readclause.c",
    "setlengths.c",
    "soundicon.c",
    "spect.c",
    "ssml.c",
    "synthdata.c",
    "synthesize.c",
    "tr_languages.c",
    "translate.c",
    "translateword.c",
    "voices.c",
    "wavegen.c",
    "speech.c",
    "espeak_api.c",
    "klatt.c",
];

const UCD: &[&str] = &[
    "case.c",
    "categories.c",
    "ctype.c",
    "proplist.c",
    "scripts.c",
    "tostring.c",
];

pub fn config_h(version: &str) -> String {
    config_h_for(Target::Mac, version)
}

pub fn config_h_for(target: Target, version: &str) -> String {
    let windows = if target == Target::Windows {
        "#define _CRT_SECURE_NO_WARNINGS\n#define _CRT_NONSTDC_NO_DEPRECATE\n"
    } else {
        ""
    };
    let mkstemp = u8::from(target != Target::Windows);
    format!(
        "{windows}#define HAVE_MKSTEMP {mkstemp}\n\
         #define USE_ASYNC 0\n\
         #define USE_KLATT 1\n\
         #define USE_LIBPCAUDIO 0\n\
         #define USE_LIBSONIC 0\n\
         #define USE_MBROLA 0\n\
         #define USE_SPEECHPLAYER 0\n\
         #define PACKAGE_VERSION \"{version}\"\n"
    )
}

pub fn dictionaries(dictsource: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dictsource).map_err(|e| format!("{}: {e}", dictsource.display()))? {
        let name = entry.map_err(|e| e.to_string())?.file_name();
        let name = name.to_string_lossy();
        if let Some(stem) = name.strip_suffix("_rules")
            && dictsource.join(format!("{stem}_list")).is_file()
        {
            out.push(stem.to_owned());
        }
    }
    out.sort();
    Ok(out)
}

pub fn dictionary_files(dictsource: &Path, name: &str) -> Vec<PathBuf> {
    let mut files = vec![
        dictsource.join(format!("{name}_rules")),
        dictsource.join(format!("{name}_list")),
    ];
    let extra = dictsource.join("extra").join(format!("{name}_listx"));
    let listx = dictsource.join(format!("{name}_listx"));
    if extra.is_file() {
        files.push(extra);
    } else if listx.is_file() {
        files.push(listx);
    }
    let emoji = dictsource.join(format!("{name}_emoji"));
    if emoji.is_file() {
        files.push(emoji);
    }
    files
}

const DOWNLOAD_LIMIT: Duration = Duration::from_secs(30 * 60);

/// Not with `ryn-http`: the Corresponding Source ([`SOURCE_REPOSITORY`]) holds only `ryn-hash`.
fn download(url: &str, limit: Duration) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    ureq::get(url)
        .config()
        .timeout_global(Some(limit))
        .build()
        .call()
        .map_err(|e| format!("{url}: {e}"))?
        .into_body()
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{url}: {e}"))?;
    Ok(bytes)
}

pub fn fetch(downloads: &Path) -> Result<PathBuf, String> {
    let path = downloads.join(format!("espeak-ng-{VERSION}.tar.gz"));
    if fs::read(&path).is_ok_and(|bytes| ryn_hash::sha256_hex(&bytes) == SOURCE_SHA256) {
        return Ok(path);
    }
    fs::create_dir_all(downloads).map_err(|e| e.to_string())?;
    let bytes = download(SOURCE_URL, DOWNLOAD_LIMIT)?;
    let got = ryn_hash::sha256_hex(&bytes);
    if got != SOURCE_SHA256 {
        return Err(format!("{SOURCE_URL}: SHA-256 {got}, not {SOURCE_SHA256}"));
    }
    fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn unpack(archive: &Path, dest: &Path) -> Result<PathBuf, String> {
    let root = dest.join(format!("espeak-ng-{VERSION}"));
    if root.join("src").is_dir() {
        return Ok(root);
    }
    let new = dest.join(format!("espeak-ng-{VERSION}.new"));
    for old in [&new, &root] {
        if old.exists() {
            fs::remove_dir_all(old).map_err(|e| format!("{}: {e}", old.display()))?;
        }
    }
    let file = fs::File::open(archive).map_err(|e| e.to_string())?;
    tar::Archive::new(flate2::read::GzDecoder::new(file))
        .unpack(&new)
        .map_err(|e| format!("{}: {e}", archive.display()))?;
    fs::rename(new.join(format!("espeak-ng-{VERSION}")), &root)
        .and_then(|()| fs::remove_dir_all(&new))
        .map_err(|e| format!("{}: {e}", root.display()))?;
    Ok(root)
}

fn run(command: &mut Command) -> Result<(), String> {
    let status = command.status().map_err(|e| format!("{command:?}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?}: {status}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Mac,
    Linux(&'static str),
    Windows,
    Container,
}

/// The glibc that the Linux packages need (`tools/make-linux-packages`).
pub const GLIBC: &str = "2.35";

pub fn compiler(target: Target) -> &'static str {
    match target {
        Target::Mac => "clang",
        Target::Linux(_) => "zig",
        Target::Windows => "clang-cl",
        Target::Container => "cc",
    }
}

pub fn compiler_path(target: Target) -> std::ffi::OsString {
    match (target, std::env::var_os("READWYN_CLANG_CL")) {
        (Target::Windows, Some(path)) => path,
        _ => compiler(target).into(),
    }
}

pub fn compiler_args(target: Target) -> Vec<String> {
    match target {
        Target::Mac => Vec::new(),
        // glibc declares `strdup` and the POSIX `strerror_r` only with the first, and `le16toh`
        // only with the second.
        Target::Container => ["-D_POSIX_C_SOURCE=200809L", "-D_DEFAULT_SOURCE"]
            .map(str::to_owned)
            .to_vec(),
        Target::Linux(arch) => vec![
            "cc".to_owned(),
            "-target".to_owned(),
            format!("{arch}-linux-gnu.{GLIBC}"),
            "-D_POSIX_C_SOURCE=200809L".to_owned(),
            "-D_DEFAULT_SOURCE".to_owned(),
        ],
        // `/MT`: the program needs no Visual C++ runtime.
        // `/FIio.h`: `espeak-ng.c` calls `_setmode` of `<io.h>` without the include.
        Target::Windows => [
            "/nologo",
            "/MT",
            "/FIio.h",
            "-D_CRT_SECURE_NO_WARNINGS",
            "-D_CRT_NONSTDC_NO_DEPRECATE",
            "-DWIN32",
            "-D_CONSOLE",
            // `espeak_ng_InitializePath` reads the registry (`RegOpenKeyExA`).
            "advapi32.lib",
        ]
        .map(str::to_owned)
        .to_vec(),
    }
}

pub fn program_dir(target: Target) -> String {
    match target {
        Target::Mac => String::new(),
        Target::Linux(arch) => format!("linux-{arch}"),
        Target::Windows => "windows-x86_64".to_owned(),
        Target::Container => "container".to_owned(),
    }
}

pub fn program_name(target: Target) -> &'static str {
    match target {
        Target::Windows => "espeak-ng.exe",
        Target::Mac | Target::Linux(_) | Target::Container => "espeak-ng",
    }
}

/// `N_PATH_HOME` is the room for the path of the data: 160 bytes by default. espeak-ng cuts a
/// longer path, such as the folder of a pack in the container of the sandboxed app.
pub fn defines() -> Vec<&'static str> {
    vec![
        "-DLIBESPEAK_NG_EXPORT=1",
        "-DPATH_ESPEAK_DATA=\"/usr/share/espeak-ng-data\"",
        "-DN_PATH_HOME=1024",
    ]
}

/// clang-cl reads an argument that starts with `/` as an option, also a path of Linux (`/work/...`
/// is the option `/w`). For Windows, the options come first, then `--`, then the sources.
pub fn compile_args(
    root: &Path,
    config: &Path,
    program: &Path,
    target: Target,
) -> Vec<std::ffi::OsString> {
    let src = root.join("src");
    let windows = target == Target::Windows;
    let mut args: Vec<std::ffi::OsString> =
        compiler_args(target).into_iter().map(Into::into).collect();
    let flags: &[&str] = if windows {
        &["/O2", "/w", "/clang:-fwrapv"]
    } else {
        &["-O2", "-std=c99", "-fwrapv", "-fno-exceptions", "-w"]
    };
    args.extend(flags.iter().map(Into::into));
    args.extend(target_flags(target).into_iter().map(Into::into));
    args.extend(defines().into_iter().map(Into::into));
    for include in [
        config.to_path_buf(),
        src.join("include"),
        src.join("include/compat"),
        src.join("ucd-tools/src/include"),
    ] {
        args.push("-I".into());
        args.push(include.into_os_string());
    }
    let mut sources: Vec<PathBuf> = LIBRARY
        .iter()
        .map(|file| src.join("libespeak-ng").join(file))
        .chain(UCD.iter().map(|file| src.join("ucd-tools/src").join(file)))
        .collect();
    sources.push(src.join("espeak-ng.c"));
    if windows {
        let mut fe = std::ffi::OsString::from("/Fe");
        fe.push(program);
        args.push(fe);
        args.push("--".into());
        sources.push(src.join("compat").join("getopt.c"));
        args.extend(sources.into_iter().map(PathBuf::into_os_string));
    } else {
        args.extend(sources.into_iter().map(PathBuf::into_os_string));
        args.extend(["-lm".into(), "-o".into(), program.as_os_str().to_owned()]);
    }
    args
}

pub fn compile(root: &Path, out: &Path, target: Target) -> Result<PathBuf, String> {
    let config = out.join("include");
    fs::create_dir_all(&config).map_err(|e| e.to_string())?;
    fs::write(config.join("config.h"), config_h_for(target, VERSION)).map_err(|e| e.to_string())?;
    let dir = out.join(program_dir(target));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let program = dir.join(program_name(target));
    let mut clang = Command::new(compiler_path(target));
    if target == Target::Windows {
        // clang-cl writes the objects into the current folder.
        clang.current_dir(&dir);
    }
    clang.args(compile_args(root, &config, &program, target));
    run(&mut clang)?;
    if strips(target) {
        run(Command::new("strip").arg(&program))?;
    }
    Ok(program)
}

const BUILD_STAMP: &str = "build.sha256";

/// The program and its data come from this code and the source that it pins.
fn build_stamp() -> String {
    ryn_hash::sha256_hex(
        [include_str!("lib.rs"), include_str!("main.rs")]
            .concat()
            .as_bytes(),
    )
}

pub fn unless_built(
    out: &Path,
    target: Target,
    build: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    let dir = out.join(program_dir(target));
    let program = dir.join(program_name(target));
    let stamp = dir.join(BUILD_STAMP);
    if program.is_file() && fs::read_to_string(&stamp).is_ok_and(|have| have == build_stamp()) {
        return Ok(program);
    }
    // A build that fails half way must not keep the stamp of an earlier one.
    let _ = fs::remove_file(&stamp);
    let built = build()?;
    fs::write(&stamp, build_stamp()).map_err(|e| format!("{}: {e}", stamp.display()))?;
    Ok(built)
}

pub fn target_flags(target: Target) -> Vec<&'static str> {
    match target {
        Target::Mac => vec!["-arch", "arm64", "-mmacosx-version-min=11.0"],
        Target::Linux(_) | Target::Windows | Target::Container => Vec::new(),
    }
}

pub fn strips(target: Target) -> bool {
    target == Target::Mac
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let target = to.join(entry.file_name());
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn data(root: &Path, program: &Path, out: &Path) -> Result<(), String> {
    let data = out.join("espeak-ng-data");
    copy_dir(&root.join("espeak-ng-data/lang"), &data.join("lang"))?;
    copy_dir(
        &root.join("espeak-ng-data/voices/!v"),
        &data.join("voices/!v"),
    )?;
    // The compiler reads the phonemes from `phsource` next to `espeak-ng-data`.
    let phsource = out.join("phsource");
    copy_dir(&root.join("phsource"), &phsource)?;
    let espeak = |cwd: &Path, arg: &str| {
        run(Command::new(program)
            .arg(arg)
            .current_dir(cwd)
            .env("ESPEAK_DATA_PATH", out))
    };
    espeak(&phsource, "--compile-intonations")?;
    espeak(&phsource, "--compile-phonemes")?;
    let dictsource = root.join("dictsource");
    let work = out.join("dictsource");
    fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    for name in dictionaries(&dictsource)? {
        for file in dictionary_files(&dictsource, &name) {
            let Some(file_name) = file.file_name() else {
                continue;
            };
            fs::copy(&file, work.join(file_name)).map_err(|e| e.to_string())?;
        }
        espeak(&work, &format!("--compile={name}"))?;
    }
    licence(root, out)
}

pub fn licence(root: &Path, out: &Path) -> Result<(), String> {
    fs::copy(root.join("COPYING"), out.join("COPYING")).map_err(|e| e.to_string())?;
    fs::write(out.join("SOURCE.txt"), source_note()).map_err(|e| e.to_string())?;
    Ok(())
}

/// English is here because a word of English in a book of another language switches to it.
pub const SHARED: &[&str] = &[
    "phondata",
    "phonindex",
    "phontab",
    "intonations",
    "lang/gmw/en",
    "lang/gmw/en-US",
    "lang/gmw/en-GB-x-rp",
    "en_dict",
    "COPYING",
    "SOURCE.txt",
];

pub const LANGUAGES: &[(&str, &[&str])] = &[
    ("en", &[]),
    ("es", &["lang/roa/es", "es_dict"]),
    ("fr", &["lang/roa/fr", "fr_dict"]),
    ("pt", &["lang/roa/pt-BR", "pt_dict"]),
    ("it", &["lang/roa/it", "it_dict"]),
    ("nl", &["lang/gmw/nl", "nl_dict"]),
    ("pl", &["lang/zlw/pl", "pl_dict"]),
    ("cs", &["lang/zlw/cs", "cs_dict"]),
    ("zh", &["lang/sit/cmn", "cmn_dict"]),
    ("fi", &["lang/urj/fi", "fi_dict"]),
    ("ru", &["lang/zle/ru", "ru_dict"]),
];

pub fn files(languages: &[&str]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = SHARED.to_vec();
    for language in languages {
        let own = LANGUAGES
            .iter()
            .find(|(tag, _)| tag == language)
            .map_or(&[][..], |(_, files)| *files);
        for file in own {
            if !out.contains(file) {
                out.push(file);
            }
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

impl Entry {
    fn of(path: &str, bytes: &[u8]) -> Entry {
        Entry {
            path: path.to_owned(),
            size: bytes.len() as u64,
            sha256: ryn_hash::sha256_hex(bytes),
        }
    }
}

fn published(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn write_published(to: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    // A later run keeps each file that it finds, so a cut file must not get the name.
    let new = to.with_extension("new");
    fs::write(&new, bytes)
        .and_then(|()| fs::rename(&new, to))
        .map_err(|e| format!("{}: {e}", to.display()))
}

pub fn site_folder() -> String {
    format!("voices/espeak-ng/{VERSION}/espeak-ng-data")
}

pub fn publish(out: &Path, site_static: &Path) -> Result<Vec<Entry>, String> {
    let dest = site_static.join(site_folder());
    let all: Vec<&str> = files(&LANGUAGES.iter().map(|(tag, _)| *tag).collect::<Vec<_>>());
    let mut entries = Vec::new();
    let mut missing = Vec::new();
    for path in all {
        let to = dest.join(path);
        if let Some(bytes) = published(&to)? {
            entries.push(Entry::of(path, &bytes));
            continue;
        }
        let from = match path {
            "COPYING" | "SOURCE.txt" => out.join(path),
            _ => out.join("espeak-ng-data").join(path),
        };
        let bytes = fs::read(&from).map_err(|e| format!("{}: {e}", from.display()))?;
        entries.push(Entry::of(path, &bytes));
        missing.push((to, bytes));
    }
    for (to, bytes) in &missing {
        write_published(to, bytes)?;
    }
    Ok(entries)
}

pub fn catalog_source(entries: &[Entry]) -> String {
    let base = format!("https://readwyn.com/{}/", site_folder());
    let mut s = format!(
        "//! `cargo run -p espeak-build -- site` writes this file: do not edit it.\n\n\
         use crate::catalog::PackFile;\n\n\
         macro_rules! espeak_file {{\n    \
         ($path:literal, $size:literal, $sha:literal) => {{\n        \
         PackFile {{\n            \
         name: concat!(\"espeak-ng-data/\", $path),\n            \
         url: concat!(\"{base}\", $path),\n            \
         size: $size,\n            \
         sha256: $sha,\n        \
         }}\n    \
         }};\n\
         }}\n\n\
         pub(crate) const FILES: &[PackFile] = &[\n"
    );
    for e in entries {
        s.push_str(&format!(
            "    espeak_file!(\"{}\", {}, \"{}\"),\n",
            e.path, e.size, e.sha256
        ));
    }
    s.push_str("];\n\npub(crate) const SHARED: &[&str] = &[\n");
    for path in SHARED {
        s.push_str(&format!("    \"{path}\",\n"));
    }
    s.push_str("];\n\npub(crate) const LANGUAGES: &[(&str, &[&str])] = &[\n");
    for (tag, own) in LANGUAGES {
        let list: Vec<String> = own.iter().map(|f| format!("\"{f}\"")).collect();
        s.push_str(&format!("    (\"{tag}\", &[{}]),\n", list.join(", ")));
    }
    s.push_str("];\n");
    s
}

/// GPL-3.0 asks for the corresponding source with each copy of the program.
pub fn source_note() -> String {
    format!(
        "espeak-ng {VERSION}, under the GNU General Public License, version 3 (COPYING).\n\
         Readwyn runs it as a separate program, without changes.\n\
         Source: {SOURCE_URL}\n\
         SHA-256: {SOURCE_SHA256}\n\
         Build: the tool espeak-build of Readwyn compiles this source with clang,\n\
         without audio output, MBROLA, and asynchronous speech.\n\
         The source with the tool: {SOURCE_REPOSITORY}/tree/{SOURCE_TAG}\n"
    )
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
