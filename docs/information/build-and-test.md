# Build, tests, and tools

Read this file if you build, write or run a test, run mutants or fuzzing, free disk space, or add a tool.

The workspace holds the crates of the app in `crates/` and the tools in `tools/`. `Cargo.toml` has the build profiles. `.config/nextest.toml` has the test runs: its profile `container` names each test that a work container cannot run, with the reason.

`tools/readwyn-linux box COMMAND` runs a command on the build server (`tools/linux-driver/src/main.rs`).

The gate is `tools/land` (`tools/land-tool/`). `tools/land-tool/src/daily.rs` lists the daily set: the tests that run each day instead of in the gate. The step `nextest` of the gate runs the tests of the workspace and of the crates of `vendor/` that have tests of Readwyn (`GATE` in `tools/land-tool/src/land.rs`). `tools/repo-rules/tests/` checks rules of the repository, and `tools/test-rules/src/lib.rs` has the helpers for skips and time budgets.

The fuzz targets are in `fuzz/<crate>/`, and `tools/fuzz` runs them. `.cargo/mutants.toml` configures cargo-mutants.

Before you run a `tools/readwyn-linux box` command, read `docs/information/vm-rules.md`, "Leases" and "Work containers and `incus`".

## Decisions of the owner

- The owner decided that a work container keeps 16 CPUs. The step `nextest` of `tools/land`, the test run of the full workspace, must end there in at most 3 minutes when the build server has a normal load. The owner accepted on 2026-12-20 that it takes up to about 4 minutes while 15 or more agents work on the server. The tests alone take at most 60 s while no other build or test uses the server.
- The owner decided on 2026-12-28 that each landing runs all tests of the gate. Do not select the tests by the changed crates.
- The owner accepts a cold build of about 3 minutes in a work container. If a build takes longer, first check whether many builds run at the same time. The private guide of the build server, not this repository, holds the number of jobs of a build and of build slots.
- The owner chose `kache`, not `sccache`, as the one rustc cache that all work containers share.
- The owner decided against `cargo-hakari` or another workspace-hack crate. It would give the shipped app the features that only tests need, such as `test-support` of `gpui` and more decoders of `image`. If a dependency compiles twice, align its features or versions in the `Cargo.toml` that asks for it.
- The owner decided that each check keeps its own test file (`<stem>_<what_it_checks>_tests.rs`). Do not merge such files into the `<stem>_tests.rs` of the module, also if they are many and small: separate files prevent merge conflicts between parallel branches.
- The owner accepted on 2026-12-20 that an ignored test with the place `on request` in `IGNORE_PLACES` (`tools/repo-rules/src/daily.rs`) has no scheduled run. This holds for each such place, not only for Windows and the speech checks.

## A new worktree

- Before the first `cargo` command on the host in a new worktree, run `git ls-files -z | xargs -0 touch -c` there. `git cow add` copies a `target/` that can hold a newer build of another commit, and cargo compares only times: it takes that build for a fresh one.
- Never commit `.design-cache`: it holds the books and covers of the owner. `.gitignore` does not name it. Only `.git/info/exclude` of the owner's clone ignores it, and only as a folder: git sees a symbolic link `.design-cache` in a worktree as a new file. Stage with `git add -A -- . ':!.design-cache'`. In another clone, run `git check-ignore .design-cache/x` before you put a file there.
- A new worktree has no `.tools/`, because git ignores that folder. If a test or a tool then reports a missing file of `.tools/` ("run tools/fetch-tools"), do not download or build the tools again. Link the folder of the main checkout: `ln -s <main checkout>/.tools .tools`.

## Build and test a change

- Before `tools/land`, run in a work container `tools/readwyn-linux box cargo clippy -p CRATE --all-targets` for the changed crates, and `tools/readwyn-linux box cargo nextest run -E 'FILTER'` for only the tests that the change can affect. For a change of a shared crate, `rdeps(CRATE)` selects that crate and each crate that depends on it.
- If you run `cargo test` or `cargo nextest run` directly, a test that called `ryn_test_rules::skip` counts as passed, and the harness hides its skip line. To prove that the test did its check, set `RYN_REQUIRE_ALL=1`, or read the output with `--nocapture`. The wrappers and `tools/land` set the variable; a direct run on a host does not.
- For a build in a work container, keep the target folder `/work/readwyn/target`. The key of the shared `kache` cache includes the path of the target folder, so a build in another folder gets no entry of the other containers and starts cold.
- Keep `ort-sys` out of the shared `kache` cache. The cache key does not cover the ONNX Runtime libraries that `ort-sys` bundles, so one container could link the old libraries of another.

## A test fails, but the code can be right

