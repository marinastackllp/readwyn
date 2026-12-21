# The macOS tart VMs

This document gives the rules, the known traps, and the verification habits of Readwyn in a macOS tart VM.

## Why the guest runs the app

`docs/platforms/vm-linux.md`, "The build server: the connection and the leases", states the rules. Synthetic input on the host goes to the app that is in front. Input sent over VNC reaches only the guest. The toolchain and the build cache are on the host.

## Wrapper script

`tools/readwyn-vm` gives its subcommands in its `case` labels and its usage line. The comment of each subcommand gives what it does, its defaults, and its variables. `ryn-vm-relay` (`tools/vm-relay/src/main.rs`) and `ryn-ax-probe` (`tools/ax-probe/src/main.rs`) give their commands in their module comments.

- The VM `readwyn-vm` is the one slot of the pool `readwyn-macos` of `dc-lease`. A second session waits until the lease is free: 10 minutes after the last command of the holder, or after `dc-lease release readwyn-macos`. One hold lasts 20 minutes at most, except a build and the tests `rest` of `tools/repair` (1 hour, the owner, 2026-12-21): split a longer job; release the lease between parts.
- Wrap a direct call of `ryn-vnc` in `timeout`.
- `test` judges the log of each binary with `ryn-test-log target` (`docs/build-and-test.md`, "Checks that ran nothing"). On a GPU that is not the paravirtual Metal driver of a VM, the tests of the driver of `frame_commands` skip, and the skip fails the run.
- The Readwyn server checks use Mac A (`readwyn-vm`) and Mac B (`READWYN_VM=readwyn-vm-b`), each with 6 GB (`READWYN_VM_MEMORY=6144`). Mac B is a clone of `readwyn-vm`: make it again before such a check.

## The disk of the VM

The data volume of `readwyn-vm` has 181 GiB. A target folder uses 5 GiB (`cargo +1.97.0 clippy -p ryn-app --all-targets`) to 27 GiB (the workspace and its tests). The simulator runtimes of Xcode use 30 GiB, and each journeys tree about 6 GiB. Before a build, the tool that builds removes the folders that a session leaves: `ryn_land::macos::space` gives the rungs of the cleanup and the rule of a stale journeys tree.

- Keep the folders of the tools: `~/journeys` (`ryn-journeys`) and `~/readwyn-perf` (`perf-libraries`).
- A build through `orchard ssh` uses only `~/readwyn-check/tree`, `CARGO_TARGET_DIR=~/readwyn-check/target`, and `CARGO_INCREMENTAL=0`, as `ryn_land::macos::build_script` does (`ryn_land::macos::CLIPPY`, then `ryn_land::macos::BUILD_APP`, which adds 3.4 GiB to the target folder). Replace the tree at each send, and unpack it with `tar -xmf -`: with the times of the commit, cargo can skip changed files.
- The limit of the free space is `MIN_FREE_GIB` of `tools/land-tool/src/lib.rs`: 30 GiB. If the VM has less, `tools/land`, `ryn-journeys`, and `tools/repair` run the cleanup under their lease, and build only if it gives the limit. The note of the macOS check of a landing names what the cleanup removed. `tools/land macos-space` runs the cleanup by hand.
- If the cleanup leaves less than the limit free, no build runs. The message names the largest folders, and the repair run gives the finding `macos-disk-full-macos-not-run`. Only the owner removes another folder (a simulator runtime, `~/flutter`, `~/android-sdk`). Report the message.
- The cleanup runs only in the VM. Each script of the cleanup checks first that no cargo process runs it (a test with a stand-in `orchard`), that the system is macOS, that `kern.hv_vmm_present` is 1, that the marker `/etc/ryn-journeys-vm` is there, and that the user is `admin` with the home `/Users/admin`. If one check fails, the cleanup removes nothing, no build runs, and the note says `the cleanup of the macOS VM refused to run` with the reason.
- A new or rebuilt VM needs the marker before its first build: `sudo sh -c "printf '%s\n' 'A VM of the Readwyn journeys (tools/journeys). The guest refuses to run without this file.' > /etc/ryn-journeys-vm"` (the text of `tools/journeys/src/vm.rs`). The install of the journeys writes it too, but only after the cleanup of its build.

