# Windows

Readwyn runs on Windows 11 on x64. The Microsoft Store distributes it as an MSIX package. This document gives the rules of the Windows port: the platform services, the window chrome, the package, and the checks in the Windows VMs. `docs/platforms/vm-windows.md` gives the VMs and the driver `tools/readwyn-windows`. `docs/features.md` tells what the user sees.

## Rules

- The macOS app and the Linux app do not change for Windows. The one exception is the reserved names of `sanitize_component` ("Files on a device"), which apply on every system.
- A platform service has one public API in a business-logic crate, with an implementation for each system. The UI crate does not call an implementation directly.
- The Windows work uses only the build server: a Linux work container builds every program for Windows, and a Windows VM runs them (`docs/platforms/vm-windows.md`). No step builds, tests, or runs Readwyn for Windows on macOS. The checkout holds the source tree, runs the `incus` client, and runs the driver `tools/readwyn-windows`, which only sends commands to the container and the VM.
- The package is for x64 only. Windows 11 on arm64 runs it through its emulation (Prism).
- The lowest version is Windows 11 22H2 (build 22621, `MinVersion` of the manifest). Windows 10 ended its support on 2025-10-14.
- No headless server on Windows: `ryn-headless` compiles for Windows, and no package holds it. A NAS runs Linux.
- No thumbnails in Explorer: the Quick Look extension of macOS has no counterpart on Linux or Windows.
- A Windows-only crate goes under `[target.'cfg(windows)'.dependencies]`. Readwyn uses the `windows` crate 0.61, the version of GPUI (`[workspace.dependencies]`).

## The platform services

