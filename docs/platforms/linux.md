# Linux

Readwyn runs on Linux on x86_64 and on arm64. This document gives the rules of the Linux port: the platform services, the builds and the packages, and the checks in the Linux VMs. `docs/engine/server.md` gives the headless server. `docs/features.md` tells what the user sees.

## Rules

- The macOS app does not change for Linux. Its features, its captures, and its measurements in `docs/engine/performance.md` stay the same.
- A platform service has one public API in a business-logic crate, with a macOS and a Linux implementation. The UI crate does not call either implementation directly.
- Readwyn targets the freedesktop standards, not one distribution or one desktop. It uses only the services that every major desktop gives: Wayland and X11, the Secret Service, the speech service, autostart, and the mount points of removable devices. If a service is missing, the feature that needs it says so, and the rest of the app works.
- The oldest C library that the Linux builds link against is glibc 2.35 (Ubuntu 22.04 LTS). The packages therefore install on Ubuntu 22.04 LTS and later, Debian 12 and later, and the Fedora releases that Fedora supports.

## The platform services

| Service | macOS | Linux |
|---|---|---|
| App folders (`ryn_core::config::Paths`) | `~/Library/Application Support/readwyn`, `~/Library/Caches/readwyn` | `$XDG_DATA_HOME/readwyn` (default `~/.local/share/readwyn`), `$XDG_CACHE_HOME/readwyn` (default `~/.cache/readwyn`) |
| Removable devices (`Paths::mount_roots`) | `/Volumes` | `/media/<user>` (Ubuntu, Debian) and `/run/media/<user>` (Fedora), where udisks mounts a device |
| The volume of a library (`libraries::volume_of`) | `/Volumes/<name>` | `/media/<user>/<name>` and `/run/media/<user>/<name>` |
| Eject of a device (`ryn_device_sync::eject::system_eject`) | Disk Arbitration, in the process of Readwyn: the module doc of `crates/ryn-device-sync/src/eject_macos.rs` gives why not `diskutil eject`, and `eject` there gives the steps. So a check of the eject on macOS runs the build of the App Sandbox. | udisks: `udisks_eject`, `mount_source`, and the deadlines of `system_eject` (`crates/ryn-device-sync/src/eject.rs`) give the steps, the device, and the deadlines. |
| Secrets (`KeychainSecrets`) | The macOS Keychain, through `keyring` | The Secret Service of the desktop (gnome-keyring, KWallet), through `oo7` over D-Bus in Rust. The module doc of `crates/ryn-secrets/src/secrets_linux.rs` gives why `oo7` and the form of the items |
| Secrets of the headless server (`FileSecrets`) | — | `secrets.json` in the app folder, mode `0600` |
| File access (`access`) | The App Sandbox with security-scoped bookmarks | No sandbox: every folder opens without a bookmark. `access::sandboxed` is false. |
| Network names (`ryn_server::config::networks`) | SystemConfiguration: "Wi-Fi", "Ethernet" | `/sys/class/net`: "Wi-Fi" for a wireless interface, "Ethernet" for another interface of a device. For any other interface, the interface name. |
| The folder of the socket of a long app folder (`ryn_server::server::user_socket_folder`, `docs/engine/server.md`, "The Unix socket") | The temporary folder of the user, `confstr(_CS_DARWIN_USER_TEMP_DIR)` | `$XDG_RUNTIME_DIR` |
| Speech (`ryn_speech::system`) | AVSpeechSynthesizer (`ryn_speech::macos`) | speech-dispatcher, through SSIP on its Unix socket in Rust (`ryn_speech::linux`); no libspeechd |
| The audio output of listening (`ryn_tts::output`, `docs/reading/listening.md`) | CoreAudio through `cpal` | ALSA through `cpal` (`libasound2`) |
| ONNX Runtime of listening (`ryn_tts::engine`) | Linked into the program (`ort`, `download-binaries`) | `libonnxruntime.so` 1.31.0, loaded at run time: the knob `READWYN_ONNXRUNTIME` (a debug build, `docs/build-and-test.md`, "The developer knobs"), else `../lib/readwyn/libonnxruntime.so` from the program (the packages put it at `/usr/lib/readwyn/`) |
| E-readers that connect over MTP (`crates/ryn-mtp`) | `mtp-rs` on `nusb`. The App Sandbox needs `com.apple.security.device.usb`. `ptpcamerad` can hold the device. | `mtp-rs` on `nusb`, through `usbfs`. The udev rule of the packages gives access to the device. `gvfs` or KIO can hold the device ("E-readers that connect over MTP") |

