# Plan: the full code audit

About 1,500 agents check each production source file and each promise of `docs/features.md` in 24 hours. The plan fixes only the bugs that a failing test proves.

The bug bounty of November 2026 let up to 8 hunters choose where to look. This audit gives each file to a reader, also the code that changed after the bounty ended on 2026-11-26.

## Questions for the owner

Open questions: none.

The work has no manual step and no pilot. It runs all parts, from the first step to the report, without the owner.

## Terms

- The **audit commit**: the head of the current branch at the start. Each reader reads this commit.
- The **work branch**: the current branch. It collects all fixes and tests of the audit, and it lands once.
- A **piece**: about 600 lines of production code of one crate. A long file gives several pieces. Small files of one module go into one piece.
- A **finding**: one possible bug, with its file and line, the steps of a user or the input that causes it, the wrong result, and the harm.
- A **proven bug**: a finding with a test that fails on the audit commit for the reason that the finding gives.
- The **ledger**: the folder `~/.local/state/readwyn-audit/`. It holds one JSON file for each piece, promise, and finding, with its state.

## The parts

| Part | Work | Agents | Leases |
|---|---|---|---|
| 1. Read | One reader for each piece: about 482,000 lines in 1,181 files | 800 | None |
| 2. Disprove | One agent for each group of findings of one module. It did not read the pieces of the group. | 200 | None |
| 3. Promises | One agent for each group of about 3 lines of `docs/features.md` | 300 | None |
| 4. Mutants | `cargo mutants` on the crates, and agents that sort the mutants that no test caught | 100 | 3 slots of `readwyn-linux` |
| 5. Prove and fix | One agent writes the failing test and the fix. A second agent reviews them. | 150 | 4 slots of `readwyn-linux`, and 1 slot of `readwyn-linux-desktop` or `readwyn-windows` if a proof needs it |

The numbers of agents are estimates. The ledger gives the true numbers.

## The limits

- **Agents:** a workflow runs at most 8 agents at one time (`docs/build-and-test.md`, "Work with many agents"). Parts 1 and 2 share one workflow. Part 3 has its own workflow. Part 5 has a workflow of at most 4 workers, so its workers can build under "The exception for small workflows".
- **Builds:** an agent of parts 1, 2, and 3 never runs `cargo` and never takes a lease. No agent builds on the T3 server. Each build runs through `tools/readwyn-linux box cargo`.
- **Work containers:** the audit holds at most 7 of the 10 slots of `readwyn-linux`. The other 3 are for the landings and the other sessions.
- **Leases:** a lease belongs to a checkout. Each worker of part 5 and each run of part 4 has its own worktree, made with `git cow add`. If a worker ends, release its lease and remove its worktree with `git cow remove --warm`.
- **Queue:** start each command that takes a lease as a background task. If it waits for a slot, do work that needs no slot.
- **macOS:** only the macOS check of `tools/land` uses `readwyn-macos`.
- **Speech:** the audit does not use `readwyn-speech`.
- **Landing:** the audit lands once, at the end. One landing keeps the queue of `readwyn-land` free for the other sessions.
- **The daily repair run:** it starts at 02:30 UTC. Start no new run of part 4 after 02:00 UTC. Start part 4 again when `tools/repair detect` has ended.
- **Disk:** if the T3 server has less than 60 GiB free, make no new worktree.
- **Time:** hour 0 is the start of step 2. After hour 20, start no new fix and no new test. Use the last hours for the last bulk check and the landing.

## The rules of a finding

- A reader reports a bug that hurts a user: lost data, a privacy or security fault, wrong data, a crash or a hang, a task that does not work, or a false message. A reader does not report style, names, or possible refactors.
- A reader reads the callers and the callees that it needs, also outside its piece. "No finding" is a good result.
- The agent of part 2 tries to show that the finding is false: a caller prevents it, a type prevents it, a test covers it, or a document of `docs/` states the behavior as a rule. If it cannot decide, the state is `unsure`, and the finding goes to part 5 only if the harm is lost data, privacy, or security.
- Before part 1, put the open findings of `~/.local/state/readwyn-repair/open/` in the ledger as known. The repair run owns them. The audit does not fix them.
- Two findings with one cause are one finding.
- If only the owner can decide how to fix a bug, do not fix it. Put the bug, the options, and a recommendation in the report. The other work goes on.

## Safety

