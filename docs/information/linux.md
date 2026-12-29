# Linux: the app, its packages, and the tart VMs

Read this file if you change the code or the packages of Readwyn for Linux, or use a Linux VM of tart (`tools/readwyn-linux` without `box`, `tools/readwyn-linux-desktop`).

The Linux app is the same GPUI app as on the other systems. Its own code stands under `cfg(target_os = "linux")` in the shared crates. Start with these files:

- `crates/ryn-app/src/agent_linux.rs`: the background server, its tray icon, and its notifications.
- `crates/ryn-ui/src/chrome.rs`: the window controls that the app draws.
- `crates/ryn-speech/src/linux.rs`: speech.
- `crates/ryn-platform/src/updates.rs`: the check for a new version.
- `linux/app/`: the menu entry, the AppStream metadata, and the udev rule of the desktop app. `linux/server/`: the unit and the package scripts of the headless server.
- `tools/make-linux-packages`: the deb, rpm, and tar packages. The manifests of the packages are in `crates/ryn-app/Cargo.toml` and `crates/ryn-headless/Cargo.toml`.

The boards are `design/quire/Linux*.dc.html`.

Before you use a VM, read `docs/information/vm-rules.md`.

## Limits of a change for Linux

- Linux work must leave the Mac app as it is: its features, its screens, and its measured performance.
- A Linux feature uses only freedesktop standards and services that every major desktop has, on Wayland and on X11, not those of one distribution or one desktop. If the service is missing, the feature says so, and the rest of the app works. Speech is the exception: without speech-dispatcher, the speak button does nothing.
- The desktop portal (another process) draws the open and save dialogs in the language of the desktop. The language declarations of the package (`tools/language-declarations`) do not change that. A dialog in another language than Readwyn is thus no fault.

## Build the packages

- Do not set `CARGO_TARGET_DIR` for `tools/make-linux-packages`. The build then writes to the other folder, but the script copies the server binary for the tar file from `target/<triple>/release/` of the repository. The script fails after the long build with "No such file or directory".

## Check the packages

- Check the Linux app packages for arm64 and for x86_64 on four tart VMs. `tools/readwyn-linux-desktop VM SYSTEM` makes a VM, but it does not give these names.
  - `readwyn-gnome`: Ubuntu 24.04 LTS with GNOME, the reference system.
  - `readwyn-jammy`: Ubuntu 22.04 LTS with GNOME.
  - `readwyn-debian`: Debian 12 with GNOME.
  - `readwyn-fedora`: Fedora with KDE Plasma.
- Keep Fedora with KDE Plasma in the package checks. It is the only checked system without Debian packages and without GNOME, so it proves that Readwyn needs no particular distribution or desktop.
- No script does the full check of a Linux app package. Do these steps in each of these VMs:
  1. Open the package from the file manager (over VNC, press Return on the selected file), and install it with the graphical installer. On Debian 12, install it with `apt`.
  2. Find Readwyn with its icon in the app menu, start it there, and open a book.
  3. Remove the package. The check passes if the program, the menu entry, and the icons are gone, and `settings.json`, `libraries.json`, and the library folders remain.
- An arm64 Fedora VM cannot install the x86_64 rpm beside its own packages. Install it into a separate root:
  1. Run `dnf --installroot=/var/lib/readwyn-x86 --forcearch=x86_64 --releasever=<release> install ./readwyn-<version>-1.x86_64.rpm mesa-vulkan-drivers`.
  2. Bind `/proc`, `/sys`, `/dev`, `/run`, `/home`, and `/tmp` into the root.
  3. Start Readwyn with `chroot` through Rosetta in the Plasma session of the guest user.
  4. Remove the package with `dnf remove --no-autoremove`.
  5. Check Discover with the arm64 rpm only.
- Fedora registers qemu for x86_64 programs (`qemu-x86_64` in `binfmt_misc`), and `tools/readwyn-linux-desktop` sets up no Rosetta in the Fedora VM. To run a program through Rosetta there, write 0 to that entry and register Rosetta for the run. Run `systemctl restart systemd-binfmt` afterwards to restore qemu.
- If you bind `/proc`, `/sys`, `/dev`, or `/run` of a Linux VM into an install root with `mount --rbind`, run `mount --make-rslave` on each bind before `umount -R`. Without it, the unmount also removes `/proc/sys/fs/binfmt_misc` of the VM, and programs of the other architecture no longer start.

## The Linux VMs of tart

- The overlay of the guest of `tools/readwyn-linux` keeps the empty folders of an earlier checkout, so an empty `.tools/library3d/` can hide the `.tools` link of a worktree. Tests of `ryn-scene3d` (`tests/checks/dressing.rs`, `tests/checks/realism.rs`) then fail because the models are missing. Copy the models into `.tools/library3d/` of the checkout inside the guest, not to the target of the link. The guest must then have the 58 `.gltf` files of `tools/fetch-library3d-assets`.
- The default runs of `tools/readwyn-linux 3d-runs` include 60,000 books, which exhaust the default 8 GB of the VM `readwyn-linux`, and the guest hangs. Before these runs, stop the VM and run `tart set readwyn-linux --memory 14336`. After them, set the memory back to 8192.
- If a command that `tools/readwyn-linux run` starts calls `xdg-open`, put a `sleep` after the call. `systemd-run` ends the unit when its first process ends, and the default kill mode then ends the app that `xdg-open` started. `tools/readwyn-linux box run` does not need the `sleep`: its unit has `KillMode=process`.
- `tools/readwyn-linux-desktop` turns Wayland on, but `tools/readwyn-linux capture` needs an X11 session. Before a capture in `readwyn-gnome`, set `WaylandEnable=false` in `/etc/gdm3/custom.conf`, run `sync`, and restart `gdm3`. Set it to `true` again before a check on Wayland.
- In `readwyn-gnome` the app reduces motion by default: GNOME Shell turns animations off there (no GPU, a VNC screen). The settings portal, which `crates/ryn-ui/src/motion.rs` reads, then gives `enable-animations` false, although `gsettings` still says true. Do not use `gsettings` to find the value that the app gets.
- After `readwyn-gnome` starts, the GNOME overview can stay open and leave no window with the focus, so keys reach no app and Orca stays silent about Readwyn. Escape, Alt+Tab, or a restart of the app does not always repair it. Before a check with keys, compare `xprop -root _NET_ACTIVE_WINDOW` with the Readwyn window in `xwininfo -root -tree`; `0x0` means that no window is active.
- If the background server in `readwyn-gnome` never listens, suspect a locked login keyring: the server waits for a password dialog before it can store its key. An empty `login.keyring` or many `login_<n>.keyring` files confirm it. Run these steps through `tools/readwyn-linux run`, each with its own `READWYN_RUN_UNIT`:
  1. Stop the app, and move each `login*.keyring` aside.
  2. Stop the socket and the service of `gnome-keyring-daemon`.
  3. Start an unlocked daemon as `KEYRING_START` of `tools/journeys/src/desktop/linux.rs` does, but with the password `readwyn`.
  4. Start the server last.
- A crash in a shader that lavapipe compiled is a segmentation fault without a Rust backtrace, and `gdb` cannot run a test binary in the arm64 guest (an SVE error). Set `ulimit -c unlimited` and `kernel.core_pattern`, then read the core with `gdb -batch -ex "thread apply all bt" BINARY CORE`. The crashed thread belongs to `libvulkan_lvp.so`; the thread that waits for it names the pass or the kernel. Then remove parts of the shader until you find the statement.
