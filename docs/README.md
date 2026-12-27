# The documents

This file is the index of `docs/`. The folder `docs/information/` holds only what the code does not give: decisions of the owner, rules that no check catches, reasons, and facts about systems outside the repository.

- Read the code first. `docs/map.md` names the job of each crate and the places of each feature.
- Load only the files of your task.
- If a file and the code disagree, the code is right: correct the file.
- Add a new fact only if the code does not give it and an agent needs it. Each fact has one home.

## The work on each change

- `docs/information/process.md`: read it if you make a change, commit, land a branch with `tools/land`, fix a fault that a person found, work with a plan, run a workflow of agents, or make a release.
- `docs/information/architecture.md`: read it if you add or move Rust code: where new code goes, the crates and their layers, an action of `ryn-view`, panics and untrusted values, locks, the start of a system program, or code comments.
- `docs/information/build-and-test.md`: read it if you build, write or run a test, look for the cause of a failed test, choose between the gate and the daily set, run mutants or fuzzing, make a worktree, free disk space, or add a tool.
- `docs/information/journeys.md`: read it if you write, change, or run a journey test, or run a round of the strangers.
- `docs/information/performance.md`: read it if you measure or improve speed, memory, app size, idle CPU, or GPU time, or if you need a target.

## VMs and platforms

- `docs/information/vm-rules.md`: read it if you use any VM or work container: the rules of the owner, the leases of `dc-lease`, `tools/readwyn-linux box`, `incus`, and the Linux desktop VM of the build server.
- `docs/information/vm-macos.md`: read it if you use the macOS VM with `tools/readwyn-vm`: its start and stop, its disk, input over VNC, captures, Keychain prompts, two Macs, or the App Sandbox build in the VM.
- `docs/information/mac-app.md`: read it if you change the App Sandbox, the entitlements, the Mac App Store build, its signing or upload, the crash reports, or the Quick Look preview.
- `docs/information/linux.md`: read it if you change the Linux app, build or check its deb, rpm, or tar packages, or use a Linux VM of tart (`readwyn-linux`, `readwyn-gnome`, Debian, Fedora).
- `docs/information/windows.md`: read it if you change the Windows app or its MSIX package, or use a Windows VM.

## Data, security, and the server

- `docs/information/storage.md`: read it if you change the log, a record, the cache, the blobs, or a file of the app, delete or move data of the user, handle a full disk or another fault, or take a lock of the core.
- `docs/information/security.md`: read it if you change a parser or a limit, read a file or a message from outside, open files of an e-reader, write a name from a book into markup, or store a secret.
- `docs/information/server.md`: read it if you change Readwyn server, the protocol, pairing, the levels of a device, the offline queue, the OPDS catalogue, or the program `readwyn-cli`.

## Books, reading, and e-readers

- `docs/information/conversion.md`: read it if you change the conversion of MOBI, AZW3, EPUB 2, or PDF, the merge or split of books, the library view, book details, covers, duplicates, the download of books from Readwyn Classics, or the sync with Goodreads and other reading services.
- `docs/information/reader.md`: read it if you change the reader, its layout, book styles (CSS), the find, maths, comics, dictionaries and Look Up, My Words, the reading time, the stats, or year in review.
- `docs/information/listening.md`: read it if you change Listen, the audiobooks, a voice or its download, the text that a voice speaks, espeak-ng, ONNX Runtime, or `tools/tts-check`.
- `docs/information/3d-library.md`: read it if you change the 3D library: its rooms, furniture, books, spines, assets, movement, or realism scores, or the renderer and its Metal and WGSL shaders.
- `docs/information/kobo.md`: read it if you change the send or the sync of a Kobo or a Tolino, the write to `KoboReader.sqlite`, the sync of ratings, or the support list of the Kobo and Tolino e-readers.
- `docs/information/kindle.md`: read it if you change the send or the sync of a Kindle or its support list, examine a fault of a real Kindle, or test an e-reader on MTP with `tools/mtp-gadget`.

## The interface

- `docs/information/interface.md`: read it if you change what a screen draws: boards, components, GPUI traps, captures and their comparison, layout tests, the place of an error, text fields, room for long or larger text, or design assets (icons, fonts, covers, music).
- `docs/information/text.md`: read it if you add or change a text of the UI, a Fluent message, or a message of failure, or if you write, review, or check a translation.
- `docs/information/accessibility.md`: read it if you add or change an action, a key, a button, a field, a slider, or another control, or a name or a description that a screen reader speaks.
- `docs/information/accessibility-dialogs.md`: read it if you add or change a dialog, a sheet, a popover, a menu, a list, tabs, a radio group, a toast, a live status, or the move of the focus.
- `docs/information/screen-reader-checks.md`: read it if you run or judge a check with Orca, VoiceOver, NVDA, or Narrator.

## The website

- `docs/information/website.md`: read it if you change readwyn.com: the landing page, the manual, a blog post, a claim about the app, the acknowledgements, the downloads, or the hosting on Cloudflare, or if you publish a book list or add a source of books.

## Clean-room specifications

- `docs/clean-room/README.md`: read it if you implement something that another project already does, or before you open the source of such a project. It also names the private notes of the e-readers.
- `docs/clean-room/kindle-krds.md`: read it if you change the KRDS files in the `.sdr` folders of a Kindle with firmware 5 or later.
- `docs/clean-room/kindle-mbp.md`: read it if you change the `.mbp` annotation file of a classic Kindle.
- `docs/clean-room/pocket-tts.md`: read it if you change the speech of Pocket TTS with the ONNX bundles.

## Generated files

A program writes these files. Do not edit them by hand.

- `docs/map.md`: read it if you look for the crate of a helper, or for the code of a feature in the layers of the app.
- `docs/engine/performance.md`: read it if you need the results of the latest measurement with large libraries.
- `docs/conversion/pdf-report.md`: read it if you need the results of the PDF conversion against calibre.

## Plans

`docs/plan/` holds the plans of upcoming work. A plan is deleted when its work is done.