## The VNC client

`tools/vnc/src/cli.rs` gives the commands of `ryn-vnc`, `tools/vnc/src/actions.rs` the actions, `tools/vnc/src/keys.rs` the key names and the modifiers of the tart VNC server, and `tools/vnc/src/rfb.rs` how the client reads the updates of the server and a new connection.

- **A black screen:** the VNC server of a Linux guest can send one black frame and no update after it, also over a held connection. A restart of gdm3 repairs it.

## Deploy pattern

Do not copy binaries through the `--dir` share. After a rebuild, the share can report a stale file length. The copied binary is then truncated, its signature is invalid, and the kernel kills it at launch. A read-only `--dir` share is fine for source and fixtures.

## Known traps

In this section, the background server is the process `readwyn --server` (`docs/engine/server.md`, "The background server"). The agent is the launchd job `com.readwyn.Readwyn.agent` that starts this process from the bundle. To stop the background server, stop the agent with `launchctl bootout`.

### The VM and the host

- **Sound:** `tart run` plays the sound of the guest on the speakers of the host. A check that needs a sound device in the guest (the narration of a book, Listen, the sound cues) starts the VM with `READWYN_VM_AUDIO=1` and mutes the guest at once: `launchctl asuser $(id -u admin) osascript -e "set volume output muted true"`. VoiceOver and Listen work the same while the output is muted. VoiceOver in `readwyn-vm` reads, uses the rotor, and reads a chapter with VO-A at the usual pace without a sound device (`tools/readwyn-vm up` with `--no-audio`). A muted guest still holds the sound device of the host, and the sound of the host stays degraded (Bluetooth headphones switch to their headset mode) until the VM stops. Stop such a VM as soon as its check is done.
- **A full host disk:** the disk of a guest is a sparse file on the host. If the host disk fills while a VM runs, the guest can stop answering, and a macOS VM can then never boot again: the screen stays black, and `tart exec` never answers. The root file system of a Linux guest becomes read-only (a restart repairs it), and files that the guest writes stop half way. Check `df -h .` before a long job, and stop the VMs when the disk gets full. `cargo clean --target` empties all of `target/`. To free one target folder, move it into a folder of its own and run `cargo clean` there with `CARGO_TARGET_DIR`. A clone of a VM (`tart clone`) gets a new MAC address, so the clone and its source can run at the same time.
- **Two macOS VMs at most:** macOS runs at most two macOS guests at one time. A third `tart run` of a macOS VM ends at once, and `tart-run.log` of its state folder has "The number of VMs exceeds the system limit (other running VMs: ...)". `up` then fails with "VM is not running", which does not name the limit. Check `tart list` first. A Linux guest does not count.
- **A guest that logs in as another user:** if the guest logs in as another user than `admin`, `run` fails with "Failed to get user context: 1: Operation not permitted", and the screen stays black. `who` in the guest names the user. `readwyn-vm-c` can log in automatically as a first-run account, and then `launchctl asuser $(id -u admin)` fails. Set the login back as root (through `su admin`): `sysadminctl -autologin set -userName admin -password admin`, `defaults write /Library/Preferences/com.apple.loginwindow autoLoginUser admin`, `killall cfprefsd`, and `sync` before `down`: without `killall cfprefsd` and `sync`, the change is lost at the restart. Also delete `autoLoginUserScreenLocked`: with it, the login keeps the screen locked, and the VNC server sends a black screen.
- **No `timeout` in the guest:** the guest has no `timeout` command. A loop of `timeout 5 security ...` in the guest ends at once with status 127.
- **VMs cannot reach each other:** the shared (NAT) network of tart isolates the VMs. A connection from one VM to another fails with "No route to host". Use `relay PORT`. Softnet (`READWYN_VM_NET=--net-softnet-allow=192.168.64.0/24`) removes the isolation, but it needs root on the host. Do not use `--net-bridged`: it puts the guests, with SSH and the password `admin`, on the home network.
- **A VM that ends with its shell:** `up` starts `tart run` with `nohup`, but in the process group of the shell that called it. If that shell ends by a signal, `tart run` ends too, and the VM stops in the middle of a long job. A background task of an agent at its time limit sends such a signal. Start the VM and a long job in a session of their own: `perl -MPOSIX -e 'setsid(); exec @ARGV' tools/readwyn-vm up`. For a Linux guest, see the comment of `exec` of `tools/readwyn-linux`.
- **Editing the script while it runs:** the comment at the top of `tools/readwyn-vm` gives the trap.
- **A held connection after a stop of the VM:** `ryn-vnc serve` of `hold` can keep running after the VM stopped, for example when the session that started the VM ended. `hold` then says "already held", and `shot` and `do` use the dead connection. Run `hold stop`, then `hold`.
- **Dark in the guest:** `defaults write -g AppleInterfaceStyle -string Dark` changes no running app, and a new Finder stays Light too. The setting takes effect after a restart of the guest (`down`, then `up`, with `sync` first). `defaults delete -g AppleInterfaceStyle` and a restart go back to Light.
- **A microphone prompt at the first sound:** if `run` starts `/tmp/readwyn`, the first sound (a voice sample, listening) shows the dialog "“tart-guest-agent” would like to access the Microphone". The guest agent started the binary, so macOS asks for the agent. The dialog blocks the start of the sound until you click "Don't Allow" or "Allow". `/Applications/Readwyn.app` (`app`, then `run-app`) shows no dialog. The dialog takes the VoiceOver cursor: press "Don't Allow" with `tell vo cursor to perform action` of VoiceOver.
- **No AppleScript to another app:** the scripts send no Apple Events: keys go through `tools/readwyn-vm ax key` and `ax syskey`. An `osascript` that sends Apple Events to another app waits for a dialog of TCC for `tart-guest-agent`: System Events ("tart-guest-agent wants access to control System Events"; the dialog takes the focus: close it with "Don't Allow", with the VoiceOver cursor and `perform action`), Finder, and Safari (an `osascript` that asks Safari, for example for the address of its page, does not return: check the start of Safari with `pgrep -x Safari`). `osascript` key events hang in the guest. `set volume` sends no Apple Event to another app and works. The AppleScript of VoiceOver works after the TCC rows of `docs/ui/accessibility.md`, "Known traps".
- **No screen capture in the guest:** `screencapture` in the guest fails ("could not create image from display") and asks for the permission Screen Recording. Capture over VNC (`shot`), or read the state from the log.
- **Eject of an attached image:** a disk image that `kobo` or `kindle` attaches is not removable. `diskutil eject` unmounts the volume and then fails with "Volume failed to eject". A check of eject in the guest ejects with `diskutil unmount` (`Core::set_ejector`), as `crates/ryn-core/tests/checks/kindle_image.rs` does.

