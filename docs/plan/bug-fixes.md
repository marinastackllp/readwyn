# Plan: fix the open bugs

A check of the whole code on 2026-12-22 and 2026-12-23 found these bugs. The first 85 fixes are done. This plan fixes the rest: 1,272 bugs in `docs/plan/bugs/`, one document for each bug, and 30 bugs of privacy and security that are not in this repository.

## Questions for the owner

62 documents of `docs/plan/bugs/` and 3 private ones have a question that only the owner can answer. Each one stands at the end of its document. To list them, run `grep -LF 'Open questions: none' docs/plan/bugs/*.md`.

Fix no part of a bug that depends on its open question. Some questions say which part of the bug needs no decision: fix that part. When the other bugs are done, ask all the questions at once, with the options and a recommendation for each.

Open questions: those of the documents above. This plan has none of its own.

## The documents

The name of a document is `NUMBER-ID.md`. The number is the order of the work: the harm first, then how often a user meets the bug. In each group, the bugs with a question for the owner come last.

| Harm | Documents | Bugs | Common | Occasional | Rare | With a question |
|---|---|---|---|---|---|---|
| Lost data | 0001 to 0029 | 29 | 1 | 13 | 15 | 2 |
| Wrong data | 0030 to 0458 | 429 | 57 | 283 | 89 | 10 |
| Crash or hang | 0459 to 0533 | 75 | 1 | 12 | 62 | 0 |
| Broken task | 0534 to 0972 | 439 | 66 | 277 | 96 | 23 |
| False message | 0973 to 1272 | 300 | 29 | 155 | 115 | 27 |

This plan fixes bugs only. Each fix brings the test that proves its bug. Tests for code that has no known bug, and runs of `cargo mutants`, are not part of this plan (the owner, 2026-12-23).

Each document gives what the user does, what goes wrong, the evidence in the code, an idea for the failing test, a hint for the fix, the other reports with the same cause, and the other open bugs in the same file.

- **A document is a claim, not a fact.** One agent found the bug, and a second agent checked it by reading. No test proves it yet. 9 documents say "not sure".
- **The line numbers are those of the commit `7b62e1120eb99d2de957dc6ca419a22ada72ef73`.** The code moved since then: search for the name of the function.
- **A document of `docs/` that is gone** has the form `7b62e1120:docs/PATH.md`: read it with `git show 7b62e1120:docs/PATH.md`. `docs/information/` replaced it. If the code and an old document disagree, the document alone does not prove a bug: find the rule in `docs/information/`, in a design board, in the manual, or in a test. Else find a result that is wrong for a user.
- **Some bugs can be fixed already**, by one of the 85 fixes or by another branch. The documents 0002, 0009 to 0012, 0015, 0017 to 0019, 0021, and 0335 waited for a branch of another session that changed the same files. Check `main` first for these.

**The bugs of privacy and security** are in the folder `~/.local/state/readwyn-audit/private-bugs/` of the T3 server, with the numbers S01 to S30. This repository is public. Do not copy these documents, their steps, or their tests into a commit, an issue, or a pull request before the fix is on `main`. The test lands in the commit of its fix. Fix them after the lost data and before the wrong data.

## Terms

- The **orchestrator**: the agent that runs this plan. It gives the bugs to the workers, checks their results, and lands.
- The **work branch**: the branch of this work. Only the orchestrator changes it.
- A **worker**: one subagent with its own worktree, its own branch, and its own slot of the pool `readwyn-linux`.
- A **group**: closely related bugs that one worker fixes together.

## The work in parallel

The orchestrator uses subagents and worktrees. It does not fix the bugs one after the other by itself.

- Give each worker its own worktree, made with `git cow add` from the head of the work branch. Two workers never share a worktree. Use a worktree again for the next group: put it at the new head of the work branch first. A worktree without a build on the T3 server uses about 250 MB. If less than 30 GiB is free on the disk, make no new worktree, and go on with those that exist.
- Start the next group when a worker ends. Do not wait for the other workers.
- Give two workers no bugs in the same file at the same time.
- Put closely related bugs into one group: the same cause, the same file, or the same part of one feature. Bugs that share only the crate or the kind of harm are not a group. Keep a group so small that one reviewer can check each of its bugs, about 5 bugs at most.
- A group saves reading and builds, not checks. Each bug of a group has its own failing test, its own answer from the reviewer, and its own line in the report. If one bug of a group is not proven or its fix is refused, the others go on without it.
- The report of a subagent is a claim. Before the orchestrator takes a fix, it sees the output of each test from before the fix and from after it, reads the change, and has the approval of a reviewer.