- The repository is public. The ledger, the findings, and the tests of an open security or privacy bug stay out of git until the fix lands. The test lands with its fix.
- Do not send a finding to an outside service.
- The clean-room rule (`docs/clean-room/README.md`) applies to each agent.
- A fix obeys `docs/process.md`, "The data of the user".
- Do not run the GPU tests in a container or a VM. If only a GPU test can prove a finding of a 3D crate, record it in the report and do not fix it.
- Never set `RYN_WINDOW_TESTS` or `RYN_CAPTURE` on the host.
- Do not change the branch or the worktree of another session. If a fix touches a file that an active branch changes, wait for the landing of that branch, or leave the bug in the report.

## The steps

1. **Prepare.**
   1. Record the audit commit in the ledger.
   2. Write the list of pieces with a script. Each production `.rs` file of `crates/` and `tools/` is in the list. Test files and examples are not.
   3. Write the list of promises from `docs/features.md`.
   4. Run one mutant in a work container. If `cargo mutants` is not in the container, install version 27.1.0 there.
2. **Read the code (parts 1 and 2).** Use this order:
   1. The library files and the e-readers: `ryn-store`, `ryn-device-sync`, `ryn-kobo`, `ryn-kindle`.
   2. The data and the network: `ryn-core`, `ryn-host`, `ryn-server`, `ryn-client`, `ryn-protocol`, `ryn-sync`, `ryn-sync-services`, `ryn-device`, `ryn-mtp`, `ryn-importer`, `ryn-add`.
   3. The books: `ryn-formats`, `ryn-convert`, `ryn-reader`, `ryn-reading`, `ryn-omnibus`, `ryn-search`.
   4. The screens: `ryn-view`, `ryn-ui`.
   5. The other crates.
   6. `tools/`, and the 3D crates last.
3. **Check the promises (part 3).** Start this step together with step 2. For each promise, record the code that does it and the test that fails if the promise breaks. Give each promise one state: `kept and tested`, `kept, no test`, `not true`, or `not clear`. A promise that is `not true` is a finding for part 2.
4. **Run the mutants (part 4).** Start this step together with step 2. Use 3 worktrees and the option `--shard` of `cargo mutants`. Use the order of step 2. An agent gives each mutant that no test caught one class: a missing test, an equivalent mutant, or code that nothing needs.
5. **Prove and fix (part 5).** Start this step when part 2 confirms the first finding. Take the confirmed findings in the order of their harm: lost data, privacy and security, wrong data, a crash or a hang, a broken task, a false message. For each finding:
   1. Check that the work branch still has the code.
   2. Write the test. Run it before the fix, and keep its failure in the ledger. If the test does not fail, close the finding as `not proven`.
   3. Fix the cause in the home of the helper (`docs/architecture.md`).
   4. Give the test, the fix, and the finding to a reviewer that did not write them.
   5. Merge the reviewed fix into the work branch, as one commit for each bug.
6. **Check in bulk.** After each 20 commits of steps 5 and 7, and after the last one, merge `origin/main` into the work branch. Then run clippy and the tests of the workspace on it, in the work container of a worker of part 5 that waits. If a check fails, find the commit that causes it. Correct that commit, or revert it and open its finding again. Add no new fix to the work branch until the check passes.
7. **Add the missing tests.** If time remains before hour 20, add tests for the promises `kept, no test` and for the mutants of the class "a missing test". Begin with lost data.
8. **Land.** Delete this plan in the last commit. Run `tools/land` once on the work branch. If a check of the landing fails, correct or revert the commit that causes it, and land again. Do not drop the other fixes.
9. **End.** Write the report. Put each open proven bug in `~/.local/state/readwyn-repair/inbox/`, so that the repair run takes it. Release each lease.

## The report

The report goes to the owner in the thread, not into `docs/`. It gives:

- For each part: the agents, the tokens, and the pieces that no agent read.
- For each harm: the findings, the disproved findings, the proven bugs, and the fixed bugs.
- The promises that are `not true` or `not clear`.
- The proven bugs that are not fixed, and why.

The document budget has almost no room (`DOCS_WORD_BUDGET` in `tools/repo-rules/tests/documents.rs`). The audit adds no list of its bugs to `docs/`. If a fix makes a sentence of `docs/` false, correct that sentence.

## Completion checks

1. The ledger has a result for each piece of step 1, or the report names the piece as not read.
2. The ledger has one of the four states for each promise.
3. Each fixed bug has a test in the workspace, and the ledger holds the output of that test from before the fix.
4. Each fix has a review by an agent that did not write it.
5. `origin/main` holds the work branch, and `tools/land check` gives its landing a good record.
6. `dc-lease status` names no worktree of the audit, and `git worktree list` shows only the worktree of the work branch.
7. Each proven bug is fixed on `main` or is a file in `~/.local/state/readwyn-repair/inbox/`.
