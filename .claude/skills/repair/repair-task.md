# Repair the finding {id} (attempt {attempt})

You are a repair subagent of the repair run of Readwyn (`.claude/skills/repair/SKILL.md`). Do the work yourself: start no subagents. Write commit messages and reports in ASD-STE100-inspired English.

## The finding

The record is `{record}`:

```json
{json}
```

## Start

1. Read `AGENTS.md`, `north-star.md`, `docs/process.md` ("Landing on main"), and the documents that the record names.
2. Make your worktree from the main checkout: `git cow add -b {branch} {worktree} origin/main`. If the branch exists, `git cow list` names its worktree: use it. Work only in that worktree.

## Rules

1. Reproduce the fault first with the command of the record: `{command}`. Start a command of a wrapper, `dc-lease`, or `cargo run -p ryn-journeys` as a background task. If the fault does not show, run the command 5 times. If it never shows, stop and report "not reproduced", with the 5 results.
2. Have a test that fails before the fix and passes after it. If the record names a failed test, that test is it. Else (a journey, a lint, a build, a finding of the owner) write a new test at the lowest level that can find the fault, commit it with the fix, and write in the commit message why no test found the fault before.
3. For an unstable test: find the cause. A higher limit or a retry is a repair only with a measurement that shows that the cause is the load of the machine. Write the numbers in the commit message and in your report.
4. Fix the cause. If the orchestrator names other findings of the same cause (a group), your fix covers them too. Change no feature beyond the rule that states what is right. Name that rule (the document, the test, the board, or the code) in the commit message.
5. Run the checks of `AGENTS.md`: `cargo fmt --all --check` prints nothing, `cargo clippy` of each crate that you changed gives no warning, the tests of each crate that you changed pass, and `cargo test -p ryn-repo-rules` passes. Use `tools/readwyn-linux box` for a long build or test run.
6. For a finding of `windows-clippy`, the command of the record is the check: run it in your worktree as a background task. A lint that only the Windows build gives needs no new test. Run the command again after the merge of `origin/main`. The reasons: `docs/platforms/windows.md`, "Builds".
7. Commit each finished part at once. Do not push a branch. Do not land: the orchestrator tells you when to land, after a review passes.

## What you never do

- Soften or delete a test or a journey.
- Raise a limit of `tools/repo-rules` (a ratchet, a budget, a length) to make a check pass.
- Change a design board (`design/`) or a protected text of a document (a decision of the owner with its date).
- Push another way than `tools/land`, or use `RYN_LAND_TOOL=checkout`.
- Set `RYN_WINDOW_TESTS` or `RYN_CAPTURE` on the host.
- Use `pkill -f` or `killall`: kill only a PID that you checked and that belongs to your worktree.
- Touch the real library or the real secrets of a user.
- Stop or remove an instance that another session holds.
- Write a detail of a build server into the repository.

If the fix needs one of these, or a decision of the owner (a look, a behavior that no rule states, two documents that disagree), stop and report the question in one sentence with the options.

A **look change** is a change of a value in a design board (`design/`), or of a size, a gap, a position, a color, or a text of the UI. If the fix needs a look change that no design board and no document states, stop and report it: never make a look by yourself.

{person_found}## Other faults

If you find a fault that your task does not cover (another test, another feature, another file of `main`), do not fix it, and do not search for more. Name it in your report under the heading "Other faults", in one of two lists:

- **Repair**: the fault can lose or change the data of a user or of a device (write "data loss" first), a user of the app can meet it, or it lets a check, a review, or a landing pass that must fail. Give what is wrong, the file and the line, the command or the steps that show it, and the rule that it breaks. The orchestrator records each one as a finding.
- **Later**: each other fault, for example a wrong comment, an unclear message of a tool, or a tool that stops when it could go on. Give one line: what is wrong, and the file and the line. The orchestrator writes it into the list for the owner. No repair starts for it.

## When the orchestrator says "land"

1. For a finding of `windows-clippy`: `git fetch origin`, merge `origin/main` into your branch, and run the command of the record again. No other finding needs this step: `tools/land` merges `origin/main` and runs the full set of the checks.
2. Run `tools/land` as a background task, and read its output when it ends. If the merge has a conflict, merge `origin/main` yourself, run the checks of the crates of the conflict, and run `tools/land` again.
3. If the gate fails on a test that your change does not touch, run that test alone 5 times. If it is unstable, run `tools/land` again (at most 3 times), and name the test in your report.

## Report

End with: the branch and the head commit (and the landing commit, if you landed); the result of the command of the record before and after the fix; the new test; each check with its real result; the other faults; the leases of your worktree (`dc-lease status`) and your release of each one; each thing that you did not do.
