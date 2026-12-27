# Journey tests and the strangers

Read this file if you write, change, or run a journey, or if the owner asks for a round of the strangers.

A journey is a test of the shipping app in a desktop VM: it does the steps of a user and checks the saved data. Each journey is one file, `tools/journeys/journeys/<id>.json`. The runner is the crate `tools/journeys` (`ryn-journeys`); `ryn-journeys list` prints each journey with its steps and faults.

Open these files first:

- `tools/journeys/src/main.rs`: the commands and the exit status.
- `tools/journeys/src/journey.rs`: the format of a journey file.
- `tools/journeys/src/host.rs`: the build, the VM, and the records in `target/journeys/`. `batch.rs` splits a macOS run into holds of the VM.
- `tools/journeys/src/guest.rs`: the steps in the VM. `desktop.rs` and `desktop/` drive each system; `tools/ax-probe` reads the accessibility tree.
- `tools/journeys/src/faults/`, `device/`, `server.rs`, and `book_source.rs`: the fault runs, the e-reader, the other computer, and the server of a book source.

`tools/land-tool/src/journey.rs` runs the journey `gate` of a landing.

The strangers are not journeys: they are agents that use the app in a VM as new users. For the leases, read `docs/information/vm-rules.md`. For the journeys of a release, read `docs/information/process.md`, "Release".

## Run a journey

- Run journeys by hand only if you changed a journey, `tools/journeys`, or `tools/ax-probe`, or if the task asks for it. The command is `cargo run -p ryn-journeys -- run linux|macos ID`. `tools/land` runs only the journey `gate`.
- Start `ryn-journeys run` as a background task of your tool. It claims its `dc-lease` slots itself. If other sessions hold every slot, it waits in the queue without a time limit and blocks a foreground session.
- After your last Linux run, run `dc-lease release readwyn-linux-desktop --repo <worktree>`. `ryn-journeys run linux` keeps its desktop VM, so other sessions wait until the lease ends. A macOS run releases its VM itself, also after SIGINT or SIGTERM. If SIGKILL stopped a macOS run, run `dc-lease release readwyn-macos --repo <worktree>`.

## Rules for the app

- Never add a test hook to the app for a journey. `ryn-journeys` uses only what the shipping build gives a user: the accessibility tree, the keys and the pointer, the open dialog of the system, `readwyn-cli`, and the saved files. It sets no developer variable that changes the behaviour of the app, such as `RYN_LANGUAGE` or `READWYN_HOST_IDLE`.
- One exception: a journey with the section `book_source` tests the page of a book source, and the shipping build reads only the real list. For such a journey the runner builds the app with the feature `knobs` and sets `READWYN_BOOK_LIST` to its own book server in the VM. Set no other variable. Do not add the section to a journey that does not test the page.
- If a journey cannot find a control because the control has no accessibility role or name, repair the app. Give the control its role and name in a separate commit with a test. Do not work around the gap in the journey file or in `tools/journeys`.

## Write the steps

- If a journey changes a value on the screen, save the shown value, and compare it after the app ends with `equals_saved` in a `cli` or `file` check. The screen alone does not prove that the app saved the change.
- If a step saves a value that the app updates later, such as the percent in the reader footer, its target must also name the state of the value, such as the page. Otherwise the step can save the old value.
- Wait only for a change that the step always causes. A larger text size can leave the page line of the reader unchanged, or change only its total. So change the text size on page 1, and after a page turn wait for another page number (`unlike` with a hole), not for another page line.
- `for_each_book` writes its steps again for each book of a range. A journey has 600 seconds, so keep these steps few, and use the keyboard.
- If a step presses "Add books" in an empty library, first see `library-welcome-import`. While the library loads, its toolbar shows another "Add books", which the welcome page then replaces.

## Accept a new journey

- Run a new journey once on macOS and then once on Linux early, before the repeated runs. The role of a control and the size of the window can differ, so a step that passes on one system can fail on the other. The app window is 974 × 680 in the macOS VM, and the reader shows one page. It is 1216 × 720 in the desktop VM of Linux, and the reader shows two pages.
- Prove that a new journey can fail. Break in the app the behaviour that the journey guards, and run the journey. Check that it fails at the expected step, and that its record shows the cause clearly. Then undo the break. Never commit it.
- A new journey is complete only after that proof, after 20 passes on Linux and 20 on macOS, and after 5 passes of each of its fault runs on each system. Use `--repeat N` and `--fault NAME` of `ryn-journeys run`.

## What the journeys do not show

- A Linux journey does not test the deb. The work containers have no `cargo-deb` and no `cargo-zigbuild`, so `stage_script` in `tools/journeys/src/host.rs` only copies the files of the deb to their install paths. The binaries link against the C library of the container, not glibc 2.35. A pass does not show that the package installs, or that the app starts on the oldest supported system.
- No journey covers an AZW3 file, the import of `My Clippings.txt`, or the import of `vocab.db` from a Kindle into My Words. The image `kindle-classic` has no clippings file and is older than firmware 5: a test of `vocab.db` needs an image of firmware 5 or later. `crates/ryn-fixtures` has no writer of AZW3 books, so `kindle-sync` sends a MOBI and an EPUB.

## Saved homes of earlier releases

- A saved home of `tools/journeys/homes` works only for the user name that saved it, because its `libraries.json` has absolute paths. If you change the user of a journeys VM, the saved homes of the earlier releases no longer open there.

## The strangers

- Owner decision: run a round of the strangers (`tools/readwyn-linux box strangers round`) only if the owner asks for it.
- The owner decided on 2026-12-22 that the stranger VMs and the `dc-lease` pool `readwyn-strangers` are removed after each round. A new round must first make them again.
- To make the VMs of a round, create `readwyn-stranger-1` and `readwyn-stranger-2` with the image and the `setup vm` steps of the desktop VM, but with 4 vCPU and 4 GiB each (`VM_SIZE` of `tools/linux-driver/src/main.rs` is larger). Then `strangers image` installs the app and makes the snapshot `clean`.
- The pool `readwyn-strangers` is configured in `pools.json`, outside this repository. A new entry needs the slots `readwyn-stranger-1` and `readwyn-stranger-2`, the variables `READWYN_STRANGER_SEAT={slot}` and `READWYN_INCUS_REMOTE`, and `stop_idle` of 120 s. Give it no `reset_on_handoff`, because each seat (one stranger with its VM) restores the snapshot `clean` itself.
- Before each round, run `tools/readwyn-linux box strangers agent tools/linux-driver/strangers/probe.md OUT` and read the answer. Start the round only if the answer names no instruction or memory of the repository, and shows that the model knows only the name of Readwyn.
- Do not change `tools/linux-driver/strangers/probe.md` to ask for the exact words of the system prompt. The safeguards of the model then stop the run with the error `reasoning_extraction`. Ask for a summary of each instruction and a list of the background information.
