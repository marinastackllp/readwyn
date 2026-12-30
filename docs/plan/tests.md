# Plan: good tests that run fast

State on 2026-12-30: step 4 is open again. The step `nextest` holds its target: its median was 144 s in the 20 landings from c7fc410a9 to dd6dfd9d5. The limits of one test do not hold: 135 of 2,177 window tests use more than 300 ms of CPU, and 428 of 10,575 unit tests use more than 50 ms. Some of the 428 use a real file, a real store, or a real server, so their limit is 2 s. Make each other test cheaper, then measure again through `tools/land`, and then delete this plan.

Each test of the workspace gets an audit. If a test is not good, as "A good test" defines it, it is made good in its place. Tests that protect the same promise are merged. The work also removes the causes of a slow gate until the targets hold.

The aim is to make the tests that exist good, not to delete the suite and create it again. If a single test needs it, the audit can delete it or write it again. `main` keeps its gate during the whole work.

## Questions for the owner

Open questions: none

## Decisions of the owner (2026-12-28)

- The tests of the gate take at most 60 s in a quiet run, and the step `nextest` takes at most 3 minutes, compile included.
- Each landing runs all tests of the gate. No landing selects tests by the changed crates.
- The fix of a fault that a person finds can extend a test that exists, if that test then fails without the fix. It adds a new test only if no test fits.
- The audit has no pilot. It continues until each test is audited and good.
- A test that only restates the code is not a good test.
- The aim is not to delete and create all tests again. Each test is audited and made good, tests are merged where needed, and the speed is raised to the targets. A single test can be deleted or written again if it needs it.
- The work of this plan can hold 9 leases of the pool `readwyn-linux` at one time. For this plan, up to 9 workers can each run `cargo` in their own work container. This is an exception to the limit of 4 workers in `docs/information/process.md`, "Run a workflow of agents".

The rule "each check keeps its own test file" (`docs/information/build-and-test.md`, "Decisions of the owner") stays. A module of a test program costs little time. Only a file that is its own test program costs much.

## Terms

- A **test program** is one binary that cargo links for tests. Each file directly in `crates/<crate>/tests/` is one.
- The **promise** of a test is the behaviour that it protects, in one sentence.
- A **planted fault** is a deliberate error in the production code: a mutant of `cargo mutants`, or the old code of a repaired fault.
- The **catch list** of a test is the set of the planted faults that make it fail.
- To **merge** a test is to move each of its useful checks into another test, and then to remove its empty shell.
- A **quiet run** is a run while no other build or test uses the build server.

## The state on 2026-12-28

- `crates/` has about 450,000 lines of test code and 364,000 lines of application code, without comments and blank lines.
- The gate runs 16,041 tests from 403 test programs. On 2026-12-21 it ran 11,704 tests. The number grew by 37 % in one week.
- The step `nextest` of `tools/land` had a median of 7.8 minutes in 147 landings. The rule of the owner is 3 minutes.

## The results

All numbers are from one work container with 16 CPUs. The CPU time of one run of the gate changes by up to 10 % with the load of the server.

| Change (step 2) | Before | After |
|---|---|---|
| All changes: the tests of the gate, clock time | 310 s | 158 s |
| All changes: the tests of the gate, CPU time | 3,348 s | 2,160 s |
| One test program for each crate: the test programs | 403 | 181 |
| One test program for each crate, and no linked program in `kache`: the CPU time of all links | 512 s | 138 s |
| The step `nextest` compiles after a change of one line of `ryn-core` | Not measured | 14 s to 30 s |
| `ryn_ui::fit` keeps the measured lines: one window test | 0.28 s | 0.17 s |
| A window test draws one frame after the ready tasks (`vendor/gpui/READWYN.md`): the same test | 0.17 s | 0.11 s |
| `ryn-text` formats a message at its first use, and has `opt-level = 2`: the shortest window test | 0.085 s | 0.062 s |
| `ryn-fixtures` writes each database in one transaction, and has `opt-level = 2`: one test of `ryn-core` with books | 0.21 s | 0.15 s |
| AWS-LC takes its random numbers from the kernel (`tools/linux-driver/src/main.rs`): one test of `ryn-client` | 0.24 s | 0.18 s |
| Groups of changes in the place of all pairs: `order_of_the_changes_of_a_library` | 264 s | 10 s |

