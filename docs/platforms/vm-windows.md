# Windows builds and Windows VMs

This document gives the rules and the known traps of the Windows builds in a Linux work container and of the Windows VMs of the build server. `USAGE` of `tools/windows-driver/src/main.rs` gives the commands of `tools/readwyn-windows`, and the comment of each module of `tools/windows-driver/src/` gives how its step works. The Linux driver (`tools/linux-driver`) and this driver share the calls of the `incus` client in `tools/incus` (`ryn-incus`).

## The instances

- The image `windows-11` of the server is an evaluation of Windows 11 Enterprise. An evaluation is valid for 90 days from its activation. Each VM is therefore made again from a script (`fresh`), never repaired by hand.
- A VM has no GPU. GPUI draws with WARP, the software renderer of DirectX 12, and so does the 3D library. The frame times of Windows are not measured.
- A VM has a sound device whose sound goes nowhere. The device plays in real time, so a speech ends by itself. No sound reaches the host.

## Builds on Linux

`tools/windows-driver/src/xwin.rs` gives the toolchain of the Windows builds, their target folders, and their environment (`CL` for a program that calls `clang-cl` itself, for example `espeak-build windows`).

## The copy into the VM

The copy sends the outputs of the writers of MOBI files and of epubcheck from `target/ryn-convert-cache` of the checkout. Only the Mac has these tools: run `cargo test -p ryn-convert` on the Mac before a Windows test run, as for Linux.

## Test runs

`test` builds the test binaries in the container and runs them in the VM as a job of `SYSTEM`. The module comment of `tools/windows-driver/src/wintest.rs`, `NEEDS_CARGO`, `VERDICT`, `verdict`, and `NOT_IN_A_RUN` give the rules of a run.

- The VM has no `7zz` unless someone installs it: then the eight tests of CB7 files of `ryn-formats` fail.

## The shaders of GPUI

`tools/windows-driver/src/shaders.rs` and `vendor/gpui/READWYN.md`, "The shaders of Windows in a build on Linux", give how `shaders` makes the output of `fxc.exe`. After `shaders`, `tools/readwyn-windows build --release -p gpui` gives no error.

## The pools

The Windows VMs are the pool `readwyn-windows` of the lease tool `dc-lease`, and the work containers are the pool `readwyn-linux` (`docs/platforms/vm-linux.md`, "The build server: the connection and the leases"). `main::missing_pools` gives the pools that each command leases, and `tools/windows-driver/src/lease.rs` gives what the driver clears for a new holder.

- The lease tool stops a VM 2 minutes after its lease ends. The driver starts it again when a command needs it: a stopped VM is a normal state of the pool.

## Known traps

The comments of the code hold these traps: the agent runs as `SYSTEM` and `param()` and the prelude (`PRELUDE` of `tools/windows-driver/src/ps.rs`), a native program and stderr (`ps::step`), the name of a VM in `incus list` (`Incus::instance` of `tools/incus/src/lib.rs`), a long exec (the module comment of `tools/windows-driver/src/job.rs`, `Incus::ps`), a capture that stopped on the host (`start_script` of `tools/windows-driver/src/capture.rs`), two runs of the driver at one time (`send::Copy`, `Incus::ps`), `clang-cl` and a path of Linux (`espeak_build::compile_args`), `tar.exe` and folders (`send::folders`), a silent agent (`Incus::exec`, `Incus::ps`, `job::run_resumable`), extended keys (`actions::is_extended` of `tools/win-session`), another local user (the module comment of `crates/ryn-protocol/tests/other_user.rs`), a test binary without the manifest (the module comment of `crates/ryn-ui/build.rs`), and a VM after a Windows seat (the module comment and `hide_script` of `tools/windows-driver/src/strangers.rs`).