- Most upload tests of `ryn-server` and `ryn-client` (such as `crates/ryn-client/tests/checks/two_macs.rs`, which starts a real server) measure the real volume of the temporary folder. If less than 5 % of that volume is free (`UPLOAD_RESERVE_PERCENT`), many of them fail with "Mac A is almost out of space." Check `df -h` first. Free disk space, and do not change the code.
- If the host volume is nearly full, run the upload tests of `ryn-client` with `TMPDIR` on another volume, for example a mounted disk image. Keep that path short: the tests put Unix sockets below it, and a long path fails with "path must be shorter than SUN_LEN".
- If a test with a time budget fails in `tools/readwyn-windows test`, run it alone with `-- --test-threads=1 NAME` before you look for slow code. Under `cargo test` the budget also holds on the clock, and the load of other test threads and other instances can break it.

## Free disk space

- `cargo clean --target TRIPLE` deletes the whole `target/` folder, not only the folder of that target. To free one target folder, move it into an empty folder and run `cargo clean` with `CARGO_TARGET_DIR` set to that folder.
- On a machine that builds with `kache`, the files in `target/` share their disk blocks with the `kache` store. A clean therefore frees little space alone: run `kache gc` after it.
- Never run `cargo clean` without flags in the main checkout: it also deletes the files of `target/` that no build makes again, such as kept measurements and approved captures. Run `cargo clean --profile dev`.

## A good test

A new test, or a test that you change, must give the answer "yes" to each question.

1. Does it protect a promise that matters? Complete the sentence "If this test fails, the user (or a named rule of the repository) ...".
2. Does it fail if the promise breaks? Break the production code, and see the test fail.
3. Does its expected result come from a source other than the code? Sources are a worked example, a specification, a design board, a file of another program, and a rule in the words of the user.
4. Does it check the real code? A fake replaces only an edge, such as the network, the clock, or a device.
5. Does it stay green if the code changes and the behaviour does not? Use the public way into the code. Do not read source text, private state, or call order, unless that is the promise.
6. Does it catch something that no cheaper test catches? If not, extend that test.
7. Does it always give the same result? Use no real sleep, no outside network, and no result of another test. Wait for the event, or control the clock. `ryn_test_rules::waits` waits until other threads wait, and `ryn_test_rules::cpu::assert_linear` compares the CPU time of a small and a large input. If the code compares a date of the input with the real clock, choose a date that gives the same result in each later year.
8. Is it as cheap as its promise allows? Test the promise at the lowest level that can prove it.
9. Does its failure say what broke? Give it one promise, a name that states the promise, and a message with the expected value and the real value.

For question 3, ask: "If the author misunderstood the rule, does this test fail?" If the answer is no, the test only restates the code, and it proves nothing. The usual forms are an expected value from the formula of the code, a copy of a constant or a table, a value from the function that the test checks, a copy of an output that no person or source confirmed, and a check that one function calls another.

If several tests are examples of one rule with the same setup, write one test with a table of cases. Its message names the case that failed. Do not merge tests of different promises to save time: make their setup cheaper.

| Level | What it proves | Where | CPU time at most |
|---|---|---|---|
| Logic | Rules, formats, calculations, and states, with no window and no server | The crate of the logic | 50 ms |
| Contract | A real store, a real file, or a real server at the edge of a crate | `tests/checks/` of the crate | 2 s |
| Window | That the window shows a state, and that a control calls its action | `crates/ryn-ui-layout` | 300 ms |
| Journey | That the shipped app works from the first click to the saved data | `tools/journeys` | - |

### The CPU limit of a test

`tools/land` gives each test of the gate the CPU time of its level (`tools/test-cpu.levels`), child processes included. A loaded server also raises the CPU time, so `tools/test-cpu` measures a test that is over the limit a second time, with a limit that a high load raises. If the test is over that limit too, it fails.

- Make the test cheaper: a smaller input, a lower level, a cheaper setup, or fewer draws of the window. If its promise needs 2 s or more, move it to the daily set under the rule of "The gate or the daily set".
- `tools/readwyn-linux box cargo nextest run ...` writes the CPU time, the clock time, and the result of each test to `target/test-cpu.tsv` in the work container.

## Write a test: its file and its name

