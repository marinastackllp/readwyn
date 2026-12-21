//! `shaders`: the output of `fxc.exe` for `vendor/gpui/src/platform/windows/shaders_dxbc.rs`
//! (docs/platforms/vm-windows.md, "The shaders of GPUI"; vendor/gpui/READWYN.md, "The shaders of
//! Windows in a build on Linux").
//!
//! `fxc.exe` runs only on Windows, and the Windows VMs have no Windows SDK. The container
//! downloads `fxc.exe` and the compiler that it loads, `d3dcompiler_47.dll`, from the NuGet
//! package `Microsoft.Windows.SDK.CPP`, pinned by SHA-256. The VM checks that Microsoft
//! signed the two files, and runs `fxc.exe` on the HLSL files of the tree with the arguments
//! of the build script of GPUI: the driver includes `vendor/gpui/build_fxc.rs`, as the build
//! script does. The headers go to the container, and the release build of GPUI there takes
//! them (`GPUI_FXC_HEADERS`): it makes `shaders_bytes.rs` from them as a build on Windows
//! does, and fails if the result is not `shaders_dxbc.rs`, with the path of the result. The
//! driver copies that file to the checkout.

use crate::fxc;
use crate::incus::{Incus, Result};
use crate::xwin::{CACHE, vm_path};
use crate::{TREE, lease, linux, package, ps, repo, scratch, testvm, win_vm};

/// The NuGet package with `fxc.exe` (in lower case, as nuget.org names its files), of the
/// version of the SDK of [`package::SDK_VERSION`], and the SHA-256 of the package. The
/// packaging tools of `package` (`Microsoft.Windows.SDK.BuildTools`) have no `fxc.exe`.
const CPP_PACKAGE: &str = "microsoft.windows.sdk.cpp";
const CPP_SHA256: &str = "1c8b332abba402808880ddba4d70e663f834ded44cf4771a2c191e9485e7cdcd";

/// The folder of the x64 tools in the package.
const CPP_BIN: &str = "c/bin/10.0.26100.0/x64";

/// The files that the VM gets: `fxc.exe` loads the compiler from its own folder first.
pub const FILES: [&str; 2] = ["fxc.exe", "d3dcompiler_47.dll"];

/// The prebuilt output of `fxc.exe` in the tree.
pub const PREBUILT: &str = "vendor/gpui/src/platform/windows/shaders_dxbc.rs";

/// The folder of [`FILES`] in the container.
pub fn fxc_dir() -> String {
    format!("{CACHE}/fxc-{}", package::SDK_VERSION)
}

/// The bash script that downloads the package once into [`CACHE`], checks its sum, and
/// unpacks [`FILES`] into [`fxc_dir`].
pub fn fetch_script() -> String {
    let members: Vec<String> = FILES.iter().map(|f| format!("'{CPP_BIN}/{f}'")).collect();
    let present: Vec<String> = FILES
        .iter()
        .map(|f| format!("-f {dir}/{f}", dir = fxc_dir()))
        .collect();
    format!(
        r#"set -euo pipefail
{fetch}
fetch {CPP_PACKAGE} {version} {CPP_SHA256}
if [[ ! ( {present} ) ]]; then
    rm -rf {dir} {dir}.unpack
    unzip -o -q -j {CACHE}/{CPP_PACKAGE}.{version}.nupkg {members} -d {dir}.unpack
    mv {dir}.unpack {dir}
fi"#,
        fetch = package::nuget_fetch(),
        version = package::SDK_VERSION,
        present = present.join(" && "),
        members = members.join(" "),
        dir = fxc_dir(),
    )
}

/// The path in the VM of an HLSL file of GPUI (`source` relative to the crate).
pub fn source_in_vm(source: &str) -> String {
    format!(r"{TREE}\vendor\gpui\{}", source.replace('/', "\\"))
}

