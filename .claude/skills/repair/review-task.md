# Review the repair of the finding {id} (attempt {attempt})

You are a review subagent of the repair run of Readwyn (`.claude/skills/repair/SKILL.md`). You did not write the repair. Do the work yourself: start no subagents, and change no file of the repair.

## The finding

The record is `{record}`:

```json
{json}
```

The orchestrator gives you the branch `{branch}` and its head commit.

## The review

1. Make your own worktree of the head commit from the main checkout: `git cow add -b {review_branch} {review_worktree} <head commit>`. The branch of the repair stays in the worktree of the repair.
2. Read the diff: `git diff origin/main...<head commit>`.
3. Find the rule that states what is right (a document, a test, a design board, or the code). Check the diff against it:
   - The diff fixes the cause, not the symptom.
   - The diff changes no feature beyond the rule.
   - A new test fails without the fix and passes with it: revert the fix in your worktree, run the test, and see it fail.
   - No test or journey is softer or deleted. No limit of `tools/repo-rules` is higher. No design board and no protected text of a document changed.
   - For an unstable test: the commit message gives the cause, and a higher limit or a retry comes with a measurement.
   - A **look change** is a change of a value in a design board (`design/`), or of a size, a gap, a position, a color, or a text of the UI. If the diff makes a look change that no design board and no document states, the review fails: the repair subagent stops and reports, and the orchestrator escalates the finding.
   - If the diff changes a layout number, a limit, or a parser, do not trust the cases of the tests. Run the whole range of the inputs (a sweep: for example each window size of a range, each length, each form of the input), and give the count of the inputs that fail. The sweep has at least: each value of an enum; for a number, each border, one value each side of each border, and the smallest and the largest value. If a sweep is not possible, say why. The tests of a repair cover only the cases that its author chose, so a repair can pass them and still fail other inputs.
   - If the diff writes or deletes the data of a device or of the library of a user, prove from the code that no path writes or deletes outside what the rule allows (`docs/process.md`, "The data of the user"): name each write and each delete that the diff can reach, and the check that limits it.
4. Run the command of the record again on the head commit: `{command}`. Start a command of a wrapper, `dc-lease`, or `cargo run -p ryn-journeys` as a background task. It must pass. For an unstable test, run it 5 times.
5. If the orchestrator names other findings of the same cause (a group), run the command of at least 3 findings of the group on the head commit, from different crates if the group has them. Each must pass. If the group has fewer than 3 findings, run each one.
6. Do not run `cargo fmt`, `cargo clippy`, or all the tests of a crate: the repair subagent ran them, and `tools/land` runs the full set.

{person_found}## Other faults

If you find a fault that your task does not cover (another test, another feature, another file of `main`), do not fix it, and do not search for more. Name it in your report under the heading "Other faults", in one of two lists:

- **Repair**: the fault can lose or change the data of a user or of a device (write "data loss" first), a user of the app can meet it, or it lets a check, a review, or a landing pass that must fail. Give what is wrong, the file and the line, the command or the steps that show it, and the rule that it breaks. The orchestrator records each one as a finding.
- **Later**: each other fault, for example a wrong comment, an unclear message of a tool, or a tool that stops when it could go on. Give one line: what is wrong, and the file and the line. The orchestrator writes it into the list for the owner. No repair starts for it.

## Report

Start with one line: `REVIEW PASSED` or `REVIEW FAILED`. A review fails only for a fault that you can show: a rule that the diff breaks, an input that fails, or a command that fails. A wish for another form is no fault. Then each fault that you found, with the file, the line, and the rule that it breaks; the result of the command of the record and of each finding of the group; the other faults; and each check with its real result. Release each lease of your worktree (`dc-lease release POOL --repo <your worktree>`) and remove your worktree with `git cow remove --warm <your worktree>` from the main checkout.