- `XDG_DATA_HOME` and `XDG_CACHE_HOME` apply only to the home folder of the user (`HOME`), not to another home such as a test home.
- The speech connects to the socket of `SPEECHD_ADDRESS` (`unix_socket:PATH`, or `unix_socket` alone for the default socket), else to the default socket in the runtime folder of the user. If speech-dispatcher is missing or does not answer, the speech has no voices and says nothing, and the rest of the app works. The module comment of `crates/ryn-speech/src/linux.rs` gives the connection, the voices, and the times.

## Dependencies

- `crates/ryn-core/tests/checks/linux_dependencies.rs` fails if a macOS crate enters the Linux dependencies of a crate other than the UI, the app, and the 3D crates. Its module comment tells where it runs.
- `vendor/xattr` patches xattr 0.2.3, which GPUI reaches through its HTTP client. Linux has no `ENOATTR` (`vendor/xattr/READWYN.md`).
- `vendor/xim-ctext` patches xim-ctext 0.3.0, the decoder of the text of an input method on X11: no bytes end the app (`vendor/xim-ctext/READWYN.md`).
- `vendor/accesskit_atspi_common` patches accesskit_atspi_common 0.21.1: a heading gives Orca its level (`vendor/accesskit_atspi_common/READWYN.md`).

## Updates

Readwyn hosts no apt or dnf repository, so the update of the system does not update Readwyn. The user downloads the new package from readwyn.com and installs it over the old one. The libraries and the settings stay. `docs/features.md`, row 29, tells what the user sees. The doc comments of `crates/ryn-platform/src/updates.rs` give the rules of the check: the address (`LATEST_URL`), the request and the times (`Check::latest`, `CHECK_EVERY`, `RETRY_AFTER`), the check file (`CheckFile`), "Later" (`dismiss`), and the knob `READWYN_UPDATE_URL` (`url`).

- The connected server tells its version (`version`) and its system (`platform`, `std::env::consts::OS`) in the greeting of the handshake (`ryn_protocol::wire::Greeting`). Only a server whose system is `linux` gets the server notice. The server of this computer is the app itself and gets none.
- The check is a call of this computer (`Backend::update_notices`, `Backend::dismiss_update`). The client sends it to the local `Core`, never over the wire.

### What readwyn.com serves

The website makes this document from the version of `Cargo.toml` (`docs/website/site.md`, "Pages").

`https://readwyn.com/linux/latest.json`, as `application/json`, over HTTPS:

```json
{
  "app": {"version": "0.2.0", "download": "https://readwyn.com/download"},
  "server": {"version": "0.2.0", "download": "https://readwyn.com/download/server"}
}
```

- The doc comments of `Latest` and `Release` (`crates/ryn-platform/src/updates.rs`) give the meaning of each part and field, and when a part has no notice.
- `version` is `MAJOR.MINOR.PATCH`, three numbers (`ryn_api::update::Version`). A version with another form, for example `0.2` or `0.2.0-beta`, has no notice. The app compares the numbers, not the text: `0.10.0` is after `0.9.0`.
- The page of `download` offers the packages of both architectures (x86_64 and arm64) as deb and rpm files.
- The page tells how to install a new version over an old one:
  - On Ubuntu and Debian: `sudo apt install ./readwyn_<version>-1_<arch>.deb`. App Center does not replace an installed version.
  - On Fedora: a double click, or `sudo dnf install ./readwyn-<version>-1.<arch>.rpm`.
  - On Debian, the page gives the same command for the first install (see "Packages").
- The app ignores other fields, so a later document can add fields.

## Builds

This Mac builds every Linux binary and package. No other machine is needed.

- `cargo zigbuild` cross-compiles for the glibc version of Ubuntu 22.04 (`zigbuild` of `tools/readwyn-linux`).
- The command is `tools/readwyn-linux build` (`docs/platforms/vm-linux.md`). The cache wrapper of the host does not take part (the comment of `zigbuild` of `tools/readwyn-linux`).
- The desktop app links the libraries of the Linux desktop (xkbcommon, xcb, fontconfig, freetype) of Ubuntu 22.04. `tools/fetch-linux-sysroot` (the Rust program `tools/linux-sysroot`) fetches them into `.tools/linux-sysroot/<arch>/`. Its doc comments give the folders.

