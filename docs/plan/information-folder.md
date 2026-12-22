# Plan: `docs/information/` replaces the documents

`docs/` has 197,860 words without `docs/clean-room/` (2026-12-22). Most of them repeat what the code says. This plan checks each paragraph, keeps only what the code does not give, and writes that again from scratch to one combined file, `information.md` in the folder `docs/`. Then an agent splits that file into the folder `docs/information/`, with one file for each area of work. An agent loads only the files that its task needs.

The work has no manual step. It runs from the first stage to the landing without the owner.

## Questions for the owner

Open questions: none.

## The decisions of the owner (2026-12-22)

- A fault needs no note in the documents. It follows the normal process of software: a test that fails before the fix, and a commit message that gives the cause.
- The skill `repair` gets the same cut as the documents.
- `AGENTS.md` gets no cut.

## Terms

- A **block**: one paragraph, one list item, or one table row of a document.
- A **fact**: one statement that passes the test of a fact, in new words, with its source block.
- The **base commit**: the head of the current branch at the start. Each reader reads this commit.
- The **combined file**: `information.md` in the folder `docs/`. It exists only from stage 4 to stage 5.
- The **ledger**: the folder `~/.local/state/readwyn-information/`. It holds one record for each block, and the facts.

## The test of a fact

A block gives a fact only if both answers are yes:

1. **Is it missing from the code?** The code is each tracked file outside `docs/`: the source, the comments, the tests, the configuration, the scripts, and the output of `--help`. "It is in the code" needs a file and a line that say it.
2. **Does an agent need it?** Without the fact, an agent would break a rule, repeat a decision that the owner made, damage the data of a user, or lose much time.

These kinds of block usually give a fact:

- A decision of the owner, and its reason.
- A rule that no check catches.
- The reason for a design that looks wrong in the code.
- A fact about something outside the repository: an e-reader, an operating system, a screen reader, a service.
- A promise about files that a released build wrote.
- A command or an order of steps that no script gives.

These kinds of block give no fact: a description of what a function does, a list of names from the code, an old measurement, the history of a change, and a fault that has a test.

If stage 3 cannot decide, the block gives no fact, except for a decision of the owner, a danger to the data of a user, or a security rule.

One exception: each area gets one short overview, also if the code gives the same. It has 150 words at most, and says what the area is and where its code starts.

## The workflow

| Stage | Work | Agents | Input | Output |
|---|---|---|---|---|
| 1. Cut | A script cuts the documents and the skill `repair` into blocks | 0 | `docs/`, `.claude/skills/repair/` | About 4,450 blocks of `docs/`, and the blocks of the skill |
| 2. Judge | One agent for about 10 blocks of one section | 450 | The blocks, the section, the code | One verdict for each block |
| 3. Check | One agent for about 30 verdicts. It did not make them. | 150 | The verdicts, the code | Confirmed or changed verdicts |
| 4. Write | One writer for each area, then one editor | 25 | The facts only | The combined file |
| 5. Split | One agent | 1 | The combined file | `docs/information/` |
| 6. Examine | Agents that never saw the old documents answer questions | 80 | `docs/information/`, the code | The corrected `docs/information/`, and no old documents |
| 7. Links | One agent for each crate or folder | 90 | The comments that name the old documents | New or removed links |

The numbers of agents are estimates. A workflow runs at most 8 agents at one time (`docs/build-and-test.md`, "Work with many agents"). Stages 1 to 6 build nothing and take no lease. Each stage starts when the stage before it has a result for each of its items. If an agent fails, a new agent gets its item.

### Stage 2: judge

- The agent reads the whole section, and then judges each block alone.
- A verdict is one of `fact`, `in the code` (with file and line), `not needed` (with the reason), or `conflict` (the code and the block disagree).
- For `fact`, the agent writes the fact in new words, in one or two sentences, with its kind and its area. It does not copy the block.
- A `conflict` can be a bug. Put it in `~/.local/state/readwyn-repair/inbox/` only if stage 3 confirms that the code is wrong. If the document is old, the verdict is `not needed`.

### Stage 3: check

- For `in the code`, open the file and the line. If they do not say the same, the verdict changes.
- For `not needed`, look for a decision of the owner, a danger to the data of a user, or a security rule in the block. If the block has one, it is a fact.
- For `fact`, look for the statement in the code. If the code gives it, the verdict changes.

### Stage 4: write

- The script groups the facts by area. Each writer gets the facts of one area, and not the old documents. So no old sentence comes back.
- The writers write chapters. No two agents write in one file. A script joins the chapters to the combined file.
- The editor removes a fact that two chapters give, and uses one term for one concept. The editor records each fact that it removes in the ledger.
- A script records the number of words of the combined file in the ledger.
- The facts of the skill `repair` do not go into the combined file. One writer writes `.claude/skills/repair/` again from them. The skill keeps each step that the orchestrator of the repair run does, and names `tools/repair --help` and the code for the rest.

### Stage 5: split

- Split by the task of a future agent, not by the folders of the old documents. Example: an agent that changes the Kobo sync needs one file, not the storage rules and the server rules too.
- Make 15 to 25 files. Together they have at most 1.1 times the words of the combined file.
- The first line of each file says when to read it: "Read this file if you change …".
- `docs/README.md` becomes the index: one line for each file, with the work that needs it.
- Change no fact in this stage. A second agent compares the facts of the ledger with the files.
- Then delete the combined file: each fact has one home.

### Stage 6: examine

This stage runs once.