### VNC and input

- **VNC crashes:** the VM sometimes exits silently when a VNC client connects (a Virtualization framework assertion), most often after an earlier connection of the same start. Keep one connection with `hold`, or put several actions in one `do` call. Run `tart run` so that you notice its exit. After a restart, run `up` and `deploy` again: the guest `/tmp` does not survive a restart. A crash also ends every process of the guest. Do not connect to VNC while a long job runs in the guest (`3d-libraries`, `perf-libraries`, a long session). Send keys with `tools/readwyn-vm ax key` (the probe posts them to the app), not with VNC. After `up`, wait 60 s before `hold`: a new connection after a restart that has not settled can stop the VM.
- **A display that sleeps:** if the guest display sleeps, the server sends no frame. Each `shot` then gives a black 1280 × 720 frame, and a second new connection can stop the VM. After `up`, run `launchctl asuser $(id -u admin) caffeinate -d -u -t 900 &` in the guest, then `hold`, and take every capture with `do ... capture PATH` over the held connection.
- **Text outside the US layout:** the tart VNC server types only the keys of the US layout: `type` of "é€ü" types nothing. To enter other text, copy it to the guest clipboard and paste it. Write the text to a guest file first, then run `launchctl asuser $(id -u admin) pbcopy < /tmp/file`. If you pipe straight into `pbcopy`, the clipboard stays empty.
- **Keys that never arrive:** the tart VNC server drops Home, End, Page Up, and Page Down, also as the keysyms of the keypad. Remap F-keys to them with `hidutil` in the guest.
- **No scroll wheel:** the guest gets no wheel events (buttons 4 and 5). Test scrolling in a framework-level test instead.
- **`ax press` in a new window:** `ax press` can find no control of a Settings window for some seconds after it opens ("no element named ..."). Try again after a pause. `ax press` reaches only the app of the bundle, not `/tmp/readwyn` of `deploy`.
- **Click coalescing:** two clicks at the same point a second apart become a double click. Move the pointer away between two clicks of one `do` call.
- **Pointer of a new VNC connection:** each new connection starts with the pointer at (0, 0). A `click` without a `move` before it clicks at (0, 0), on the Apple menu. `hold` keeps the pointer between calls. While the 3D library holds the pointer, the first `move` of a new connection is a large mouse movement and turns the camera away. Press Esc to free the pointer first. Then, in one call, move to the middle of the window, click once to lock the pointer, and click again to take out the book under the crosshair.
- **KOReader as an OPDS reader app:** KOReader has no stable macOS release. Its macOS builds are the nightly `.7z` files of the GitHub release `ota` (unpack with `7zz`). It runs in the guest as a black box. Never open the Lua files in its bundle: they are its source. Cmd-V does not paste into KOReader. No check proved that `type` can type an address into KOReader. This way works: copy the address to the guest clipboard, long-press the field (`mousedown 1 pause 1.5 mouseup 1`), and choose Paste in the clipboard dialog of KOReader. KOReader saves its catalogues when it quits. After a VNC crash, add the catalogue again.

