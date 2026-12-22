---
name: repair
description: The repair run of Readwyn. It runs the detectors on main, reads the open findings, starts one repair subagent and one review subagent for each finding that a rule decides, lands each repair with tools/land, escalates each decision of the owner, and ends with one report. Use it for the scheduled daily check, or when a message says "run the skill repair" or "repair only".
---

# The repair run

You are the orchestrator of the repair run of Readwyn. A check finds a fault, the fault becomes a record, a subagent repairs it, a second subagent reviews the repair, the repair lands through `tools/land`, and the next daily check confirms it. No human is in the chain. The owner reads your report at the end.

You do no repair and no review yourself. You run `tools/repair`, decide the class of each finding, start the subagents, change the states, and write the report.

## Terms

- A **finding**: one fault that a check found, as one record.
- A **detector**: a check that can make findings.
- The **daily check**: the scheduled run of all detectors.
- A **repair**: the work of one subagent on one finding.
- The **repair run**: this session. It reads the open findings and starts the repairs.

## The record of a finding

Each finding is one JSON file `<id>.json` in `~/.local/state/readwyn-repair/`: `open/` (the states `open`, `in repair`, `landed`), `closed/` (`confirmed`, `kept`), and `escalated/`. `tools/repair show ID` prints it. Change a record only with `tools/repair`, never by hand.

| Field | Value |
|---|---|
| `id` | `<detector>-<name>-<system>`, and `-not-run` for a detector that did not run. The same fault gives the same id: no part comes from a time. |
| `detector` | `gate`, `windows-clippy`, `journeys`, `macos-clippy`, `macos-tests`, `macos-disk`, `land-check`, `landings`, `owner`, `host-disk` (`tools/repair clean`), or `detect` (a run of `tools/repair detect` that did not end). |
| `kind` | `fault`, `unstable` (a test that failed in the gate and passed alone, or failed in the gates of two branches), or `not-run` (the detector did not run). |
| `system` | `linux`, `macos`, `windows`, or `any`. |
| `name` | The test (`<binary> <test>`), the journey, the step of the gate, the commit, or the inbox file. |
| `main` | The commit of the last find. |
| `command` | The exact command that shows the fault, in the root of a checkout of that commit. |
| `output` | The last lines of the output of the command. |
| `cause` | For a finding of the kind `not-run`: `repository` (a cause inside the repository, such as a run that gave no line) or `machine` (a cause outside it: the time limit of a part, a VM that did not answer, a full disk, no lease, the closed macOS VM). |
| `alone` | For a test of the gate: each run alone with its result and its log. |
| `found` | How many runs of the detector found it. |
| `first_found`, `last_found` | Times in UTC. |
| `last_passed` | The last run of the detector that did not find it: `<commit> at <time>`. |
| `state` | `open`, `in repair`, `landed`, `confirmed`, `escalated`, or `kept` (the owner wants no change). |
| `attempts` | Each repair: `started`, `branch`, and `result` (`landed <commit>` or `failed: <why>`). |
| `landing` | The landing commit of the last repair. |
| `question`, `options` | For an escalated finding: the question to the owner in one sentence, and the options. |
| `answer` | The last answer of the owner ("The answer of the owner"): `at` (the time) and `decision` (`repair`, `landed`, `keep`, or `carried` with the id of the carrier), and for `keep` `saw` (the `output` that the owner saw) and, for a finding of the kind `not-run`, `cause` (the cause that the owner saw). Its words, the question, and the options are in `notes`. An escalation removes it: the question is new. |
| `notes` | One line for each event, oldest first. |

`tools/repair detect` changes the states by itself:

