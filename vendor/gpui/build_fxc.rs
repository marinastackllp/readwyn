//! Readwyn: the calls of `fxc.exe` for the HLSL shaders of Windows. `build.rs` and the
//! driver of the Windows VMs (`tools/windows-driver`, the command `shaders`) both include
//! this file, so the two make the same calls (`READWYN.md`, "The shaders of Windows in a
//! build on Linux"). It uses only `std`.

/// The HLSL files, relative to the crate, in the order of the hash of `shaders_dxbc.rs`.
/// `fxc.exe` compiles the first two, and both include the third.
pub const SOURCES: [&str; 3] = [
    "src/platform/windows/shaders.hlsl",
    "src/platform/windows/color_text_raster.hlsl",
    "src/platform/windows/alpha_correction.hlsl",
];

/// Each module and its HLSL file, in the order of the constants of `shaders_bytes.rs`.
const MODULES: [(&str, &str); 8] = [
    ("quad", SOURCES[0]),
    ("shadow", SOURCES[0]),
    ("path_rasterization", SOURCES[0]),
    ("path_sprite", SOURCES[0]),
    ("underline", SOURCES[0]),
    ("monochrome_sprite", SOURCES[0]),
    ("polychrome_sprite", SOURCES[0]),
    ("emoji_rasterization", SOURCES[1]),
];

/// One entry point of a module: one call of `fxc.exe`.
pub struct Entry {
    /// The HLSL file, relative to the crate.
    pub source: &'static str,
    /// The entry point: `<module>_vertex` or `<module>_fragment`.
    pub entry_point: String,
    /// The shader model: `vs_4_1` or `ps_4_1`.
    pub target: &'static str,
    /// The name of the constant in the header and in `shaders_bytes.rs`.
    pub const_name: String,
    /// The name of the header that `fxc.exe /Fh` writes: `<module>_vs.h` or `<module>_ps.h`.
    pub header: String,
}

/// The entry points of every module, the vertex shader before the fragment shader.
pub fn entries() -> Vec<Entry> {
    let mut out = Vec::new();
    for (module, source) in MODULES {
        for (stage, short, target) in [("vertex", "vs", "vs_4_1"), ("fragment", "ps", "ps_4_1")] {
            out.push(Entry {
                source,
                entry_point: format!("{module}_{stage}"),
                target,
                const_name: format!("{}_{}_BYTES", module.to_uppercase(), stage.to_uppercase()),
                header: format!("{module}_{short}.h"),
            });
        }
    }
    out
}

impl Entry {
    /// The arguments of `fxc.exe` that compile this entry point of the HLSL file `source`
    /// into the header `header`.
    pub fn args(&self, header: &str, source: &str) -> Vec<String> {
        [
            "/T",
            self.target,
            "/E",
            self.entry_point.as_str(),
            "/Fh",
            header,
            "/Vn",
            self.const_name.as_str(),
            "/O3",
            source,
        ]
        .into_iter()
        .map(String::from)
        .collect()
    }
}

/// The words between the prebuilt file and the file to copy in [`copy_error`].
const COPY: &str = " is not the output of fxc.exe: copy ";
/// The words after the file to copy in [`copy_error`].
const TO_IT: &str = " to it";

/// The error of a build whose shaders are not the prebuilt file `prebuilt` (relative to the
/// crate): it names `out`, the file to copy to it.
pub fn copy_error(prebuilt: &str, out: &str) -> String {
    format!("vendor/gpui/{prebuilt}{COPY}{out}{TO_IT}")
}

/// The file to copy that the first [`copy_error`] in `output` names.
pub fn named_copy(output: &str) -> Option<&str> {
    let start = output.find(COPY)? + COPY.len();
    let line = output[start..].lines().next()?;
    let end = line.rfind(TO_IT)?;
    Some(line[..end].trim()).filter(|file| !file.is_empty())
}
