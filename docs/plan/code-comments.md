# Plan: far fewer comments in the code

The Rust code of this repository, without `vendor/`, has 97,888 comment lines in 46,876 blocks: about 1.17 million words. `docs/information/` has about 41,000 words. This plan puts each comment into one category, and the category decides what happens to it. The numbers of this plan are those of the commit `adddc324e`.

**Do not start this plan until the owner says so explicitly.** There is no pilot: the first run covers the whole repository.

## Decisions of the owner (2026-12-23)

- Be ruthless: remove each comment that is not necessary. If you are not sure, delete it. There is no target number.
- `docs/` can grow by 5,000 words for this plan. This is a limit, not a goal.
- If a comment and its code disagree, an agent finds out which one is right and corrects the other one.
- A comment stays only if it belongs to a category of "Comments that stay". If it fits no category, delete it.
- The 12 translations in `locales/` lose their comments, which are copies of the English ones. `locales/en/` keeps its comments.

## Questions for the owner

Open questions: none

## Scope

| Files | Comment lines | Work |
|---|---|---|
| Rust in `crates/`, `tools/`, `fuzz/` | 97,888 | Sort each block |
| Metal, WGSL, shell, JavaScript, TypeScript, CSS, PowerShell, and TOML files of our own, and the scripts in `tools/` | about 4,500 | Sort each block |
| `locales/<language>/`, without `locales/en/` | about 70,600 | Delete each comment with a script |

Not in scope: `vendor/`, `locales/en/`, `design/`, `docs/clean-room/`, libraries of other projects, and test data.

If a program writes a file, change the comment in the program, then run the program. Such programs are `tools/make-fonts`, `tools/make-brand`, and `tools/espeak-build`.

## The categories

A **block** is a run of comment lines without a code line between them. If the sentences of a block belong to different categories, judge each sentence alone.

### Comments that go

| Code | Category | Action |
|---|---|---|
| `repeat` | It says what the name, the type, the signature, or the code below it says. Most docs of fields, simple functions, and modules are of this kind. | Delete |
| `steps` | It tells the steps of a function or a test, or the values that a fixture shows itself. | Delete |
| `history` | It tells what was wrong before, a date, who decided, or how a value was found. | Delete. If the reason still applies, keep only the reason, as `why`. |
| `copy` | Another comment, a document, a board, or the text of a test failure says it. | Delete |
| `name` | It explains a name that is not clear. | Delete. Give a better name only if the item is private to one file. |
| `docs` | It is a product decision or a rule for several crates, and no single place in the code can hold it. | Move to `docs/information/`, only if an agent would break something without it and no document has it |

### Comments that stay

| Code | Category | Example |
|---|---|---|
| `trap` | A surprising behaviour of a system, a device, a file format, a library, or a screen reader | `SETTLE_DELAYS` in `crates/ryn-ui/src/app_icon.rs`: macOS first gives the wrong icon in the App Sandbox |
| `why` | The reason for a choice or a number that a reader would otherwise "correct" | The value of `MAX_SCALED_PIXELS` in `crates/ryn-formats/src/raster.rs` |
| `rule` | A condition that the code does not show and that a change can break: an order, a lock, a unit, a range, a meaning of `None` | "Call this only while the lock is held" |
| `safety` | A `SAFETY` note, or a `# Safety` part | Each `unsafe` block that has one |
| `tool` | A tool, a test, or the compiler reads it | See "Comments that a tool reads" |

Apply these rules to a comment that stays:

- Write it as short as possible: one or two lines. Use more lines only if the trap needs them.
- Keep each number, error code, version, and exact name that the reason needs.
- Never write a new fact. Shorten only what the comment says.

**The test for each block:** a good engineer reads the code without the comment, then changes it. If you cannot name what the engineer would break, the comment goes.

**A comment that disagrees with its code** gets the code `conflict`. Step 5 decides which one is right.

### Comments that a tool reads

These have the category `tool`. Shorten one only if its check still passes.

