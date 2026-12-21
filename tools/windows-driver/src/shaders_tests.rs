use super::*;

const OUT: &str = r"C:\work\out\h\fxc";
const TAR: &str = r"C:\work\out\h\fxc.tar";

/// The arguments of `compile_shader_impl` of GPUI 0.2.2: the shader model, the entry
/// point, the header, the name of the constant, the optimization, and the HLSL file last.
#[test]
fn fxc_gets_the_arguments_of_the_build_script_for_each_entry_point() {
    let entries = fxc::entries();
    assert_eq!(entries.len(), 16);
    assert_eq!(
        entries[0].args("h", "s"),
        [
            "/T",
            "vs_4_1",
            "/E",
            "quad_vertex",
            "/Fh",
            "h",
            "/Vn",
            "QUAD_VERTEX_BYTES",
            "/O3",
            "s"
        ]
    );
    assert_eq!(
        entries[1].args("h", "s"),
        [
            "/T",
            "ps_4_1",
            "/E",
            "quad_fragment",
            "/Fh",
            "h",
            "/Vn",
            "QUAD_FRAGMENT_BYTES",
            "/O3",
            "s"
        ]
    );
    for entry in &entries {
        let fragment = entry.entry_point.ends_with("_fragment");
        assert_eq!(entry.target, if fragment { "ps_4_1" } else { "vs_4_1" });
        // The emoji rasterization has its own HLSL file.
        let source = if entry.entry_point.starts_with("emoji_rasterization") {
            "src/platform/windows/color_text_raster.hlsl"
        } else {
            "src/platform/windows/shaders.hlsl"
        };
        assert_eq!(entry.source, source, "{}", entry.entry_point);
        assert!(fxc::SOURCES.contains(&entry.source));
    }
}

#[test]
fn the_headers_are_those_of_each_module_in_the_order_of_shaders_dxbc() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let headers: Vec<String> = fxc::entries().into_iter().map(|e| e.header).collect();
    let mut expected = Vec::new();
    for module in [
        "quad",
        "shadow",
        "path_rasterization",
        "path_sprite",
        "underline",
        "monochrome_sprite",
        "polychrome_sprite",
        "emoji_rasterization",
    ] {
        expected.push(format!("{module}_vs.h"));
        expected.push(format!("{module}_ps.h"));
    }
    assert_eq!(headers, expected);
    // The constants of the committed output of fxc.exe, in their order.
    let path = root.join(PREBUILT);
    let text = std::fs::read_to_string(&path).unwrap();
    let names: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("const "))
        .filter_map(|rest| rest.split(':').next())
        .collect();
    let consts: Vec<String> = fxc::entries().into_iter().map(|e| e.const_name).collect();
    assert_eq!(names, consts);
}

#[test]
fn fxc_comes_from_a_pinned_package_of_the_sdk() {
    let script = fetch_script();
    assert_eq!(CPP_SHA256.len(), 64);
    assert!(CPP_SHA256.bytes().all(|b| b.is_ascii_hexdigit()));
    assert!(
        script.contains(&format!(
            "fetch microsoft.windows.sdk.cpp {} {CPP_SHA256}",
            package::SDK_VERSION
        )),
        "{script}"
    );
    assert!(script.contains("sha256sum -c"), "{script}");
    assert!(script.contains("api.nuget.org"), "{script}");
    assert!(
        script.contains(
            "'c/bin/10.0.26100.0/x64/fxc.exe' 'c/bin/10.0.26100.0/x64/d3dcompiler_47.dll'"
        ),
        "{script}"
    );
    assert!(
        script.contains(&format!("-d {}.unpack", fxc_dir())),
        "{script}"
    );
    assert_eq!(
        vm_path(&format!("{}/fxc.exe", fxc_dir())),
        r"C:\var\cache\readwyn-windows\fxc-10.0.26100.9457\fxc.exe"
    );
}

