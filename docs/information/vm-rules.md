# VMs, leases, and the Linux VM of the build server

Read this file if you use a VM or a work container of any system: it gives the rules of the owner, the leases, the work containers, and the desktop VM of `tools/readwyn-linux box`.

Readwyn runs its app, its captures, and its platform tests in VMs and work containers, not on the host. Four scripts in `tools/` are the entries:

- `tools/readwyn-vm`: the macOS VM (tart, `readwyn-vm`).
- `tools/readwyn-linux`: the Linux VMs (tart, `readwyn-linux` and `readwyn-gnome`). `tools/readwyn-linux box` uses a work container and the desktop VM of the build server through Incus; its driver is `tools/linux-driver/src/main.rs`.
- `tools/readwyn-windows`: the Windows builds in a work container and the Windows VMs; its driver is `tools/windows-driver/src/main.rs`.
- `tools/readwyn-linux-desktop`: tart desktop VMs of other Linux systems, for the packages.

The host is the computer that runs these scripts. The guest is the system inside a VM.

The drivers share `tools/incus`. `tools/vnc` (`ryn-vnc`) does the captures and the input, `tools/ax-probe` reads the accessibility tree on macOS, `tools/capture-diff` compares captures, and `tools/mtp-gadget` acts as an MTP e-reader. The strangers are agents that use the app in a VM as new users (`tools/linux-driver/src/strangers.rs`).

The other files of the VMs:

- `docs/information/vm-macos.md`: the macOS VM.
- `docs/information/linux.md`, "The Linux VMs of tart".
- `docs/information/windows.md`, "The Windows VMs".
- `docs/information/interface.md`, "Check a UI change": how to capture and to judge a capture.
- `docs/information/kindle.md`, "The MTP gadget".
- `docs/information/journeys.md`, "The strangers".

## Rules of the owner and of the host

- Never start the app, or another program that opens a window or takes the keyboard focus, on the host. Run it in a VM with `tools/readwyn-vm`, `tools/readwyn-linux`, or `tools/readwyn-windows`. `tools/agent-guard` stops only some cases (synthetic input, the window variables, `perf`, `read_capture`), not a start of the app itself.
- Never give `--net-bridged` to a tart VM (`READWYN_VM_NET`): it puts a guest with SSH and a known password on the home network. If one VM must reach another, use `tools/readwyn-vm relay PORT`. The Softnet option in the comment of `start_vm` also works, but it needs root on the host.
- If the owner says "do not use macOS", run `dc-lease close readwyn-macos --now REASON` as a background task, and give the owner the last line of its output. For another system, close its pool in the same way. Only the owner decides when `dc-lease open POOL` runs.
- If a command of a pool ends with exit status 69, run `dc-lease status POOL`. If the output has a `closed since` line, the owner closed the pool: do not retry and do not wait. Report each part that did not run as "the owner closed the macOS VM", or name the other pool. This rule holds for agents and for the tools.
- If the disk of the Mac fills while a tart VM runs, a macOS VM can be damaged so that it never boots again (black screen, `tart exec` never answers). A Linux VM gets a read-only root, which a restart repairs, and its new files can be incomplete. Check `df -h .` before a long job, and stop the VMs if the disk gets full.

## Leases

