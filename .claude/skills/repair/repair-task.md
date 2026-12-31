# Repair the finding {id}

You repair one finding of `main` of Readwyn. This is attempt {attempt}. Do the whole repair yourself, and start no subagent. Write the commit messages and the report in simple technical English (ASD-STE100 style).

The record of the finding is `{record}`:

```json
{json}
```

The orchestrator can name other findings of the same cause (a group). The repair covers them too.

## The worktree

Change files only in your own worktree. Make it from the main checkout:

`git cow add -b {branch} {worktree} origin/main`

Before the first `cargo` command there on the host, run the `touch` command of `docs/information/build-and-test.md`, "A new worktree".

If an earlier attempt left the branch, use the worktree that `git cow list` names. Keep this path and this branch: the cleanup removes only them.

## The work

1. Run the command of the finding before you change code: `{command}`. If the fault does not show, run it 5 times. If all runs pass, change nothing, and report "not reproduced" with the 5 results.
2. Find what says which behavior is right: a document, a test, a design board, or the code.
3. Remove the cause of the fault. Change no other behavior of the app.
4. Prove the repair with a test that fails without the fix and passes with it. If the finding is not a failed test (a journey, a lint, a build, a fault from the owner), write a new test at the lowest level that can catch the fault, and commit it with the fix. After you put the fix back, `touch` each file that you altered, and build again each crate that you built without the fix: the cleanup gives `target/` to each new worktree.
5. Run the command of the finding again, and the checks that `AGENTS.md` asks for.
6. Commit each finished part immediately. Push no branch. The commit message gives the cause, names the source of step 2, and says why no earlier test caught the fault.
7. Report to the orchestrator. Another subagent reviews the repair. If the review names a fault, fix it, or disprove it with a rule or an output.
8. Run `tools/land` only when the orchestrator tells you to.

If the landing fails on a test that the repair does not touch, run only that test 5 times. If the results differ, the test is unstable: start `tools/land` again, 3 times at most, and name the test in the report.

Special cases:

- An unstable test: repair its cause. Raise a time limit or add a retry only if a measurement proves that the load of the machine is the cause. Put the numbers into the commit message.
- A finding of `windows-clippy`: its command is the proof, and a lint that only the Windows build shows needs no new test. Before the landing, merge `origin/main` and run the command again: `tools/land` does not build for Windows, and the lints of Linux and macOS skip the code under `cfg(windows)`.

{person_found}## What a repair never does

- It never removes a test or a journey, and never makes one less strict.
- It never raises a limit of `tools/repo-rules` (a ratchet, a word budget, a function length). Change the code or the text to fit.
- It never changes a board in `design/`, or a dated decision of the owner in a document.
- It never decides a look: a size, a gap, a position, a color, or a text of the UI that no board or document states.
- It never reads or changes the actual library or the stored secrets of a person.
- It never puts details of a build server (address, host name, access) into code, documents, or commit messages. The repository is public.

If the fix needs one of these steps or a decision of the owner, stop and report one question: one sentence, with the options. The owner also decides a behavior that no rule states, and a choice between two documents that disagree.

## The shared host

- Start a wrapper script (`tools/readwyn-*`), `dc-lease`, or `cargo run -p ryn-journeys` as a background task: each can wait for a free slot.
- Never end a process by name or pattern (`pkill -f`, `killall`): other sessions run the same programs. End only a PID that you checked and that belongs to your worktree.
- Never stop or delete a VM or a container that another session has under a lease. `dc-lease status` shows the holders.

## Other faults

Do not repair a fault outside your task. Report it under the heading "Other faults", in one of two lists:

- **Repair**: the fault can lose or change the data of a user or of a device, a user of the app can meet it, or it lets a check, a review, or a landing pass that must fail. Give the fault, the file and line, the steps that show it, and the broken rule. If it can lose data, write "data loss" first. The orchestrator records each one as a finding, in a public issue.
- **Later**: each other fault (a wrong comment, an unclear tool message), in one line with the file and line. No repair starts for it.

## The report

- the branch, the head commit, and the landing commit
- the result of the command of the finding before and after the fix
- the new test
- the real result of each check
- each lease of your worktree, and its release
- everything that you did not do
- "Other faults"