| Service | Windows |
|---|---|
| App folders (`ryn_core::config::Paths`) | `%LOCALAPPDATA%\Readwyn` and `%LOCALAPPDATA%\Readwyn\Cache` (the Known Folder `FOLDERID_LocalAppData`). A test home other than the home of the user takes `<home>\AppData\Local\Readwyn`. |
| Removable devices (`ryn_device::drives::mounts`) | Each drive letter of the type `DRIVE_REMOVABLE`, and each `DRIVE_FIXED` on the USB bus (`IOCTL_STORAGE_QUERY_PROPERTY`; a device whose media does not say "removable"), with its volume label (`GetVolumeInformationW`). The files of the drive then decide, as on macOS and Linux. `Paths::mount_roots` is empty. |
| Eject of a device (`ryn_device_sync::eject::system_eject`) | `windows::eject` and `eject_with_tries` (`crates/ryn-device-sync/src/eject.rs`) give the steps and the tries of a veto `PNP_VetoOutstandingOpen`. The message `core-device-in-use` tells the user that a program still uses the device. |
| Secrets (`ryn_secrets::system_secrets`) | One file for each key in `<app folder>\secrets\`, sealed with DPAPI for the user: `DpapiSecrets` and `secret_file_name` (`crates/ryn-secrets/src/secrets.rs`). |
| File access (`access`) | No sandbox: every folder opens without a bookmark. `access::sandboxed` is false. |
| Network names (`ryn_server::config::networks`) | `GetAdaptersAddresses`: "Wi-Fi" for a wireless adapter, "Ethernet" for an Ethernet adapter, else the friendly name of the adapter. |
| The local socket (`ryn_protocol::local`, `docs/engine/server.md`, "The Unix socket") | An AF_UNIX socket of Windows (`uds_windows`): `server.sock` in the app folder, else in `%TEMP%\readwyn-sockets\` if the path is too long. Before the bind, the server gives the folder of the socket an ACL for its owner only (`ryn_protocol::local::prepare_private_folder`). |
| The user of a socket peer (`ryn_protocol::local::peer_is_this_user`) | `SIO_AF_UNIX_GETPEERPID` gives the process at the other end. The SID of the user of its token must be the SID of this process (`docs/security.md`). |
| Speech (`ryn_speech::system`) | `Windows.Media.SpeechSynthesis.SpeechSynthesizer` into a `MediaPlayer`, on a thread of its own in the MTA (`ryn_speech::windows`). The default voice of the system comes first. |
| ONNX Runtime of listening (`ryn_tts::engine`) | `onnxruntime.dll` 1.31.0 of the NuGet package `Microsoft.ML.OnnxRuntime` (the setup step `onnxruntime`, `docs/platforms/vm-windows.md`), loaded at run time by its full path: `onnxruntime.dll` beside `readwyn.exe`, else the knob `READWYN_ONNXRUNTIME` (a debug build, `docs/build-and-test.md`, "The developer knobs"). A load by the bare name could take the older copy in `System32`. |
| espeak-ng of listening (`ryn_tts::espeak`) | `espeak-ng.exe` beside `readwyn.exe`, started with `CREATE_NO_WINDOW`, so no console window shows. |
| Crash reports (`ryn_platform::crash`) | A pending report first: the module doc of `crates/ryn-platform/src/crash.rs`. The build id of a report is the CodeView GUID of the PE image (`main_image`). |
| Updates (`ryn_platform::updates::Platform`) | No check: the Store updates the app. |

- A file operation that Windows refuses while another process holds the file (a scan of an antivirus program, the search indexer) gets more tries: `ryn_api::fs_retry` tries a rename or a removal again for the errors 5, 32, and 33.
- `ryn_api::fs_open::open` refuses a path in the device namespace (`\\.\`, `\\?\GLOBALROOT`), and opens a reparse point as itself (`FILE_FLAG_OPEN_REPARSE_POINT`), not its target: the rule of `O_NOFOLLOW` on Unix.
- A `file://` URL of Windows has the forms of the drive (`file:///C:/Books/a.epub`) and of UNC (`file://server/share/a.epub`). A path that is not valid UTF-16 keeps its form through WTF-8 (`ryn_api::file_url`).
- A flush of a file to the disk (`File::sync_all`, `File::sync_data`: `FlushFileBuffers`) needs a handle that is open for a write. `File::open(path)` opens for a read only, and its flush fails with "Access is denied", which the app shows as `fault-no-access`. A flush of a file by its path opens the file with `OpenOptions::new().write(true)`.
- A truncation (`File::set_len`: `FILE_END_OF_FILE_INFO`) needs a handle with `FILE_WRITE_DATA`. A file that is open for an append (`OpenOptions::append`) does not have it. The writer of the log opens a segment for a write and writes at its end (`crates/ryn-store/src/log.rs`, `SegmentWriter`), so that the removal of the bytes of an append works ("Write order" of `docs/storage.md`).
- SQLite opens its files with the sharing of a read and a write. Another program that holds a file of a cache without sharing (a backup, an antivirus) makes the open fail with "unable to open database file", after about 1.4 s of tries. The probe of the fault finds the file in use (`docs/storage.md`, "The probe of a fault"). Another program cannot hold a file that a connection of the app has open: its own open without sharing fails.

## Files on a device