### Captures

- **A capture without the window:** on macOS, a screen of `capture` can come out as the desktop of the guest, with a good PNG and no error. This happens after a VNC restart (also for screens after the first), in the first one or two screens after `capture` starts the VM again, in the first one or two screens of a run, and when a window of an earlier check (Finder, the installed `Readwyn.app`) stands in front.

  Read each PNG. Such a PNG has no window and is about 800 KB (about twice as large as a good capture). It differs from its board by more than 100,000 pixels (`magick compare -metric AE`). Put two screens that you do not need first in `SCREENS`. To repair such a screen, capture it again into a new folder, with one or two other screens before it. If the screen still has no window, do these steps:
  1. Stop the app of the guest (`pkill -f Readwyn.app`).
  2. Run `hold`.
  3. Start `/tmp/ryn-capture THEME SCREEN` with `launchctl asuser` and `env RYN_CAPTURE=1`, as `start` of `tools/vnc/src/capture.rs` does.
  4. Wait some seconds and take a `shot`.
  5. Crop the shot to the bounds of `CONTENT`.
- **Two captures of one build differ:** two captures of one binary can differ by 1 or 2 levels of 255 on many screens, at random. To prove that two builds give the same PNG files, capture the screens that have no byte-identical pair again with each build (`CAPTURE_BINARY`), until each screen has one. A real change never matches. The label "last synced today" of `sync-none` shows the time of the capture: set the clock of the guest first (`sudo systemsetup -setusingnetworktime off`, `sudo date MMDDhhmmYYYY`).
- **A capture that looks like two screens:** if a capture shows the upper part of one screen over the pixels of an earlier screen, start the capture binary and take a `shot` for each screen instead.

### The Keychain

