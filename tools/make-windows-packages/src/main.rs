//! Makes the MSIX package of Readwyn for Windows (docs/platforms/windows.md, "The package"). It runs
//! in the Windows VM, from the root of the tree, after the build container built the release
//! program (`tools/readwyn-windows package`, docs/platforms/vm-windows.md):
//!
//! `ryn-make-windows-packages [--test] [--without-listening] [--name NAME] [--publisher CN] [--revision N]`
//!
//! - It stages the files of [`stage::entries`] in `target\windows-package\stage\`, writes
//!   `AppxManifest.xml`, and packs `target\windows-package\Readwyn_<version>_x64.msix`
//!   with `makeappx.exe`. The package of the Store is unsigned: the Store signs it.
//! - `--test` also makes `Readwyn_<version>_x64-test.msix` for the checks: the publisher
//!   of the test certificate, signed with `signtool.exe`. The tool makes the certificate
//!   `CN=Readwyn Test` in the store of the user once, and exports its public part to
//!   `target\windows-package\readwyn-test.cer` for `package-test`. The private key stays
//!   in the store of the VM, and a VM after `fresh` makes a new one.
//! - `--without-listening` leaves out ONNX Runtime and espeak-ng when they are not built
//!   (`docs/platforms/windows.md`, "The package"). The Store package never uses it.
//! - `--name` and `--publisher` give the identity that Partner Center reserved for the app.
//! - `--revision N` gives the fourth part of the version (default 0): a second build of one
//!   release, for a check that a newer package installs over the old one.
//!
//! The SDK tools are in `READWYN_WINDOWS_SDK_BIN`: the driver sets it to the tools of the
//! NuGet package `Microsoft.Windows.SDK.BuildTools` (`tools/windows-driver/src/package.rs`).

mod manifest;
mod stage;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use manifest::Package;
use stage::Part;

/// The subject of the test certificate, and the publisher of the test copy.
const TEST_PUBLISHER: &str = "CN=Readwyn Test";

struct Options {
    test: bool,
    without_listening: bool,
    name: String,
    publisher: String,
    revision: u16,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("make-windows-packages: {e}");
            ExitCode::FAILURE
        }
    }
}

fn options() -> Result<Options, String> {
    let mut out = Options {
        test: false,
        without_listening: false,
        name: "Readwyn.Readwyn".to_owned(),
        publisher: TEST_PUBLISHER.to_owned(),
        revision: 0,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--test" => out.test = true,
            "--without-listening" => out.without_listening = true,
            "--name" => out.name = args.next().ok_or("--name needs a value")?,
            "--publisher" => out.publisher = args.next().ok_or("--publisher needs a value")?,
            "--revision" => {
                out.revision = args
                    .next()
                    .and_then(|n| n.parse().ok())
                    .ok_or("--revision needs a number from 0 to 65535")?
            }
            _ => {
                return Err(
                    "usage: ryn-make-windows-packages [--test] [--without-listening] \
                     [--name NAME] [--publisher CN] [--revision N]"
                        .to_owned(),
                );
            }
        }
    }
    Ok(out)
}

