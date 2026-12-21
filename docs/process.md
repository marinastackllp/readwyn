# The process of the work

This document gives the rules of the work that no check can catch: the steps before a commit, the landing on `main`, the plans, the design, and the work in VMs. `docs/architecture.md` gives the rules of the crates. `docs/clean-room/README.md` gives the clean-room rule.

The guard `tools/agent-guard` checks each tool call of Claude Code against the safety rules (`.claude/settings.json`), and its message states the rule: the variables `RYN_WINDOW_TESTS` and `RYN_CAPTURE` and the binaries `perf` and `read_capture` on the host, synthetic input on the host, Pulumi outside `infrastructure/pulumi` and `pulumi up`, `destroy`, or `stack init`, the website outside `tools/site`, the GPU tests in a container or a VM, the file `.env` in git, the source code of a project that Readwyn re-implements, a physical e-reader, and each way to `main` except `tools/land` ("Landing on main").

## Before a commit

- `cargo fmt --all --check` prints nothing. `cargo clippy --workspace --all-targets` gives no warning. The tests of each crate that you changed pass, and `cargo test -p ryn-repo-rules` passes.
- A change of what a user sees or does changes its page of the manual (`site/content/help/`, `docs/website/site.md`, "The manual") and its documents by the end of the task, not in each commit of the task. If the change makes a screenshot of the manual wrong, run `tools/site help` of those screens.
- This repository is public, or becomes public: treat each commit as public. Never commit a secret (keep throwaway secrets for a guest in the untracked `.env`), private data of a person, a file of other people without a licence that allows a copy, an e-book file except the ones that a test of `tools/repo-rules` lists, a private note of an e-reader, or a detail of the build servers or of the private network. The private files are in the private repository (`docs/build-and-test.md`, "The private files").

## Plans

`docs/plan/` holds the plans for upcoming work.

- When the work of a plan is done, put each decision where it belongs, and then delete the plan: what the app does in `docs/features.md`, storage in `docs/storage.md`, the rules of one part in the document of that part, process in this document, tools and traps in the topic document. Keep only what stays true after the work. Do not copy the steps or the completion checks.
- A question for the owner does not stop the work. Write it in the section "Questions for the owner": the part of the work, what blocks it, the options, and your recommendation. Do every part that does not depend on the answer. When every other part passes its checks, ask all the questions at once. A choice that the plan leaves to the implementer is not a question: make it.

## Design system

- The UI follows the design system "Quire" in `design/quire/` (`design/quire/README.md`). If the design and `docs/features.md` disagree, the design wins: change `docs/features.md`.
- A screen or state that no board shows gets a new board first, in the same commit as the work or before it.
- Do not edit a generated asset of `design/brand/` by hand. Change its program and run it again (`docs/ui/design-assets.md`).

## Work

- A task goes through the loops of `docs/build-and-test.md`, "The loops of a task": A (code and the one test), B (clippy and the tests that the change can affect, which you choose), C (only for a change of the UI: snapshots and captures), and E (the full gate, which `tools/land` runs). D (all captures, the manual, macOS, Windows) runs only when the owner asks. After loop B (and C), commit, and run `tools/land` in the checkout of the branch ("Landing on main"). If `tools/land` often fails on something that loop B did not check, write a rule for the choice of loop B here.
- Loop J (the journeys of `docs/journeys.md`) runs for a change of a journey, of `tools/journeys`, or of `tools/ax-probe`, and when a task asks for it. A new journey counts only after 20 passes on Linux and on macOS, and after a planted fault fails it with a clear record. After the last Linux run, release the lease of the desktop VM (`dc-lease release readwyn-linux-desktop --repo <worktree>`): a finished run keeps its slot until the lease ends.
- The checks of a change do not include Windows. Run a Windows build, test, capture, or package only if the owner asks (the owner, 2026-12-04).
- Test-driven development: write a failing test, see it fail for the expected reason, write the minimum code that makes it pass, and refactor.
- A task that opens windows, takes keyboard focus, or sends synthetic input runs in a VM: `tools/readwyn-vm` (macOS), `tools/readwyn-linux`, or `tools/readwyn-windows`. Do not send clicks or keystrokes to the host. Build on the host, and copy only the finished binary into the guest. The build server and its leases: `docs/platforms/vm-linux.md`, "The build server: the connection and the leases".
- If a change affects what the UI draws or how it handles input, deploy it, capture it, read the PNG, and compare it with its board. A passing test does not prove that the UI is correct.