- **Re-signing:** each re-sign changes the code directory hash. The keychain then refuses access to items created by the old binary, without a prompt.
- **Keychain items of an old signature:** `security delete-generic-password` deletes one item per call. If an item of an old signature stays, the next write of that item shows a Keychain prompt in the guest, and the process waits for it without end. A paired Mac loses its key at each `deploy` and `app` and must pair again. At the next launch, the app shows the libraries of this Mac and opens Settings › Other devices at the code entry, with the focus in the code field. Make a code on the other Mac (`ryn-check code LEVEL`) and type its digits.
- **A Keychain prompt over a capture:** a guest with Keychain items of an old signature shows the dialog "Readwyn wants to use your confidential information" over the app. `capture` then writes it into each PNG, without an error. Before a capture, stop the agent, end `SecurityAgent`, unlock the keychain, and delete the items in a loop (see "A Keychain prompt in `perf`"). Read one PNG before you compare a set. After `tools/readwyn-vm deploy`, the first start of the app can show the dialog "readwyn wants to use your confidential information stored in “readwyn” in your keychain". It takes the keys of VNC: close it with `tools/readwyn-vm ax click` on "Deny".
- **A Keychain prompt in `perf`:** a Keychain prompt in the guest blocks `security delete-generic-password`, so `perf` waits without end. A background server of an old signature can open such a prompt. Do these steps:
  1. Stop the agent (`launchctl bootout gui/$(id -u admin)/com.readwyn.Readwyn.agent`).
  2. Run `pkill -9 -x readwyn` and `pkill -9 -x SecurityAgent`.
  3. Run `security unlock-keychain -p admin ~/Library/Keychains/login.keychain-db`.
  4. Delete the items in a loop. Give each `security` call a time limit. `find-generic-password` exits with status 44 when no item is left.
- **Another HOME has no keychain:** macOS finds the default keychain under `$HOME/Library/Keychains`. If the app runs with `HOME` set to another folder (for example a test home of `tools/make-library`), every keychain call fails with "A default keychain could not be found" (`-25307`), without a prompt. The sync services read the keychain: their list fails, and the library window shows the error. If you start the app with another `HOME` outside `run` and `run-app`, link `HOME/Library/Keychains` to the keychains of the guest user.
- **The key of the server after `deploy` or `app`:** the server keeps its private key in the Keychain item `server-identity` (`docs/storage.md`, "Keychain items"). `deploy` and `app` delete the items of the old signature, so the server of the guest makes a new key at its next start. A Mac that paired with it before pinned the old key and refuses it: "This is not the <name> that this Mac paired with." Click "Forget <name>…" under the message in Settings › Other devices of that Mac and confirm, or deploy both Macs. Then pair again. If you check with `ryn-check` and no window, delete the item `server-key:<server_id>` on that Mac in a loop.
- **`ryn-check` and the keychain of the app:** `ryn-check` is a binary of its own. A pairing that it makes stores the key of the other Mac under its own signature. The app then reads that key, the keychain shows a prompt in the guest, and the app waits for it without end (the window shows nothing). Pair the app itself: in the window, or with `ryn-check` only for the server side (`code LEVEL`).
  - To end a waiting app, quit `SecurityAgent` and delete the items in a loop. `killall SecurityAgent` (SIGTERM) leaves the dialog open. `kill -9` ends it.
  - The server makes its key (`server-identity`) at its first start. If `ryn-check` runs before the app and the background server, `ryn-check` writes that item under its own signature, and the app then waits at the same prompt. Start the app first.
  - The other way round: on a Mac that is a client of another Mac, every `ryn-check` (also `connection` and `books`) reads the key of the app for that Mac (`server-key:<server_id>`), and the guest shows "ryn-check wants to use … readwyn". The socket of the app gives only the libraries of this Mac, so `ryn-check` opens its own connection to the other Mac with that key. Type the guest password (`admin`) and click Allow over VNC, not Always Allow, so that the access list of the item stays as the app made it. Or check the state in the window, and on the other Mac (`macs`).

### The background server and the App Sandbox

