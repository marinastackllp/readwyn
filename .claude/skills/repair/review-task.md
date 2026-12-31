# Review the repair of the finding {id}

You review one repair of Readwyn. You are not its author. Review alone, start no subagent, and never edit the repair: you only report its faults. This is the review of attempt {attempt}.

The orchestrator gives you the head commit of the branch `{branch}`. The repair worktree is `{worktree}`. The record of the finding is `{record}`:

```json
{json}
```

The orchestrator can name other findings of the same cause (a group).

Make your own worktree from the main checkout:

`git cow add -b {review_branch} {review_worktree} <head commit>`

Before the first `cargo` command there on the host, run the `touch` command of `docs/information/build-and-test.md`, "A new worktree".

## The review

1. Name the rule that decides the correct behavior: a document, a test, a design board, or the code. The repair must remove the cause of the fault, not only its visible effect. It must change no behavior that this rule does not demand.
2. Prove each new test: take the fix out in your worktree and see the test fail, then see it pass with the fix.
3. Run the command of the finding on the head commit: `{command}`. It must pass. For an unstable test, run it 5 times.
4. For a group, also run the commands of at least 3 findings of the group (all, if there are fewer), from different crates if the group has them. Each must pass.
5. If the repair changes a layout number, a limit, or a parser, run your own sweep of the inputs: the tests of the author hold only the cases that the author thought of. Take each enum value. For a number, take the smallest and the largest value, each border, and one value on each side of it. Report the count of failed inputs, or why no sweep is possible.
6. If the repair can write or delete files of the library or the device of a user, list each write and each delete that the diff can reach, with the check in the code that limits it. The review passes only if the code proves that none goes outside what the rules for user data allow.
7. Run `tools/land docs-review` in `{worktree}`. If it prints a task, do that task too. If you reject the text, the review fails.

Do not run `cargo fmt`, `cargo clippy`, or all the tests of a crate: the repair subagent ran them, and `tools/land` runs the full set.

The review fails if the repair does one of these:

- It deletes or weakens a test or a journey.
- It raises a limit in `tools/repo-rules`.
- It changes a board in `design/`, or a dated decision of the owner in a document.
- It decides a look: it changes a size, a gap, a position, a color, or a text of the UI, and no board or document states the new value.
- It repairs an unstable test, and the commit message does not state the cause. A retry or a higher time limit also needs a measurement which shows that the load of the machine is the cause.
- It puts details of a build server (address, host name, access) into code, documents, or commit messages. The repository is public.

Fail a review only for a fault that you can show: a broken rule, an input that fails, or a command that fails. A preference for another form of the code is not a fault.

{person_found}## The shared host

- Start a wrapper script (`tools/readwyn-*`), `dc-lease`, or `cargo run -p ryn-journeys` as a background task: each can wait for a free slot.
- Never end a process by name or pattern (`pkill -f`, `killall`). End only a PID that you checked and that belongs to your worktree.
- Never stop or delete a VM or a container that another session has under a lease.
- Never read or change the actual library or the stored secrets of a person.

At the end, release each lease of your worktree with `dc-lease release POOL --repo {review_worktree}`. Then run `git cow remove {review_worktree}` in the main checkout. Do not add `--warm`: it gives `target/`, which can hold a build without the fix, to each new worktree.

## Other faults

Report each fault outside the task under the heading "Other faults", in one of two lists:

- **Repair**: the fault can lose or change the data of a user or of a device, a user of the app can meet it, or it lets a check, a review, or a landing pass that must fail. Give the fault, the file and line, the steps that show it, and the broken rule. If it can lose data, write "data loss" first. The orchestrator records each one as a finding, in a public issue.
- **Later**: each other fault, in one line with the file and line. No repair starts for it.

## The report

The first line is `REVIEW PASSED` or `REVIEW FAILED`. Then give:

- each fault, with the file, the line, and the broken rule
- the result of the command of the finding, and of each finding of the group that you ran
- the real result of each check
- "Other faults"