- `// Not UI text` (1,303 lines): `crates/ryn-text/tests/ui_text.rs` and `tools/repo-rules/tests/sources.rs`.
- The `///` line above each `const MAX_*` and above each knob of `crates/ryn-knobs/src/lib.rs`: `tools/repo-rules/tests/sources.rs`.
- `// fuzz_api start` and `// fuzz_api end`, and a comment that names `ui::small_button` above a button: the same file.
- The first sentence of the `//!` doc of each crate: `docs/map.md` takes the job of the crate from it. Do not change this sentence.
- The `//!` doc of `tools/land-tool/src/lib.rs`: a test of that crate reads it.
- Doc tests, for example the `compile_fail` example in `crates/ryn-api/src/calls.rs`.
- Directives of a tool: a shebang, `eslint-disable`, `shellcheck`, `@ts-`, and a licence notice.
- A comment that a script prints as its help.
- A comment that a document names as the home of a fact. `docs/information/` and `docs/engine/performance.md` name some, for example the top comment of `tools/make-app`, the comment of `start_vm`, and the docs of `Driver` in `crates/ryn-app/tests/perf.rs`. Search `docs/` for "module doc", "doc comment", "the docs of", and "comment".

## The method

The agents never edit a source file to remove a comment. They write decisions, and a script applies them. A script that touches only comments cannot damage the code, and the same decisions can clean another branch.

The scripts, the decisions, and the ledger are in `~/.local/state/readwyn-comments/` on the T3 server. They are not in the repository.

1. **`list`** gives each block of a file an ID, made from the path, the text of the block, and the next code line. It writes the batches.
2. **`apply`** reads the decisions and changes the files. Each decision is one line: the ID, the code of the category, and for a block that stays, what breaks without it and the new, shorter text. A block without a decision is an error.
3. **`check`** proves that only comments changed. For each Rust file it removes the comments and the doc attributes from the old file and the new file, runs `rustfmt` on both, and compares the tokens. `rustfmt` comes first because it can remove a brace or a comma when a comment goes. `proc-macro2`, which `tools/repo-rules` uses, gives the tokens. For each other file, each changed line must be a comment line or a blank line. For a comment at the end of a code line, the code part must be equal.

## The steps

### 1. Prepare

1. Tell the session of `docs/plan/bug-fixes.md` to pause: its workers finish their groups, it lands its work branch, and it starts no new group. Wait for that landing. Its ledger is in `~/.local/state/readwyn-bugfix/`.
2. Merge `origin/main` into the work branch. Freeze this commit as the base.
3. Write the three scripts. Test them on files with raw strings, `//` inside a string, nested block comments, macros, and a comment at the end of a line. Test that `check` fails when one token of the code changes.

### 2. Remove the copies in the translations

1. Delete each line that starts with `#` in `locales/<language>/`, without `locales/en/`. Remove the blank lines that this leaves double.
2. Compare the parsed messages of each file before and after with `fluent_syntax`: they must be equal.
3. In `crates/ryn-text/tests/translations.rs`, add a check that a translation has no comment. Correct each text that says that the comments of a translation stay in English.

### 3. Sort the blocks

1. Make batches of about 10,000 lines of code from one crate. A crate and its tests go to the same agent if they fit. This gives about 95 batches.
2. Give each batch to a new subagent with the categories of this plan. At most 7 sort at one time. The agent reads the code of the batch, not only the comments. It runs no `cargo` command.
3. Each agent returns the decisions, the list of `docs`, the list of `name`, and the list of `conflict` with the lines of code that disagree.

### 4. Review the decisions

A second subagent, which did not sort the batch, checks these blocks against the code:

- each deleted block that has a sign of a trap: the name of a system, a device, or a screen reader, a number with a unit, an error code, or a word such as "because", "must", "never", "only", "before", "lock", or "order";
- one in ten of the other deleted blocks;
- each block that stays: the reviewer deletes it if the sorter cannot name what breaks without it.

The reviewer corrects a wrong decision in both directions. If more than 2 % of the one-in-ten sample was wrong, a new agent sorts the batch again.

### 5. Decide the conflicts