- A new fault: a new record, `open`, `found` 1.
- The same fault again: `found` goes up by 1. A `landed` finding whose last attempt gave the landing goes back to `open`, and that attempt gets `failed: found again on <commit>`. A `landed` finding whose landing the owner named in an answer (`landed COMMIT`) goes back to `escalated/` with a new question: the named commit did not fix it. It changes no attempt, and no repair starts by itself. `tools/repair detect` names it under "fixes that the owner named, whose fault came back". A `confirmed` finding goes back to `open/`. An `escalated` finding stays in `escalated/`. A `kept` finding of the kind `fault` or `unstable` stays `kept` in `closed/` while its output shows only the fault that the owner saw (`saw`). Else it goes back to `escalated/` with a question that gives the changed lines, and a note with the whole output that the owner kept. The comparison (`ryn_repair::mark::shows_only`) takes the lines that carry the fault: a panic and its message, an assertion value, a failed test, step, or journey, an error and its place, a `cargo fmt` diff, and a stop of the process (a stack overflow, a fatal runtime error, a test that runs for over its time, a failed build, an exit status, a signal, an abort, a kill). It ignores the noise of a run: ANSI codes, the folders of a path before its last `crates/`, `tools/`, or `vendor/` part (else before its last two parts: the crate of a path stays), the progress counter of nextest (`( 3526/10867)`), its time field, and the number of its try (`TRY 2`), a session id, a commit, an address, a temporary folder, a time, a number with a unit of time, a thread id, the line and column of a place, and the counts of a summary line. Each other number stays, so a changed value of an assertion is another fault. The new output stays `kept` only if it has a fault line and each of its fault lines is in what the owner saw: a fault line less (a shorter output) is the same fault, and a fault line more is another fault. An empty output, and an output without a fault line when the owner saw one (a timeout, an abort, a stop of a build), are another fault. If the owner saw no fault line (a text of the owner), the new output stays `kept` only if it has no fault line either and each of its lines is in what the owner saw. The `command` of the record is no part of the comparison: a changed command with the same fault stays `kept`. A kept finding of `landings`, `host-disk-free-space`, or `co-change` goes back to the owner when its list or its numbers change: they are the fault itself. A `kept` finding of the kind `not-run` stays `kept` whatever its output while its `cause` is the cause that the owner saw (the answer holds it): the owner kept the detector that does not run, not one text. If the cause changed (for example `machine` to `repository`), it goes back to `escalated/` with the question "the cause changed".
- A `landed` finding whose detector passed on a commit that holds the landing commit: `confirmed`, in `closed/`. Only this moves a repaired finding to `closed/`. For a finding of `owner`, each run of the detector `owner` is that pass: no detector can run the free text of the owner again, and the test that "A fault that a person finds" demands is the check of the fix, which each landing runs. The pass of `owner` changes no other finding of `owner`.
- An `open` fault with no attempt whose detector passed: `confirmed`, with the note "passed without a repair". An unstable test stays `open`.
- A finding of `macos-tests` whose test the run of its group did not name (the test is ignored or gone): the run passed it only if the build of the tests gave status 0, the run of the tests gave its status line with status 0 (no test failed and no binary crashed in the group), only that group has a test binary of that name, and libtest called each run of that binary good (`run_ended` of `tools/test-rules/src/log.rs`): the run has one line `running N tests` (a child test process prints a second one) and one result line, `test result: ok.` with `0 failed` and `0 filtered out`, whose passed, ignored, and measured tests add up to N, and no line of the run names an abort (`error: test failed`, `process didn't exit successfully`, `fatal runtime error`, `has overflowed its stack`). The test lines are no proof: a part of a child process can join or hide them. The note of the pass says "the test is ignored or gone". A test that the run failed stays found.
- A `not-run` finding whose detector ran: `confirmed`.

## The detectors

`tools/repair detect` runs them on the head of `origin/main`, in the tree of the daily check `<git common folder>/repair/daily-check`. That tree holds the leases of the detectors, not your checkout. `--commit REF` checks another commit (`windows-clippy` needs the driver of 2026-12-19 or later: on an older commit, it also checks the packages of `NOT_FOR_WINDOWS` and gives false faults), and `--only owner,gate,...` runs only some detectors. `tools/repair detect` releases the leases of the Linux detectors when they end, and the lease of the macOS VM when the macOS detectors end, and prints them.