Windows refuses the names `CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, and `LPT1` to `LPT9`, also with an extension. `ryn_device::files::sanitize_component` adds `_` after such a base name on every system, so that a book from a Mac or a Linux computer has the same name on the device as a book from Windows (`files_reserved_names_tests.rs`).

- On Windows, a device path with a backslash or a colon leaves the device. Each check of a device path refuses them through `ryn_device::files::has_windows_syntax`. The doc comment of `has_backslash_or_colon` gives the reason.

## E-readers over MTP

On Windows, `mtp-rs` reaches an MTP Kindle and an Android Tolino through the Windows Portable Devices (WPD) stack. Readwyn needs no driver and no setting. `docs/devices/kindle.md`, "Kindles that connect over MTP", gives the behavior on every system.

The owner asked for one Windows check of the MTP work before its commit. This check is an exception to `docs/process.md`, "Work" ("The checks of a change do not include Windows").

The screens of the check are the screens of the Linux check (`docs/platforms/vm-linux.md`, "The MTP gadget") and of their boards. The Windows VM gets the USB gadget of the Linux desktop VM over USB/IP (`docs/platforms/vm-windows.md`, "The MTP gadget over USB/IP").

- These tests of file faults are open faults on Windows, outside the MTP code. They failed in the last run on Windows, and no run since shows that they pass. They stay open faults until a run on Windows passes them:
  - `a_folder_that_goes_away_in_the_middle_gives_the_message_of_the_fault` gives "The download stopped: the connection was lost." in place of the message of a folder that is gone.
  - In `a_failed_write_at_the_close_is_saved_by_the_next_close` and `a_failed_write_at_the_close_keeps_the_time_for_the_next_write_of_the_book`, the failed write of the test does not fail on Windows.
  - `a_choice_that_is_not_saved_fails_the_download` and `remove_with_settings_that_do_not_read_keeps_the_font` give `fault-no-access` in place of the message of a disk error.
  - `an_import_whose_calibre_folder_goes_away_stops_with_its_message` (the `checks` binary) fails.
- The model of the test Tolino is the MTP device name of the gadget, `tolino`. The Sync screen before the first sync, and the second line of "Send to device", show it. After the first sync, the device has its saved name "Tolino". A real Tolino gives its model name (`docs/devices/kobo.md`, "How Readwyn finds an Android Tolino"; no device confirmed this).

## Builds

- A Linux work container builds every Windows binary for `x86_64-pc-windows-msvc` with `cargo-xwin`, `clang-cl`, and `lld-link`, and the C runtime and the SDK of Microsoft that `cargo-xwin` downloads (`docs/platforms/vm-windows.md`, "Builds on Linux"). The toolchain is the version of Rust of the Mac, so the lints of the two systems are the same.
- `cargo build --workspace` and `cargo clippy --workspace --all-targets` for `x86_64-pc-windows-msvc` give no error and no warning, without the packages of `NOT_FOR_WINDOWS` (`tools/windows-driver/src/xwin.rs`, with the reason of each): `ryn-site`, `ryn-journeys`, `ryn-repair`. `tools/readwyn-windows build` and `clippy` run them so. No landing runs the Windows build, and a clippy of Linux or macOS does not compile the code under `cfg(windows)`: the detector `windows-clippy` of `tools/repair` checks it each day.
- `readwyn.exe` carries its icon (`design/brand/windows/readwyn.ico`) and its manifest (`windows/app/readwyn.manifest`) as resources: `windows/app/readwyn.rc`, compiled by `crates/ryn-app/build.rs` with `embed-resource`. The comments of the build script and of the manifest give the rules. `crates/ryn-app/tests/windows_resources.rs` checks them in `readwyn.exe`.
- A release build of GPUI on Windows compiles its shaders with `fxc.exe` of the Windows SDK, and the Windows VMs have no Windows SDK. After a change of an HLSL file, run `tools/readwyn-windows shaders` (`tools/windows-driver/src/shaders.rs`; `vendor/gpui/READWYN.md`, "The shaders of Windows in a build on Linux").
- `espeak-ng.exe` is compiled in the work container with `clang-cl` (`espeak-build windows`, `tools/espeak-build`). `tools/readwyn-windows package` runs it.
- A test cache that is keyed by the bytes of a file holds the same keys on every system. A writer of zip files names Unix as the system of each entry (`ryn_fixtures::zip_options`, `crates/ryn-convert/src/epub_out.rs`, `crates/ryn-kobo/src/kepubify.rs`), so one book gives the same bytes on every system. `RYN_EPUBCHECK_COPIES` (`epubcheck` of `crates/ryn-convert/tests/support/mod.rs`) finds why a key differs.

## Shortcuts

Windows uses the shortcuts of Linux (`docs/platforms/linux.md`, "Shortcuts"): Ctrl takes the place of ⌘, and the text fields move and delete as on Linux. The Windows key does not take the place of ⌘, because Windows keeps it for itself. Windows has no menu bar of the app: the window "Keyboard shortcuts" lists the keys, as on Linux (`WindowsKeyboardShortcuts.dc.html`; `docs/platforms/linux.md`, "Keyboard shortcuts").

## Windows

On Windows the app draws the title bar itself. GPUI hides the title bar of the system (`TitlebarOptions::appears_transparent`). The module comment and the doc comments of `crates/ryn-ui/src/chrome.rs` give the window chrome of Windows, and the boards `WindowsLibrary.dc.html`, `WindowsReader.dc.html`, `WindowsLibrary3d.dc.html`, `WindowsSettings.dc.html`, and `WindowsAbout.dc.html` show it.

- The caption buttons (`.wcap` of `quire.css`, the icons `crates/ryn-ui/assets/icons/caption-*.svg`) are minimize, maximize (restore when the window is maximized), and close, at the top right corner of the window. The chrome marks each part of the window for the hit test of Windows (`WindowControlArea`, a Readwyn patch of GPUI: `vendor/gpui/READWYN.md`, "The window controls of Windows").
- The caption buttons keep their size on the screen under Larger text (`Chrome::caption_size`). The bars of a book file and of a comic file outside the libraries count them (`READER_BUTTONS_DRAWN`, `COMIC_BUTTONS_DRAWN` of `crates/ryn-ui/src/reader/source.rs`).
- The Settings window stays in the work area of its monitor (`resize_keep_top` of `crates/ryn-ui/src/settings/window_size.rs`). As a guard for a window that is not Settings, `ryn-win-session capture` (`tools/win-session`) also moves the window of the `CONTENT` line up into the work area before the shot (`place::lift`, `win::fit_in_work_area`).
- A synthetic hover of the pointer shows no Snap Layouts in a Windows VM, also over Explorer: check them with a real pointer.

## A book file from Explorer

- The package registers the file types of the Linux menu entry and the protocol `readwyn` (`FILE_TYPES` of `tools/make-windows-packages/src/manifest.rs`).
- One app runs for each user session (`crates/ryn-app/src/instance.rs`). A second start sends its URLs to the app that runs, and ends (`hand_over` of `crates/ryn-app/src/main.rs`).

## The 3D library

- The renderer is the wgpu renderer of `crates/ryn-render3d` over DirectX 12, else Vulkan (`docs/engine/render3d.md`). A computer without a GPU draws with WARP, the software renderer of DirectX 12.
- The app carries no asset of the 3D library: the owner decided so. It downloads the files of a library as on Linux, the set of source images (`docs/library/3d.md`, "The download of the materials").
- Mouse look locks the pointer through GPUI (`Window::lock_pointer`, `vendor/gpui/READWYN.md`, "The change: the pointer lock of Linux and Windows"). The module comment of `crates/ryn-ui/src/library3d/native.rs` gives the movement on Windows.
- The pinch of a precision touchpad does not zoom: GPUI on Windows has no pinch event. Ctrl and the wheel zoom.
- In a Windows VM, check mouse look with relative moves of the mouse (`ryn-win-session do nudge`): `move` sets the cursor and gives no raw input, so the view does not turn.

## Captures of the screens

- `tools/readwyn-windows capture` shows the screens of the app in both themes in the desktop session of a Windows VM (`docs/platforms/vm-windows.md`). `capture --language L` shows the app in the language L, a folder of `locales/`. The module comment of `tools/windows-driver/src/capture.rs` gives the screens, the boards to compare, and the expected differences, and `start_script` gives the clean start of a run.

## Idle CPU

- An idle window uses less than 1 % of a CPU on Windows too (`docs/engine/performance-targets.md`). Measure it in the Windows VM with the `TotalProcessorTime` of the process `readwyn` over 60 s or more, after the screen settles: the reader counts the pages of a new book first.

## The package

`tools/readwyn-windows package [--test] [--without-listening]` builds the package (`tools/windows-driver/src/package.rs`, `tools/make-windows-packages`). The module comments give the build in the container, the downloads, and the steps in the Windows VM. The driver copies the packages to `C:\work\out\<holder>\package\` of the VM, where `package-test` takes them.

| Path in the package | Content |
|---|---|
| `readwyn.exe` | The app and the background server (`--server`). |
| `readwyn-cli.exe` | The console program of the command line (`crates/ryn-cli-launcher`, `docs/engine/cli.md`). It runs `readwyn.exe --cli` in the terminal that started it. |
| `onnxruntime.dll`, `licences\onnxruntime\` | ONNX Runtime for listening, with `LICENSE` and `ThirdPartyNotices.txt`. |
| `espeak-ng.exe`, `licences\espeak-ng\` | espeak-ng for listening, with `COPYING` and `SOURCE.txt`. The data comes with each download of voices. |
| `licences\Readwyn.txt` | The licence of Readwyn (`LICENSE`). |
| `licences\fonts\` | The licences of the embedded fonts. |
| `assets\` | The tiles and the logos of `design/brand/windows/` (`tools/make-brand`). |

- The manifest gives the identity, the file types, the protocol, the startup task, the rule of the firewall for TCP port 7313, the alias `readwyn-cli.exe`, and the capabilities (`manifest` of `tools/make-windows-packages/src/manifest.rs`).
- `unvirtualizedResources` and `desktop6:FileSystemWriteVirtualization` off keep the folders of the app in the real `%LOCALAPPDATA%`, not in the folder of the package. The removal of the package therefore keeps the libraries and the settings. The Store reviews this restricted capability.
- `readwyn.exe` is a program of the desktop and `readwyn-cli.exe` a console program: the tool refuses to stage a program of the other kind (`stage::is_desktop_program`, `stage::is_console_program`). The folder of an installed package is not on the `Path`, and the user cannot open it. The alias puts `readwyn-cli.exe` in `%LOCALAPPDATA%\Microsoft\WindowsApps`, which is on the `Path`, so `readwyn-cli` is a command of every terminal.
- The package needs the framework `Microsoft.VCLibs.140.00.UWPDesktop` (`VCLIBS`), which gives the C runtime to `readwyn.exe`, `readwyn-cli.exe`, and `onnxruntime.dll`, also on a Windows without the Visual C++ runtime. The Store installs it with the app.
- The module comment of `tools/make-windows-packages/src/main.rs` gives the signature, the test certificate, `--without-listening`, and `--revision`.
- `<Resources>` of the manifest declares each language of the app, English first (`docs/ui/text.md`, "The declarations to the systems"). The Store lists these languages. The open and save dialogs of the app follow the language of the app: `use_in_process` and `ui_languages` (`crates/ryn-platform/src/languages.rs`) give the rules.
- The texts of the manifest stay in English: the name "Readwyn", the description, and the name of the startup task "Readwyn server". A text of the manifest in each language needs a resource index (`resources.pri`, made by `makepri.exe` from a `.resw` file of each language) and `ms-resource:` names in the manifest. The package has no resource index yet: no check has proven one.
- Check the languages in a Windows VM that has the language pack of a language of the app (`Install-Language`): install the test package, choose the language in Settings › Language, start the app again, and open the open dialog. The dialog is in that language. `Get-AppxPackage Readwyn.Readwyn` and the manifest in the folder of the package list the languages. For a system in another language, set the languages of the user (`Set-WinUserLanguageList`, `Set-WinUILanguageOverride`) and sign in again: a language of the user without its pack does not count, and `GetUserPreferredUILanguages` still gives `en-US`.
- The download page of readwyn.com names the listing in the Store.