- **The toolchain:** a newer toolchain can give lints that the Mac does not give. The container builds with the Rust of its setup, which `linux setup` gives the version of the machine of the driver. After an update of Rust on the Mac, run `tools/readwyn-windows linux setup`.
- **The desktop session:** a process of the agent has no visible desktop, and its windows do not show. `run` runs its command in the desktop session of the user `readwyn`, from an ASCII file that `cmd.exe` runs: `cmd.exe` changes `%`, `"`, and a `\` before a quote. Send such a text to the session with `do typehex`, not with `type`.
- **Edge as `SYSTEM`:** headless Edge ends with the code 1002 when it runs as `SYSTEM`, the user of `incus exec`. Run it in the desktop session of the VM. Edge leaves processes behind after the screenshot: wait for the PNG, not for Edge.
- **A task that still runs:** `Start-ScheduledTask` does not start a task that still runs. Stop the task first.
- **`,` and `+` in PowerShell:** `@('a', 'b' + 'c')` is the array `a`, `b`, `c`: the comma binds before `+`. Put a concatenation in an array in parentheses.
- **A folder as a file:** `File::open` of a folder fails on Windows with "Access is denied" (os error 5). NTFS journals the change of a name itself, so a sync of a folder is not necessary. A program that changes the time of a folder opens it with `FILE_FLAG_BACKUP_SEMANTICS` and `FILE_WRITE_ATTRIBUTES` (`tools/linux-sysroot`).
- **The memory of the server:** the server runs the instances of other work too. When its memory runs out, it restarts a VM from outside the guest: a long `incus file push` then fails with "connection lost" or "VM agent isn't currently running". If a long run ends early without a test result, look at `incus info` of the VM for a new start time first.
- **The tests that draw on the GPU:** the 3D crates draw with WARP in the VM and take hours; with them, a run of the whole workspace takes more than two hours. `test` leaves them out. Run them only when a change needs them, each crate on its own (`test -p ryn-render3d`), once at the end of a piece of work, and never in the Linux container. The tests `crates/ryn-ui-layout/tests/checks/library3d.rs` draw with the renderer too: in the VM they fail with "Not enough memory left" of `Device::create_texture`. They belong to the same run at the end.
- **The Visual C++ runtime:** the image has no Visual C++ runtime (`vcruntime140.dll`), so a program of the container does not start in a new VM, without a message. The package needs none: the app gets it from the framework `Microsoft.VCLibs.140.00.UWPDesktop`, which the image has (14.0.33728, x64 and x86). The window tests and the captures need `vcredist` first. A check of the package uses a VM after `fresh`, without the runtime: `fresh`, then `package --test`, then `package-test`.
- **A long exec:** an `incus exec` of an hour can end with "Lost connection to the event listener" or "tls: bad record MAC" while the command in the VM goes on. The long commands therefore run their script as a job (`tools/windows-driver/src/job.rs`, `linux::job_start`).
- **A capture that stopped on the host:** a stop of `tools/readwyn-windows capture` on the host (the end of a background task) does not stop `ryn-win-session` and its capture binary in the desktop session of the VM: they go on with the screens of their batch, and a new run then gets no CONTENT line. `start_script` of `tools/windows-driver/src/capture.rs` gives the cure.
- **A silent agent:** during long test runs the agent of a Windows VM can stop answering, and an `incus exec` then hangs without an end. A silent agent comes back only with a new start of the VM. `Incus::exec` and `Incus::ps` of `tools/windows-driver/src/incus.rs`, and `job::run_resumable`, give how the driver goes on.
- **Two leases and `DC_LEASE_SLOT`:** each `dc-lease run` sets `DC_LEASE_SLOT` to its own slot, so under two leases it names the inner one. Name an instance by the variable of its pool: `READWYN_LINUX_CHECK` or `READWYN_WIN_VM`.
- **A backtrace without names:** the `.pdb` files stay in the container, so a backtrace in the VM gives `<unknown>` for the frames of the program. A test must not find a function by its name in a backtrace.
- **The path of a source file:** `file!()` and the location of a panic hold the path as the compiler took it: with `/` in a build on Linux, with `\` in a build on Windows. A test compares with `file!()`, not with a path that it writes with `MAIN_SEPARATOR` (`crates/ryn-platform/src/crash_tests.rs`).
- **The timing tests:** the Windows runs use `cargo test`, so a test with a budget of time holds it on the clock too (`docs/build-and-test.md`, "Tests with a time budget"). Such a test passes alone but can miss its budget when many test threads share the vCPUs of the VM, which the other instances of the server share too. If such a test fails, run it again alone (`-- --test-threads=1 NAME`) before you look for slow code.
- **The EPUB cache misses:** the conversion tests take the results of `epubcheck` and of the writers of MOBI files from the cache of the Mac. A key that differs between the two systems sends a test to a tool that the VM does not have ("epubcheck.jar is missing"). Set `RYN_EPUBCHECK_COPIES=FOLDER` in both systems, run the same test, and compare the copies byte by byte (`docs/platforms/windows.md`, "Builds").
- **A screen reader in the VM:** start NVDA in the desktop session with a debug log, `run powershell -Command "Start-Process 'C:\Program Files\NVDA\nvda.exe' -ArgumentList '--log-file=C:\work\nvda.log','--log-level=10'"`, and read the lines "Speaking [" of the log with `exec`. NVDA says nothing that a check can read without the log. Stop NVDA before Narrator starts. Narrator keeps no log: check its focus box in a shot. Close the welcome dialog of each first, and click the button of the app in the taskbar: the buttons of the taskbar move when a dialog closes.
- **A VM after `fresh`:** Windows ends the first start of a new VM with a restart of its own. `testvm::settle` gives the restart and how `fresh` waits for it.
- **`package-test` and the install:** a package installs for a user, so `exec` (as `SYSTEM`) fails with a `DeploymentError`. After `package-test`, install the `-test.msix` in the desktop session: a double click, or `run powershell -Command "Add-AppxPackage -Path C:\work\package\Readwyn_<version>_x64-test.msix"`.
- **The packaged app:** the program of a package does not start by its path. Start it with `run powershell -Command "Start-Process 'shell:AppsFolder\Readwyn.Readwyn_5t6v0kzr92gze!Readwyn'"` (the test publisher), from the Start menu, or by a file. `run cmd /c start "" explorer.exe "shell:AppsFolder\…!Readwyn"` also opens Explorer on Documents over the app. The package of the same version installs again only after `Remove-AppxPackage`; the data in `%LOCALAPPDATA%\Readwyn` stays. A newer package does not install while the background server of the old one runs: `Add-AppxPackage` ends with a `DeploymentError`. Stop the processes `readwyn` first, or give `-ForceApplicationShutdown`.
- **Sound in a VM:** a test that plays sound runs in the desktop session of the VM, as the app does. Build it with `test -p <crate> --test <name> --no-run`, copy it with `push-test debug/deps/<name>-<hash>.exe`, install the runtime with `vcredist`, then `run C:\var\target-windows\x86_64-pc-windows-msvc\debug\deps\<name>-<hash>.exe --ignored`. The voices of Windows (`ryn-speech`) work as `SYSTEM` too: the silent tests run in the job of `test`. The sound of a VM stays on the server.
- **Another local user:** run `crates/ryn-protocol/tests/other_user.rs` (ignored) as its module comment says.
- **A test binary without the manifest:** each test binary that links GPUI needs the resources of `readwyn.exe` (`crates/ryn-ui/build.rs`, `crates/ryn-app/build.rs`). To find an entry point that is not found, list the imports of the binary with `llvm-objdump -p` in the container, and look up each one with `GetProcAddress` in the VM.
- **The screen of a VM:** a new VM has a screen of 1280 × 800 (the VirtIO GPU DOD controller). A window of 1280 × 800 does not fit beside the taskbar. For a check by hand, set a larger screen with `do display WIDTH HEIGHT`.
- **A VM after a Windows seat:** the `cd` of each `run` fails until `free` (`hide_script` of `tools/windows-driver/src/strangers.rs`). `strangers free CODE` takes back the deny and the hosts lines; `fresh` makes the VM new (`docs/platforms/vm-linux.md`, "A Windows seat").
- **The app in a shot:** a window of the installed app (left from a check of the package) covers the other windows, and a shot shows that window. Stop the processes `readwyn` of the VM before a shot by hand.

## Kobo and Kindle

`tools/windows-driver/src/devices.rs` gives how `kobo` and `kindle` make and attach the volumes.

- Windows sees the clone as a fixed drive on the USB bus (the USB disk of QEMU does not say "removable"), with a drive letter and the label of the image. The app takes such a drive as it takes a removable one (`docs/platforms/windows.md`, "The platform services").
- **The Kobo image has no partition table:** `~/kobo/kobo.img` is a FAT32 file system from sector 0 (a "superfloppy"). macOS and Linux mount it. Windows reads the boot sector as an MBR without partitions and mounts nothing on the USB disk of the VM, so the app shows no device. The Windows volume `readwyn-kobo-mbr` therefore puts an MBR in front of the image (`tools/windows-driver/src/devices.rs`), and the volume `readwyn-kobo` holds the bare image. A Kobo itself gives Windows a disk with a partition table, and the Kindle image has an MBR and mounts.

## The MTP gadget over USB/IP

The Windows check of an e-reader that connects over MTP uses the USB gadget of the Linux desktop VM (`docs/platforms/vm-linux.md`, "The MTP gadget"). The Linux VM exports the gadget over USB/IP, and the Windows VM attaches it. Windows then finds the device through its own MTP stack, the Windows Portable Devices (WPD).

1. In the Linux desktop VM: `tools/mtp-gadget/vm up kindle DIR --export` (or `tolino`). `incus info` of the Linux VM gives its address on the network of the server.
2. In the Windows VM: install the USB/IP client usbip-win2 (https://github.com/vadimgrn/usbip-win2, release `v.0.9.8.1`, `USBip-0.9.8.1-x64.exe`) with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`, then restart the VM. Its drivers are attestation-signed by Microsoft, so the VM keeps Secure Boot and needs no test signing.
3. In the Windows VM: `"C:\Program Files\USBip\usbip.exe" attach -r <address of the Linux VM> -b usbip-vudc.0`. `usbip.exe detach --all` unplugs it.

