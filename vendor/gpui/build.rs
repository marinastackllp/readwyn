#![allow(clippy::disallowed_methods, reason = "build scripts are exempt")]
#![cfg_attr(any(not(target_os = "macos"), feature = "macos-blade"), allow(unused))]

//TODO: consider generating shader code for WGSL
//TODO: deprecate "runtime-shaders" and "macos-blade"

use std::env;

// Readwyn: the calls of fxc.exe, which the driver of the Windows VMs makes too
// (`READWYN.md`, "The shaders of Windows in a build on Linux").
#[allow(dead_code, reason = "the driver of the Windows VMs uses the rest")]
#[path = "build_fxc.rs"]
mod fxc;

fn main() {
    let target = env::var("CARGO_CFG_TARGET_OS");
    println!("cargo::rustc-check-cfg=cfg(gles)");

    #[cfg(any(
        not(any(target_os = "macos", target_os = "windows")),
        all(target_os = "macos", feature = "macos-blade")
    ))]
    check_wgsl_shaders();

    match target.as_deref() {
        Ok("macos") => {
            #[cfg(target_os = "macos")]
            macos::build();
        }
        Ok("windows") => {
            #[cfg(target_os = "windows")]
            windows::build();
            // Readwyn: the target decides, not the host: a build for Windows on Linux takes
            // the prebuilt shaders (`READWYN.md`, "The shaders of Windows in a build on Linux").
            windows_target::build();
        }
        _ => (),
    };
}

#[cfg(any(
    not(any(target_os = "macos", target_os = "windows")),
    all(target_os = "macos", feature = "macos-blade")
))]
fn check_wgsl_shaders() {
    use std::path::PathBuf;
    use std::process;
    use std::str::FromStr;

    let shader_source_path = "./src/platform/blade/shaders.wgsl";
    let shader_path = PathBuf::from_str(shader_source_path).unwrap();
    println!("cargo:rerun-if-changed={}", &shader_path.display());

    let shader_source = std::fs::read_to_string(&shader_path).unwrap();

    match naga::front::wgsl::parse_str(&shader_source) {
        Ok(_) => {
            // All clear
        }
        Err(e) => {
            println!("cargo::error=WGSL shader compilation failed:\n{}", e);
            process::exit(1);
        }
    }
}
#[cfg(target_os = "macos")]
mod macos {
    use std::{
        env,
        path::{Path, PathBuf},
    };

    use cbindgen::Config;

    pub(super) fn build() {
        generate_dispatch_bindings();
        #[cfg(not(feature = "macos-blade"))]
        {
            let header_path = generate_shader_bindings();

            #[cfg(feature = "runtime_shaders")]
            emit_stitched_shaders(&header_path);
            #[cfg(not(feature = "runtime_shaders"))]
            compile_metal_shaders(&header_path);
        }
    }

    fn generate_dispatch_bindings() {
        println!("cargo:rustc-link-lib=framework=System");

        let bindings = bindgen::Builder::default()
            .header("src/platform/mac/dispatch.h")
            .allowlist_var("_dispatch_main_q")
            .allowlist_var("_dispatch_source_type_data_add")
            .allowlist_var("DISPATCH_QUEUE_PRIORITY_HIGH")
            .allowlist_var("DISPATCH_TIME_NOW")
            .allowlist_function("dispatch_get_global_queue")
            .allowlist_function("dispatch_async_f")
            .allowlist_function("dispatch_after_f")
            .allowlist_function("dispatch_time")
            .allowlist_function("dispatch_source_merge_data")
            .allowlist_function("dispatch_source_create")
            .allowlist_function("dispatch_source_set_event_handler_f")
            .allowlist_function("dispatch_resume")
            .allowlist_function("dispatch_suspend")
            .allowlist_function("dispatch_source_cancel")
            .allowlist_function("dispatch_set_context")
            .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
            .layout_tests(false)
            .generate()
            .expect("unable to generate bindings");

        let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
        bindings
            .write_to_file(out_path.join("dispatch_sys.rs"))
            .expect("couldn't write dispatch bindings");
    }