For each `conflict`, a subagent finds out what is correct. It reads the code, its callers, its tests, the board, the manual in `site/content/help/`, `docs/information/`, and the git history of both. Then it chooses:

- **The comment is wrong:** delete it. If a category of "Comments that stay" needs it, correct its text.
- **The code is wrong:** this is a bug. Fix it as `docs/information/process.md`, "Make a change", says: a test that fails first, then the fix, in a commit of its own after the commits that have only comments. If a document of `docs/plan/bugs/` has the same bug, remove that document in the same commit. The comment gets the decision of its category.
- **Nothing proves which one is right:** keep the code, delete the comment, and name the case in the report.

A second subagent checks each choice before it goes into the decisions.

### 6. Apply and check

1. Run `apply`, `cargo fmt --all`, and `check` for all files. Correct each fault of `check` in the decisions or the script, never by hand in the code.
2. Commit each crate alone: the commit has only comments.
3. Make the renames of the category `name`, in separate commits. Leave a rename out if it is not simple.
4. Commit the fixes of step 5, each with its test.
5. Raise `DOCS_WORD_BUDGET` in `tools/repo-rules/tests/documents.rs` from 47,300 to 52,300 words, and correct its comment. Then move the facts of the category `docs`. Move only what an agent needs: a comment that nobody needs goes away, also if there is room for it. Tell the reviewer of the documents that the owner allowed the new limit.
6. Correct each sentence of `docs/information/` that names a comment that is gone. Run `cargo run -p ryn-repo-rules --bin write-map`.
7. Run clippy and the tests of the workspace once in a work container, with `tools/readwyn-linux box cargo`.

### 7. Stop the growth

1. Replace the rule in `docs/information/architecture.md`, "Comments in code", with the categories that stay, in at most 80 words. This is the one home of the rule.
2. Extend `tools/land docs-review` to comments. If a branch adds more comment lines than it removes in the files of the scope, it lands only after a reviewer approved the added comments. The review of the documents and of the comments is one task with one approval. A branch that adds no comment line in total needs no review.
3. The task text of the reviewer gives the test for each block and the categories of this plan.
4. Test it in `tools/land-tool`: a branch with more comment lines is refused, the same branch lands after `approve`, a moved comment does not count, and `vendor/` does not count.
5. In `docs/plan/bug-fixes.md` and in `~/.local/state/readwyn-bugfix/RULES.md`, change the sentence "The explanation goes into the doc comment of the code". The new sentence says that the cause goes into the commit message, and that a comment needs a category that stays.

### 8. Land and end

1. Give the text that the branch adds to `docs/` to a reviewer (`docs/information/process.md`, "Change a document").
2. Copy this plan to `~/.local/state/readwyn-comments/`, and delete it here in the last commit.
3. Run `tools/land` as a background task. All the work lands together, so that the other branches meet one large change and not many.
4. Tell the session of the bug fixes to go on. For its branches and each other open branch: run `apply` with the same decisions on the branch, commit, then merge `origin/main`. Both sides then have the same change, and few conflicts stay. Do not change the branch of another session: give that session the command.
5. Report the lines before and after, the moves to the documents, and each `conflict` with its choice and its proof.

## If something goes wrong

- If `origin/main` moves before the landing, merge it and run `list` again. Only the new or changed blocks need a decision.
- If a test fails after `apply`, a tool reads a comment that this plan does not name. Restore that comment, and add its kind to `tool`.
- The old text of each comment stays in git: `git show adddc324e:PATH`.

## Completion checks

1. `check` reports no change of code between the base and the last commit that has only comments.
2. Each block of the base has a decision, and a reviewer checked each block that stays.
3. No file of `locales/`, except those of `locales/en/`, has a line that starts with `#`.
4. `DOCS_WORD_BUDGET` is 52,300, and its test passes.
5. Each `conflict` has a choice that a second agent checked, and each fix of the code has a test that failed before it.
6. `tools/land` refuses a test branch that adds a comment without an approval.
7. `origin/main` holds the work, and `tools/land check` gives the landing a good record.
8. The session of the bug fixes runs again.
