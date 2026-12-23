# The way of work

Read this file if you make a change, land a branch, work with a plan, run a workflow of agents, or make a release.

This area holds the steps around a change: what never goes into a commit, how a branch gets to `main`, how agents share the host, and how a plan or a release ends.

`tools/land` lands a branch. Its program is `tools/land-tool`: start in `src/land.rs` (the steps), `src/check.rs` (`tools/land check`), `src/docs_review.rs` (the review of the documents), `src/hook.rs` (the `pre-push` hook), and `src/host_disk.rs` (the free space of the host disk and its cleanup). `tools/agent-guard/src/lib.rs` checks each tool call of an agent against the safety rules; `.claude/settings.json` starts it.

`tools/repo-rules/tests/` has the checks of the repository itself, for example `books.rs`. `tools/private-files` gets the files of the private repository. `tools/repair-tool` is the program of `tools/repair`, which runs the detectors and keeps the findings. `tools/journeys` runs the journeys that a release needs.

Before you use a VM or a work container, read `docs/information/vm-rules.md`. For the manual, read also `docs/information/website.md`, "The manual".

## Data, processes, and secrets

- An agent never opens or changes the real Readwyn library or the real stored secrets of a person on the host.
- Many sessions share one host. Never stop a process there by a name or a pattern (`pkill -f`, `killall`): it can end the work of another session. Check that the PID comes from your own worktree, then kill that PID. In a VM, the scripts may use `pkill`.
- The repository is public. Keep these out of every file and every commit message: secrets, personal data, third-party files whose licence does not permit copies, the private notes about e-readers, and details of the build servers or the private network (address, host name, access, setup). The private guide of the build server holds those details. Put throwaway secrets for a guest into the untracked `.env`. No check catches most of these; `tools/repo-rules/tests/books.rs` catches only e-book files.
- The files of `marinastackllp/readwyn-private` stay out of this repository. Their licences or their content (books in copyright, dictionary entries, the data of a real person, account data) allow no public copy. Never copy one into a fixture, a comment, or a commit here.

## Decisions of the owner

- Windows is not part of the checks of a change, and `tools/land` does not check it. The detector `windows-clippy` of `tools/repair` compiles the Windows code each day. Build, test, capture, or package for Windows only if the owner asks (the owner, 2026-12-04).
- The owner wants a small fix by one subagent to take at most 30 minutes from its start to its landing. The subagent checks only its change and lands its own branch with `tools/land`, which runs the full gate.

## Make a change

- Work test-first. Before you write the code of a change, write its test and see it fail for the reason that you expect. Then write the least code that passes, and clean up.
- If a person (the owner, a user, or a reviewer who uses the app) finds a fault, the fix follows the normal process of software: a test at the lowest level that can find the fault, which fails before the fix, and a commit message that gives the cause. Write no note about the fault in a document (the owner, 2026-12-22). `tools/repair landed` asks for the test only for a finding of the detector `owner`. For each other fix, no check exists.
- If a task changes what a user sees or does, update the matching manual page in `site/content/help/` and each document that the change makes wrong before the task ends. One update for the whole task is enough. If a manual screenshot no longer matches the app, make it again with `tools/site help`. No check finds an outdated page or screenshot.
- Only if the owner asks, run the capture of every screen, the full set of manual screenshots, or macOS checks beyond those of `tools/land`.
- Never split one change into several commits to lower the share of wide commits that the detector `co-change` of `tools/repair` measures.

## Change a document

- Do not only add. First try to change, merge, or delete a sentence that is there (the owner, 2026-12-23).
- A new agent reviews each addition to `docs/`, with the output of `tools/land docs-review` as its task. If it rejects the text, correct the text and start a new reviewer, for three passes at most. `tools/land` refuses an addition without an approval, but it cannot see who approved: never approve your own text.

## Land on main

- Start `tools/land` as a background task of your tool, never in the foreground, and read its output after it ends. If another branch lands, the command waits in a queue: the wait and the checks can last longer than a foreground command may run.
- Never merge into `main` on the web page of GitHub. Nothing blocks the merge button there: `tools/agent-guard` and the `pre-push` hook do not see it, and only a later `tools/land check` shows such a commit.
- The tree of the landings (`Tree::open` in `tools/land-tool/src/tree.rs`) is made with plain `git worktree add` on purpose. Do not change it to `git cow`, the tool for the worktrees of a person or an agent: this tree is internal to `tools/land`, and its work container keeps the warm build.

## Work with a plan

- If a plan needs an answer from the owner, continue with all parts that do not need it. Record in the plan's section "Questions for the owner" the blocked part, the cause, the options, and a recommendation. Ask all questions together, after the other parts pass their checks. If the plan leaves a choice to the implementer, decide it without a question.
- When all work of a plan is finished, delete the plan file. Before that, move each decision that stays valid to the document of its topic. Leave out the steps and the completion checks.

## Run a workflow of agents

- A workflow runs at most 8 agents at one time on the host where the agents work.
- If a workflow has at most 4 workers, a worker in its own git worktree may run `cargo check -p` and its own tests of its crate, with `tools/readwyn-linux box cargo`. A larger workflow must not do this, because each such worker occupies a work container and a build slot of the build server.
- If a workflow has more than 4 workers, a worker only reads, writes, and judges. It never runs `cargo`, `rustc`, `cargo fuzz`, or `cargo mutants`. It writes only new files of its own. If a shared file must change (`Cargo.toml`, a `mod` line, `.cargo/mutants.toml`), the worker returns that change as structured output and does not edit the file.
- If a workflow has more than 4 workers, one separate step, the build gate, does each build, test, fuzz, and mutants run. The gate starts after all workers of the round returned, applies their changes to the shared files with a script, and builds all the work together. It sends each compile error to a repair worker that owns the file. Never run two gates at once.

## Release

- Before you make the builds of a release, choose its commit on `main` and make a worktree at that commit. There, run all journeys on Linux and on macOS, each as a background task: `cargo run -p ryn-journeys -- run linux` and `cargo run -p ryn-journeys -- run macos`.
- Release a commit only if the summary of the full journey run shows 0 FAIL and 0 NOT RUN on Linux and on macOS. NOT RUN does not count as a pass: repeat that journey. A FAIL stops the release of that commit.
- For each release, starting with the beta, save the app folder that the journey `home-seed` makes on both systems. No script does this step. In the worktree at the release commit, run as a background task `cargo run -p ryn-journeys -- run linux home-seed --save-home tools/journeys/homes`, then the same with `macos`. Land the two new folders on `main` with `tools/land`. Without them, the journey `old-data` cannot test that later builds open the data of this release.