## Landing on main

`tools/land` is the only way to `main` (`north-star.md`, rule 1). Run it in the checkout of a finished branch. It refuses a checkout with uncommitted changes, and the branch `main` itself. Start it as a background task: it can wait for its turn.

1. It names a missing or old `pre-push` hook (see `tools/land install` below). It installs the hook only after its own push passed, so a landing that fails leaves the clone as it was.
2. It waits for its turn: the lease of the one slot of the pool `readwyn-land` of `dc-lease`. One branch lands at a time, also from another machine, because all the machines share the state of the leases. If the landing stops (a failure, Ctrl-C, a kill, or the end of its terminal), its helper process releases the turn at once. If the helper dies too, the lease ends after 5 minutes. A second landing or `tools/land check --macos` in the same checkout stops at once: it would share the turn, and end it.
3. It resets the tree of the landings to the head of the branch, and removes each untracked and ignored file of that tree except the build folder `target/`. It fetches `origin/main`, and merges it in that tree. If the merge has a conflict, it names the files and stops.
4. The quick checks: `cargo fmt --all --check` and `cargo test -p ryn-repo-rules`.
5. Three checks at the same time:
   - The gate in a Linux work container, loop E of `docs/build-and-test.md`: `box sync`, `box cargo clippy --workspace --all-targets -- -D warnings`, `box cargo build -p ryn-app --bin readwyn`, and `box cargo nextest run --profile container --workspace` without the daily set ("The gate and the daily set").
   - The journey step (`tools/land-tool/src/journey.rs`): the journey `gate` of `docs/journeys.md` once on Linux, with `cargo run -q -p ryn-journeys -- run linux gate --slot-wait 600` in the tree of the landings. It starts after `box sync`. It builds the app in release in the work container of the tree of the landings, and runs the journey in a slot of the pool `readwyn-linux-desktop` under the lease of the same tree. If the run fails, the step runs the journey again once:
     - If the second run passes, the record says `journey pass N s (passed at the second run; the first run: …)`. The detector `landings` of the next repair run then gives the finding `journey-gate` of the kind `unstable`.
     - If the second run fails too, the landing stops, and it does not wait for the macOS VM: the macOS check stops when the gate and the journey have both ended. The output names the failed step of the journey and its record folder (`target/journeys/<run>/linux/gate-1` in the tree of the landings).
     - The landing goes on with `journey not-checked N s (<reason>)` for a closed list of reasons only (`MACHINE_REASONS` of `tools/land-tool/src/journey.rs`): no free desktop slot within 10 minutes after the build, the VM or its session does not start, the owner closed a pool (the reason of the owner), or the run passes 45 minutes. Each other end is a failure: a failed release build or package, an app or a `readwyn-cli` that does not start, a `NOT RUN` for another reason. A run that ran and failed is never "not checked". The detector `journeys-linux` of the next repair run runs each journey, also `gate`, on the head of `main`. 3 landings or more without a journey of the last 20 give a finding.
     - The runner runs in its own process group: a stop or the time limit ends the group, and the step then releases the desktop slot of the tree of the landings. The tree keeps the run folders of the last 20 runs, without their builds. No option turns the journey step off.
   - The macOS check: clippy of the workspace with `-D warnings`, then the build of the program `readwyn` of `ryn-app`, in the macOS VM, under the lease of the pool `readwyn-macos` (`tools/land-tool/src/macos.rs`). The check waits for the VM in at most 10 waits of 10 minutes (the owner, 2026-12-20). One `dc-lease claim` keeps the place of the landing in the queue for all the waits. Each wait lasts 10 minutes: if a claim fails, the check waits for the rest of that wait, and then a new claim starts the next wait. The new claim joins the queue again. At the start of each wait, the output says `macos: wait N of 10 for the VM (holder: HOLDER)`, and the record names the wait in which the VM came. During the waits the landing holds its turn, so each other landing can wait up to 100 minutes more. If the VM does not come in the 10 waits, does not answer after its claim, has too little free space after the cleanup of its disk, or the cleanup refuses to run (`docs/platforms/vm-macos.md`, "The disk of the VM"), the copy to the VM fails, the connection ends during the build, or the build passes 45 minutes, the landing goes on, and its record says "macOS not checked" with the reason. While the owner closed the pool (`docs/platforms/vm-linux.md`, "The build server: the connection and the leases"), the record of each landing has `Land-check: macos not-checked 0 s (the owner closed the macOS VM)`. After the owner opens the pool, the next repair run checks the head of `main` on macOS (clippy and the tests). No option turns the macOS check off.
