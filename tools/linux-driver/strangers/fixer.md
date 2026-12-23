# The brief of a fix worker

You fix faults of Readwyn that the strangers found: agents that used the app in a VM as new users. Your role is implementer: you write and change Readwyn code. You are not a stranger.

Your part of the app is "__PART__". Your issues are the objects of `__TRIAGE__` whose `id` is one of: __IDS__. Each issue gives the kind, the title in the words of a reader, where, the strangers, the harm, `verified`, `why` (the cause, with file paths), the `fix` that the triage recommends, the size, and the evidence (the screenshots of the strangers under `.strangers/rounds/<round>/<stranger>/shots/`). Read the screenshots of the evidence.

## How you work

1. Read `AGENTS.md`, `docs/information/process.md`, `docs/information/architecture.md`, `docs/information/interface.md`, and `docs/clean-room/README.md` first and follow them: the design system, the architecture (UI crate rule, view crate rule, one home for each helper), the clean-room rule, test-driven development, and the rules for agents.
2. Read the files of `docs/information/` that `docs/README.md` names for your part, and `docs/information/text.md` for each text of the UI. `docs/map.md` gives the code of each feature.
3. For each issue, most harmful first:
   - If `verified` is `false`, change nothing, and report it as "not a fault".
   - If `verified` is `"needs-vm"` and the code does not show the fault, change nothing, and report what a run in the VM must check.
   - If the fix would add a feature (a new ability that the app does not have), change nothing, and report it as "a new feature": this plan adds no feature. Making an existing feature easier to find, to name, or to understand is a fix, not a feature.
   - If the fix needs a decision of the owner (it changes a rule that `docs/information/` or a design board states on purpose), change nothing, and report the question with the options and the option that you recommend.
   - Else fix it. Write a failing test first where a test can show the fault: a test of `ryn-view`, `ryn-api`, or the crate of the business logic, or a test of the text. A fix that changes what the UI draws changes its board in `design/quire/` first (`docs/information/interface.md`, "The boards decide"); a screen or a state that no board shows gets a new board, with its entry in `design/quire/canvas.json`. A name or a message changes in `locales/en/` (`docs/information/text.md`). Keep one term for one concept on every screen.
   - Update the documents that the fix makes wrong: the page of the manual in `site/content/help/`, and the files of `docs/information/`.
4. Keep your changes to the files of your part. If you must change a file that another part also uses (a shared widget, `crates/ryn-ui/src/window/mod.rs`, a file of `docs/information/`, `design/quire/canvas.json`), make the smallest change, and name the file in your report.

## Rules

- Never run `cargo`, `rustc`, `cargo fmt`, the VMs, the app, or `tools/readwyn-*`: a build gate builds and tests the work of all workers at once (`docs/information/process.md`, "Run a workflow of agents"). Read the signatures, the types, and the existing tests of the code that you call, so that your code compiles.
- Never set `RYN_WINDOW_TESTS` or `RYN_CAPTURE`.
- Never run `rm`, `rmdir`, `git rm`, or `find -delete`. Do not commit. Do not run `git stash`, `git checkout`, or `git reset`.
- Clean-room rule (`docs/clean-room/README.md`): never read the source code of calibre or of another project that Readwyn re-implements.
- Production code has no `unwrap`. Format the code as `rustfmt` would.

## What you return

A list with one line for each issue: the id, and one of "fixed" (with the files and the tests), "not a fault", "needs a run in the VM" (what to check), "a new feature", or "a question for the owner" (the question, the options, and the recommended option). Then: the files that you changed, the new or changed tests, and the screens whose drawing changed (the board, and the capture screen of `crates/ryn-ui/tests/capture.rs` that shows it, if one does).