| The audit (step 4), 2026-12-29 | Before | After |
|---|---|---|
| The tests of the gate, clock time, median of 3 runs beside a small load | 158 s | 60 s |
| The tests of the gate, CPU time, median of the 3 runs | 2,160 s | 758 s |
| The tests of the gate | 16,041 | 15,586 |
| Tests over 2 s of CPU | 233 over 1.5 s | 0 |
| Window tests over 300 ms of CPU | Not measured | 135 of 2,177 |

The step `nextest` had a median of 271 s in the 20 landings before 2026-12-29 13:00. The compile is now its largest part: 90 s alone after a change of `ryn-api`, and 128 s beside the release build of the journey. For this reason the journey of a landing builds in its own work container.

These changes were tried and left out:

- 32 or 40 test threads in the place of 24: no difference.
- The release build of the journey with a low priority (`nice`): no difference.
- `opt-level = 1` for the whole workspace: the tests used 1,850 s of CPU and not 3,350 s, but a full build used 150 minutes of CPU and not 58, and a build of `ryn-ui` took 3 times as long.
- `opt-level` 1 or 2 for `ryn-scene3d` and `ryn-library3d`: a build after a change took more than 25 % longer.
- No debug information for the dependencies: the test program of `ryn-ui-layout` had 410 MB and not 628 MB, but its build took the same 14 s.
- No debug assertions in the dependencies: 6 % less CPU time.

On 2026-12-28, 233 tests used 1.5 s of CPU or more. They used half of the CPU time of the gate, and step 4 made them cheaper.

## What makes the tests slow

The numbers come from old logs. No test ran for them. Step 1 measures them again in a quiet run.

| Cause | Evidence |
|---|---|
| The step `nextest` also compiles the test programs. | In 20 logged runs of more than 9,000 tests, the compile took 4.7 minutes and the tests took 5.4 minutes (medians). The compile was 47 % of the time. |
| Many test programs link the same code again. | 403 test programs. `ryn-ui-layout` has 31 files directly in `tests/`, and 29 of them exist to set one language each. `ryn-view` has more than 30 such files. |
| The time of a run changes with something other than the tests, probably the load of the server. | The time for each 1,000 tests was between 10 s and 52 s in the 20 runs. The slowest runs of the tests of `ryn-ui-layout` add up to 5 times their fastest runs. |
| `ryn-ui-layout` uses most of the test time. | 65 % to 68 % of the test time in two runs that included it with 7,000 tests. `ryn-core` was second with 15 %. |
| A few tests use much of the time. | 10 % of the tests of `ryn-ui-layout` use 49 % of its time. Its module `library3d` has 57 tests and uses 283 s. Its module `book` has 233 tests and uses 287 s. |
| One test does the work of many. | `only_cancel_and_escape_drop_a_typed_note` tries 16 ways to leave a note. Its fastest run took 13.7 s. |
| Most tests of `ryn-ui-layout` open a whole library window and draw it. | `open`, `open_reader`, and `settle` in `crates/ryn-ui-layout/tests/common/`. `settle` draws the window again only if the app asks for a frame (before 2026-12-29: at each call). `ryn-ui` has no optimization in the profile `dev`. The median test takes 0.33 s at best. The median test of `ryn-view` takes less than 0.1 s. |
| Limit tests and speed tests run in the gate. | A test of a save of 1,000 books took 12.8 s at best. One memory test of `ryn-convert` took 76 s on 2026-12-28. |
| Tests wait for the real clock. | 269 lines of test code call a sleep. |

The fastest runs of the tests of `ryn-ui-layout` and of `ryn-core::checks` add up to about 1,640 s of test time. Divided over 16 CPUs, this is about 100 s. A target below 60 s therefore needs less work in the tests, not only a quiet server.

## Targets

| What | Target | Now |
|---|---|---|
| The tests of the gate, without the compile, in a quiet run | 60 s at most | 56 s to 61 s |
| The step `nextest`, compile included, median of 20 landings | 3 minutes at most | 144 s |
| One test of logic | 50 ms of CPU at most | 96 % of the unit tests |
| One test of a window | 300 ms of CPU at most | 94 % of the window tests |
| One test in the gate, of any kind | 2 s of CPU at most | All |

The limits use CPU time, because the load of the server changes the clock time.

## A good test

A test is good if the answer to each question is yes. The column "Proof" gives the evidence. The opinion of an agent alone is no proof for questions 2, 6, 7, and 8. The column "If no" gives the work that makes the test good.