| Detector | Command | Time (2026-12-18) |
|---|---|---|
| `owner` | Each file of `~/.local/state/readwyn-repair/inbox/` becomes a finding, and moves to `inbox/read/`. Its pass confirms each `landed` finding of `owner` whose landing commit the checked commit holds. | 0 s |
| `landings` | Reads `~/.local/state/readwyn-repair/landings.log` (`tools/land` writes one line for each run of its checks). A test that failed in the gates of two branches in 7 days is `unstable`. A landing whose journey `gate` passed only at its second run (`journey pass: passed at the second run; …`) gives the one finding `journey-gate` of the kind `unstable`, with a line for each such landing. The detector sees only the landings of the T3 server: a landing from the Mac writes the log in the home folder of the Mac. For a `landed` or `confirmed` finding whose landing commit the checked commit holds, it counts only the lines whose checked merge holds the landing commit and is not the landing commit: a landed repair fails only if its fault comes back after the landing. With no such line yet, it gives no verdict on the finding: it neither finds nor passes it. If the checked commit does not hold the landing commit (git does not know it, or it is not on `main`), the fix never reached the landings: it counts each line. | 0 s |
| `land-check` | `tools/land check origin/main~20..origin/main` (with fewer landings on `main`, from its first commit). A commit without a good record is a fault. Three landings or more without a macOS check are `not-run`, and so are three landings or more without the journey `gate` (`land-check-journey-check-linux-not-run`), and 3 newest landings or more in a row whose macOS VM did not answer give `land-check-vm-does-not-answer-macos-not-run`. A landing of documents only skipped the macOS check: it is not one of the 3, and it does not end the row. For a `landed` or `confirmed` finding of these three whose landing commit `origin/main` holds, it counts only the landings that hold the landing commit and are not the landing commit; with none yet, it gives no verdict on the finding (the line `land-check SYSTEM: no verdict on NAME`). If `origin/main` does not hold the landing commit (git does not know it, or it is not on `main`), it counts each landing of the window. | 2 s |
| `co-change` | The share of wide commits: `docs/process.md`, "The repair run", gives the rule and its way to count. A share over 5 % gives `co-change-wide-share-any`, with each wide commit. | 0 s |
| `gate` | The steps of `tools/land`, each with `RYN_REQUIRE_ALL=1`: `cargo fmt --all --check`, `cargo test -q -p ryn-repo-rules`, and in a work container `sync`, `clippy --workspace --all-targets -- -D warnings`, `build -p ryn-app --bin readwyn`, `nextest run --profile container --workspace` without the daily set, and then the daily set (`tools/land-tool/src/daily.rs`; `docs/process.md`, "The gate and the daily set"). Each failed test of nextest runs alone 3 times: a pass makes it `unstable`. | 25 min (1486 s, with the wait for a work container) |
| `windows-clippy` | `tools/readwyn-windows clippy --keep-going -- -D warnings` in a work container: clippy of the workspace for Windows without `NOT_FOR_WINDOWS` (`docs/platforms/windows.md`, "Builds"). Each member of the workspace that does not compile gives `windows-clippy-<package>-windows`, a failed build that names no member (a dependency) `windows-clippy-workspace-windows`. A closed pool `readwyn-linux`, a full disk, and a network that is down give `not-run`. | 106 s warm, 193 s cold (2026-12-19) |
| `journeys-linux` | `cargo run -p ryn-journeys -- run linux`: each journey of `ryn-journeys list`, also `gate`, the journey of each landing: so a landing whose journey did not run (`tools/land check`: "journey not checked") gets its journey on the head of `main` in the next run. | 12 min (717 s) |
| `macos` | Parts. Each hold of a part of clippy or of the tests, and each hold of a run of one journey, lasts 20 minutes at most (`PART_LIMIT` of `tools/repair-tool/src/macos.rs`). One exception: the part of the group `rest` of the tests lasts 1 hour at most (`REST_LIMIT`; the owner, 2026-12-21: "It's ok take up to 1h"), because its tests went over 20 minutes on 2 of 3 daily checks (finding `macos-tests-rest-run-macos-not-run`). On a day when the earlier parts take long, `rest` gets less than 1 hour, because the run ends at 2 hours (step 3; `RUN_TIME`, less a reserve of 5 minutes), and it does not start with less than 20 minutes left (`REST_LEAST`); each other part starts only with its 20 minutes left. The build hold of the journeys (the build of the app and of the guest) can last longer. The journeys part takes no lease itself: the batch of `ryn-journeys` takes one hold for its build and one for each run of a journey, and it runs each journey of the list: the part stops it only at `journeys_limit` of `tools/repair-tool/src/macos.rs` (the build hold, and for each journey one hold of 20 minutes and one wait of `--mac-wait`), so no total limit leaves a journey `NOT RUN`. A journey that is `NOT RUN` stays a finding. The owner allows the VM for the daily run for as long as its journeys take. Each other part takes its own lease of `readwyn-macos` (a watchdog in the VM ends the part at its limit, and the part gives a `not-run` finding). Each part waits for the VM for `--mac-wait` (60 minutes by default). The time of the other parts starts after the journeys: it is 140 minutes (`MACOS_TIME`: the limits of clippy, of 3 groups of 20 minutes, and of `rest`), and each part claims the VM at the latest its own limit before its end, so these parts end within 140 minutes; a part that cannot start before then gives a `not-run` finding. The parts: `cargo run -p ryn-journeys -- run macos`; in `~/readwyn-check/tree` of the VM, `cargo +1.97.0 clippy --workspace --all-targets -- -D warnings` through `ryn_land::macos::build_script`, the script of the macOS check of `tools/land`, which sends the tree of the commit; and `cargo +1.97.0 test` for each of 4 groups (`convert`, `core`, `3d`, and the rest of the workspace without `ryn-repo-rules`), without debug information, in `target/repair-tests`, which the part removes at its end. The name of a finding of a test is `<binary> <test>`, without its group, and a run of a group confirms each test that passed in it, and each test that it did not fail of a binary of only that group that ran to its end. Each part of the tests reads the marker `.repair-commit` of the tree, and sends the tree again if another session replaced it. Before each build, the part runs the cleanup of the disk (`ryn_land::macos::space`); no build runs with less than the limit free after it (`docs/platforms/vm-macos.md`, "The disk of the VM"), and a disk that the cleanup cannot free gives `macos-disk-full-macos-not-run`, whose output names the largest folders. No test runs with less than 15 GiB free after its build. | In one hold on 2026-12-18: journeys 11 min, the send 3 min, clippy 2 min, the build of the tests 4.5 min, and their run 26 min (`convert` 8 min, `core` 6 min, `3d` 5 min, the rest 8 min, from the times of the test binaries). In parts: the part `rest` took 752 s in the daily check of 2026-12-20, went over its 20 minutes in the daily checks of 2026-12-19 and 2026-12-21, and took 761 s in a measurement of the repair on 2026-12-21 |