## The Linux VMs

A check that runs Linux binaries runs in a tart VM (`docs/platforms/vm-macos.md`). `docs/platforms/vm-linux.md` gives the VMs, the commands of `tools/readwyn-linux`, and the known traps. This section gives what the checks of the port need in a guest.

- The speech tests need speech-dispatcher with espeak-ng and a sound card that plays in real time, so that a speech ends by itself. `tools/readwyn-linux setup` installs this with the ALSA dummy card. Its comment gives the packages, the files, and the traps of a `tart exec` session.

## Checks of the packages

The checks of the packages run on these systems, each for arm64 and x86_64:

- The reference system (`readwyn-gnome`, Ubuntu 24.04 LTS with GNOME).
- Ubuntu 22.04 LTS (`readwyn-jammy`) with GNOME.
- Debian 12 (`readwyn-debian`) with GNOME.
- Fedora with KDE Plasma (`readwyn-fedora`). Fedora with KDE is the second system: it shows that the app depends on no one distribution and no one desktop.

`tools/readwyn-linux-desktop` makes these VMs (`docs/platforms/vm-linux.md`). Its comments give the settings that keep the dialogs of the system off the app.

- Each check has these parts: a double click on the package in Files (Dolphin on KDE; Return on the selected file sends the same open over VNC), the install in the installer of the system, Readwyn in the app menu with its icon, the start from the menu, the library, and a book open in the reader. Then the removal: the program, the menu entry, and the icons are gone. `settings.json`, `libraries.json`, and the library folders stay.
- The update: the knob `READWYN_UPDATE_URL` points the app of a package with the knobs (`PACKAGE_KNOBS=1 tools/make-linux-packages app`) at a test copy of `latest.json` on the host (`http://192.168.64.1:PORT/linux/latest.json`). The notice says "Readwyn 0.2.0 is out". "Download" opens `https://readwyn.com/download` in the browser. "Later" writes `update_later` to `settings.json`. A package of the version 0.2.0 (`PACKAGE_KNOBS=1 PACKAGE_VERSION=0.2.0 tools/make-linux-packages app`) installs over 0.1.0, and `settings.json`, `libraries.json`, and the books stay the same.
- The install: Ubuntu installs the package by a double click in App Center, and Fedora by a double click in Discover, which also installs the required packages that the system does not have. On Debian 12, a double click opens Archive Manager, so the check installs with `sudo apt install ./readwyn_<version>-1_<arch>.deb` ("Packages").
- Fedora has no packages of another architecture beside those of the system (no multiarch), so an arm64 Fedora cannot install the x86_64 package. The check of the x86_64 package uses an install root of x86_64 (`dnf --installroot=/var/lib/readwyn-x86 --forcearch=x86_64 --releasever=<release> install ./readwyn-<version>-1.x86_64.rpm mesa-vulkan-drivers`; `docs/platforms/vm-linux.md`, "An install root of another architecture"). The program runs from that root through Rosetta in the Plasma session of the guest user (`chroot` with `/proc`, `/sys`, `/dev`, `/run`, `/home`, and `/tmp` bound in), and `dnf remove --no-autoremove` removes it. The double click and Discover are checked with the arm64 package only.

## Captures of the screens

`tools/readwyn-linux capture [OUT]` shows each screen of `tools/readwyn-vm capture` in each theme on Linux, over the same sample data (`crates/ryn-ui/tests/capture.rs`). It adds the screens of Linux only: `lookup-no-dictionary`, `lookup-downloading`, `lookup-getting-ready`, and `lookup-download-error` (`LinuxReaderLookup.dc.html`, `LinuxLookupDownload.dc.html`), and `update-app` and `update-server` (`LinuxLibrary.dc.html`, `LinuxUpdateServer.dc.html`). The sample backend answers as the backend of Linux does: no macOS Dictionary, and Open English WordNet as the source of the entries.