After the attach, `Get-PnpDevice` gives `Kindle`, class `WPD`, status `OK`, instance `USB\VID_1949&PID_9981\READWYN-TEST`. A VM made again with `fresh` has no usbip-win2: install it again.

- **A restart of the Linux VM:** the gadget goes away. Run `up ... --export` again. Until the Linux VM has its address, the attach fails with "A connection attempt failed".
- **A second attach:** usbip-win2 can attach the device again on its own when the export comes back. An attach after that fails with "Device busy (already exported)". `Get-PnpDevice` shows whether the device is there.
- **The library of the app:** `ryn-check import` makes a new library (`CalibreLib`), and the app opens on "My library". Switch to the new library in the switcher of the sidebar.

## The Linux check container

A part of the Windows work changes shared code (the gates of the systems, the default variants of `locales/`). So each part ends with the check that Linux still builds, lints without a warning, and passes the tests of its crates. A Linux work container of the build server (the pool `readwyn-linux`) runs this check, so the Mac does not. `tools/readwyn-windows linux ...` runs it. The owner approved the downloads of its setup: the image `images:ubuntu/24.04` and Rust from `sh.rustup.rs`.

- The container is x86_64 and has no display. The tests of the desktop crates and of the 3D crates stay in the Linux VMs of the Mac (`docs/platforms/vm-linux.md`). `SKIPPED_IN_THE_CONTAINER` of `tools/windows-driver/src/linux.rs` gives the tests that the container cannot run, with the reasons.
- Known trap: a sync removes only the files that the checkout sent before and no longer has. A file that another holder left in the tree (for example a test file of another branch) stays, and `cargo test --workspace` builds it. If a build fails in a file that the checkout does not have, the failure is not of the checkout: name the test targets that git tracks (`-p CRATE --test NAME`) instead of the whole workspace.
- A cargo command that compiles takes a build slot of the server first (`docs/process.md`, "Work"). If every slot is in use, it prints "every build slot of the server is in use; waiting" and waits.