- Put a test of the public interface of a crate into the one test program of the crate: a module `<module>_<what_it_checks>.rs` that `crates/<crate>/tests/checks/main.rs` includes. Do not add a new file directly in `tests/`: each such file compiles and links as a program of its own, and `tools/repo-rules/tests/checks/manifests.rs` refuses it. Only `crates/ryn-ui-layout` has two programs, because one program with all its tests made the build of each landing longer: `tests/reading/` has the tests of the book page, the reader, listening, the notes, the statistics, and a quit with work that is not stored, and `tests/checks/` has the others. Code that both use is in `tests/common/`. If the test needs private items, put it in `<stem>_<what_it_checks>_tests.rs` beside the code.
- If a test changes a value of its whole process, such as `TZ`, the language (`ryn_text::set_language`), or an added font (`add_font_files`), write `ryn_test_rules::own_process!();` as its first line: under `cargo test`, the tests of a program share one process. Do not use the macro with `#[should_panic]`.
- If a test takes a file lock that its process held before, such as `LibraryLock` after `Server::release`, use `ryn_test_rules::waits::until_the_lock_is_free`. If the test checks that the lock is free at once, use `ryn_test_rules::own_process!();` and one try.
- If a test uses a port that it released before, for example for a server that stops and starts again, take the port from `ryn_test_rules::ports::port_to_use_again`. The system can give a port that came from port 0 to another test in between.
- If a test counts allocated bytes with its own `#[global_allocator]`, put it alone in a separate file of `crates/<crate>/tests/`, not in `tests/checks/`. Other tests in the same process would change the count.
- Start the name of a hardening test with its purpose: `sec_` proves a security rule, `mut_` fails under a mutant that no earlier test caught, and `fuzz_` covers an input that fuzzing found or a place that it made suspect. A regression test of an ordinary fix does not use these prefixes.
- If you repair a panic that real input can cause, add a test of that input in `<module>_panic_tests.rs` beside the module. No check asks for this test.
- If you keep an input that `tools/fuzz tmin` wrote to `crates/<crate>/tests/fixtures/fuzz/`, add a test `fuzz_crash_<target>_...` for it in `crates/<crate>/tests/checks/`. The test runs the steps of the fuzz target on the input and fails if the parser panics, takes too long, or gives a wrong result. No check finds an input without a test.

## Write a test: its content

- If a test calls code with deeply nested input, run the call in a child process, or in a thread with a large `stack_size`. A stack overflow is not a normal test failure: it aborts the process, and under `cargo test` the other tests of that binary give no result.
- A test must not look for a function name in a backtrace. The Windows test runs copy no `.pdb` file into the VM, so each frame of the program is `<unknown>` there.
- If a test checks the source path of a panic, it must compare with `file!()` and not build the path with `MAIN_SEPARATOR`. A Windows program that Linux built holds `/` in that path; one that Windows built holds `\`.

## The gate or the daily set

- A new test starts in the gate. Move a test to the daily set (`tools/land-tool/src/daily.rs`) only if it uses 2 s or more of CPU in a work container, child processes included, and one of these is true: another test of its module stays in the gate, or it tests a look (`ryn-render3d`, `ryn-scene3d`, `ryn-library3d`, `ryn-ui-layout`). A test of a look can leave its module without a test in the gate. Never move a test that guards the data of the user, whatever its CPU time: `USER_DATA` in `tools/repo-rules/src/daily.rs` names these packages, and only a test that guards no such data can get an entry in `USER_DATA_EXCEPTIONS`. A check enforces only the rule of `USER_DATA`.
- For this rule, the module of a unit test is the module that it tests: drop the name of the test and a last path part `tests` or `..._tests`. The module of an integration test is its test file.

## Run mutants

- To run only some mutants of a crate that has `tests/checks/`, use cargo-mutants 27.1.0: `cargo mutants -p <crate> --re '<regex of the mutant name, no line numbers>' -j 3 --baseline skip --cargo-test-arg=--lib --cargo-test-arg=--test --cargo-test-arg=checks`. Only the unit tests and the `checks` binary run.
- Tests of `ryn-server` cover modules of `ryn-protocol`. If you run mutants of `ryn-protocol`, add `--test-package ryn-protocol --test-package ryn-server`.
- cargo-mutants 27.1.0 ignores `exclude_re`, `--exclude-re`, and `--re` for its "delete field ... from struct" mutants. An entry in `.cargo/mutants.toml` cannot silence one: remove the struct field from the expression if it only repeats the default value. A run with `--re` can also list such mutants that you did not select.
- On macOS, `cargo mutants` reports each mutant of Linux-only code as missed, because that code is not compiled there. Judge such a mutant on Linux: in a copy of the source, apply its diff from `cargo mutants --list --json --diff`, run `TEST_ARGS=<filter> tools/readwyn-linux test aarch64 -p CRATE --lib`, and revert the diff.

## A new tool

- If a new tool does the same kind of job as an existing crate of `tools/`, add it as a command of that crate. Do not make a new crate for it. Examples: `devices` of `tools/make-brand`, `scripts` of `tools/make-fonts`, `--boards` of `tools/serve`.