- **The arguments of a sandboxed start:** macOS ignores `NSWorkspaceOpenConfiguration.arguments` for a caller in the App Sandbox. The app that the sandboxed background server starts gets no `--open URL` and opens at the library. A sandboxed background server gives the app its URLs through `ServerStatus::show` (`docs/engine/server.md`, "The App Sandbox").
- **The agent in a debug build of the sandbox:** in `app --sandbox` (debug, ad-hoc signature), the switch Readwyn server registers the agent, but launchd cannot start it. `launchctl print gui/$(id -u admin)/com.readwyn.Readwyn.agent` gives "last exit code = 78: EX_CONFIG" and "spawn scheduled", and the switch says "Turn Readwyn server off and on again". To check the background process there, set `"enabled": true` in `server.json` of the container and start the binary yourself: `( launchctl asuser $(id -u admin) /Applications/Readwyn.app/Contents/MacOS/readwyn --server >/tmp/agent.log 2>&1 </dev/null & )`. The entitled binary runs in the sandbox, and macOS gives it the files of `open`. If `enabled` is false, the binary exits with status 0 and says nothing.
- **Which process gets a file:** while only the background server runs, `open` of a file reaches that process, as `open` of a `readwyn://` URL does. Check `access.json` of the container. The bookmark of the file shows that the file went that way. The app deletes the bookmark after it reads the file.
- **`run-app HOME=PATH` while the background server runs:** if the background server of the real home runs (Readwyn server on), `open` activates it, and macOS says "Application /Applications/Readwyn.app was already running and so the additional environment variables could not be set". The app then starts with the real home, not with PATH. Stop the agent first: `launchctl bootout gui/$(id -u admin)/com.readwyn.Readwyn.agent`. The agent comes back at the next login.
- **`SMAppService` and an agent with the same label:** a plist in `~/Library/LaunchAgents/` with the label of the agent of the bundle (for example from a run outside a bundle) keeps its Background Task Management (BTM) record after the file is gone. `register` then fails or starts nothing. `docs/engine/server.md`, "The background server", gives the cause and the two labels. Never give the two the same label.
- **The log of `SMAppService`:** an app that `open` starts writes its standard error nowhere. To read the standard error of the bundled app, start it with `launchctl asuser $(id -u admin) open --stderr /tmp/app-err.log /Applications/Readwyn.app`. Read the results of `register` in the system log of the guest: `log show --start "YYYY-MM-DD HH:MM:SS" --style compact | grep -i "SMAppService\|com.readwyn.Readwyn.agent\|job-creation"`. In the sandbox, `register` logs "deny(1) job-creation" (checker smd) also when it succeeds.
- **`sfltool resetbtm` in the guest:** it does not return in `tart exec`. Start it in the background (`(sudo sfltool resetbtm &)`), then restart the guest (`down`, then `up`). After the restart, `sfltool dumpbtm` shows the reset records.
- **The settings of the app domain:** after the build of the App Sandbox has run once, `defaults read com.readwyn.Readwyn` reads the domain in the container, also for the build without the sandbox. Read the domain of the build without the sandbox with `plutil -p ~/Library/Preferences/com.readwyn.Readwyn.plist` (for example the key `AppleLanguages` of Settings › Language).
- **`ryn-check` and the sandboxed server:** the socket of the sandboxed server is in the container. `ryn-check` reaches it only with the environment of the container: `launchctl asuser $(id -u admin) env HOME=/Users/admin/Library/Containers/com.readwyn.Readwyn/Data APP_SANDBOX_CONTAINER_ID=com.readwyn.Readwyn /tmp/ryn-check status`.

### Quick Look

- **The Quick Look extension after `app`:** `app` replaces the bundle, and pluginkit forgets the extension until the app starts once. `pluginkit -m` then prints nothing, and Space shows the generic preview, without an error. `pluginkit -a` does not help. Start the app once. Also, a running `ReadwynPreview` keeps its old code: run `pkill -x ReadwynPreview`.
- **Space with an open panel:** Space closes an open Quick Look panel, also of another file. Press Esc after each shot.

### Test homes and recorded runs

- **A recorded run in a library without books:** a recorded run waits without end at "3D run: waits for the books", with the CPU idle, and writes no result. The app reads `log/<segment>.jsonl` only, and a record that does not read stops the library. If a test home has no books, make it again (`3d-libraries`).
- **A crosshair between two books:** a fixed view of the layout (`start view NAME` in a run file) can put the crosshair exactly into the gap of 1 mm between two books. `take` then logs "no book under the crosshair (None)" although the snapshot shows books at the middle. Turn the view by a few points first (`look 4 0`).
- **The cache of a test home from an older build:** a change of the schema of the cache that keeps `SCHEMA_VERSION` (`crates/ryn-store/src/cache.rs`) leaves the old cache of a test home in place, and the app then fails on it. Move `index.db*` of the cache folder of each library aside. The next run rebuilds it.

## Check Quick Look