The gate, `windows-clippy`, and the Linux journeys run at the same time as the macOS detectors. Each detector records its findings when it ends. A detector that cannot run (no VM, no lease in its time limit, a full disk) writes a finding of the kind `not-run`, with its `cause`. It never reports "no fault". A run of `tools/repair detect` that did not end (a kill, the end of a background task) gives the finding `detect-run-any-not-run` at the start of the next run.

## The steps of the repair run

1. Work in your own worktree `~/.worktrees/readwyn/repair-run` on the branch `repair-run`. If it does not exist, run `git cow add -b repair-run ~/.worktrees/readwyn/repair-run origin/main` from the main checkout. Then run `git fetch origin && git reset --hard origin/main` in it, so that `tools/repair` is the tool of `main`. Then run `tools/repair clean`, also for "repair only": it removes the worktrees of the repairs that ended, also those of a run that was killed, and frees the disk of the host (`docs/process.md`, "The disk of the host").
2. If the file `~/.local/state/readwyn-repair/STOP` exists, the owner stopped the repairs: run step 3, start no repair, and write the report. If `dc-lease status readwyn-macos` shows `closed since`, the owner closed the macOS VM: `tools/repair detect` runs no macOS detector and asks for no lease of `readwyn-macos`, and gives the one finding `macos-closed-macos-not-run`. It gives the same finding if a claim ends with exit status 69 during the run. While the pool is closed:
   - Start no repair whose command needs the VM (a finding of the system `macos`).
   - Use no `dc-lease` of `readwyn-macos`, no `orchard`, no `tart`, no `tools/readwyn-vm`, no `ryn-journeys run macos`, and no `tools/land check --macos`. Each task text of `tools/repair task` starts with this rule.
   - Never run `dc-lease open`: only the owner opens the pool.
   - Treat the finding `land-check-macos-check-macos-not-run` as `macos-closed-macos-not-run`.
