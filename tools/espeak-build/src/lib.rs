//! Builds espeak-ng and its data from the pinned source.
//!
//! Readwyn runs espeak-ng as a separate program and does not link it: espeak-ng is a project
//! of its own, with its own licence, GPL-3.0 (`README.md`, "Licence";
//! `docs/reading/listening.md`, "Text to sounds").
//! The app carries only the program: `tools/make-app` puts it into
//! `Contents/Helpers/espeak-ng`, and `tools/make-linux-packages` into
//! `/usr/lib/readwyn/espeak-ng`. The data comes with each download of voices, from
//! readwyn.com ([`publish`]).
//!
//! The steps: download the source of [`VERSION`] and check its SHA-256, unpack it,
//! compile the program with `clang` (no CMake), then compile the intonations, the
//! phonemes, and each dictionary with the new program. Audio output is off: Readwyn only
//! asks for IPA (`-q --ipa`).

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

pub mod pronunciation;

/// The version of espeak-ng.
pub const VERSION: &str = "1.52.0";
/// The source archive of [`VERSION`].
pub const SOURCE_URL: &str =
    "https://github.com/espeak-ng/espeak-ng/archive/refs/tags/1.52.0.tar.gz";
/// The SHA-256 of [`SOURCE_URL`].
pub const SOURCE_SHA256: &str = "bb4338102ff3b49a81423da8a1a158b420124b055b60fa76cfb4b18677130a23";
/// The public repository of the Corresponding Source of the program that Readwyn ships: a
/// fork of espeak-ng. Its branch `readwyn` is the tag [`VERSION`] of espeak-ng, without
/// changes, with the folder `readwyn/`: a copy of `tools/espeak-build/` and of
/// `crates/ryn-hash/`, and manifests that build them outside the workspace.
/// `/acknowledgements/` of readwyn.com links to [`SOURCE_TAG`].
pub const SOURCE_REPOSITORY: &str = "https://github.com/marinastackllp/espeak-ng";
/// The tag of [`SOURCE_REPOSITORY`] with the source of this build: `readwyn-<VERSION>-<n>`.
/// A change of [`VERSION`], or a change of this tool that changes a program of a release,
/// gets a new tag before the release: copy the two folders into `readwyn/` of the
/// branch `readwyn`, commit, push the tag with the next `<n>`, and name it here. A tag never
/// moves: a copy of the program names it ([`source_note`]).
pub const SOURCE_TAG: &str = "readwyn-1.52.0-1";

/// The sources of the library, of `src/libespeak-ng/` (the build list of [`VERSION`]
/// without the parts for audio, MBROLA, and asynchronous speech).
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

/// The sources of `src/ucd-tools/src/`.
const UCD: &[&str] = &[
    "case.c",
    "categories.c",
    "ctype.c",
    "proplist.c",
    "scripts.c",
    "tostring.c",
];

/// The `config.h` of the build: no audio output, no MBROLA, no asynchronous speech,
/// and Klatt as in the default build.
pub fn config_h(version: &str) -> String {
    config_h_for(Target::Mac, version)
}

/// The `config.h` of the build of `target`. The C runtime of Windows has no `mkstemp`, and
/// it warns of the POSIX names that espeak-ng uses.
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

/// The dictionaries of `dictsource`: each name with a file `<name>_rules` and a file
/// `<name>_list`, sorted.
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

/// The files that the dictionary `name` compiles from: its rules, its list, the extra
/// list (`extra/<name>_listx`, else `<name>_listx`), and its emoji, where they exist.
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