`tools/readwyn-vm capture` does not cover Quick Look (`docs/reading/reader.md`, "Quick Look"), because the panel belongs to Finder. Check it with a real Space:

1. Copy the files into the guest, into a folder of the user (`~/Documents`), and run `app` (`--sandbox`, `--release`).
2. Start the app once: `launchctl asuser $(id -u admin) open -g /Applications/Readwyn.app`, then quit it. Check that `pluginkit -m -p com.apple.quicklook.preview | grep -i readwyn` prints the extension. `mdls -name kMDItemContentType FILE` gives the type of a file. `qlmanage -m` lists only the old generators, also with the extension installed, so it proves nothing here.
3. Run `hold`. For each file, in this order: run `launchctl asuser $(id -u admin) open -R FILE`, wait 2 s, then run `do key space pause 3 capture OUT.png key esc`. The panel of 720 points takes the middle of the screen. A panel may stand behind Finder after `qlmanage -p`, so use Finder for a shot.
4. Render `tools/render-board 1280 1120 FinderQuickLook` (also `--dark`), crop the body of both, and measure with `magick compare -metric AE -fuzz 25%`. In a 1600 × 1200 screen the view starts at x = 440, and the bar of the system ends at y = 430 for the height of the board. Make an EPUB with the values of the board and its cover for the comparison.

## The panic hook

`test_panic` of `crates/ryn-ui/src/lib.rs` gives the cases of `RYN_TEST_PANIC` in a debug build and the expected result of each. The module doc of `crates/ryn-platform/src/crash.rs` gives the rule that each case checks.

Do these steps:

1. Run `deploy`. The guest needs a library: `check new-library NAME`, then `fixtures` and `check add FILE` with a book of `~/Calibre Library`. If the first start shows a Keychain prompt, follow "A Keychain prompt in `perf`" of "The Keychain".
2. Run `run RYN_TEST_PANIC=main`. Wait 6 s. List the folder of the reports through `tart exec`.
3. Run `run` without the variable. The sidebar shows the card "Readwyn closed unexpectedly" (`LibraryClosedUnexpectedly.dc.html`). "Show report" opens Finder with the newest report selected.
4. Click "Dismiss". The file `dismissed` of the folder names the report. Run `run` again: the card does not show.

`tools/readwyn-vm capture` with the screen `crash-report` shows the card over the sample data, for the comparison with the board.

## Random input

### Repeat a panic

The module comment of `tools/vnc/src/monkey.rs` gives how `ryn-vnc monkey` finds the shortest input of a panic.

### Known traps of random input

- **Cmd+W ends the app:** the app ends with its last window, and the steps after Cmd+W go to Finder until the round ends.
- **The first-run screens:** a new test home starts with the sheets of the first run ("Make Readwyn easy for you" and the introduction). The random input passes them after some rounds.
- **Downloads in the guest:** random clicks can start a download of the app, for example the materials of the 3D library ("Reading nook · 181 MB"), a voice, or Open English WordNet. The guest network stays open, so the run also reaches the screens of a download and of its end.
- **Finder in front:** "Show in Finder" of a book and the open panel of Cmd+O can bring Finder to the front, and the next keys then go to Finder (Cmd+I opens Get Info windows). The windows of Finder stay on the desktop and can cover a part of AREA.

## Verification habits

`docs/platforms/vm-linux.md`, "The build server: the connection and the leases", states the rules for a change of the UI and for a Kobo or a Kindle.

- Read app state out of the guest (for example `sqlite3` on the app's SQLite cache through `tart exec`) instead of reading it off the screen.
- `crates/ryn-core/tests/checks/kindle_image.rs` runs the checks of `docs/devices/kindle.md`. A read-only mount of the Kindle image on the host is enough for the read-only part of these checks (`hdiutil attach -readonly -imagekey diskimage-class=CRawDiskImage -mountpoint DIR/Kindle`).
- To compare a capture with its design board, render the board with `tools/render-board W H Board` (the size of its entry in `design/quire/canvas.json`), and put the capture and the render side by side.
- Measure captures with ImageMagick instead of judging by eye. `magick shot.png -crop 1xH+X+0 txt:` gives exact pixels. `magick compare -metric AE` proves that nothing changed.
