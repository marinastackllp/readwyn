# The documents

This file is the map of `docs/`. Each document has one line. `tools/repo-rules/tests/documents.rs` checks that each document of `docs/`, except a plan, has its line here.

## Rules for all work

- `docs/process.md`: the rules of the work that no check can catch: the steps before a commit, the landing on `main`, the plans, the design system, and the work in VMs.
- `docs/architecture.md`: the rules of the crates: the job and the dependencies of each crate, the one home of each helper, the UI crate, the view crate, and the calls of `Backend`.
- `docs/map.md`: the map of the code: the places of each feature in the layers of the app, and the search of the production code. A test of `tools/repo-rules` makes it.
- `docs/build-and-test.md`: the targets, the test runs, the worktrees, the profiles, the developer knobs, the Mac App Store build, and the known traps of the build.
- `docs/journeys.md`: the journey tests: the steps of a user in the build that ships, in a desktop VM, through the accessibility tree, with the checks of the saved data.
- `docs/security.md`: the trust boundaries of the app and the rules that the code keeps at each boundary.
- `docs/fuzzing.md`: the hardening tests, fuzzing, mutation testing, and the hostile book zoo.
- `docs/clean-room/README.md`: the clean-room rule for each project that Readwyn re-implements.

## What the app does and stores

- `docs/features.md`: what the app does, one row for each feature.
- `docs/storage.md`: the storage rules, the files of a library, and the names of the values in the files.

## Reading

- `docs/reading/reader.md`: the render tree of a chapter, the Text panel, the page, the fonts, the view Scroll, the bookmarks, and Quick Look.
- `docs/reading/book-styles.md`: the tool that lays out real books in the reader and in a browser, side by side, to find the styles that the reader misses.
- `docs/reading/search.md`: find in the open book.
- `docs/reading/comics.md`: the comic archives, the page reader, and the send of a comic to a Kobo.
- `docs/reading/dictionaries.md`: the look-up of a word, and the offline Open English WordNet.
- `docs/reading/my-words.md`: the saved terms of My Words, and their sync with a Kobo and a Kindle.
- `docs/reading/stats.md`: reading stats and the year in review.
- `docs/reading/time.md`: the reading time of a book.
- `docs/reading/listening.md`: Listen and the audiobooks: the voices, their sources, and their downloads.
- `docs/reading/listening-checks.md`: the checks of the voices: their method, and the results that decide which voices ship.

## The library

- `docs/library/view.md`: the library view: the sort by author, the list, the filters, the search, the shelves, and the series.
- `docs/library/health.md`: library health: the duplicates, and the books whose details or files need work.
- `docs/library/sync-services.md`: the sync with the reading services (Goodreads first).
- `docs/library/3d.md`: the 3D library: the bay, the tiers, the order of the books, the scene, and the light.

## Conversion of books

- `docs/conversion/ebook.md`: the conversion of an older ebook format to EPUB 3 at import.
- `docs/conversion/pdf.md`: the conversion of a PDF to EPUB 3, its corpus, and its measures.
- `docs/conversion/pdf-report.md`: the generated report of the PDF conversion against the calibre baseline.
- `docs/conversion/epub-merge-split.md`: the merge of books into one book, and the split of one book.

## E-readers

- `docs/devices/kobo.md`: what Readwyn knows about the Kobo database, and how Readwyn writes to it.
- `docs/devices/kindle.md`: what Readwyn knows about the files of a Kindle, and how Readwyn reads and writes them.

The clean-room specifications of the e-readers and of Pocket TTS:

- `docs/clean-room/kindle-krds.md`: the KRDS sidecar files of Kindle firmware 5 and later.
- `docs/clean-room/kindle-mbp.md`: the `.mbp` annotation file of a classic Kindle.
- `docs/clean-room/pocket-tts.md`: Pocket TTS inference with the ONNX bundles.

The notes of the e-readers are private files: `docs/clean-room/README.md` gives their file names.

## The interface

- `docs/ui/text.md`: the text of the UI, the Fluent files of `locales/`, and the translations.
- `docs/ui/components.md`: the shared components of the UI crate.
- `docs/ui/gpui.md`: the behavior of GPUI that gives wrong results, and what to do about each case.
- `docs/ui/accessibility.md`: screen readers, the keyboard alone, larger text, and the accessibility settings of the system.
- `docs/ui/design-assets.md`: the tools that make the design assets of `design/brand/`.
- `docs/ui/prototypes.md`: how to serve, drive, and measure the web prototypes of `prototypes/`.

## The engine

- `docs/engine/server.md`: the Readwyn server: the connections, the pairing, the background and headless servers, and the App Sandbox.
- `docs/engine/backend-calls.md`: how to add a call of `Backend`.
- `docs/engine/cli.md`: the command-line program `readwyn-cli`: where it is, which process holds the libraries, the output, and the commands.
- `docs/engine/render3d.md`: the 3D renderer on Metal and on wgpu.
- `docs/engine/maths.md`: the maths of a book: the tree of a formula, the spoken words, and the drawing.
- `docs/engine/performance-targets.md`: the test libraries, the measurements, and the targets for large libraries.
- `docs/engine/performance.md`: the generated results of the latest run against the targets.

## Platforms and VMs

- `docs/platforms/linux.md`: the Linux port: the platform services, the builds, and the packages.
- `docs/platforms/windows.md`: the Windows port: the platform services, the window chrome, and the MSIX package.
- `docs/platforms/vm-macos.md`: the macOS tart VMs.
- `docs/platforms/vm-linux.md`: the Linux tart VMs, the VM on the build server, and the leases.
- `docs/platforms/vm-windows.md`: the Windows builds in a Linux work container, and the Windows VMs.

## The website

- `docs/website/site.md`: the website readwyn.com, the manual, and the blog.

## Plans

`docs/plan/` holds the plans for upcoming work. `docs/process.md`, "Plans", gives their rules.