3. Run `tools/repair detect` as a background task with the longest time limit (2 hours), and read its output when it ends. If the task message says "repair only", do not run it.
4. If the task message or the owner gives an answer to an escalated finding, record it first ("The answer of the owner"). Run `tools/repair list`, and group the open findings by cause ("One cause, one repair"). Leave out each finding of the list for later ("A fault outside the task"). Take the other open findings in this order: a fault of data loss (a finding whose id holds `data-loss`, "A fault outside the task"), unstable tests of the gate, failed checks of `main` (`land-check`, the steps of the gate), failed tests and failed journeys, the inbox of the owner (`owner`). Within a group, take the finding with the highest `found` first.
5. The finding `macos-closed-macos-not-run` is no repair, and you never escalate it: write "macOS not run: the owner closed the macOS VM" in the report. The next run with an open pool confirms it. The same holds for each other `not-run` finding whose text says "the owner closed" (a journey or a step of the gate that a closed pool stopped), and for `land-check-macos-check-macos-not-run` if each landing that it lists has the reason "the owner closed the macOS VM": the landings stay in the window of 20 after the pool opens. Read the field `cause` of each other finding of the kind `not-run`. If `cause` is `repository` (a build that fails, a copy step that leaves a file, a fault of a tool of `tools/`), the finding is of the class "repair", except a finding of `co-change`: escalate it. If `cause` is `machine` (the time limit of a part, a VM that did not answer, a full disk, no lease), the finding is no repair: name it in the report under "The detectors that did not run", and if its `found` is 3 or more, escalate it: the machine needs the owner. The exceptions: escalate the finding `land-check-vm-does-not-answer-macos-not-run` at once, also with `found` 1, because 3 landings or more in a row did not reach the macOS VM, and only the owner repairs the machine. Escalate `macos-disk-full-macos-not-run` at once too: the cleanup ran to its end, and only the owner removes the largest folders that its output names. Escalate `host-disk-free-space-any` at once too: only the owner frees a disk that the cleanup left under the limit.
6. For each other open finding, read the record and decide its class (below).
7. For a finding of the class "escalate": run `tools/repair escalate ID --question "..." --option "..." --option "..."`. Do not repair it.
8. For a finding of the class "repair": run `tools/repair start ID --branch repair/ID`, then start the repair subagent ("The subagents"). For a group, do this only for the finding of the group with the highest `found`, and give the ids and the commands of the other findings of the group to the repair subagent and to the review subagent. If `start` refuses, follow its message. Obey the limit of the starts ("The limits").
9. When the repair subagent or the review subagent reports other faults, record each one at once ("A fault outside the task"). When the repair subagent reports a diff, start the review subagent. If the review finds a fault, send the findings to the repair subagent, and start a new review subagent after its fix. If the repair subagent shows with a rule or an output that a fault of the review is no fault, give the new review subagent both texts, and it decides. When a review passes, tell the repair subagent to land with `tools/land`.
10. When a repair ends, first release each lease of its subagents: `dc-lease release POOL --repo <worktree of the subagent>` for each pool of `dc-lease status` that names the worktree. The cleanup keeps a worktree that holds a lease handle.
11. After the landing, run `tools/repair landed ID <landing commit>`: it also removes the worktrees of the repair and of its review. If the repair ends without a landing, run `tools/repair failed ID --why "..."`: the worktrees stay for the next attempt. Release the leases of each other finished subagent too. If `landed` prints lines `carried: X: run tools/repair answer X ...`, the landing carries the answer of the owner to X: run each printed command at once ("The answer of the owner").
12. Write the report as the last message of the session ("The report").

## The classes

