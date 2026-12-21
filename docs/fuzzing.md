# Fuzzing and mutation testing

This document gives the rules of the hardening tests and the known traps of fuzzing, of mutation testing, and of the host builds and test runs that they need. `docs/security.md` gives the trust boundaries and the rules that the hardening tests check.

## Hardening tests

The hardening tests check that the code rejects bad input from outside, keeps the rules of `docs/security.md`, and fails a test under each mutant that changes a result.

### Fuzzing

`tools/fuzz --help` (`tools/fuzz-tool/src/main.rs`) gives the commands, the folders of the corpus and of the artifacts, and the limits of a run.

- The comments of `fuzz/Cargo.toml` give the fuzz workspace: the fuzz crates and their targets, `fuzz_api`, the patches, `fuzz/Cargo.lock`, and the seeds.
- `tools/fuzz run-all` fails if it finds no fuzz target, if a target has no binary (`NOBINARY`), or if a target crashes. A crash is a run that exits with a status other than 0 or a run that writes a new artifact. At the end, `run-all` prints a count of each result.
- Each regression input of `crates/<crate>/tests/fixtures/fuzz/` (the output of `tools/fuzz tmin`) has a test `fuzz_crash_<target>_...` in `crates/<crate>/tests/checks/`. The test feeds the input to its parser and expects an error, without a panic and in time.
- An input that comes from a test book is a changed copy of that book. If the licence of the book does not allow a public copy, the input goes to the private repository (`docs/build-and-test.md`, "The private files").
- A target that writes the images of a book (`lib_open`, `lib_chapter` of `ryn-reader`) removes its image folder at the end of each input. Two timeout inputs did not minimize: the comments of `pdb_dump` and `mobi_read_ncx` (`fuzz/ryn-convert/fuzz_targets/`) name their regression tests.

### Names of the tests

- Each crate with hardening tests has one test binary for them: `crates/<crate>/tests/checks/main.rs`. A file of `tests/checks/` is `<module>_<what_it_checks>.rs`. A test that needs private items is in a `<stem>_<what_it_checks>_tests.rs` file beside the code.
- The module doc of `crates/ryn-core/tests/checks/main.rs` gives the one test binary of `ryn-core`, how to run the tests of one file, and the tests that stay binaries of their own.
- A test that measures memory is a test binary of its own, because it counts the bytes that it allocates, for example `crates/ryn-dict/tests/wordnet_element_memory.rs`.
- The prefix of a test function tells its kind: `fuzz_` (a fuzz regression or a parser suspect), `sec_` (a proof of a rule of `docs/security.md`), or `mut_` (a test that kills a surviving mutant). A regression test of a fix has another prefix or none. `cargo test -p <crate> -- sec_ mut_ fuzz_` runs the tests with the three prefixes.
- A test file beside the code names the rule that it checks: `*_hostile_*_tests.rs`, `*_limit*_tests.rs`, `*_links_*_tests.rs`, `*_time_tests.rs`, `*_clean_text_tests.rs`, or `*_active_content_tests.rs`. `git ls-files '*_hostile_*'` lists one kind. Each place where a name enters the app has a `*_clean_text_tests.rs` file beside its code (`docs/security.md`, "Clean text"). Each writer of a file from a book has an `*_active_content_tests.rs` file beside its code.
- Each fix of a panic site that real input can reach has a test in `<module>_panic_tests.rs` beside the module (`mod_panic_tests.rs` for a `mod.rs`), included as `mod panic_tests`. `cargo test -p <crate> --lib panic_tests` runs the panic tests of a crate, and `git ls-files '*_panic_tests.rs'` lists them. `docs/build-and-test.md`, "Panics", gives the audit that found the sites.
- A test of deep nesting runs the call in a child process or in a thread with a large stack. An overflow of the stack in a test thread stops the whole test binary (SIGABRT).

### Mutation testing