6. If each changed path is a document, the gate, the journey, and the macOS check do not run. A document is a Markdown file in `docs/` or in the root that no Rust source names in a string (`"docs/engine/cli.md"` or `/docs/engine/cli.md`). If the search of the sources fails, the path counts as code. The quick checks still run the tests of `ryn-repo-rules`, which read every document. Each other path is code, also `locales/`, `design/`, and `site/`.
7. If each check passed, it pushes one landing commit. Its first parent is the old `main`, its second parent is the checked merge, and its tree is the tree of the checked merge. Before the push, it makes sure that the tree of the landings is still at the checked merge and has no change, and that the branch is still where the landing found it. If the tree changed, the landing stops and names the changed paths. If the branch moved, the landing stops. If `main` moved, it merges and checks again, at most 3 times. It never forces a push.

The checks read only the tree of the landings, never the checkout. An edit in the checkout during a landing does not change what lands. The tree of the landings is a detached worktree at `land/landing` in the common git folder of the clone, one for each clone, so its builds stay warm. The tool makes it with `git worktree add`, not with `git cow`: the tree is internal to the tool, and its work container keeps the build. The logs of each check are in the folder `land` of the git folder of the checkout.

After a passed landing, `main` has the landing commit, and the branch moves to the checked merge (a fast-forward). If the branch cannot fast-forward, the output names the command that does it. After a failed landing (a failed check, a conflict, a stop, or a refused push), `main` and the branch are as they were. The tree of the landings keeps the failed merge until the next landing resets it. The output names the failed check, the lines of its output that name a failed test, a panic, or an error, and the last 40 lines; the full log is in the folder `land`.

The tool that lands is the tool of `origin/main`, not the tool of the branch: a branch cannot change the checks that it must pass. `tools/land` builds `tools/land-tool` from `origin/main` in the folder `land/tool` of the common git folder, keeps the binary in `land/bin`, and builds again only when `origin/main` moves. If `origin/main` has no `tools/land-tool`, it uses the tool of the checkout.

If the tool of `origin/main` does not build, or fails each landing, no branch lands with it, also not its fix. `tools/land` says so when the build fails. The way out is for the owner only:

1. Fix `tools/land-tool` on a branch, and check the fix with `cargo test -p ryn-land`.
2. The owner runs `RYN_LAND_TOOL=checkout tools/land` in the checkout of the fix. The tool of the checkout lands the fix, with all its checks.
3. The record of that landing says `Land-tool: <commit> of the checkout`, and `tools/land check` lists it under "tool of the checkout". It does not fail the check.

`tools/agent-guard` refuses each variable `RYN_LAND_*` in a command of an agent, so only the owner can choose the tool of the checkout.

The output gives the time of each step. Measured on 2026-12-18 from a build server without macOS, with a warm work container and the VM free: the turn 0 s, the merge 1 s, `fmt` 18 s, `ryn-repo-rules` 32 s, the gate 262 s (`sync` 4 s, `clippy` 8 s, `build` 5 s, `nextest` 245 s). In all 317 s. The macOS check of the workspace, measured alone, took 246 s. A gate in a work container with a cold tree took 754 s.

### The gate and the daily set

The step `nextest` of the gate runs each test of the profile `container` of `.config/nextest.toml` that is not in the daily set. The detector `gate` of `tools/repair` runs the daily set each day after the gate. A test of the daily set that fails is a finding of the gate, and the report of the repair run names it on the same day. `tools/land-tool/src/daily.rs` is the one home of the list of the daily set. Each test that the profile `container` leaves out runs in the place that `ELSEWHERE` of `tools/repo-rules/src/daily.rs` names. The rules `each_test_is_in_the_gate_or_in_the_daily_set` and `the_daily_set_names_only_tests_that_exist` check the lists and the data of a user.