#[test]
fn the_vm_checks_the_signatures_of_microsoft_before_fxc_runs() {
    let script = fxc_script(OUT, TAR);
    let first_call = script.find("fxc.exe' '/T'").unwrap();
    for file in FILES {
        let check = script
            .find(&format!(
                r"Get-AuthenticodeSignature -FilePath 'C:\var\cache\readwyn-windows\fxc-10.0.26100.9457\{file}'"
            ))
            .unwrap_or(usize::MAX);
        assert!(check < first_call, "{file}: {script}");
    }
    assert!(script.contains("O=Microsoft Corporation"), "{script}");
}

#[test]
fn the_vm_runs_fxc_once_for_each_entry_point_on_the_hlsl_files_of_the_tree() {
    let script = fxc_script(OUT, TAR);
    assert!(
        script.contains(
            r"& 'C:\var\cache\readwyn-windows\fxc-10.0.26100.9457\fxc.exe' '/T' 'vs_4_1' '/E' 'quad_vertex' '/Fh' 'C:\work\out\h\fxc\quad_vs.h' '/Vn' 'QUAD_VERTEX_BYTES' '/O3' 'C:\work\readwyn\vendor\gpui\src\platform\windows\shaders.hlsl'"
        ),
        "{script}"
    );
    assert!(
        script.contains(
            r"'/E' 'emoji_rasterization_fragment' '/Fh' 'C:\work\out\h\fxc\emoji_rasterization_ps.h' '/Vn' 'EMOJI_RASTERIZATION_FRAGMENT_BYTES' '/O3' 'C:\work\readwyn\vendor\gpui\src\platform\windows\color_text_raster.hlsl'"
        ),
        "{script}"
    );
    assert_eq!(script.matches("fxc.exe' '/T'").count(), 16, "{script}");
    // A call that fails ends the script with its status.
    assert_eq!(
        script.matches("if ($LASTEXITCODE -ne 0)").count(),
        17,
        "{script}"
    );
    // The tar file holds each header, and nothing else.
    let tar = script.find("& 'tar.exe' '-cf'").unwrap();
    let line = script[tar..].lines().next().unwrap();
    assert!(
        line.starts_with(r"& 'tar.exe' '-cf' 'C:\work\out\h\fxc.tar' '-C' 'C:\work\out\h\fxc'"),
        "{line}"
    );
    for entry in fxc::entries() {
        assert!(line.contains(&format!("'{}'", entry.header)), "{line}");
    }
    assert!(script.ends_with("exit 0"), "{script}");
}

#[test]
fn the_release_build_of_gpui_takes_the_headers_of_the_vm() {
    let command = build_command("/work/jobs/fxc-7");
    assert!(
        command.starts_with("export GPUI_FXC_HEADERS=/work/jobs/fxc-7\n"),
        "{command}"
    );
    assert!(
        command
            .contains("cargo 'build' '--target' 'x86_64-pc-windows-msvc' '--release' '-p' 'gpui'"),
        "{command}"
    );
    let unpack = unpack_script("/work/jobs/fxc-7.tar", "/work/jobs/fxc-7");
    assert!(
        unpack.contains("tar -xf /work/jobs/fxc-7.tar -C /work/jobs/fxc-7"),
        "{unpack}"
    );
}

#[test]
fn the_error_of_the_build_names_the_file_to_copy() {
    let out =
        "/var/target-windows/x86_64-pc-windows-msvc/release/build/gpui-0a1b/out/shaders_bytes.rs";
    let error = fxc::copy_error("src/platform/windows/shaders_dxbc.rs", out);
    assert!(error.starts_with(&format!("{PREBUILT} is not")), "{error}");
    assert_eq!(fxc::named_copy(&error), Some(out));
    // Cargo prints the error of a build script after other lines.
    let output = format!(
        "   Compiling gpui v0.2.2 (/work/readwyn/vendor/gpui)\nerror: {error}\nerror: failed to run custom build command for `gpui v0.2.2`\n"
    );
    assert_eq!(fxc::named_copy(&output), Some(out));
    assert_eq!(fxc::named_copy("error: could not compile `gpui`\n"), None);
}