- 20 agents read the old documents and write 200 questions. Each question asks what an agent must do or must not do in a real task. Use past commits and past findings of the repair run as the tasks. Some questions are about the repair run.
- 40 other agents answer in a worktree without the old documents. They get `AGENTS.md`, `docs/README.md`, `docs/information/`, the skill `repair`, and the code. They record the files that they loaded.
- 20 agents compare the answers with the old documents. For each wrong answer, they name the cause: a missing fact, a fact in the wrong file, or a bad line in the index.
- Correct each cause in `docs/information/`, `docs/README.md`, or the skill `repair`. Do not ask the questions again.
- Then delete each file of `docs/` that "What stays in `docs/`" does not name. Git holds the old text.

## What stays in `docs/`

- `docs/README.md`: the index.
- `docs/information/`: the new files.
- `docs/clean-room/`: the specifications and their rule. The private notes name them.
- `docs/plan/`: the plans.
- The generated files: `docs/map.md`, `docs/engine/performance.md`, and `docs/conversion/pdf-report.md`. Their programs write them, so no agent judges them.

`AGENTS.md` keeps its text (`CLAUDE.md` is a link to it). Three things change: its paths of documents that go, the sentence about the note of a fault, and one new line that names `docs/README.md`.

## The code that reads the documents

Tests and tools read these documents. Stage 6 deletes the documents in the branch of this plan. In stage 7, give each part that code reads its new home, before the branch lands:

| Document | Reader | New home |
|---|---|---|
| `docs/architecture.md`, "The crates" | `tools/repo-rules/src/crates.rs` | The architecture file of `docs/information/` |
| `docs/engine/performance-targets.md` | `tools/perf-table` | The performance file of `docs/information/` |
| `docs/engine/cli.md` | `crates/ryn-cli/tests/program.rs` | `--help` of `readwyn-cli` |
| `docs/journeys.md` | `tools/repo-rules/tests/documents.rs` | The files of the journeys |
| `docs/devices/kobo.md`, `docs/devices/kindle.md` | `tools/repo-rules/tests/documents.rs`, for the website | The device files of `docs/information/` |
| `docs/conversion/pdf.md` | `tools/repo-rules/tests/books.rs` | The conversion file of `docs/information/` |
| `docs/platforms/vm-linux.md` | `tools/linux-driver/src/main_tests.rs` | The file of the VMs of `docs/information/` |
| `docs/build-and-test.md`, the notes of the faults | `FAULT_NOTES` in `tools/repair-tool/src/store.rs` | None: `tools/repair landed` asks only for the test |

This list comes from a search on 2026-12-22. Before stage 7, search again for `docs/` in all tracked files.

`tools/repo-rules/tests/documents.rs` keeps its checks of the references and of the index. Set `DOCS_WORD_BUDGET` to 1.1 times the words of the combined file plus the words of the generated files, and remove the old documents from `LONG_DOCUMENTS`.

## Stage 7: the links

3,975 lines in 1,550 files of `crates/` and `tools/` name a document. `locales/`, `design/`, `site/`, `vendor/`, and other folders name documents too.

- If the comment is complete without the link, remove the link.
- If the rule is in `docs/information/`, point to its file.
- If the comment needs the deleted text, write one sentence in the comment.
- Do not move paragraphs of the old documents into comments.
- Change comments only. A script checks that the code without its comments is the same as before.
- Make one commit for each crate.
- Stage 7 ends when no tracked file names a deleted document. The branch cannot land before that, because the test of the references fails.

## The order with other work

- Stages 1 to 6 can run at the same time as the full code audit (its plan is also in `docs/plan/`): they change no code, and the audit reads its own audit commit.
- If the audit runs, start stage 7 after its landing. If it does not run, start stage 7 after stage 6.
- Stage 7 changes each file, also a file that an active branch changes. If a merge has a conflict in a comment, keep the text of `main`, and correct its link again.
- `main` moves during the work. After each merge of `main`, give each block of an old document that changed after the base commit to stages 2 and 3. Write its facts into the file of its area in `docs/information/`, and keep the old document deleted.
- Do not land a change of the skill `repair` or of `tools/repair` while a repair run is active. The daily run starts at 02:30 UTC.

## The landing

One branch lands once. It holds `docs/information/`, the new index, the removal of the old documents, the links of stage 7, the new homes of the parts that code reads, the skill `repair`, the rule of the fault notes, the paths in `AGENTS.md`, `README.md`, `IDEAS.md`, `.claude/`, and `.github/`, and the new limit of words.

The private repository names old documents in its `AGENTS.md` and in its notes. Change these names, and set `tools/private-files.commit`, in the same landing.

At the end, send one report to the owner: the words before and after, the verdicts of each kind, the result of stage 6, and each conflict between a document and the code.

## Completion checks

1. The ledger has a confirmed verdict for each block of the base commit and for each block that changed later.
2. Each verdict `in the code` has a file and a line.
3. `docs/information/` has 15 to 25 files, with at most 1.1 times the words of the combined file that the ledger records.
4. `docs/` holds only the files of "What stays in `docs/`". The combined file does not exist.
5. `docs/README.md` names each file of `docs/information/`. A test checks this.
6. No tracked file names a document that does not exist. The test of the references checks this.
7. The ledger has a correction for each wrong answer of stage 6. The report gives the number of wrong answers, and the words that an agent loaded for one question.
8. The code without its comments is the same before and after the landing, except the files of "The code that reads the documents" and the rule of the fault notes.
9. The next daily repair run ends with its report, and `tools/repair landed` asks for no note of a fault.
10. This plan is deleted.