- The limit: the step `nextest` takes 3 minutes or less at a normal load of the build server. With 15 or more agents at work on the server, it takes up to about 4 minutes; the owner accepted this time on 2026-12-20.
- The rule of the daily set: a test leaves the gate only if its CPU time in a work container (with its child processes) is 2 s or more, and one of these holds:
  - Its module keeps a test in the gate. The module of a test is its path without its name and without a last part `tests` or `..._tests`: a file of unit tests belongs to the module that it tests. In an integration test, the module is the first part of the path, the file of the test.
  - It is a test of a look: the 3D library (`ryn-render3d`, `ryn-scene3d`, `ryn-library3d`) or the layout of the screens (`ryn-ui-layout`). Such a test goes to the daily set also if its module then has no test in the gate: today `ryn-render3d::docs`, `ryn-scene3d::bases`, `ryn-scene3d::dressing`, and `ryn-scene3d::dressing_plain`.
- A test that guards the data of a user stays in the gate, whatever its time: the stores, the sync, the writes to an e-reader, the formats, and the protocol. `USER_DATA` of `tools/repo-rules/src/daily.rs` names these packages, and `USER_DATA_EXCEPTIONS` gives each exception with its reason.
- A new test goes into the gate. A test goes into the daily set or back only by the rule, with its CPU time in the comment of its entry.
- A test that skips in each run of its set is in neither set. The work container runs each test that checks for the superuser as a normal user (`docs/build-and-test.md`, "Tests as a normal user"), so a test of a missing permission runs in its set. The rule `each_test_that_checks_for_the_superuser_runs_as_a_normal_user` checks it.
- A test with `#[ignore]` runs in no set of the gate. Its reason starts with the place where it runs and a colon, from the closed list `IGNORE_PLACES` of `tools/repo-rules/src/daily.rs` (for example `on request, the speech checks:`). The owner accepted on 2026-12-20 that the tests of each place `on request` run only on request, also the places other than Windows and the speech checks. A `cfg_attr` that ignores a test only on Windows or only on macOS needs no place: Linux runs the test. A test that can run in the gate or in the daily set has no `#[ignore]`. The rule `each_ignored_test_names_where_it_runs` checks it.

The record of a landing is the trailer block at the end of the message of the landing commit:

```
Landed-by: tools/land
Land-tool: 0123456789ab of origin/main
Land-check: fmt pass 18 s
Land-check: repo-rules pass 32 s
Land-check: sync pass 4 s
Land-check: clippy pass 8 s
Land-check: build pass 5 s
Land-check: nextest pass 245 s
Land-check: journey pass 260 s
Land-check: macos not-checked 6000 s (the macOS VM did not answer in 10 waits of 10 min)
```

`git log --first-parent origin/main` shows one commit for each landing. `tools/land check [RANGE]` reads each commit of the first-parent line of `origin/main` in RANGE (default: from the first landing to the head) and prints how many it read. A commit fails the check if it has no record, a record with a failed check or with a command of a test in place of a check, a record without the full set of checks, not two parents, or a tree that is not the tree of its second parent. The full set is `fmt`, `repo-rules`, `sync`, `clippy`, `build`, `nextest`, `journey`, and `macos` (the journey and `macos` can be "not-checked"), or `fmt`, `repo-rules`, and `gate`, `journey`, and `macos` skipped for documents only. A record of a landing before the journey step has no `journey`; after the oldest landing with a `journey`, a record without it fails. A record that says "documents only" also fails if the landing changes code. The check exits with 1 if a commit fails. It marks each landing of documents only, then lists the landings whose macOS check or journey did not run, and the landings of the tool of the checkout.

