# Windows: the app, its package, and the VMs

Read this file if you change the code or the package of Readwyn for Windows, or use a Windows VM.

The Windows app is the same GPUI app as on the other systems. Its own code stands under `cfg(windows)` in the shared crates. Start with these files:

- `crates/ryn-app/src/agent_windows.rs`: the background server, its icon in the notification area, and its toasts.
- `crates/ryn-ui/src/chrome.rs`: the caption buttons and the top bars of the windows.
- `crates/ryn-speech/src/windows.rs`: speech.
- `windows/app/`: the resources and the manifest of `readwyn.exe`.
- `tools/make-windows-packages`: the MSIX package. `src/manifest.rs` writes the manifest, and `src/stage.rs` lists the files.
- `tools/windows-driver`, started by `tools/readwyn-windows`: a work container builds each program with `cargo-xwin`, and a Windows VM runs it and packs the package.

The boards are `design/quire/Windows*.dc.html`.

The owner decides when a change is checked on Windows (`docs/information/process.md`, "Decisions of the owner"). Before you use a VM or a work container, read `docs/information/vm-rules.md`. For NVDA and Narrator, read `docs/information/screen-reader-checks.md`.

## Files and faults

- On Windows, `sync_all`, `sync_data`, and `set_len` work only on a handle with write access. No check on Linux or macOS finds an error here.
  - If code flushes a file by its path, open the file with `OpenOptions::new().write(true)`. After `File::open`, the flush fails with "Access is denied", and the user sees `fault-no-access`.
  - If code truncates a file, do not open the file with `append`.

## Limits of a change for Windows

- Work for Windows must leave the behaviour of the Mac app and the Linux app as it is. The one accepted exception is `sanitize_component` (`crates/ryn-device/src/files.rs`): it marks the reserved Windows names on every system.
- The workspace without `NOT_FOR_WINDOWS` (`tools/windows-driver/src/xwin.rs`) must build and pass clippy for Windows with no error and no warning. Clippy on Linux or macOS skips the code under `cfg(windows)`, and `tools/land` does not check it: only the daily detector `windows-clippy` of `tools/repair` finds such a fault. For a normal change, run `tools/readwyn-windows clippy` only if the owner asks (the owner, 2026-12-04).
- Book thumbnails in the file manager are out of scope on Windows and Linux. Only macOS has them, through the Quick Look extension (`ryn-quicklook`). Readwyn deliberately has no Explorer version of it.

## Contents of the package

- The Windows package contains no 3D library asset (a decision of the owner for all packages): the app downloads what a library needs. Do not add such a file to `entries` of `tools/make-windows-packages/src/stage.rs`. Its test compares the full list of files, but does not name this decision.
- Readwyn ships no arm64 package for Windows. The one x64 package also serves a Windows 11 computer with an arm64 processor: Prism, the x64 emulation of the system, runs it.
- Readwyn ships no headless server for Windows, because a NAS runs Linux. `ryn-headless` still compiles for Windows, but do not add it to a Windows package.
- The name, the description, and the startup task name in the MSIX manifest (`tools/make-windows-packages/src/manifest.rs`) are English on purpose. Windows translates a manifest text only through an `ms-resource:` name and a `resources.pri` file, which `makepri.exe` builds from one `.resw` file per language. The package has no `resources.pri`, and nobody has tested one.
- Microsoft treats `unvirtualizedResources` in that manifest as a restricted capability. The Microsoft Store reviews its use when Readwyn is submitted.

## The Windows VMs

- The image `windows-11` of the build server holds an evaluation copy of Windows 11 Enterprise, which expires 90 days after activation. If a Windows VM is broken or expired, replace it with `tools/readwyn-windows fresh`. Do not repair it by hand: put each lasting change of the setup into `tools/windows-driver/guest/prepare-test.ps1`.
- The build server can run out of memory, because other work shares it. It then restarts a Windows VM from outside, and the guest shows no cause. If a long run or an `incus file push` in the VM breaks off without a result, first compare the start time in `incus info` of the VM with the start of the run.
- Run the tests of `GPU_CRATES` (`tools/windows-driver/src/linux.rs`) in the Windows VM only if the change needs them: name one crate for each run (`tools/readwyn-windows test -p ryn-render3d`), once, when the change is complete. The driver accepts this command, but `tools/agent-guard` refuses it to an agent if it names `ryn-render3d`, `ryn-scene3d`, or `ryn-library3d`.
- The owner accepts three test failures on WARP, because the VM has no GPU: `frames_go_on_while_the_light_bakes` and `the_frames_of_a_window_that_draw_the_probes_feed_the_adaptive_quality` (`ryn-render3d`) do not finish in their 60 s limit, and `the_floor_is_darker_at_the_foot_of_each_thing` (`ryn-scene3d`) fails. Do not repair them for WARP. The other tests of the 3D crates pass there; a full run takes about 7 hours.
- `crates/ryn-ui-layout/tests/checks/library3d.rs` also uses the 3D renderer, but `GPU_CRATES` does not leave it out. It exhausts the memory of WARP if 4 of its tests run at once; the owner accepts this limit of a VM without a GPU. If its tests fail with "Not enough memory left" from `Device::create_texture`, this is that limit. Run them in the same final run as the tests of the 3D crates.
- To run an ignored sound test: build it with `tools/readwyn-windows test -p CRATE --test NAME --no-run`, send `debug/deps/NAME-HASH.exe` with `push-test`, run `vcredist`, then start the path that `push-test` prints with `run PATH --ignored`. The test needs the desktop session, so `exec` is not enough.
- A real Kobo gives Windows a disk with a partition table; only the test image `~/kobo/kobo.img` has none. For a Windows VM, use the volume `readwyn-kobo-mbr` of `tools/windows-driver/src/devices.rs`. Windows mounts nothing from the bare volume `readwyn-kobo`, which the Linux VMs use, so a missing Kobo there is no fault of the app.