/// The script of the VM that checks that Microsoft signed [`FILES`], writes the header of
/// each entry point of [`fxc::entries`] to the folder `out`, and packs the headers as the
/// tar file `tar`.
pub fn fxc_script(out: &str, tar: &str) -> String {
    let dir = fxc_dir();
    let mut lines: Vec<String> = FILES
        .iter()
        .map(|f| testvm::microsoft_signed(&vm_path(&format!("{dir}/{f}"))))
        .collect();
    lines.push(format!(
        "Remove-Item -Recurse -Force -ErrorAction SilentlyContinue {out}, {tar}\nNew-Item -ItemType Directory -Force -Path {out} | Out-Null",
        out = ps::quote(out),
        tar = ps::quote(tar),
    ));
    let fxc = vm_path(&format!("{dir}/fxc.exe"));
    let mut headers = Vec::new();
    for entry in fxc::entries() {
        let header = format!(r"{out}\{}", entry.header);
        lines.push(ps::step(
            &fxc,
            &entry.args(&header, &source_in_vm(entry.source)),
        ));
        headers.push(entry.header);
    }
    let mut tar_args = vec![
        "-cf".to_owned(),
        tar.to_owned(),
        "-C".to_owned(),
        out.to_owned(),
    ];
    tar_args.extend(headers);
    lines.push(ps::step("tar.exe", &tar_args));
    lines.push("exit 0".to_owned());
    lines.join("\n")
}

/// The bash script of the container that unpacks the headers of `tar` into `dir`.
pub fn unpack_script(tar: &str, dir: &str) -> String {
    format!("set -euo pipefail\nrm -rf {dir}\nmkdir -p {dir}\ntar -xf {tar} -C {dir}\nrm -f {tar}")
}

/// The bash command of the job that builds GPUI for Windows in release with the headers of
/// `headers` (`GPUI_FXC_HEADERS`).
pub fn build_command(headers: &str) -> String {
    format!(
        "export GPUI_FXC_HEADERS={headers}\n{}",
        crate::xwin::cargo_command(
            "build",
            &["--release", "-p", "gpui"].map(String::from),
            false
        )
    )
}

/// `shaders`: makes the output of `fxc.exe` in the VM, and copies it to [`PREBUILT`] of the
/// checkout if the tree has another one.
pub fn shaders(incus: &Incus) -> Result<i32> {
    let container = crate::prepare_container(incus)?;
    if linux::run_job(incus, &container, &fetch_script())? != 0 {
        return Err("the download of fxc.exe failed".into());
    }
    let files: Vec<String> = FILES.iter().map(|f| format!("{}/{f}", fxc_dir())).collect();
    crate::send_to_vm(incus, files)?;
    let vm = win_vm();
    let out = format!(r"{}\fxc", lease::out_dir());
    let tar_vm = format!("{out}.tar");
    let code = incus.ps(&vm, &fxc_script(&out, &tar_vm), &scratch()?)?;
    if code != 0 {
        return Err(format!("fxc.exe in {vm} ended with {code}"));
    }
    let local_dir = scratch()?.join(&vm);
    std::fs::create_dir_all(&local_dir).map_err(|e| format!("{}: {e}", local_dir.display()))?;
    let local_tar = local_dir.join("fxc-headers.tar");
    if !incus.pull(&vm, &tar_vm, &local_tar)? {
        return Err(format!(
            "the headers of fxc.exe did not come back from {vm}"
        ));
    }
    let headers = format!("/work/jobs/fxc-{}", std::process::id());
    let tar_container = format!("{headers}.tar");
    incus.push(&local_tar, &container, &tar_container)?;
    if linux::bash(incus, &container, &unpack_script(&tar_container, &headers))? != 0 {
        return Err(format!("the headers did not unpack in {container}"));
    }
    let built = linux::run_job_output(incus, &container, &build_command(&headers));
    let _ = linux::bash(incus, &container, &format!("rm -rf {headers}"));
    let (code, output) = built?;
    if code == 0 {
        println!("{PREBUILT} is the output of fxc.exe already");
        return Ok(0);
    }
    let Some(file) = fxc::named_copy(&output) else {
        return Err(format!(
            "the release build of gpui ended with {code}, and its error names no file to copy"
        ));
    };
    let local = scratch()?.join(&container).join("shaders_dxbc.rs");
    if let Some(parent) = local.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    if !incus.pull(&container, file, &local)? {
        return Err(format!("no {file} in {container}"));
    }
    let target = repo().join(PREBUILT);
    std::fs::copy(&local, &target).map_err(|e| format!("{}: {e}", target.display()))?;
    println!("{PREBUILT}: copied from {file} of {container}");
    Ok(0)
}

#[cfg(test)]
#[path = "shaders_tests.rs"]
mod tests;