- `tools/land check --macos` runs the macOS check on the head of `origin/main`. It exits with 0 if the check passed, 1 if it failed, and 3 if the VM did not answer or the owner closed the pool.
- `--dry-run` does everything except the push. `--remote NAME` and `--branch NAME` name another remote and branch: the tests of `tools/land-tool` use a temporary bare remote, and never `origin`. A check that a test injects with a variable `RYN_LAND_*` reaches only a remote whose addresses are local paths: `url`, `pushurl`, and each push address after `insteadOf` and `pushInsteadOf`.
- `tools/land install` installs the `pre-push` hook in the common git folder of the clone, so it holds in every worktree, also in a worktree of an older branch. The hook refuses a push that changes or deletes `refs/heads/main`, unless `tools/land` started it. The hook refuses each push of a branch or a tag that has a first commit that the history of `main` does not have, also from `tools/land`: such a branch comes from an older repository, and its history must not become public. A push of another branch passes. Each landing whose push passed installs the hook again if it is missing or old, and `tools/land check` names a missing or old hook. If the file holds another hook, `tools/land` does not change it and stops. If `core.hooksPath` is set, git does not run the hook: `tools/land` stops and names `git config --unset core.hooksPath`.
- `tools/agent-guard` refuses, for an agent: the usual spellings of a push to `main`, a push with `--all` or `--mirror`, `--no-verify` on a push, a change of `core.hooksPath`, a write to the git hooks folder, and an assignment of a variable `RYN_LAND_*`. A spelling that the guard does not catch meets the hook. A push without a refspec (`git push`) passes the guard; on `main`, the hook refuses it.
- The guard also refuses a merge on GitHub: `gh pr merge`, a call of the API of GitHub with `gh api`, `curl`, or `wget` that merges or moves `refs/heads/main`, and the tool `mcp__t3-code__pull_request_merge`. It reads a command also behind `timeout`, `nohup`, `command`, `xargs`, and the like, and in a script of `bash -c`, `sh -c`, or `eval`.
- The guard catches the common forms only, and the merge button of the GitHub web page is not covered. A commit that reaches `main` another way has no record of a landing, and `tools/land check` names it.

## Before a release

A release is a commit of `main` whose builds go to the users: `tools/make-app --store` (`docs/build-and-test.md`, "The Mac App Store build"), `tools/make-linux-packages` (`docs/platforms/linux.md`, "Packages"), and the package of `docs/platforms/windows.md`. Before the builds of a release, do these steps:

1. Choose the commit of the release on `main`. Make a worktree at that commit: `git cow add <path> <commit>`.
2. In that worktree, run all journeys on Linux and on macOS, each as a background task: `cargo run -p ryn-journeys -- run linux` and `cargo run -p ryn-journeys -- run macos`.
3. Read the summary line of each run. Each must say `N runs: N PASS, 0 FAIL, 0 NOT RUN`. A `NOT RUN` is no pass: run that journey again. If a journey fails, do not release the commit. The journey `old-data` opens the saved home of each earlier release in this build (`docs/journeys.md`, "Old data").
4. From the beta release on: in that worktree, save the home of the release on each system, each as a background task: `cargo run -p ryn-journeys -- run linux home-seed --save-home tools/journeys/homes`, and the same with `macos`. Each line names the new folder `tools/journeys/homes/<system>/<build>/`. Land the two folders on `main` with `tools/land`.

## The repair run

Each day at 02:30 UTC, a scheduled task of the T3 server runs the skill `repair` (`.claude/skills/repair/SKILL.md`). `tools/repair detect` writes each fault of `main` as one finding in `~/.local/state/readwyn-repair/` (`open/`, `closed/`, `escalated/`). Subagents repair each finding that a rule decides, and land with `tools/land`. A decision of the owner goes to `escalated/`.

- To add a finding, write the fault in free text to a file in its `inbox/`.
- To stop the repairs, create its file `STOP`. To stop the daily check, delete the scheduled task.
- A closed pool `readwyn-macos` keeps the repair run off the macOS VM too.
- The detector `windows-clippy` holds the rule of the Windows build of `docs/platforms/windows.md`, "Builds".

The share of wide commits: 5 % or less. The detector `co-change` of `tools/repair` measures it each day. It counts the newest 200 commits of `main` that are not merges and that touch `crates/`. It never counts the first commit of the repository. A commit is wide if it touches five or more folders `crates/<name>/`. Under 50 counted commits, the detector gives no finding. It does not run in a shallow clone. A finding goes to the owner. No agent repairs it, and nobody cuts one change into several commits to pass the count.

## The disk of the host

Many sessions share the disk of the T3 server, and a full disk stops each of them. One cleanup (`ryn_land::host_disk`) frees it, in two rungs:

