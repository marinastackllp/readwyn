# The clean-room rule

This document gives the whole clean-room rule: the roles, the licences, what the implementer can use, the form of a specification, and the delegation. `tools/repo-rules/tests/checks/documents.rs` checks the form of each specification of this folder.

The notes of the e-readers are private files (`docs/information/process.md`, "Data, processes, and secrets"): `kobo-database.md`, `kobo-rows.md`, `kobo-import-and-files.md`, `kindle-databases.md`, `kindle-files-and-connection.md`, `kindle-clippings.md`, `kindle-annotation-files.md`, and `tolino.md`.

If Readwyn re-implements something that another project already does, use clean-room methods only. The implementer never reads the source code of that project, whatever its licence. Examples of such projects: calibre (`kovidgoyal/calibre`), calibre plugin repositories (`kiwidude68/calibre_plugins`), and poppler. The rule does not apply to the libraries that Readwyn uses, for example GPUI and the crates in `Cargo.toml`. You can read their source code. Exception: if Readwyn re-implements a behavior of one of these libraries, the rule applies to that library.

## Roles

| Role | Who | Can read the other project's source code |
|---|---|---|
| Reader | A subagent that only studies the other project and writes a clean-room specification. | Yes |
| Checker | A separate subagent that checks the specification before the handoff. | No |
| Implementer | The main session and every subagent that writes, reviews, or tests Readwyn code. | No |

A session or subagent that read the source code is a reader for the rest of its life. It must not write or review Readwyn code for that behavior.

## Licences

A reader can read a file only if the licence of that file is an open source licence that the Open Source Initiative approved: https://opensource.org/licenses. Find the licence file of the repository at the version that the reader reads. If there is no licence file, or it does not clearly state an approved licence, do not use a reader: use only the sources of "What the implementer can use". The reader checks the licence header of each file that it opens, and the licence files of the folders above it. If a file or a folder states a licence that is not approved, the reader stops reading that file, and nothing from it goes into the specification. If the code is leaked or confidential, do not use a reader, whatever the licence says.

## What the implementer can use

- Clean-room specifications in `docs/clean-room/`, after the checker passed them.
- Specifications and format documentation, for example the EPUB specification and the MobileRead wiki.
- User manuals, `--help` text, and real files.
- Other programs as black boxes. Give them input and examine the output. For example, run `ebook-convert` to see what calibre does with a file.

The implementer does not read the other project's source code in any form: on GitHub, in a local clone, in an installed application, in a package registry, and in search results. If a web page or a document shows that source code, the implementer does not read it. The implementer does not read the reader's notes or transcript.

## Clean-room specifications

The reader writes one file for each topic: `docs/clean-room/<topic>.md`, in the style of the documents in `docs/`. The part "Record" gives the project, the version or commit, the licence with the path of the licence file, and the files that the reader read. The part "Behavior" gives what the other project does, as rules, techniques, thresholds, edge cases, and examples of input with the expected output. The file must not contain code, pseudocode that follows the code line by line, or the other project's identifiers, function structure, file layout, or comments. The file must not copy data from the other project: word lists, regular expressions, lookup tables, or message strings. Describe what the data does. Readwyn makes its own data from real files and documentation. The checker reads only the specification, not the source code. If the specification breaks one of the rules above, the checker returns it to the reader. The implementer receives the specification only after the checker passes it. Record the pass at the end of the file.

## Delegation

A reader is the agent `clean-room-reader` (`.claude/agents/clean-room-reader.md`). For every other agent, the guard `tools/agent-guard` blocks the known places of the source code of calibre, its plugins, and poppler, and the files of an installed calibre. When you delegate work, include this rule in the prompt and name the role of the subagent. Give a reader no task other than the specification. The reader reports only the path of the specification. Give the implementer the path of the specification, not the reader's output.