## Install and start the package in a VM

- `tools/readwyn-windows package-test` does not install the app. Install `C:\work\package\Readwyn_<version>_x64-test.msix` with `Add-AppxPackage -Path` through `run powershell -Command`, in the desktop session. Through `exec` it fails with a `DeploymentError`: `exec` is `SYSTEM`, and a package installs for one user.
- The installed MSIX app does not start by the path of its program. Start the test package with `tools/readwyn-windows run powershell -Command "Start-Process 'shell:AppsFolder\Readwyn.Readwyn_5t6v0kzr92gze!Readwyn'"`. If you start it through `explorer.exe`, an Explorer window also opens over the app.
- While the background server of the old version runs, a newer MSIX package fails to install with a `DeploymentError`. Stop the `readwyn` processes first, or give `Add-AppxPackage` the option `-ForceApplicationShutdown`.
- To install an MSIX package of the same version again, run `Remove-AppxPackage` first. The data in `%LOCALAPPDATA%\Readwyn` stays after the removal.

## Checks in a VM

- To check that the Windows open dialog follows the app language, add the language pack to the VM with `Install-Language`, install the test package, select the language in Settings › Language, restart the app, and open the dialog. To simulate a system in another language, also run `Set-WinUserLanguageList` and `Set-WinUILanguageOverride`, then sign in again. If the pack is missing, `GetUserPreferredUILanguages` continues to return `en-US`.
- A pointer hover that a tool injects in a Windows VM never opens the Snap Layouts, not even over the Maximize button of Explorer. Their absence there is no fault of the app. Check the Snap Layouts over the Maximize button of Readwyn (`crates/ryn-ui/src/chrome.rs`) with a real pointer.
- If a Windows program ends with 0xC0000139 (entry point not found), Windows does not name the missing entry point. List the imports of the program with `llvm-objdump -p` in the work container. Then look up each import with `GetProcAddress` in the VM.

## The MTP gadget in a Windows VM

- A Windows VM needs the USB/IP client usbip-win2 to use the MTP gadget of the Linux desktop VM. No script installs it. Get `USBip-0.9.8.1-x64.exe` (release `v.0.9.8.1` of https://github.com/vadimgrn/usbip-win2), run it with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`, and restart the VM. Microsoft signed its drivers, so leave Secure Boot on and test signing off. Install it again after each `tools/readwyn-windows fresh`.
- To plug the exported gadget (`tools/mtp-gadget/vm up kindle DIR --export`) into a Windows VM, run there `"C:\Program Files\USBip\usbip.exe" attach -r ADDRESS -b usbip-vudc.0`. ADDRESS is the address of the Linux desktop VM, from `incus info`. `Get-PnpDevice` then shows `Kindle` with the class `WPD` and the status `OK`. To unplug it, run `usbip.exe detach --all`.
- usbip-win2 can attach the gadget again by itself when the Linux desktop VM exports it again. If `usbip.exe attach` then fails with "Device busy (already exported)", the device is probably already in the Windows VM: look with `Get-PnpDevice` before you repair anything.

## Tests that already fail on Windows

- Six tests failed in the last Windows run, so do not blame a new change for them. They stay open faults until a Windows run passes them. The causes differ:
  - `a_failed_write_at_the_close_is_saved_by_the_next_close` and `a_failed_write_at_the_close_keeps_the_time_for_the_next_write_of_the_book` cannot make their write fail.
  - `a_choice_that_is_not_saved_fails_the_download` and `remove_with_settings_that_do_not_read_keeps_the_font` (`script_fonts_tests.rs`) get `fault-no-access` where they expect `fault-disk-error`.
  - `a_folder_that_goes_away_in_the_middle_gives_the_message_of_the_fault` (the download test) reports a lost connection where it expects `fault-folder-gone`.
  - `an_import_whose_calibre_folder_goes_away_stops_with_its_message` fails too.