fn run() -> Result<(), String> {
    let options = options()?;
    let repo = std::env::current_dir().map_err(|e| e.to_string())?;
    let version = manifest::package_version_with(env!("CARGO_PKG_VERSION"), options.revision)
        .ok_or("the version of the workspace has no package form")?;
    // The target folder of cargo: `CARGO_TARGET_DIR` (a package build beside a test run in
    // the Windows VM: the Windows target folder of the build), else `target`.
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| repo.join("target"));
    let out = target.join("windows-package");
    let stage_dir = out.join("stage");
    if stage_dir.exists() {
        fs::remove_dir_all(&stage_dir).map_err(|e| format!("{}: {e}", stage_dir.display()))?;
    }
    let tiles = names(&repo.join("design/brand/windows"))?;
    let release = target.join("release");
    for entry in stage::entries(&repo, &release, &tiles) {
        if entry.part == Part::Listening && options.without_listening {
            continue;
        }
        if !entry.from.is_file() {
            return Err(format!("no {}: {}", entry.from.display(), hint(&entry)));
        }
        if entry.to == "readwyn.exe" {
            let image = fs::read(&entry.from).map_err(|e| e.to_string())?;
            if !stage::is_desktop_program(&image) {
                return Err(format!(
                    "{} is a console program (subsystem {:?}): build it with --release",
                    entry.from.display(),
                    stage::pe_subsystem(&image)
                ));
            }
        }
        if entry.to == stage::CLI {
            let image = fs::read(&entry.from).map_err(|e| e.to_string())?;
            if !stage::is_console_program(&image) {
                return Err(format!(
                    "{} is no console program (subsystem {:?})",
                    entry.from.display(),
                    stage::pe_subsystem(&image)
                ));
            }
        }
        let to = stage_dir.join(entry.to.replace('\\', "/"));
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::copy(&entry.from, &to).map_err(|e| format!("{}: {e}", entry.from.display()))?;
    }
    let description = ryn_text::text!("about-tagline");
    // The languages of the app: the folders of `locales/` that the build embedded.
    let languages =
        ryn_language_declarations::Catalog::new(&ryn_language_declarations::embedded())?
            .languages()
            .into_iter()
            .map(str::to_owned)
            .collect();
    let mut package = Package {
        name: options.name.clone(),
        publisher: options.publisher.clone(),
        version: version.clone(),
        port: ryn_api::server::DEFAULT_PORT,
        description: description.to_owned(),
        languages,
    };
    let store = out.join(stage::package_name(&version, false));
    pack(&stage_dir, &package, &store)?;
    println!("{}", store.display());
    if options.test {
        package.publisher = TEST_PUBLISHER.to_owned();
        let test = out.join(stage::package_name(&version, true));
        pack(&stage_dir, &package, &test)?;
        let thumbprint = test_certificate(&out.join("readwyn-test.cer"))?;
        sdk(
            "signtool.exe",
            &[
                "sign".as_ref(),
                "/fd".as_ref(),
                "SHA256".as_ref(),
                "/s".as_ref(),
                "My".as_ref(),
                "/sha1".as_ref(),
                thumbprint.as_ref(),
                test.as_os_str(),
            ],
        )?;
        println!("{}", test.display());
    }
    Ok(())
}

/// What makes a missing file.
fn hint(entry: &stage::Entry) -> &'static str {
    if entry.to == "readwyn.exe" {
        "run cargo build --release -p ryn-app"
    } else if entry.to == stage::CLI {
        "run cargo build --release -p ryn-cli-launcher"
    } else if entry.to.contains("espeak-ng") {
        "run cargo run --release -p espeak-build -- windows"
    } else if entry.to.contains("onnxruntime") {
        "run tools/readwyn-windows package, which downloads it"
    } else {
        "the file is part of the checkout"
    }
}

fn names(dir: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        if let Some(name) = entry.file_name().to_str() {
            out.push(name.to_owned());
        }
    }
    Ok(out)
}

/// Writes the manifest of `package` into `stage` and packs it into `to`.
fn pack(stage: &Path, package: &Package, to: &Path) -> Result<(), String> {
    fs::write(
        stage.join("AppxManifest.xml"),
        manifest::appx_manifest(package),
    )
    .map_err(|e| e.to_string())?;
    sdk(
        "makeappx.exe",
        &[
            "pack".as_ref(),
            "/o".as_ref(),
            "/d".as_ref(),
            stage.as_os_str(),
            "/p".as_ref(),
            to.as_os_str(),
        ],
    )
}

fn sdk(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let bin = std::env::var_os("READWYN_WINDOWS_SDK_BIN")
        .map(PathBuf::from)
        .ok_or("READWYN_WINDOWS_SDK_BIN is not set: run tools/readwyn-windows package")?;
    let status = Command::new(bin.join(program))
        .args(args)
        .status()
        .map_err(|e| format!("{program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} failed: {status}"))
    }
}

/// The thumbprint of the test certificate in the store `My` of the user. It makes the
/// certificate if the store has none, and writes its public part to `cer`.
fn test_certificate(cer: &Path) -> Result<String, String> {
    let script = format!(
        r#"$ErrorActionPreference = "Stop"
$cert = Get-ChildItem Cert:\CurrentUser\My | Where-Object {{ $_.Subject -eq "{TEST_PUBLISHER}" }} | Select-Object -First 1
if (-not $cert) {{
  $cert = New-SelfSignedCertificate -Type Custom -Subject "{TEST_PUBLISHER}" -KeyUsage DigitalSignature -FriendlyName "Readwyn test" -CertStoreLocation Cert:\CurrentUser\My -TextExtension @("2.5.29.37={{text}}1.3.6.1.5.5.7.3.3", "2.5.29.19={{text}}")
}}
Export-Certificate -Cert $cert -FilePath '{cer}' | Out-Null
Write-Output $cert.Thumbprint
"#,
        cer = cer.display().to_string().replace('\'', "''"),
    );
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .map_err(|e| format!("powershell: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "the test certificate: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let thumbprint = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if thumbprint.len() == 40 && thumbprint.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(thumbprint)
    } else {
        Err(format!(
            "the test certificate gave no thumbprint: {thumbprint}"
        ))
    }
}