| # | Question | Proof | If no |
|---|---|---|---|
| 1 | Does it protect a promise that matters? | The auditor completes the sentence "If this test fails, the user (or a named rule of the repository) ...". | Find the promise that it was written for, from its name and its commit, and make it check that promise. If there is none, delete it. |
| 2 | Does it fail if the promise breaks? | Its catch list has at least one planted fault that breaks the promise. | Repair its input or its check until it fails for such a fault. |
| 3 | Does its expected result come from a source other than the code? | The auditor names the source: a worked example, a specification, a design board, a file of another program, or a rule in the words of the user. | Replace the expected result with one from such a source. If no source exists, check what the user gets instead. If that is not possible, delete it. |
| 4 | Does it check the real code? | The checked result comes from production code. A fake replaces only an edge, such as the network, the clock, or a device. | Replace the fake with the real part. |
| 5 | Does it stay green if the code changes and the behaviour does not? | It uses the public way into the code. It does not read source text, private state, or call order, unless that is the promise. | Change it to use the public way in. |
| 6 | Does it catch something that no cheaper test catches? | The comparison of the catch lists. | Merge it. |
| 7 | Does it always give the same result? | 20 runs pass, 10 of them on a loaded machine. It uses no real sleep, no outside network, and no result of another test. | Repair it. |
| 8 | Is it as cheap as its promise allows? | Its CPU time is in the limit of its kind, and no lower level can prove the promise. | Move it down a level, or make it smaller. |
| 9 | Does its failure say what broke? | It has one promise. Its name states that promise. Its message shows the expected value and the real value. | Give it a better name or message. If it holds several promises, split it. |

### A test that restates the code

Question 3 finds a test that says the same thing as the code in other words. Questions 2 and 5 do not find it:

- It passes question 2. Each change of the code makes it fail, so its catch list is long.
- It can pass question 5. It can use only the public way into the code.
- It still proves nothing. If the rule in the code is wrong, the test is wrong in the same way.

The auditor asks: "If the author misunderstood the rule, does this test fail?" If the answer is no, the test restates the code. The usual forms:

- The test calculates the expected value with the formula of the code.
- The test compares a constant, a default, or a table with a copy of it.
- The test gets the expected value from the function that it checks, or from a helper that the function also uses.
- The expected value is a copy of the output of the code, and no person or source confirmed it.
- The test checks that a function calls another function, and not what the user gets.

Example: the code gives the price of 3 books as `3 * PRICE`. A test that expects `3 * PRICE` restates the code. A test that expects 29.97 for 3 books of 9.99 does not.

A test can use a constant of the code to build its input, for example a list with `MAX + 1` entries. The expected result must still come from another source.

A search of the source on 2026-12-28 found no test that only compares a constant with a literal value. The simple forms are therefore rare, and the auditor must read each test to find the others.

### Rules for a merge

- Merge two tests if they protect the same promise, or if they are examples of one rule with the same setup. A merged test of several examples is a table of cases, and its message names the case that failed.
- Do not merge tests of different promises only to save time. If they share an expensive setup, make the setup cheaper.
- The merged test catches each fault that the tests before it caught and that breaks a promise.
- Two tests can share a promise at two levels only if each has a fault that the other cannot catch, for example a wrong rule and a button that does not call the rule.
- A check that proves nothing (question 1, 2, or 3) and that cannot be made good does not move into the merged test.

The number of tests and the line coverage are no proof of quality.

## The levels

A promise is tested at the lowest level that can prove it.

| Level | What it proves | Where |
|---|---|---|
| Logic | Rules, formats, calculations, and states, with no window and no server | The crate of the logic |
| Contract | A real store, a real file, or a real server at the edge of a crate | `tests/checks/` of the crate |
| Window | That the window shows a state, and that a control calls its action | `ryn-ui-layout` |
| Journey | That the shipped app works from the first click to the saved data | `tools/journeys` |

First make a limit test, a speed test, or a sweep over all sizes or languages as cheap as its promise allows. If it is then still over the CPU limit of the gate, move it to the daily set. A test of the data of the user stays in the gate, so it must get smaller.

## The steps

### 1. Measure

- Record for each test: the CPU time, the clock time, the test program, and the crate. Use a quiet run, 3 times.
- Record the compile time, the link time, and the run time of the gate as separate numbers in `tools/land`.
- Record the load of the server at each landing.

Done if: one table has a row for each test of the gate, and the median of the 3 runs differs by at most 10 % from each run. If the difference is larger, find its cause before step 2.

### 2. Remove the waste that needs no judgment