## The steps

1. **Take a bug or a group.** Take the document with the lowest number that no other worker has. Add the closely related bugs, also those with a higher number: the document names the other open bugs in the same file. Steps 2 to 4 apply to each bug of the group.
2. **Check the code.** Read the code at the head of the work branch.
   - If the bug is gone, delete its document. The commit message names the commit that fixed it.
   - If an active branch of another session changes the same files, leave the bug until that branch lands.
3. **Write the test.** Write it before the fix, at the lowest level that shows the wrong result to a user. Run it, and see it fail for the reason of the bug. If it does not fail after an honest try, delete the document, and name the bug as "not proven" in the report.
4. **Fix the cause.** Make the smallest correct change, in the home of the helper (`docs/map.md`, "The crates"). Look for the same cause in the sibling code. Obey `docs/information/storage.md`, "Never lose data of the user".
5. **Review.** Give the tests, their failing output, the fix, and the documents to a subagent that did not write them. For each bug, the reviewer checks that its test fails without the fix, that the cause is gone on each system, and that the fix brings no new fault. For each entry of "Reports with the same cause", the reviewer checks that the fix repairs it too. One approval for a whole group is not enough.
6. **Commit.** One commit holds the test, the fix, and the removal of the document. Each bug of a group gets its own commit. If one change fixes several bugs, one commit holds that change, a test for each bug, and the removal of each document. The subject says what the app does now. It does not name this plan or the ID of a bug. The orchestrator then puts the reviewed commits onto the work branch.
7. **Land.** After each 20 fixes, run `tools/land` on the work branch as a background task. If a check fails, correct or revert the commit that causes it, and land again.
8. **End.** When only the bugs with a question are left, ask the questions. When `docs/plan/bugs/` and the private folder are empty, delete this plan in the last commit.

## The limits that a fix often breaks

`tools/repo-rules` checks these limits. Run `cargo test -p ryn-repo-rules` before each landing.

- `crates/ryn-core/src` cannot grow. Put new code in the crate of its area.
- `docs/information/` holds only what the code does not give. Change a sentence of it only if the fix makes it false. The cause goes into the commit message. Write a comment only if `docs/information/architecture.md`, "Comments in code", allows it: a branch that adds more comment lines than it removes needs a reviewer (`tools/land docs-review`).
- A new text of the interface goes through each language (`docs/information/text.md`). A new state of a screen needs its board first (`design/quire/README.md`).
- A new dependency between two crates needs its row in `docs/information/architecture.md`, "The crates".

## Safety

- Build and test in a work container with `tools/readwyn-linux box cargo`, not on the T3 server. Use at most 7 workers, thus at most 7 leases of the pool `readwyn-linux` (the owner, 2026-12-23): the pool has 10 slots, and other sessions need the rest. Release the lease of a worker that has no work.
- Do not run the GPU tests in a container or a VM. If only a GPU test can prove a bug of a 3D crate, leave its document and name it in the report.
- Never set `RYN_WINDOW_TESTS` or `RYN_CAPTURE` on the host.
- The clean-room rule (`docs/clean-room/README.md`) applies to each worker and each reviewer.
- Do not change the branch or the worktree of another session.

## How long it takes

4 workers fixed 9 to 15 bugs in an hour, and all the bugs take about 5 to 6 days at that speed. If the speed grows with the number of workers, 7 workers fix 16 to 26 bugs in an hour, and all the bugs take about 2 to 3.5 days. Nobody measured 7 workers: the landings and two workers in the same files make the gain smaller.

## Completion checks

1. `docs/plan/bugs/` holds only bugs with an open question for the owner, bugs that only a GPU test can prove, and bugs that wait for a branch of another session.
2. The same holds for the private folder.
3. Each fixed bug has its own test in the workspace that failed before the fix, also a bug of a group.
4. A subagent that did not write the fix approved it for each bug.
5. `origin/main` holds the work branch, and `tools/land check` gives each landing a good record.
6. `dc-lease status` names no worktree of this work, and `git worktree list` shows only the worktree of the work branch.