    fn generate_shader_bindings() -> PathBuf {
        let output_path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("scene.h");
        let crate_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        let mut config = Config {
            include_guard: Some("SCENE_H".into()),
            language: cbindgen::Language::C,
            no_includes: true,
            ..Default::default()
        };
        config.export.include.extend([
            "Bounds".into(),
            "Corners".into(),
            "Edges".into(),
            "Size".into(),
            "Pixels".into(),
            "PointF".into(),
            "Hsla".into(),
            "ContentMask".into(),
            "Uniforms".into(),
            "AtlasTile".into(),
            "PathRasterizationInputIndex".into(),
            "PathVertex_ScaledPixels".into(),
            "PathRasterizationVertex".into(),
            "ShadowInputIndex".into(),
            "Shadow".into(),
            "QuadInputIndex".into(),
            "Underline".into(),
            "UnderlineInputIndex".into(),
            "Quad".into(),
            "BorderStyle".into(),
            "SpriteInputIndex".into(),
            "MonochromeSprite".into(),
            "PolychromeSprite".into(),
            "PathSprite".into(),
            "SurfaceInputIndex".into(),
            "SurfaceBounds".into(),
            "TransformationMatrix".into(),
        ]);
        config.no_includes = true;
        config.enumeration.prefix_with_name = true;

        let mut builder = cbindgen::Builder::new();

        let src_paths = [
            crate_dir.join("src/scene.rs"),
            crate_dir.join("src/geometry.rs"),
            crate_dir.join("src/color.rs"),
            crate_dir.join("src/window.rs"),
            crate_dir.join("src/platform.rs"),
            crate_dir.join("src/platform/mac/metal_renderer.rs"),
        ];
        for src_path in src_paths {
            println!("cargo:rerun-if-changed={}", src_path.display());
            builder = builder.with_src(src_path);
        }

        builder
            .with_config(config)
            .generate()
            .expect("Unable to generate bindings")
            .write_to_file(&output_path);

        output_path
    }

    /// To enable runtime compilation, we need to "stitch" the shaders file with the generated header
    /// so that it is self-contained.
    #[cfg(feature = "runtime_shaders")]
    fn emit_stitched_shaders(header_path: &Path) {
        use std::str::FromStr;
        fn stitch_header(header: &Path, shader_path: &Path) -> std::io::Result<PathBuf> {
            let header_contents = std::fs::read_to_string(header)?;
            let shader_contents = std::fs::read_to_string(shader_path)?;
            let stitched_contents = format!("{header_contents}\n{shader_contents}");
            let out_path =
                PathBuf::from(env::var("OUT_DIR").unwrap()).join("stitched_shaders.metal");
            std::fs::write(&out_path, stitched_contents)?;
            Ok(out_path)
        }
        let shader_source_path = "./src/platform/mac/shaders.metal";
        let shader_path = PathBuf::from_str(shader_source_path).unwrap();
        stitch_header(header_path, &shader_path).unwrap();
        println!("cargo:rerun-if-changed={}", &shader_source_path);
    }