- `docs/platforms/vm-linux.md`, "Wayland and the captures", gives the session and the screen of the captures.
- `tools/readwyn-linux box capture [--language L] [OUT]` makes the same captures in the desktop VM of the build server, with the system language L (`docs/platforms/vm-linux.md`, "The VM on the build server").
- One process of the capture binary shows the screens one after another (`capture --serve`; `docs/platforms/vm-linux.md`, "One process for many screens"). Each screen shows as in a new process. The screens that set the language of the app or the fonts of the system, and `reader-text-added`, get a process of their own.
- The captures have the sizes of the macOS captures, with these differences:
  - Settings is up to 960 px high, 80 % of the screen, because GPUI on X11 gives the whole screen, not the screen without the top bar (macOS: 936 px).
  - `reader-wide` asks for a window wider than the screen. GNOME maximizes it, and its capture shows the dock at the left and cuts the right end of the bar.
  - The other differences from the macOS captures are the ones of this document: the window controls, Ctrl in the shortcut labels, "this computer", Open English WordNet as the only dictionary, and the 3D library.

### Captures on a build machine without a screen

A Linux build machine without a desktop (for example an Incus container of the build server) can capture a screen under an X server without a screen. The module comment of `crates/ryn-ui/tests/capture.rs` gives the steps. `RYN_CAPTURE` is set only on that machine.

- With the package `mesa-vulkan-drivers`, a headless test finds a Vulkan device and renders on the CPU. The layout tests draw no scene (`ryn_ui::library3d::draw_no_scene`; `docs/library/3d.md`, "When the 3D library cannot open"), so they never use the Vulkan device.
- Known trap: the window manager can move the window under the pointer after GPUI saw the pointer. The capture binary moves the pointer of GPUI in the library window until the shot (`settle_pointer` and `pointer_spot` of `crates/ryn-ui/tests/capture.rs`).

## Tests of the business logic on Linux

- The tests of the business logic also run on x86_64 in a Linux work container of the build server (the pool `readwyn-linux`): `tools/readwyn-windows linux sync` and `tools/readwyn-windows linux test` (`docs/platforms/vm-windows.md`, "The Linux check container"). The Windows work runs its Linux check there.
- The tests of every crate except `ryn-ui`, `ryn-ui-layout`, `ryn-app`, `ryn-render3d`, `ryn-render3d-demo`, `ryn-scene3d`, and `ryn-library3d` run on Linux. `ryn-ui-layout` is the headless layout test of the UI crate. It builds `ryn-ui`, so it runs with the desktop app.
- The tests of the 3D crates run on Linux in a tart VM, with lavapipe in the guest: `tools/readwyn-linux test ARCH -p ryn-render3d` (about 3 minutes) and `-p ryn-scene3d -p ryn-library3d` (longer: lavapipe bakes on the CPU). `test` without arguments leaves them out. A container or VM of the build server runs no GPU test, and its test runs leave out the four 3D crates (`docs/platforms/vm-linux.md`, "The build server: the connection and the leases").
- `crates/ryn-secrets/tests/secret_service.rs` needs a D-Bus session with an unlocked Secret Service. Its module comment gives the steps on the build server.
- `crates/ryn-speech/tests/linux.rs` speaks through speech-dispatcher (the check setup of "The Linux VMs"). Its module comment gives the steps in the guest and on the build server.
- The conversion tests (`crates/ryn-convert/tests/`) read the outputs of the macOS writers of MOBI and AZW3 files from `target/ryn-convert-cache`: run `cargo test -p ryn-convert` on the Mac before the Linux run. `Writer::version` and `epubcheck` of `crates/ryn-convert/tests/support/` give the cache and the needs of a work container.

## Shortcuts

On Linux, Ctrl takes the place of ⌘. Super does not, because the desktop keeps Super for itself (the overview, the tiling of windows, the launcher). Ctrl is the convention of GNOME, KDE, and their apps. The module comment of `crates/ryn-ui/src/keys.rs` gives the rules. The text fields move and delete as the Linux text fields do, and `LINUX_KEYS` gives each key in place of the key of macOS.