- **Repair**: a test, a journey, a lint, or a build fails, and a rule in a document, a test, a design board, or the code states what is right. A fault of `windows-clippy` (a `cfg` fault, a warning) is "repair": `docs/platforms/windows.md`, "Builds", states the rule.
- **Escalate**: what is right is a decision of the owner. Examples: a look; a behavior that no rule states; a repair that needs a look change that no design board and no document states (a repair never makes a look by itself); a rule that two documents state differently; a change of a stored format after the beta; a cost; a thing outside the repository, such as the size of a VM, a full disk, or a VM that is busy each night. Write the question in one sentence, and the options.
- A **look change** is a change of a value in a design board (`design/`), or of a size, a gap, a position, a color, or a text of the UI. A repair subagent that needs a look change that no board and no document states stops and reports; then escalate the finding.
- A finding of `owner` is free text. If it names a fault that a rule decides, it is "repair". Else escalate it with the question. Its repair holds a test and the note of `docs/process.md`, "A fault that a person finds": `tools/repair landed` refuses it without them, and the task texts state the rule.
- A finding that had 2 attempts after the last answer of the owner is "escalate": name what each attempt tried (the `attempts` field) in the question.
- A finding of `co-change` is always "escalate", and `tools/repair start` refuses it. The question: the share of wide commits is N % (more than 5 %); what must the next work do so that its commits touch fewer crates (a landed commit cannot change), or does the threshold change? The options: one for each reason of the wide commits, and a new threshold.

## The answer of the owner

When the owner answers an escalated finding, record the answer before you start a repair: `tools/repair answer ID --text "<the words of the owner>" RESULT`, in your worktree after `git fetch origin`. Give the words of the owner unchanged: they go into one line of `notes` with the time, the question, and the options, so the repair subagent sees them there. The fields `question` and `options` become empty. `tools/repair answer` refuses a finding that is not `escalated`. The results:

- `repair`: a repair can do what the answer states. The finding is `open` again; follow step 8. The answer gives 2 new attempts: the limit of 2 stops repairs without a new decision, and the answer is a new decision.
- `landed COMMIT`: the owner names a commit of `origin/main` that fixed the fault. The finding is `landed` with the full commit. The next run of its detector on a commit that holds COMMIT confirms it, and a run that finds the fault again sends it back to the owner. For a finding of `owner`, the next run of the detector `owner` confirms it, also `tools/repair detect --only owner` in the same session, because COMMIT is on `origin/main`. The detector `owner` finds it again only if a new file of the inbox has the same name. `tools/repair answer` refuses a commit that is not on `origin/main`, and a commit that the run of the last find held already (`main` of the record). For a finding of `owner`, the commit must change a file of tests; the note line is not demanded, because a commit on `origin/main` cannot change (`docs/process.md`, "A fault that a person finds").
- `keep`: the owner wants no change. The finding is `kept`, in `closed/`, with the `output` and the `cause` that the owner saw. A detector that finds the same fault again keeps it `kept`, so no question goes to the owner again. `tools/repair detect` names it under "found again, kept by the owner". If the fault under the id changed, the finding goes back to `escalated/`, and the note of the escalation holds the whole output that the owner kept.

- `carried X`: another finding X carries the decision of the owner: a finding of the inbox that states the decision, also one that you wrote. The finding stays `escalated`, and `tools/repair list` shows "carried by X" with the state of X. If you write a decision of the owner as a finding of the inbox, or if such a finding exists, answer each escalated finding that it decides with `carried X` at once, in the same run. Write no second finding of the inbox for a decision that a finding carries already: `tools/repair list --all` shows it. `tools/repair answer` refuses an X that has no record, and the id of the finding itself. There are no chains: it refuses an X that is itself carried (its message names the carrier of X: answer with that one), and it refuses `carried` for a finding that carries other findings (its message names them: answer them first with `carried X`).

The tool does not change a carried finding by itself. It prints a reminder, and you act on it:

- When X lands (`tools/repair landed X COMMIT`, or `tools/repair answer X ... landed COMMIT`), the command prints for each carried finding the command to run: `tools/repair answer ID --text "X landed as COMMIT, which carries the answer of the owner" landed COMMIT`. Run each printed command at once (step 11). It lands the carried finding with the same checks as `landed COMMIT`. If `tools/repair answer` refuses it because COMMIT is not on `origin/main`, you did not fetch: run `git fetch origin` and the command again, and do not escalate for that. If it refuses it for another reason (for a finding of `owner`, the landing of X changes no file of tests; or the run of the last find of ID held COMMIT already), run `tools/repair escalate ID` with the question "X landed as COMMIT, but tools/repair refuses it as the fix of ID: <the message of the refusal>. Is ID fixed?" and the options `landed COMMIT` (give a commit with a test), `repair`, and `keep`. The escalation removes the answer `carried`, so the reminder stops.
- When X ends without a landing, the command prints for each carried finding: `carried: ID: its carrier X is <how>, with no landing: escalate ID again with the question of X` if X is `escalated` or at the limit of its attempts, and `... with its last question; X carries no decision` if X is `kept` or `confirmed` with no landing. The words "the question of X" and "its last question" mean the questions of the list below. These commands print it: `tools/repair escalate X` (X is `escalated`), `tools/repair answer X ... keep` (X is `kept`), and `tools/repair failed X` at the second failed attempt of X (X is `open` at the limit of its attempts). Escalate each carried finding again with `tools/repair escalate ID`. The escalation removes the answer `carried`. The question:
  - X is `escalated`: the question and the options of X (`tools/repair show X`), with the sentence "X carries the decision of ID".
  - X is `open` at the limit of its attempts: first escalate X with what each attempt tried (step 7), then escalate ID with the same question and options as X.
  - X is `kept`, `confirmed` with no landing, or has no record: the last question of ID (the words after "The question was:" in the last answer line of its `notes`) and its options, with the sentence "X was kept as it is", "X passed without a repair", or "X has no record", so it carries no decision.
- `tools/repair detect` prints the same lines under "carried findings whose carrier ended" for each carried finding whose carrier is `landed`, `confirmed`, `kept`, or `escalated`, is `open` at the limit of its attempts, or has no record: the lines that a run did not act on come back each day.
- A carried finding that its detector confirms (a `not-run` finding whose detector ran) leaves `tools/repair list`. `tools/repair detect` names it under "confirmed while carried (no answer needed)". Give it no answer.

When the fault of a fix that the owner named came back ("fixes that the owner named, whose fault came back" in the output of `tools/repair detect`), the finding is `escalated` with a new question: the named commit did not fix it. Start no repair for it. Give the question to the owner in the report (item 5) with the commit and the output.

## One cause, one repair

Many findings can have one cause: on 2026-12-20, 147 of 152 findings of `macos-tests` came from one line of `tools/test-rules/src/script.rs`. Before you start repairs, group the open findings by cause: the same panic text and the same place (file and line) in `output`, or the same failed step. A finding with no other finding of its cause is a group of one.

- Start one repair for each group, on the finding with the highest `found`.
- Leave the other findings of the group open. The next daily check closes each one whose test passes; a finding that still fails then is a new group.
- The review of the repair runs the command of at least 3 findings of the group, from different crates if the group has them (`tools/repair task review` says how).

## A fault outside the task

A repair subagent or a review subagent names each fault that its task does not cover in its report, under "Other faults", in the lists "Repair" and "Later" (the task texts say how). Check the list of each fault yourself. A fault is of the list "Repair" only if one of these holds:

- It can lose or change the data of a user or of a device.
- A user of the app can meet it.
- It lets a check, a review, or a landing pass that must fail.

Each other fault is of the list "Later". Reason: on 2026-12-22, 38 of 41 open findings came from subagents, and most of them were about the tools of the repair run itself.

Record each fault of the list "Repair" in the same run, as a finding of the inbox of the owner:

1. Write the fault in free text to a new file `~/.local/state/readwyn-repair/inbox/<name>.txt`: what is wrong, the file and the line, the command or the steps that show it, the rule that it breaks, and the subagent that found it. `<name>` is a few words of lowercase letters, digits, and `-`. If the fault can lose or change the data of a user or of a device, `<name>` starts with `data-loss-`.
2. Run `tools/repair detect --only owner`. It needs no tree and no lease, and it records the finding `owner-<name>-any`.

Add each fault of the list "Later" as one line to `~/.local/state/readwyn-repair/later.md`: the date, what is wrong, and the file and the line. Write no line for a fault that the file names already. Start no repair for it. If the owner asks for the repair of a line, record it as a finding with the two steps above, and remove the line.

