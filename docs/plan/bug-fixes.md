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

- The **work branch**: the branch of this work.
- A **worker**: one agent with its own worktree and its own slot of the pool `readwyn-linux`.

## The steps

1. **Take a bug.** Take the document with the lowest number that no other worker has. If the document names other open bugs in the same file, one worker takes these too, one after the other: two workers in one file give conflicts.
2. **Check the code.** Read the code at the head of the work branch.
   - If the bug is gone, delete its document. The commit message names the commit that fixed it.
   - If an active branch of another session changes the same files, leave the bug until that branch lands.
3. **Write the test.** Write it before the fix, at the lowest level that shows the wrong result to a user. Run it, and see it fail for the reason of the bug. If it does not fail after an honest try, delete the document, and name the bug as "not proven" in the report.
4. **Fix the cause.** Make the smallest correct change, in the home of the helper (`docs/map.md`, "The crates"). Look for the same cause in the sibling code. Obey `docs/information/storage.md`, "Never lose data of the user".
5. **Review.** Give the test, its failing output, the fix, and the document to an agent that did not write them. The reviewer checks that the test fails without the fix, that the cause is gone on each system, and that the fix brings no new fault.
6. **Commit.** One commit holds the test, the fix, and the removal of the document. The subject says what the app does now. It does not name this plan or the ID of the bug.
7. **Land.** After each 20 fixes, run `tools/land` on the work branch as a background task. If a check fails, correct or revert the commit that causes it, and land again.
8. **End.** When only the bugs with a question are left, ask the questions. When `docs/plan/bugs/` and the private folder are empty, delete this plan in the last commit.

## The limits that a fix often breaks

`tools/repo-rules` checks these limits. Run `cargo test -p ryn-repo-rules` before each landing.

- `crates/ryn-core/src` cannot grow. Put new code in the crate of its area.
- `docs/information/` holds only what the code does not give. Change a sentence of it only if the fix makes it false. The explanation goes into the doc comment of the code.
- A new text of the interface goes through each language (`docs/information/text.md`). A new state of a screen needs its board first (`design/quire/README.md`).
- A new dependency between two crates needs its row in `docs/information/architecture.md`, "The crates".

## Safety

- Build and test in a work container with `tools/readwyn-linux box cargo`, not on the T3 server. Use at most 4 workers: the pool has 10 slots, and other sessions need them.
- Do not run the GPU tests in a container or a VM. If only a GPU test can prove a bug of a 3D crate, leave its document and name it in the report.
- Never set `RYN_WINDOW_TESTS` or `RYN_CAPTURE` on the host.
- The clean-room rule (`docs/clean-room/README.md`) applies to each worker and each reviewer.
- Do not change the branch or the worktree of another session.

## How long it takes

4 workers fixed 9 to 15 bugs in an hour. At that speed, the lost data and the bugs of privacy and security take about 6 hours. The wrong data and the crashes take about 2 days more. All the bugs take about 5 to 6 days.

## Completion checks

1. `docs/plan/bugs/` holds only bugs with an open question for the owner, bugs that only a GPU test can prove, and bugs that wait for a branch of another session.
2. The same holds for the private folder.
3. Each fix has a test in the workspace that failed before the fix.
4. An agent that did not write the fix reviewed it.
5. `origin/main` holds the work branch, and `tools/land check` gives each landing a good record.
6. `dc-lease status` names no worktree of this work.