/// The source archive in `downloads`, downloaded if it is missing or wrong.
pub fn fetch(downloads: &Path) -> Result<PathBuf, String> {
    let path = downloads.join(format!("espeak-ng-{VERSION}.tar.gz"));
    if fs::read(&path).is_ok_and(|bytes| ryn_hash::sha256_hex(&bytes) == SOURCE_SHA256) {
        return Ok(path);
    }
    fs::create_dir_all(downloads).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    ureq::get(SOURCE_URL)
        .call()
        .map_err(|e| format!("{SOURCE_URL}: {e}"))?
        .into_body()
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{SOURCE_URL}: {e}"))?;
    let got = ryn_hash::sha256_hex(&bytes);
    if got != SOURCE_SHA256 {
        return Err(format!("{SOURCE_URL}: SHA-256 {got}, not {SOURCE_SHA256}"));
    }
    fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Unpacks the archive into `dest` and returns the source root.
pub fn unpack(archive: &Path, dest: &Path) -> Result<PathBuf, String> {
    let root = dest.join(format!("espeak-ng-{VERSION}"));
    if root.join("src").is_dir() {
        return Ok(root);
    }
    let file = fs::File::open(archive).map_err(|e| e.to_string())?;
    tar::Archive::new(flate2::read::GzDecoder::new(file))
        .unpack(dest)
        .map_err(|e| format!("{}: {e}", archive.display()))?;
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

/// Where a build of the program runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// The macOS app: arm64 (Apple silicon) only, from macOS 11.
    Mac,
    /// The Linux packages of an architecture ("x86_64", "aarch64"), for the glibc of
    /// the packages ([`GLIBC`]).
    Linux(&'static str),
    /// The Windows app: x86_64, built in a Linux work container with `clang-cl` and the C
    /// runtime and the SDK of `cargo-xwin`.
    Windows,
    /// The tests in a Linux work container: built in the container with its `cc`, for the
    /// container only (`docs/platforms/vm-linux.md`, "The tools of the work container").
    Container,
}

/// The glibc that the Linux packages need (`tools/make-linux-packages`).
pub const GLIBC: &str = "2.35";

/// The compiler of `target`: `clang` for the Mac, `zig cc` for Linux (the toolchain of
/// `cargo zigbuild`).
pub fn compiler(target: Target) -> &'static str {
    match target {
        Target::Mac => "clang",
        Target::Linux(_) => "zig",
        Target::Windows => "clang-cl",
        Target::Container => "cc",
    }
}

/// The program of [`compiler`]: for Windows, `READWYN_CLANG_CL` if it is set (for example
/// `clang-cl.exe` of the Build Tools on Windows), else the name on the `PATH`.
pub fn compiler_path(target: Target) -> std::ffi::OsString {
    match (target, std::env::var_os("READWYN_CLANG_CL")) {
        (Target::Windows, Some(path)) => path,
        _ => compiler(target).into(),
    }
}

/// The arguments before the common flags: the subcommand and the target of `zig`, and
/// the POSIX functions of glibc.
pub fn compiler_args(target: Target) -> Vec<String> {
    match target {
        Target::Mac => Vec::new(),
        // glibc declares `strdup` and the POSIX `strerror_r` only with the first, and
        // `le16toh` only with the second.
        Target::Container => ["-D_POSIX_C_SOURCE=200809L", "-D_DEFAULT_SOURCE"]
            .map(str::to_owned)
            .to_vec(),
        Target::Linux(arch) => vec![
            "cc".to_owned(),
            "-target".to_owned(),
            format!("{arch}-linux-gnu.{GLIBC}"),
            // glibc declares `strdup` and the POSIX `strerror_r` only with the first, and
            // `le16toh` only with the second.
            "-D_POSIX_C_SOURCE=200809L".to_owned(),
            "-D_DEFAULT_SOURCE".to_owned(),
        ],
        // The C runtime goes into the program (`/MT`): it needs no Visual C++ runtime.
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

/// The folder of `out` that holds the program of `target`.
pub fn program_dir(target: Target) -> String {
    match target {
        Target::Mac => String::new(),
        Target::Linux(arch) => format!("linux-{arch}"),
        Target::Windows => "windows-x86_64".to_owned(),
        Target::Container => "container".to_owned(),
    }
}

/// The file name of the program of `target`.
pub fn program_name(target: Target) -> &'static str {
    match target {
        Target::Windows => "espeak-ng.exe",
        Target::Mac | Target::Linux(_) | Target::Container => "espeak-ng",
    }
}

/// The defines of the build. `N_PATH_HOME` is the room for the path of the data: 160
/// bytes by default, and a longer path (the folder of a pack in the container of the
/// sandboxed app) is cut, so that espeak-ng reads the wrong folder.
pub fn defines() -> Vec<&'static str> {
    vec![
        "-DLIBESPEAK_NG_EXPORT=1",
        "-DPATH_ESPEAK_DATA=\"/usr/share/espeak-ng-data\"",
        "-DN_PATH_HOME=1024",
    ]
}

/// The arguments of the compiler of `target` that build `program` from the source root
/// `root`, with `config.h` in `config`. clang-cl reads an argument that starts with `/` as
/// an option, also a path of Linux (`/work/...` is the option `/w`): for Windows, the
/// options come first, then `--`, then the sources.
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
        // The C runtime of Windows has no `getopt`: espeak-ng brings its own.
        sources.push(src.join("compat").join("getopt.c"));
        args.extend(sources.into_iter().map(PathBuf::into_os_string));
    } else {
        args.extend(sources.into_iter().map(PathBuf::into_os_string));
        args.extend(["-lm".into(), "-o".into(), program.as_os_str().to_owned()]);
    }
    args
}

/// Compiles the program `out/<program_dir>/espeak-ng` from the source root.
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

/// The flags of the target: the Mac program is for Apple silicon only, as the app is, from
/// macOS 11.
pub fn target_flags(target: Target) -> Vec<&'static str> {
    match target {
        Target::Mac => vec!["-arch", "arm64", "-mmacosx-version-min=11.0"],
        Target::Linux(_) | Target::Windows | Target::Container => Vec::new(),
    }
}