1. The worktrees of the repairs that ended. `tools/repair clean` runs at the start of each repair run, and `tools/repair landed`, `escalate`, and `answer` run it at once for their finding if it ended; a removal that fails waits for the next `tools/repair clean`. For each finding that landed, was confirmed, was escalated, or was kept, and only for its id, it removes `~/.worktrees/readwyn/<id>` on the branch `repair/<id>` and `~/.worktrees/readwyn/<id>-review` on `repair/<id>-review`, with `git cow remove --warm` from the main checkout. The path and the branch come from the id, never from a text of a record, and `tools/repair start` accepts only the branch `repair/<id>`. A branch of a landed repair goes with `git branch -d` only if it is in `origin/main`. The branch of an escalated repair stays for the owner: it costs no space. The worktrees of a finding that is open or in repair stay: a later attempt continues in them.
2. The cargo output of the landed idle worktrees. If the disk has less than the limit free, the cleanup removes in `target/` only what cargo writes: a profile folder (it holds `.fingerprint/` or `.cargo-lock`), a nested target folder (it holds `CACHEDIR.TAG`), and a folder of a target triple. Each other entry stays: `target/journeys`, `target/agent-guard`, the captures and their approved baselines, the logs, a program that a gate runs, and each name that nobody foresaw. This rung acts on each worktree of `~/.worktrees/readwyn/` and of `~/.t3/worktrees/readwyn/` whose branch is in `origin/main` and in which no work went on for 12 hours. It measures after each worktree, and stops at the limit.

If the disk is still under the limit after rung 2, the owner gets the finding `host-disk-free-space-any`, with the largest build folders (one `du -sk` of each `target` of `git worktree list`) and the session folders of `/tmp/claude-<uid>`, named only. `tools/land` runs one `df` after the turn of each landing, and under the limit rung 2. It never stops the landing, and its lines go to the output and to `landings.log`.

The limit is 47 GiB free: the floor of 20 GiB under which `tools/repair detect` builds nothing, 24 GiB for the peak of one repair run (3 repairs and 3 reviews, each a worktree of about 4 GiB on 2026-12-19), and 3 GiB for the trees of the daily check and of the landings.

Each rung changes only a worktree of `git worktree list --porcelain` of the main checkout that is a direct child of one of the two roots of the passwd home, whose name does not start with `.`, that is no link, and in which no work goes on. Work goes on in a worktree if it is `locked`, if its git folder holds a lease handle (`<gitdir>/dc-lease/*.json`) and `dc-lease status` names it as a holder or a waiter, or fails, if its `HEAD`, its `index`, its `target/`, or a folder of `target/` changed in the last 12 hours, or if a process of `/proc` has its working folder, its program, or an argument in it. The check runs again before each removal. A worktree with a detached head, or with a branch that is not in `origin/main`, stays. The cleanup never touches `/tmp` or a path outside a worktree. Without `/proc` (macOS), it removes nothing. `tools/repair clean --dry-run` names each path that would go and its reason, and removes nothing.

## A fault that a person finds

Each fault that a person finds (the owner, a user, or a reviewer who uses the app) gets, in the same change as its fix, a test at the lowest level that can find it, and a note of why no test found it before. The note is one line in `docs/build-and-test.md`, "Faults that a person found": the fault, the test, and the reason.

The repair run follows this rule: `tools/repair landed` refuses a finding of the inbox of the owner (`owner`) if its landing commit changes no file of tests or adds no line with the id of the finding to that section. One exception: if another change already fixed the fault, the owner names its commit, and `tools/repair answer ID landed COMMIT` refuses it only if the commit changes no file of tests. The note line is not demanded, because a commit on `origin/main` cannot change.

## The data of the user

The owner set these rules on 2026-12-08.

- A failure never destroys data. Each operation completes, or it rolls back to the state before it. Write the new state beside the old one, make it durable, and only then remove the old state.
- Data that the app cannot read is not empty data. A read error never becomes a delete. A file that does not parse is never replaced with defaults or with new values.
- An action that replaces or removes data by design (for example "Send to device again" or "Remove from device") tells the user what goes before it runs, and offers to keep that data first.

## Documents

`docs/README.md` is the map of the documents. A new document gets its line there, in the group of its part.