An open finding of `owner` that a subagent wrote (its text names the subagent) and that is of the list "Later" by the three conditions gets no repair either. It stays open, and item 6 of the report names it with the reason "for later". A finding that the owner wrote is never "for later".

The finding then follows "The classes" like each finding of `owner`. A finding of data loss comes first in the order of step 4.

## The subagents

The orchestrator runs with the model `claude-fable-5-2`: the thread of the scheduled task has this setting in T3 Code.

Start each repair and each review as a subagent with the model `claude-opus-5-6`. The effort is `medium` for the first attempt of a finding, and `high` for the second attempt and for each finding of data loss. Set both explicitly: a subagent otherwise takes the model of the orchestrator. With T3 Code: `delegate_task` with the model `claude-opus-5-6` and the effort. With the `Agent` tool of Claude Code: `model: "opus"` and the effort; the name `opus` means the newest Opus, so check that it is Opus 5.6. If Opus 5.6 is not available, start no repair, and say so in the report.

- The task text of a repair subagent is the output of `tools/repair task repair ID`. Give it unchanged.
- The task text of a review subagent is the output of `tools/repair task review ID`, and the branch and the head commit of the repair.
- Each repair subagent works in its own worktree, which it makes with `git cow`. The task text says how.

## The limits

- At most 3 repairs at one time.
- At most 10 repair starts (`tools/repair start`) in one run. A group of findings with one cause is one start. Item 6 of the report names each open finding that the run did not start, with the reason: the limit, its group, or "for later".
- At most 2 attempts for one finding after the last answer of the owner. Then escalate it with what was tried. `tools/repair start` refuses a third attempt.
- Never more than one repair for one record. `tools/repair start` refuses a finding that is `in repair`.
- If the account reports a usage limit, start no new repair. Let the running repairs end, and write the report.

## What no repair does

- Soften or delete a test or a journey.
- Raise a limit of `tools/repo-rules` (a ratchet, a budget, a length) to make a check pass.
- Change a design board (`design/`) or a protected text of a document (a decision of the owner with its date).
- Push another way than `tools/land`, or use `RYN_LAND_TOOL=checkout`.
- Set `RYN_WINDOW_TESTS` or `RYN_CAPTURE` on the host.
- Use `pkill -f` or `killall`.
- Touch the real library or the real secrets of a user.
- Stop or remove an instance that another session holds.
- Write a detail of a build server into the repository.

## The report

The report is the last message of the session. It has:

1. A table of each finding that this run found, changed, or left open: id, detector, system, state, and the landing commit or the question. For each repair also: the effort, the number of reviews that failed, and the time from the start to the landing. `tools/repair list --all` gives the rows.
2. The detectors that did not run, with the reason of each.
3. The leases that `tools/repair detect` released, and the leases of the subagents that you released.
4. What `tools/repair clean`, `landed`, `escalate`, and `answer` removed, each worktree that they kept and why, and the free space of the host.
5. The questions for the owner: each escalated finding with its question and options, and each answer of the owner that the run recorded. A carried finding whose carrier X is open, in repair, or landed is no question: list it as "answered, carried by X (state of X)".
6. Each open finding that the run did not start: its id and the reason ("The limits"). Then the number of lines of `later.md`, and each line that this run added.
7. Each `kept` finding that `tools/repair detect` found again with the same fault ("found again, kept by the owner"): one line each, not a question.

## The schedule

The daily check runs on the T3 server at 02:30 UTC (08:00 in the time zone of the owner, when the Mac is free). The scheduled task of T3 runs this prompt in the project of Readwyn:

```
Run the skill `repair` of the Readwyn project at 02:30 UTC each day: run the detectors on origin/main, repair each open finding that a rule decides, escalate the rest, and end with the report.
```

One full daily check on 2026-12-18 took 81 minutes (4887 s), with 34 minutes of wait for the macOS VM. The Linux detectors and the macOS detectors run at the same time. `~/.local/state/readwyn-repair/runs.log` has the time of each detector of each run.

The rule of a closed macOS VM (who closes and opens the pool, and when): `docs/platforms/vm-linux.md`, "The build server: the connection and the leases". The owner stops the repairs with the file `~/.local/state/readwyn-repair/STOP`, and stops the daily check when the owner deletes the scheduled task.