- Use a pool instance (a work container, a desktop VM, a Windows VM, the speech VM, or the macOS VM) only under a lease of `dc-lease`. The wrappers `tools/readwyn-windows`, `tools/readwyn-linux box`, `tools/readwyn-linux speech`, and `tools/readwyn-vm` take the lease. A direct `incus` or `tart` command takes none. If `dc-lease` is not on the `PATH`, a wrapper runs without a lease and without a warning. No check catches this.
- Never stop, remove, or delete a VM or a container that another session or checkout holds under a lease. `dc-lease status` names the holders. Do not create a new Incus instance or tart VM for work that a pool of `dc-lease` does.
- Give each session its own git worktree before it uses a VM or a work container. `dc-lease` identifies a holder by its checkout, so two sessions in one checkout get the same instance and can disturb each other.
- Start each `tools/readwyn-linux box` command as a background task. If other sessions hold all work containers, `dc-lease` puts the command in a queue, and a foreground command blocks the session until a slot is free.
- `dc-lease` frees a work container of the pool `readwyn-linux` 1 hour after the last command of its checkout. Within that hour, the next `box` command finds the same container with its warm `target`. `dc-lease` frees a VM 10 minutes after the last command. If a wrapper waits in the queue, do work that does not need the instance.
- `dc-lease` stops a desktop VM of the build server 2 minutes after its lease ends. If another checkout gets the VM, `dc-lease` first restores the snapshot `clean`, so every app, setting, and file in the VM is lost. Copy the results out before the lease ends. A stopped VM in the pool is not a fault: the next driver command starts it.
- If a work container goes to another checkout, `dc-lease` restores its snapshot `warm`, and the files of the last holder are gone. `warm` is a build of `origin/main` that the build server renews each night in a template, with the commands of `tools/readwyn-windows linux` and `tools/readwyn-linux box`. If the same checkout takes its container again, its files and its `target` are still there.
- Never reuse the name of a work container from an earlier run in a direct `incus` command. A new lease of the pool `readwyn-linux` can give another container, and the old one can belong to another session. Read the current name from `dc-lease status`.

## Work containers and `incus`

- A cargo command that compiles in a work container first waits for a build slot of the build server, also if the checkout already holds the lease of the container. A long wait before the first compile is thus no fault. An ephemeral Incus container of the profile `sandbox` needs no lease and no build slot.
- `incus exec` can cut off the last lines of the output of a command that ends quickly. Do not judge a job by that output: let the job write a log file in the instance, and get the file with `incus file pull`.
- In a script, give `incus exec` and `incus storage volume create` the input `< /dev/null`. If their standard input is not a terminal, they read it to its end: the call can wait without end, or take the input of the script around it.
- `tools/readwyn-windows linux sync` deletes only files that its list `/work/readwyn.sums` names. A file that another checkout put into the work container by another way stays, and `cargo test --workspace` compiles it. If a build fails in a file that your checkout does not have, your change is not the cause. Name the tracked test targets (`-p CRATE --test NAME`), or use `tools/readwyn-linux box cargo`, whose rsync runs with `--delete`.
- The work container keeps the Rust version of its last setup, and no command compares it with the Rust of the machine that runs the driver. If you update Rust on that machine, run `tools/readwyn-windows linux setup` again. If you do not, clippy can give different lints in the container and on that machine.
- The owner approved two downloads for `tools/readwyn-windows linux setup`: the image `images:ubuntu/24.04` and Rust from `sh.rustup.rs`.
- If tests in a work container fail with "espeak-ng does not start", first suspect an old `warm` snapshot, not the code. A container gets a change of its template only at a refresh by `dc-lease`. A slot that is leased during the refresh keeps the older snapshot until the next refresh.
- If the tests of `ryn-convert` hang in a work container, check that `java` exists there: an old snapshot can lack it, and also `.tools/epubcheck-5.4.0` and `target/ryn-convert-cache`. The panic of a check without `java` never frees its slot in `with_slot` (`crates/ryn-convert/tests/support/mod.rs`), so the other tests wait for ever. Exclude `ryn-convert` there, and run its tests on the Mac with the tools of `tools/fetch-tools`.

## The desktop VM of the build server

`readwyn-linux-desktop` and its copies have 8 vCPU, 8 GiB, and a 30 GiB root disk (`VM_SIZE` in `tools/linux-driver/src/main.rs`).

- The first start of the app with `tools/readwyn-linux box run` shows a system dialog for the password of a new keyring. Type `readwyn` in both fields and press Enter. After a restart of the VM, the dialog "Authentication required" asks for the same password.
- The first click of `tools/readwyn-linux box do` after a pause can have no effect, and `box shot` can show an old frame. Click an empty place of the window first, and compare the clock of the top bar. If the frames stay old, run `tools/readwyn-linux box exec 'systemctl restart readwyn-vnc'`.
- The Settings window can open behind the main window. If Settings does not show after a click, click a visible part of its window: the VM has no tool that raises a window.