- `cargo mutants -p <crate>` (cargo-mutants 27.1.0) runs the mutants of one crate.
- `.cargo/mutants.toml` holds the equivalent mutants in `exclude_re`: mutants that no test can tell from the original code, and mutants that do not compile.
- To check single mutants: `cargo mutants -p <crate> --re '<regex of the name without line numbers>' -j 3 --baseline skip --cargo-test-arg=--lib --cargo-test-arg=--test --cargo-test-arg=checks`. This runs only the unit tests and the `checks` binary of the crate.
- A mutation run of `ryn-protocol` also runs the tests of `ryn-server`, which exercise its modules: add `--test-package ryn-protocol --test-package ryn-server`. With the `--cargo-test-arg` options above, the run leaves out the other test targets of `crates/ryn-server/tests/`: if it reports a mutant as missed, run the mutant again without these options.

## Known traps of fuzzing and mutation testing

- **sevenz-rust2 and libFuzzer:** `sevenz-rust2` also builds a cdylib. The cdylib does not link with the instrumentation of libFuzzer ("Undefined symbols _sancov.module_ctor_8bit_counters"), so `cargo fuzz build` fails. Nothing loads that cdylib, and `tools/fuzz build` lets the link leave its symbols open. Build the fuzz crates only through `tools/fuzz build`.
- **No address sanitizer:** the fuzz build has no address sanitizer. The parsers are safe Rust. Debug assertions and overflow checks stay on.
- **kache and `cargo fuzz`:** with `kache`, `cargo fuzz build` prints many "unable to open object file" warnings of `dsymutil`. They are harmless. A panic message of a fuzz binary shows paths as `/kache/workspace/src/...`. Such a path is in `src/` of the crate.
- **A timeout under load:** a fuzz run beside other work (other fuzz runs, cargo builds) can report a timeout for an input that is only slow. Run the input alone (`tools/fuzz run CRATE TARGET 0 ARTIFACT`) before you call it a hang. "Fuzzing" names the two timeout inputs that did not minimize.
- **No `--keep-going` for `cargo test`:** `cargo test` stops at the first test target that does not compile. `cargo test --no-run --no-fail-fast` compiles every test target and reports all the errors.
- **A full disk of the host:** the server refuses an upload of a paired Mac that leaves too little of the volume free (`docs/engine/server.md`, "Limits"). The tests of `crates/ryn-client/tests/two_macs.rs` run a real server on the disk of the host. If the disk has less than 5 % free, the tests that upload fail with "Mac A is almost out of space."
  - The build folders of finished worktrees fill the disk fast. Run `cargo clean` in a worktree whose branch is merged.
  - To run these tests on a nearly full disk, set `TMPDIR` to a folder on a disk image with free space. Use a short path. The sockets of the tests have a limit of length ("path must be shorter than SUN_LEN").
- **`cargo clean` and `target/perf`:** `cargo clean` without flags also deletes `target/perf`, the kept measurements and perf binaries. In the main checkout, use `cargo clean --profile dev`, after a run with `--dry-run`. The files of `target/` are clones of the store of `kache`, so the disk gets the space back only after `kache gc`.
- **The fuzz crate of `ryn-server` on Linux:** `ryn-server` reaches `ryn-tts`, whose audio output links ALSA through `cpal`. `tools/fuzz build ryn-server` on a Linux host needs the package `libasound2-dev`; without it, the build stops in `alsa-sys` ("Package alsa was not found in the pkg-config search path").
- **`exclude_re` and deleted fields:** in cargo-mutants 27.1.0, `exclude_re` (and `--exclude-re`) does not exclude a mutant that deletes a field of a struct expression ("delete field ... from struct ... expression in ..."). Write the code so that such a mutant does not exist. Leave out a field that only repeats the default of the struct.
- **Mutants of Linux-only code:** on macOS, `cargo mutants` lists the mutants of code under `#[cfg(target_os = "linux")]` or `#[cfg(not(target_os = "macos"))]`. That code does not compile on macOS, so every such mutant is missed. Check these mutants in `readwyn-linux`:
  1. Apply the diff of each mutant (`cargo mutants --list --json --diff`) in a copy of the source.
  2. Run `tools/readwyn-linux test aarch64 -p CRATE --lib` with `TEST_ARGS` set to the test filter.
  3. Revert the diff.

  In a full check, a "delete field" mutant also ignores `--re`, so a check of single mutants can list more mutants than it asked for.