/// True if the program of `target` loses its symbols after the link: the app runs it and
/// needs none of them.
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

/// Compiles the data into `out/espeak-ng-data` with `program`: the languages and the
/// voices, the intonations, the phonemes, and every dictionary.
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

/// Writes the licence (`COPYING`) and the note of the source (`SOURCE.txt`) into `out`:
/// they go with each copy of the program.
pub fn licence(root: &Path, out: &Path) -> Result<(), String> {
    fs::copy(root.join("COPYING"), out.join("COPYING")).map_err(|e| e.to_string())?;
    fs::write(out.join("SOURCE.txt"), source_note()).map_err(|e| e.to_string())?;
    Ok(())
}

/// The files of `espeak-ng-data` that every download of voices takes: the phonemes, the
/// intonations, English (a word of English in a book of another language switches to
/// it), and the licence with the place of the source. Checked on 2026-11-14: with them,
/// each voice of [`LANGUAGES`] writes the same IPA as with the whole data.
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

/// The files of each language of Readwyn (a BCP 47 primary tag) besides [`SHARED`]: the
/// language of espeak-ng and its dictionary. Chinese is the voice `cmn`.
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

/// The files of `espeak-ng-data` for `languages`: [`SHARED`], then the files of each
/// language, each file once. A language that is not in [`LANGUAGES`] adds nothing.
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

/// A file of the data on readwyn.com.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The path in `espeak-ng-data`: "phondata", "lang/zlw/cs".
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

/// The address of the data on readwyn.com, with the version: the folder
/// `site/static/voices/espeak-ng/<VERSION>/espeak-ng-data/`.
pub fn site_folder() -> String {
    format!("voices/espeak-ng/{VERSION}/espeak-ng-data")
}

/// Copies every file of [`SHARED`] and [`LANGUAGES`] from `out` (the build of [`data`])
/// into `static/<site_folder>` and returns each file with its size and hash.
pub fn publish(out: &Path, site_static: &Path) -> Result<Vec<Entry>, String> {
    let dest = site_static.join(site_folder());
    let all: Vec<&str> = files(&LANGUAGES.iter().map(|(tag, _)| *tag).collect::<Vec<_>>());
    let mut entries = Vec::new();
    for path in all {
        // The licence and the note of the source are next to `espeak-ng-data`.
        let from = match path {
            "COPYING" | "SOURCE.txt" => out.join(path),
            _ => out.join("espeak-ng-data").join(path),
        };
        let bytes = fs::read(&from).map_err(|e| format!("{}: {e}", from.display()))?;
        let to = dest.join(path);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&to, &bytes).map_err(|e| format!("{}: {e}", to.display()))?;
        entries.push(Entry {
            path: path.to_owned(),
            size: bytes.len() as u64,
            sha256: ryn_hash::sha256_hex(&bytes),
        });
    }
    Ok(entries)
}

/// The Rust source of `crates/ryn-tts/src/espeak_data.rs`: the files on readwyn.com
/// with their sizes and hashes, [`SHARED`], and [`LANGUAGES`].
pub fn catalog_source(entries: &[Entry]) -> String {
    let base = format!("https://readwyn.com/{}/", site_folder());
    let mut s = format!(
        "//! The data of espeak-ng {VERSION} that a download of voices takes \
         (`docs/reading/listening.md`, \"Downloads\").\n\
         //! `cargo run -p espeak-build -- site` writes this file: do not edit it.\n\n\
         use crate::catalog::PackFile;\n\n\
         /// A file of the data: its name in the folder of a pack, and its address.\n\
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
         /// Every file of the data on readwyn.com.\n\
         pub(crate) const FILES: &[PackFile] = &[\n"
    );
    for e in entries {
        s.push_str(&format!(
            "    espeak_file!(\"{}\", {}, \"{}\"),\n",
            e.path, e.size, e.sha256
        ));
    }
    s.push_str("];\n\n/// The files of every download.\npub(crate) const SHARED: &[&str] = &[\n");
    for path in SHARED {
        s.push_str(&format!("    \"{path}\",\n"));
    }
    s.push_str(
        "];\n\n/// The files of each language, besides [`SHARED`].\n\
         pub(crate) const LANGUAGES: &[(&str, &[&str])] = &[\n",
    );
    for (tag, own) in LANGUAGES {
        let list: Vec<String> = own.iter().map(|f| format!("\"{f}\"")).collect();
        s.push_str(&format!("    (\"{tag}\", &[{}]),\n", list.join(", ")));
    }
    s.push_str("];\n");
    s
}

/// Where the source of the program is, for the copy in the app: GPL-3.0 asks for the
/// corresponding source with each copy of the program. The last line names the source with
/// this tool ([`SOURCE_TAG`]). The note of a folder of the data on readwyn.com stays as its
/// version published it: a published file never changes.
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