    #[cfg(not(feature = "runtime_shaders"))]
    fn compile_metal_shaders(header_path: &Path) {
        use std::process::{self, Command};
        let shader_path = "./src/platform/mac/shaders.metal";
        let air_output_path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("shaders.air");
        let metallib_output_path =
            PathBuf::from(env::var("OUT_DIR").unwrap()).join("shaders.metallib");
        println!("cargo:rerun-if-changed={}", shader_path);

        let output = Command::new("xcrun")
            .args([
                "-sdk",
                "macosx",
                "metal",
                "-mmacosx-version-min=10.15.7",
                "-MO",
                "-c",
                shader_path,
                "-include",
                (header_path.to_str().unwrap()),
                "-o",
            ])
            .arg(&air_output_path)
            .output()
            .unwrap();

        if !output.status.success() {
            println!(
                "cargo::error=metal shader compilation failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
            process::exit(1);
        }

        let output = Command::new("xcrun")
            .args(["-sdk", "macosx", "metallib"])
            .arg(air_output_path)
            .arg("-o")
            .arg(metallib_output_path)
            .output()
            .unwrap();

        if !output.status.success() {
            println!(
                "cargo::error=metallib compilation failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
            process::exit(1);
        }
    }
}

/// Readwyn: the shaders of a release build for Windows on any host. fxc.exe runs only on
/// Windows, so `src/platform/windows/shaders_dxbc.rs` holds its output, with a hash of the
/// HLSL sources in its first line. If `GPUI_FXC_HEADERS` names a folder, the build takes the
/// headers that fxc.exe wrote there on another machine, and calls no fxc.exe. The output of
/// fxc.exe (on Windows, or from these headers) must be that file; else, on another host, the
/// file must be from the HLSL sources of this tree.
mod windows_target {
    #[cfg(not(debug_assertions))]
    use super::fxc;

    /// The folder of the headers that `fxc.exe /Fh` wrote on another machine
    /// (`GPUI_FXC_HEADERS`), if the variable is set.
    #[cfg_attr(debug_assertions, allow(dead_code))]
    pub(super) fn fxc_headers() -> Option<std::path::PathBuf> {
        println!("cargo:rerun-if-env-changed=GPUI_FXC_HEADERS");
        std::env::var_os("GPUI_FXC_HEADERS")
            .filter(|dir| !dir.is_empty())
            .map(Into::into)
    }

    #[cfg(not(debug_assertions))]
    pub(super) fn build() {
        use std::{fs, path::PathBuf, process};

        const PREBUILT: &str = "src/platform/windows/shaders_dxbc.rs";
        let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
        let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
        let out = out_dir.join("shaders_bytes.rs");
        // FNV-1a of 64 bits over the sources without carriage returns: a checkout with
        // CRLF line ends has the same hash.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for source in fxc::SOURCES {
            println!("cargo:rerun-if-changed={source}");
            let text = fs::read(dir.join(source)).unwrap();
            for byte in text.into_iter().filter(|byte| *byte != b'\r') {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        println!("cargo:rerun-if-changed={PREBUILT}");
        let header = format!("// FNV-1a 64 of the HLSL sources: {hash:016x}\n");
        let prebuilt = fs::read_to_string(dir.join(PREBUILT))
            .unwrap_or_default()
            .replace('\r', "");
        let headers = fxc_headers();
        if cfg!(target_os = "windows") || headers.is_some() {
            // The headers of fxc.exe: from `GPUI_FXC_HEADERS`, else from
            // `windows::compile_shaders` in `OUT_DIR`.
            let from_elsewhere = headers.is_some();
            bindings(&headers.unwrap_or(out_dir), &out, from_elsewhere);
            let compiled = header + &fs::read_to_string(&out).unwrap().replace('\r', "");
            fs::write(&out, &compiled).unwrap();
            if prebuilt != compiled {
                println!(
                    "cargo::error={}",
                    fxc::copy_error(PREBUILT, &out.display().to_string())
                );
                process::exit(1);
            }
        } else {
            if !prebuilt.starts_with(&header) {
                println!(
                    "cargo::error=vendor/gpui/{PREBUILT} is not from the HLSL sources of this tree: \
                     run `tools/readwyn-windows shaders`, which copies the output of fxc.exe to it"
                );
                process::exit(1);
            }
            fs::write(&out, prebuilt).unwrap();
        }
    }

    /// Writes `out` from the header of each entry point in `headers`. A header of another
    /// machine (`from_elsewhere`) builds again when it changes; the headers of `OUT_DIR` are
    /// new at each run.
    #[cfg(not(debug_assertions))]
    fn bindings(headers: &std::path::Path, out: &std::path::Path, from_elsewhere: bool) {
        if out.exists() {
            std::fs::remove_file(out).expect("Failed to remove existing Rust binding file");
        }
        for entry in fxc::entries() {
            let header = headers.join(&entry.header);
            if from_elsewhere {
                println!("cargo:rerun-if-changed={}", header.display());
            }
            if !header.is_file() {
                println!(
                    "cargo::error=no {}: fxc.exe writes it for the entry point {}",
                    header.display(),
                    entry.entry_point
                );
                std::process::exit(1);
            }
            generate_rust_binding(
                &entry.const_name,
                header.to_str().unwrap(),
                out.to_str().unwrap(),
            );
        }
    }

    #[cfg(not(debug_assertions))]
    fn generate_rust_binding(const_name: &str, head_file: &str, output_path: &str) {
        use std::{fs, io::Write};

        let header_content = fs::read_to_string(head_file).expect("Failed to read header file");
        let const_definition = {
            let global_var_start = header_content.find("const BYTE").unwrap();
            let global_var = &header_content[global_var_start..];
            let equal = global_var.find('=').unwrap();
            global_var[equal + 1..].trim()
        };
        let rust_binding = format!(
            "const {}: &[u8] = &{}\n",
            const_name,
            const_definition.replace('{', "[").replace('}', "]")
        );
        let mut options = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(output_path)
            .expect("Failed to open Rust binding file");
        options
            .write_all(rust_binding.as_bytes())
            .expect("Failed to write Rust binding file");
    }

    #[cfg(debug_assertions)]
    pub(super) fn build() {}
}

#[cfg(target_os = "windows")]
mod windows {
    use std::{
        path::{Path, PathBuf},
        process::{self, Command},
    };

    pub(super) fn build() {
        // Compile HLSL shaders
        #[cfg(not(debug_assertions))]
        compile_shaders();

        // Embed the Windows manifest and resource file
        #[cfg(feature = "windows-manifest")]
        embed_resource();
    }

    #[cfg(feature = "windows-manifest")]
    fn embed_resource() {
        let manifest = std::path::Path::new("resources/windows/gpui.manifest.xml");
        let rc_file = std::path::Path::new("resources/windows/gpui.rc");
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rerun-if-changed={}", rc_file.display());
        embed_resource::compile(rc_file, embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }

    /// You can set the `GPUI_FXC_PATH` environment variable to specify the path to the fxc.exe compiler.
    ///
    /// Readwyn: writes the header of each entry point of `fxc::entries` to `OUT_DIR`, and
    /// `windows_target::build` makes `shaders_bytes.rs` from them. With `GPUI_FXC_HEADERS`,
    /// the headers of another machine replace this step.
    fn compile_shaders() {
        if super::windows_target::fxc_headers().is_some() {
            return;
        }
        let crate_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
        let out_dir = std::env::var("OUT_DIR").unwrap();

        // Check if fxc.exe is available
        let fxc_path = find_fxc_compiler();

        for entry in super::fxc::entries() {
            let output_file = format!("{}/{}", out_dir, entry.header);
            let shader_path = crate_dir.join(entry.source);
            compile_shader_impl(
                &fxc_path,
                &entry.entry_point,
                &entry.args(&output_file, shader_path.to_str().unwrap()),
            );
        }
    }

    /// You can set the `GPUI_FXC_PATH` environment variable to specify the path to the fxc.exe compiler.
    fn find_fxc_compiler() -> String {
        // Check environment variable
        if let Ok(path) = std::env::var("GPUI_FXC_PATH")
            && Path::new(&path).exists()
        {
            return path;
        }

        // Try to find in PATH
        // NOTE: This has to be `where.exe` on Windows, not `where`, it must be ended with `.exe`
        if let Ok(output) = std::process::Command::new("where.exe")
            .arg("fxc.exe")
            .output()
            && output.status.success()
        {
            let path = String::from_utf8_lossy(&output.stdout);
            return path.trim().to_string();
        }

        // Check the default path
        if Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe")
            .exists()
        {
            return r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe"
                .to_string();
        }

        panic!("Failed to find fxc.exe");
    }

    fn compile_shader_impl(fxc_path: &str, entry_point: &str, args: &[String]) {
        let output = Command::new(fxc_path).args(args).output();

        match output {
            Ok(result) => {
                if result.status.success() {
                    return;
                }
                println!(
                    "cargo::error=Shader compilation failed for {}:\n{}",
                    entry_point,
                    String::from_utf8_lossy(&result.stderr)
                );
                process::exit(1);
            }
            Err(e) => {
                println!("cargo::error=Failed to run fxc for {}: {}", entry_point, e);
                process::exit(1);
            }
        }
    }
}