Measure each change alone. Keep it only if the numbers of step 1 improve.

- Put the files directly in `tests/` into one test program for each crate. A test that sets a global value, such as the language, needs its own process. `cargo nextest` gives each test its own process, but `cargo test` does not: first find each run that uses `cargo test`, and move it to `nextest` or keep its isolation. A test with its own `#[global_allocator]` keeps its own test program.
- Try a separate profile for the gate with optimization of `ryn-ui`, `ryn-view`, and `ryn-core`. Compare the saved test time with the added compile time.
- Try less debug information and a faster linker for the test programs.
- Find what one `open` and one `settle` of `ryn-ui-layout` cost, with a profiler. Repair the largest cost first.
- Replace each real sleep with a controlled clock or with a wait for the event.
- Give the landing a reserved share of the CPUs, if step 1 shows that the load causes the slow runs.

Done if: each change has its numbers before and after in the pull request or the commit message.

### 3. Stop the growth

- Add a check of the CPU limit of each test to the gate.
- Add the questions of "A good test" to `docs/information/build-and-test.md`, as the rule for each new test.
- Reject a new file directly in `tests/`, unless it needs its own process under the rule of step 2.

Done if: a test over the limit and a new test program each make the gate fail.

### 4. Audit each test and make it good

Do these steps for one module at a time. Each module is one landing. Up to 9 modules can run at the same time, each in its own git worktree with its own lease. Two modules that run at the same time share no test file and no shared setup. If a module is done, release its lease.

1. Plant the faults: the mutants of the production code of the module, and the repaired faults of the past. Run all tests that cover the module against each fault without a stop at the first failure. The result is the catch list of each test.
2. Read each test with its production code, and answer the 9 questions. Write one record for each test: its name, its promise, the source of its expected result, its level, its CPU time, its catch list, the answers, and one verdict. The verdicts are **keep**, **improve**, **merge**, **rewrite**, and **delete**. The verdict "improve" names each question with the answer "no" and the work that repairs it. Choose "rewrite" only if a repair costs more than a new test. Choose "delete" only if the test protects no promise, or if it cannot be made good. The record gives the reason for both.
3. A second agent, which does not see the first verdict, judges each test with the verdict "merge", "rewrite", or "delete", and a sample of 10 % of the others. If the two verdicts differ, a third agent decides.
4. Do the work of each verdict. Make the shared setup of the module cheaper before you change its single tests.
5. Plant the same faults again. Each fault that breaks a promise and that a test caught before must still be caught. If one is not, repair the changed test.
6. Measure the CPU time of each test again. If a test is over its limit, make it cheaper: a smaller input, a lower level, a cheaper setup, or fewer draws of the window.
7. Land the module, and add its numbers to the record: the tests, the lines, the CPU time, and the caught faults, before and after.

The order: `ryn-ui-layout`, `ryn-core`, `ryn-view`, `ryn-formats`, `ryn-convert`, `ryn-client`, `ryn-server`, the other crates, and then the tools. In each crate, the tests of the data of the user come last.

- The audit does not stop between modules for the owner. A question for the owner goes into "Questions for the owner", and the other modules continue.
- If a planted fault breaks a promise and no test catches it, first try to improve a test of that promise. If no test fits, write a new one.
- If the audit finds a fault of the app, repair it as its own change, under the normal rule for a fault.
- Include the tests of the daily set, the ignored tests, and the tests that only macOS or Windows runs.
- Keep the records in the private repository during the work.

Done if: each test from `cargo nextest list` on each system has a record, each record has the answer "yes" to the 9 questions or an exception with its reason, and no test is over its CPU limit.

### 5. Finish

- Move the definition of a good test, the levels, and the limits to `docs/information/build-and-test.md`.
- Delete this plan.

If a target does not hold after step 4, use the measurements of step 1 again, and repair the largest cost until it holds.

Done if: the targets hold for 20 landings in a row, and the numbers come from `tools/land`.

## Risks

- A mutant is a small change of code. Some real faults are not like a mutant, for example a wrong order of two events. The repaired faults of the past cover a part of this gap. The journeys cover another part.
- The runs against the planted faults use much CPU time. Run them for one module at a time in each work container. Before a quiet run, stop the other work of this plan, and check that no other session builds or tests.
- Agents change the tests while the audit runs. If a test changed after its record, audit it again.

## Not part of this plan

- A new feature or a change of the behaviour of the app.
- A new test framework.
- A new suite in the place of the old one.
