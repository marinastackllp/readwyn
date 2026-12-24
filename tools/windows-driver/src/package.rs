use crate::incus::{Incus, Result};
use crate::xwin::{CACHE, STATIC_TARGET_DIR, TARGET, TARGET_DIR, vm_path};
use crate::{TREE, job, lease, linux, ps, scratch, send, testvm, win_vm};

const JOB: &str = "package";

const ORT_VERSION: &str = "1.31.0";
const ORT_SHA256: &str = "7e35fdb4f5adb62f01e60798e2e5ed05108f5fbbe1cca03fbcc37903cf7c5e3b";

pub const SDK_VERSION: &str = "10.0.26100.9457";
const SDK_SHA256: &str = "4c2e0d85f3490e7f7c065c35b4c47fe913b1bc9627e9711ae349b2cdc7edc791";
const SDK_BIN: &str = "bin/10.0.26100.0/x64";

fn ort_dir() -> String {
    format!("{}/.tools/windows/onnxruntime", linux::TREE)
}

pub fn sdk_dir() -> String {
    format!("{CACHE}/sdk-buildtools-{SDK_VERSION}")
}

pub fn nuget_fetch() -> String {
    format!(
        r#"fetch() {{
    local name=$1 version=$2 sum=$3 file="{CACHE}/$1.$2.nupkg"
    if [[ ! -f "$file" ]] || ! echo "$sum  $file" | sha256sum -c --quiet; then
        curl -fsSL -o "$file" "https://api.nuget.org/v3-flatcontainer/$name/$version/$name.$version.nupkg" || exit 1
        echo "$sum  $file" | sha256sum -c --quiet || exit 1
    fi
}}
mkdir -p {CACHE}"#
    )
}

pub fn fetch_script() -> String {
    format!(
        r#"set -euo pipefail
{fetch}
fetch microsoft.ml.onnxruntime {ORT_VERSION} {ORT_SHA256}
mkdir -p {ort}
unzip -o -q -j {CACHE}/microsoft.ml.onnxruntime.{ORT_VERSION}.nupkg runtimes/win-x64/native/onnxruntime.dll LICENSE ThirdPartyNotices.txt -d {ort}
fetch microsoft.windows.sdk.buildtools {SDK_VERSION} {SDK_SHA256}
if [[ ! -f {sdk}/makeappx.exe ]]; then
    rm -rf {sdk} {sdk}.unpack
    unzip -o -q {CACHE}/microsoft.windows.sdk.buildtools.{SDK_VERSION}.nupkg '{SDK_BIN}/*' -d {sdk}.unpack
    mv {sdk}.unpack/{SDK_BIN} {sdk}
    rm -rf {sdk}.unpack
fi"#,
        fetch = nuget_fetch(),
        ort = ort_dir(),
        sdk = sdk_dir(),
    )
}

fn programs() -> [String; 2] {
    ["readwyn.exe", "readwyn-cli.exe"].map(|name| format!("{TARGET_DIR}/{TARGET}/release/{name}"))
}

fn packager() -> String {
    format!("{STATIC_TARGET_DIR}/{TARGET}/release/ryn-make-windows-packages.exe")
}

fn espeak_files() -> Vec<String> {
    let out = format!("{}/.tools/espeak/out", linux::TREE);
    vec![
        format!("{out}/windows-x86_64/espeak-ng.exe"),
        format!("{out}/COPYING"),
        format!("{out}/SOURCE.txt"),
    ]
}

pub fn build_command(listening: bool) -> String {
    let mut steps = vec![format!(
        "export READWYN_BUILD=\"${{READWYN_BUILD:-$(date '+%Y.%m')}}\"\n{}",
        crate::xwin::cargo_command(
            "build",
            &["--release", "-p", "ryn-app", "-p", "ryn-cli-launcher"].map(String::from),
            false,
        )
    )];
    if listening {
        steps.push(format!(
            "cd {tree} && {env}\n{run}",
            tree = linux::TREE,
            env = crate::xwin::env_script(false),
            run = linux::bash_line(
                "cargo",
                &["run", "--release", "-p", "espeak-build", "--", "windows"].map(String::from)
            ),
        ));
    }
    steps.push(crate::xwin::cargo_command(
        "build",
        &["--release", "-p", "ryn-make-windows-packages"].map(String::from),
        true,
    ));
    steps.push(fetch_script());
    // Not `( step ) || exit`: bash ignores the `set -e` of a step on the left of `||`.
    steps
        .iter()
        .map(|step| format!("( {step}\n)\ncode=$?\n[[ $code == 0 ]] || exit $code"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn pack_script(args: &[String]) -> String {
    let target = vm_path(&format!("{TARGET_DIR}/{TARGET}"));
    format!(
        r#"Set-Location {tree}
$env:CARGO_TARGET_DIR = {target}
$env:READWYN_WINDOWS_SDK_BIN = {sdk}
{pack}
New-Item -ItemType Directory -Force -Path {out}\package | Out-Null
Remove-Item -Force -ErrorAction SilentlyContinue {out}\package\*
Copy-Item -Force {target_ps}\windows-package\*.msix, {target_ps}\windows-package\*.cer {out}\package\ -ErrorAction SilentlyContinue
Get-ChildItem {out}\package | ForEach-Object {{ Write-Output $_.FullName }}
exit 0"#,
        tree = ps::quote(TREE),
        target = ps::quote(&target),
        target_ps = target,
        sdk = ps::quote(&vm_path(&sdk_dir())),
        pack = ps::step(&vm_path(&packager()), args),
        out = lease::out_dir(),
    )
}

pub fn package(incus: &Incus, args: &[String]) -> Result<i32> {
    let listening = !args.iter().any(|a| a == "--without-listening");
    let container = crate::prepare_container(incus)?;
    let code = linux::run_job(incus, &container, &build_command(listening))?;
    if code != 0 {
        return Ok(code);
    }
    let listing = send::bash_output(
        incus,
        &container,
        &format!("find {} -type f | sort", sdk_dir()),
    )?;
    let mut extra: Vec<String> = listing
        .lines()
        .filter(|l| l.starts_with('/'))
        .map(str::to_owned)
        .collect();
    if extra.is_empty() {
        return Err(format!("no packaging tools in {}", sdk_dir()));
    }
    extra.extend(programs());
    extra.push(packager());
    if listening {
        extra.extend(espeak_files());
        for name in ["onnxruntime.dll", "LICENSE", "ThirdPartyNotices.txt"] {
            extra.push(format!("{}/{name}", ort_dir()));
        }
    }
    let vm = win_vm();
    crate::up(incus, &vm)?;
    let stop = format!("{}\nexit 0", job::stop_script(JOB));
    if incus.ps(&vm, &stop, &scratch()?)? != 0 {
        return Err("the stop of an earlier packaging failed".into());
    }
    crate::send_to_vm(incus, extra)?;
    job::run_resumable(incus, &vm, JOB, &pack_script(args))
}

pub fn package_test(incus: &Incus) -> Result<i32> {
    let vm = win_vm();
    crate::up(incus, &vm)?;
    let copy = format!(
        r#"$ErrorActionPreference = "Continue"
& robocopy {out}\package {dir} /MIR /R:2 /W:2 /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) {{ exit $LASTEXITCODE }}
exit 0"#,
        out = lease::out_dir(),
        dir = testvm::PACKAGE_DIR,
    );
    let code = incus.ps(&vm, &copy, &scratch()?)?;
    if code != 0 {
        return Ok(code);
    }
    incus.ps(&vm, &testvm::trust_script(), &scratch()?)
}

#[cfg(test)]
#[path = "package_tests.rs"]
mod tests;