- Back is Alt+←, the key of the Linux browsers and file managers, in place of ⌘[.
- In the reader, → and ← turn the page and keep the caret of the screen reader where it is (`NextPageByArrow`, `PreviousPageByArrow`, `ReaderView::arrow_turn`): Orca said one character for the caret move after these keys. Page Down, Space, and the turn buttons move the caret to the start of the new spread, as on macOS (`docs/ui/accessibility.md`, "Continuous reading").

### Keyboard shortcuts

Linux has no menu bar of the app, so no menu shows the keys. The window "Keyboard shortcuts" (`crates/ryn-ui/src/shortcuts.rs`, `LinuxKeyboardShortcuts.dc.html`) lists them. The module comment gives the keys that open it, its size, its keys, and what a screen reader hears.

## Windows

On macOS the windows hide the title bar, and macOS draws the window controls. On Linux the app asks GPUI for client-side decorations (`ryn_ui::chrome::decorations`, `WindowDecorations::Client`). GNOME on Wayland draws no decorations, so the app draws them. The module comment and the constants of `crates/ryn-ui/src/chrome.rs` give the window chrome of Linux. Each window carries the app ID `com.readwyn.Readwyn` (`ryn_ui::chrome::app_id`), the name of the menu entry, so the desktop matches the windows to the entry and shows its icon.

- The controls are minimize, maximize, and close. `.wctl` of `quire.css` and the Linux boards give their form. The module comment and the constants of `crates/ryn-ui/src/chrome.rs` give the top bars, the windows that have each control, the move, and the resize.
- The 3D library has no toolbar for the controls (`LinuxLibrary3d.dc.html`). The controls stand in a panel of their own at the top right (`.l3win`, `library3d-window`), and the top bar (`.l3bar`) starts 20 px from the left edge, because Linux has no window controls at the left. While the pointer is locked, Esc frees it first, as for the top bar.
- If the system draws the decorations (`Decorations::Server`: an X11 window manager without a compositor, or a Wayland compositor that keeps server-side decorations), the app draws no controls, no border, and no resize bands, and the top bars do not move the window.

## Words

- The texts of the UI are written for macOS. On Linux, "this Mac" is "this computer", and every other word "Mac" that names a computer is "computer" ("On this computer", "The libraries of this computer", "No computers connected"). Readwyn cannot know that another computer is a Mac, so no text on Linux says so. "device" stays "device".
- A message of `locales/` that names this computer chooses its words by the argument `$system` (`docs/ui/text.md`, "Arguments"): the default variant `*[other]` says "this computer", and the variant `[mac]` says "this Mac". The code does not pass a message through `ryn_api::system`.
- `ryn_api::system` words an English text that is not a message, for example the message of a server: its doc comments give `MAC`, `NAME`, `words`, `words_of`, `text`, and `linux_words`. Each text of the UI and of the backend is a message of `locales/`, and a message that names this computer chooses its words by `$system` (`docs/ui/text.md`). Only tests and a fake still use `words`, `words_of`, and `text`.
- A message of a server about the device that receives it ("This Mac must pair first.") has no `$system`: the server does not know the system of the device, so the device words the message (`of_this_device` and `this_device_words` of `ryn_api::system`, `crates/ryn-client/src/conn.rs`). A message of a server about the computer of the server, or about a computer that the server does not know, chooses by `$system`, the system of the server: `server-catalogue-other-name`, `server-other-macos-user`, and `server-mac-not-paired`. Such a message names no other device "Mac": "A device works with the computer that it is connected to." (`server-device-of-another-mac`).
- The Linux boards (`LinuxSettings.dc.html`, `LinuxSettingsReading.dc.html`, `LinuxSettingsAccessibility.dc.html`, `LinuxSettings3d.dc.html`, `LinuxSettingsMacs.dc.html`, `LinuxAbout.dc.html`, `LinuxReaderFonts.dc.html`) show the other texts of Linux. The messages of `locales/` choose them by `$system`, for example "Show in folder" in place of "Show in Finder".

## Settings and About

- Linux has no app menu and no Help menu. The foot of Settings › Appearance has the buttons "About Readwyn", "Readwyn help", "Readwyn introduction", and "Keyboard shortcuts" (`LinuxSettings.dc.html`). Each button has the border of a button, so that a reader finds it. Each does what its item in the Readwyn menu or the Help menu does on macOS. "Keyboard shortcuts" opens the window "Keyboard shortcuts" ("Keyboard shortcuts").

## The 3D library

- The 3D library is on Linux as on macOS: the button of the view switch, "View › Enter the 3D Library", Ctrl+Shift+L, the Settings tab "3D library", and the "3D library" row of Settings › Libraries (`ryn_view::library3d::AVAILABLE` is true on both systems).
- The renderer of Linux is the wgpu renderer of `crates/ryn-render3d` over Vulkan (`docs/engine/render3d.md`, "Linux"). It needs a Vulkan driver. The package recommends the Mesa Vulkan drivers. If the computer has no GPU, lavapipe of Mesa draws on the CPU, slowly.
- GPUI on Linux has no surface for the frames of another renderer, so the picture is one to three frames late (`docs/engine/render3d.md`, "The frame in the app").
- The packages hold no asset of the 3D library: the app downloads the files of a library (`docs/library/3d.md`, "The download of the materials"). Linux uses the set of the source images, not the packed ASTC textures of macOS.
- The frame times of Linux are not measured (`docs/library/3d.md`, "Frames and memory").
- Mouse look: a click on the scene locks the pointer through GPUI (`Window::lock_pointer`, a Readwyn patch). The module comment of `crates/ryn-ui/src/library3d/native.rs` and `vendor/gpui/READWYN.md`, "The change: the pointer lock of Linux and Windows", give the lock. Esc frees the pointer, as on macOS. `READWYN_POINTER_LOG` (`LOG_VAR`) logs each lock and each movement.

## Look up

- Linux has no dictionary of its own. Open English WordNet is the only dictionary, and it is ready after its download (`docs/reading/dictionaries.md`, "No dictionary ready").

## Reduce motion

- On Linux, the UI reads the setting of the desktop through the settings portal (`crates/ryn-ui/src/motion.rs`).
- The 3D library reads the same setting (`library3d::native::reduce_motion`). If animations are off, a glide, a read at a table, and the way back from the reader are fades, as with Reduce Motion on macOS (`docs/library/3d.md`).
- The portal gives the setting that GNOME Shell applies, not only the key of `gsettings`. In `readwyn-gnome` (no GPU, a VNC screen), GNOME Shell turns animations off (`org.gnome.Shell.Introspect` `AnimationsEnabled` false), and the portal gives `enable-animations` false although `gsettings` says true: the app there reduces motion.

## A book file from the file manager

Readwyn is a viewer of its book formats on Linux too (`docs/reading/reader.md`, "A book file from the desktop").

- The menu entry (`linux/app/com.readwyn.Readwyn.desktop`) runs `readwyn %U`, with `MimeType=` for each book format and `x-scheme-handler/readwyn`.
- `linux/app/com.readwyn.Readwyn.xml` goes to `/usr/share/mime/packages/` of the deb and rpm packages. Its comment gives the types and the triggers. The tar package holds the headless server only, which has no window.
- `readwyn` takes URLs and paths: `file://` URLs, `readwyn://` links, and absolute or relative paths (`urls_to_open` of `crates/ryn-app/src/main.rs`).
- A second start hands its URLs to the app that runs, and ends, within 2 s (`hand_over` of `crates/ryn-app/src/main.rs`). If no app runs, the start opens its own window.
- On Wayland, an app cannot take the focus by itself. The window may only ask for attention.
- An `xdg-open` in a unit of `tools/readwyn-linux run` needs a `sleep` after it, because the unit ends with its first process and takes the child with it.

## The default app of a file

"Open in …" of the "…" menu of the book screen names the default app of the shown file, as on macOS (`crates/ryn-ui/src/book/default_app.rs`).

- The doc comments of `crates/ryn-ui/src/book/default_app.rs` give the MIME types, the order of the `mimeapps.list` files, the name in the language of the system, and the ids with a dash. Windows names no app.
- The app asks once for each extension while it runs.

## E-readers that connect over MTP

The Kindles of 2024 and later and the Android Tolinos of line A4 show no volume. Readwyn opens them over USB with `mtp-rs` on `nusb` (`docs/devices/kindle.md`, "Kindles that connect over MTP").

- **Access.** A USB device file (`/dev/bus/usb/<bus>/<device>`) belongs to root. The packages install `/usr/lib/udev/rules.d/60-readwyn-mtp.rules` (`linux/app/60-readwyn-mtp.rules`), which gives the user at the seat access to the two devices. The comment of the rule gives when it acts.
- **Another program.** GNOME's `gvfs-mtp` (the volume monitor of `gvfs`) opens an MTP device as soon as it connects, and KDE's KIO MTP worker opens it when the file manager shows it. Only one program at a time can hold the interface. Readwyn then gets the device as held and shows "Another program uses the Kindle" with the steps: unmount the device in the file manager, then "Try again" (`mtp-held-linux`). Readwyn never stops `gvfs` or KIO.
- **The tests.** The tests of layer 1 open no USB device: they use the virtual device of `mtp-rs` (`ryn_mtp::testing`). Layer 2 is a USB gadget in the desktop VM (`docs/platforms/vm-linux.md`, "The MTP gadget").

## Packages

`tools/make-linux-packages [app] [server] [ARCH...]` builds every package on this Mac, for x86_64 and arm64, into `target/linux-packages/`. Its header comment gives the variables and the tools that it needs. The packages need no repository. The user installs a downloaded package with the installer of the system (a double click; on Debian 12, `apt`) and installs a new version over the old one.

| Package | Content |
|---|---|
| `readwyn_<version>-1_<arch>.deb`, `readwyn-<version>-1.<arch>.rpm` | The desktop app `/usr/bin/readwyn`, the command-line program `/usr/bin/readwyn-cli` (`docs/engine/cli.md`), ONNX Runtime and `espeak-ng` for listening, the menu entry, the AppStream metadata, the MIME package, the udev rule of the MTP e-readers, the icon, and the licences. The `assets` of `crates/ryn-app/Cargo.toml` give each file and its place. |
| `readwyn-server_<version>-1_<arch>.deb`, `readwyn-server-<version>-1.<arch>.rpm`, `readwyn-server-<version>-<arch>.tar.gz` | The headless server (`docs/engine/server.md`, "The headless server"). |

- deb and rpm are the formats that install out of the box on most Linux desktops: in 2026-10 about 76 % of the Linux desktops and about 93 % of the arm64 Linux desktops, with no setup. Flatpak, Snap, and AppImage are not made.
- The app package requires the libraries that the app links against (xkbcommon, xcb, fontconfig, freetype, the Vulkan loader, the Wayland client libraries, ALSA) and DejaVu Sans Mono. It carries its own `espeak-ng` program at `/usr/lib/readwyn/espeak-ng`, which listening runs as a separate program, and no espeak-ng data: the data comes with each download of voices (`docs/reading/listening.md`, "Text to sounds"). The `espeak-ng-data` of Ubuntu and Debian has no Mandarin. DejaVu Sans Mono is the monospace face of code in the reader and of the command in the pairing hint (Menlo on macOS). The app package recommends speech-dispatcher and the Mesa Vulkan drivers. It bundles no GPU driver, no Secret Service, and no speech service.
- "A book file from the file manager" gives the menu entry. "Windows" gives the app ID of the windows.
- The menu entry and the AppStream metadata are in each language of the app. `tools/make-linux-packages` writes them with `tools/language-declarations` from the templates of `linux/app/` (`stage_menu_entry`). The launcher and the software centre then show the name and the line of the app in the language of the system. Check in the Linux VM: install the package, log in with a locale of a translated language, and read the line of the app in the launcher. `grep "\[ta\]" /usr/share/applications/com.readwyn.Readwyn.desktop` lists the Tamil keys. `docs/ui/text.md`, "The declarations to the systems", gives the rules and the locales of each folder.
- The open and save dialogs of the app belong to the desktop portal or to GTK, other processes, and are in the language of the desktop.
- A removal of a package removes the program, the menu entry, and the icons. The libraries and the settings of the users stay in their home folders. An autostart entry of the background server (`~/.config/autostart/com.readwyn.Readwyn.server.desktop`) stays too. It does nothing without the program.
- On Ubuntu 24.04 and 22.04, a double click on a `.deb` opens it in App Center (the snap `snap-store`), which installs it after a warning about a package from outside App Center. App Center does not install a newer local package over an installed one: it shows "Installed" for the name. The user installs a new version with `sudo apt install ./readwyn_<version>-1_<arch>.deb`, which replaces the old version and keeps the libraries and the settings. The download page says so.
- On Debian 12 with GNOME, a double click on a `.deb` opens it in Archive Manager: Debian sets it as the default in `/usr/share/applications/gnome-mimeapps.list`. Software (GNOME Software 43) is under Open With › Software Install, but it opens no local package, also no package of Debian (checked with `hello`). Its window shows the start page, and nothing more. The user installs with `sudo apt install ./readwyn_<version>-1_<arch>.deb`. The download page says so.
- On an arm64 system that has the `amd64` architecture of apt, App Center also installs the x86_64 package. The program then runs through the x86_64 emulation of the system (Rosetta in the VMs).
