# STP-66 — The review in the editor

## Description

Source: `docs/PLAN.md`, phase 3c, item 3c.3 (ledger 2026-12-09; taken after 5.2d ticket 8 by the ledger
of 2026-12-10).

### Frame

**Problem.** The person reads `page.md` of `stapel page` while the dialog of `stapel ok` waits. (1) `stapel
page` only prints the path, and the person opens it by hand. (2) The page marks changed lines only in the
Frame, Criteria and Decisions; other sections get one count line. (3) `stapel lsp` sends its highlights
as Information and Hint, which Zed hides by default (STP-39 ST-1). Measure: the person finds the lines
to confirm without the diff of the chat dialog.

**Plan item:** 3c.3.

**Risk tags:** `interface` (a new table `[editor]` in `.stapel/stapel.toml`, a new line of `stapel page`,
new parts of `page.md`, new severities of the LSP diagnostics).

**Non-goals.** An editor extension other than the existing `editors/zed/`; a change of the dialog of
`stapel ok` or of its summary; opening the page from `stapel ok` or from `stapel next`; a fix of the
deferred LOW findings of STP-64 (group C, the review point, is a later candidate); the inbox of 3c.2;
installing the `zed` command for the person.

**Promise (closed list).**

1. `.stapel/stapel.toml` may hold `[editor] open`, a command with the placeholder `{path}`. `stapel page`
   runs it after it writes the page, with `{path}` replaced by the absolute path of `page.md`, without a
   shell, in a process group of its own and without waiting for the editor to exit; it does not run it when
   no page is written. Without `[editor]` it prints the path as today and runs nothing. This repository sets
   `open = "open -a Zed {path}"`.
2. A malformed `[editor]` (no `open`, an empty `open`, no `{path}` in an argument, not a string, another key) is refused at load with exit code 1, as every config error. A
   command that cannot start, or that exits with an error at once, gives a warning line; the page is
   still written and `stapel page` still exits 0.
3. `page.md` gives every waiting section a part in which each line added or changed since the section's
   last confirmation is marked: Description and Spec as today, every other section as hunks of its
   changed lines with two lines of context; a section with no confirmation shows all its lines unmarked.
4. The diagnostics of `stapel lsp` for waiting sections and changed lines use a severity that Zed shows
   with its default settings; a Zed stand before code review records that the person can see them.
5. `stapel init` writes a commented `[editor]` example into a new `stapel.toml`; `editors/zed/README.md`
   and the skill say how the page opens.

Not promised: an editor that ignores a second open of the same file; a command that needs a shell
(pipes, `~`, variables, quotes: a word is split at white space only); a page path that is not UTF-8; that the editor shows the page in a given pane; an `[editor]` table per person
outside the tracked `stapel.toml`; another editor than Zed at the stand; section titles made unique (a part is headed by the title of the
config as it is).

**Prior art.** STP-25 (the dialog of `stapel ok`), STP-32 (`stapel page` and `page.md`), STP-39 (3c.1,
`stapel lsp`, the Zed extension, the stand finding ST-1), the inbox ticket of 3c.2.

**Size.** About 300 source and 700 test lines; 8 Plan steps. Route: full, auto (risk tag).

<!-- stapel:places:begin -->
- places: 9 indexed, 0 unknown, 1 new, 4 not indexed
- place: crates/stapel-core/src/config.rs
- place: crates/stapel-core/src/page.rs
- place: crates/stapel-cli/src/page.rs
- place: crates/stapel-lsp/src/lib.rs
- place: crates/stapel-cli/tests/page.rs
- place: crates/stapel-cli/tests/lsp.rs
- place: crates/stapel-cli/tests/cli_config.rs
- place: crates/stapel-cli/tests/init.rs
- place: crates/stapel-cli/tests/pilot.rs
- place: crates/stapel-cli/tests/golden/page_new.md
- new: crates/stapel-cli/tests/golden/page_sections.md
- place: editors/zed/README.md
- place: crates/stapel-cli/assets/skill.md
- place: .stapel/stapel.toml
- radius: 52 dependent, 1 unit, 9 test, 84 system

```
unit crates/stapel-cli/src/table_props.rs
system crates/stapel-cli/tests/answer.rs
system crates/stapel-cli/tests/attention.rs
system crates/stapel-cli/tests/brief.rs
system crates/stapel-cli/tests/brief_places.rs
system crates/stapel-cli/tests/cargo_lock.rs
system crates/stapel-cli/tests/check.rs
system crates/stapel-cli/tests/check_cache.rs
system crates/stapel-cli/tests/check_failing.rs
system crates/stapel-cli/tests/check_guards.rs
system crates/stapel-cli/tests/check_history.rs
system crates/stapel-cli/tests/check_history_reason.rs
system crates/stapel-cli/tests/check_junit.rs
system crates/stapel-cli/tests/check_levels.rs
system crates/stapel-cli/tests/check_node.rs
system crates/stapel-cli/tests/check_project.rs
system crates/stapel-cli/tests/check_target_change.rs
test crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
system crates/stapel-cli/tests/close_ledger.rs
system crates/stapel-cli/tests/closed_pipe.rs
system crates/stapel-cli/tests/decisions.rs
system crates/stapel-cli/tests/depends.rs
system crates/stapel-cli/tests/e2e_cargo.rs
system crates/stapel-cli/tests/export.rs
system crates/stapel-cli/tests/flow.rs
system crates/stapel-cli/tests/grammar_build.rs
system crates/stapel-cli/tests/hook.rs
system crates/stapel-cli/tests/hook_guards.rs
system crates/stapel-cli/tests/hook_post.rs
system crates/stapel-cli/tests/hook_session.rs
system crates/stapel-cli/tests/hook_tokens.rs
system crates/stapel-cli/tests/hooks_install.rs
system crates/stapel-cli/tests/impact_query.rs
system crates/stapel-cli/tests/import_graph.rs
system crates/stapel-cli/tests/inbox.rs
system crates/stapel-cli/tests/index_query.rs
test crates/stapel-cli/tests/init.rs
```
- left out: 106 of 146 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-14: Decision (the person): this repository sets `[editor] open = "open -a Zed {path}"`, since
  the `zed` command is not on the person's `PATH`.
- 2026-12-14: Decision (the person): the sections other than Description and Spec show the hunks of their
  changed lines with two lines of context; a section with no confirmation shows all its lines.
- 2026-12-14: Decision (the person): `stapel lsp` sends the waiting section and the changed lines as
  Warning diagnostics; a Zed stand confirms that Zed shows them.
- 2026-12-14: Decision (the person): without `[editor] open`, `stapel page` prints the path only; it does
  not guess from `$VISUAL` or `$EDITOR`.
- 2026-12-15: Decision (pyramid, unit): the pure hunk logic gets two library tests of
  `stapel_core::page::hunks` (`page_hunks`), not unit tests: `stapel check` reads RED tests only from
  `crates/<dir>/tests/` (agent, 2026-12-15, step 4); the rest is the behaviour of commands, config files,
  a child process and the LSP protocol, which only system tests observe (SR1-1, SR2-8).
- 2026-12-15: Decision (agent, SR1-5): stdout gets `editor: started <program name>` only when the
  command has not failed by the end of the wait window; on a failure stdout is the `page:` line only and
  the reason is one of two fixed forms.
- 2026-12-15: Decision (agent, SR1-6): `{path}` must be in an argument; a `{path}` in the program word
  is malformed; quotes are not parsed (not promised).
- 2026-12-15: Decision (agent, SR1-8): the editor runs in a process group of its own, so a kill of the
  group of `stapel page` leaves it open.
- 2026-12-15: Decision (agent, SR1-11, deferred): a command from the tracked `stapel.toml` runs on
  `stapel page`; the threat model is a careless agent, so a local-only config key is a proposal for the
  person at the close.

## Spec

Terms:

- **Editor command**: the value of `[editor] open` split at runs of white space into words; the first
  word is the program, the others its arguments; each `{path}` inside an argument is replaced. A `{path}`
  in the program word is not replaced, and a value with no `{path}` in an argument is malformed.
- **Page path**: the absolute path of `.stapel/tickets/<KEY>/page.md` in the working tree of the run.
- **Program name**: the program word with each control character as one space.
- **Wait window**: one second after the start of the editor command.
- **Other section**: a waiting section whose id is neither `description` nor `spec`.
- **Hunk**: a run of inserted and deleted lines of the line diff of the normal-form lines (the lines the section hash reads, with white space at the line ends trimmed; not the joined logical
  lines of the Frame, Criteria and Decisions parts) between the confirmed text and the current text of an
  other section, with up to two equal lines before and after it, each line marked ` `, `+` or `-`; hunks
  whose context lines would meet or overlap are one hunk.
- **Hunk line**: the line number in `ticket.md` of the first current line (` ` or `+`) of a hunk; for a
  hunk of only deleted lines, the line number of the current line that follows them, or of the line after
  the section's last line. The line of the section heading comes from `ticket.md` of the ticket folder.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel page KEY` writes the page and `[editor] open` is valid THE editor command runs once, after the page is written, with its words in order and `{path}` replaced by the page path, and when it has not failed by the end of the wait window stdout holds the `page:` line and then `editor: started <program name>`. | `page::opens_the_editor` |
| AC-2 | WHEN the editor command is still running at the end of the wait window THE `stapel page` exits 0 without waiting for it, and the command keeps running after `stapel page` has exited. | `page::does_not_wait_for_the_editor` |
| AC-3 | IF the program cannot start, or exits with a code other than 0 inside the wait window THEN stdout is only the `page:` line, stderr holds `warning: editor: <program name>: cannot start: <error>` (the error text of the system; tests check the part before it), `warning: editor: <program name>: exited with code <n>` or `warning: editor: <program name>: ended by signal <n>`, the page is written and the exit code is 0. | `page::editor_failure_is_a_warning` |
| AC-4 | IF `[editor]` has no `open`, or `open` is empty or only white space, has no `{path}` in an argument, is not a string, or `[editor]` holds another key THEN `stapel status` exits 1; stderr holds `editor.open must be a command with {path} in an argument` for the empty, white space, no `{path}` and `{path}` only in the program cases; the other three cases are checked by the exit code only. | `cli_config::editor_open` |
| AC-5 | WHEN `.stapel/stapel.toml` has no `[editor]` THE stdout of `stapel page KEY` is only the `page:` line, and the page holds the parts of AC-7 for the new Design, Proof and Plan of the test ticket. | `page::writes_the_page` |
| AC-6 | WHEN an other section waits and its last confirmation holds a text THE page has the part `## <title>` after the Frame, Criteria and Decisions parts that it has, in the order of the sections, with a `diff` fence of the section's hunks, each control character of a line as one space; each hunk starts with the line `@@ line <n> @@`, where n is its hunk line. | `page::hunks_of_other_sections`, `page_hunks::groups_near_changes`, `page_hunks::numbers_lines_from_the_heading`, `page_hunks::appended_line_at_the_end` |
| AC-7 | WHEN an other section with at least one line waits with no confirmation, or with a confirmation that holds no text THE part `## <title>` holds every line of the section marked with a space, each control character as one space, and no `@@` line; an empty such section has no part. | `page::layout_of_a_new_ticket` |
| AC-8 | WHEN an other section waits and its text equals the confirmed text THE page has no part for it, while a changed other section of the same page has its part; the line of each in `## Sections` is as today. | `page::part_only_for_changed_sections` |
| AC-9 | WHEN `stapel lsp` publishes the diagnostics of a `ticket.md` THE diagnostic of a waiting section heading and the diagnostic of a changed line have the severity 2 (Warning), with the ranges and messages of STP-39. | `lsp::waiting_headings`, `lsp::changed_lines` |
| AC-10 | WHEN `stapel init` writes a new `.stapel/stapel.toml` THE file holds the lines `# [editor]` and `# open = "zed {path}"` with a comment that `stapel page` runs it with no shell, and the file loads. | `init::starter_names_the_editor` |
| AC-11 | WHEN `.stapel/stapel.toml` of this repository is read THE `[editor] open` is `open -a Zed {path}`. | `pilot::editor_opens_zed` |
| AC-12 | IF `stapel page KEY` writes no page (the page is not ignored by git, or nothing waits) THEN the editor command does not run and stdout holds no `editor:` line, while for a written page of the same repository it runs. | `page::no_editor_without_a_page` |

## Test plan

Test files: `crates/stapel-cli/tests/page.rs` (with the golden files `page_new.md` and the new
`page_sections.md` in `crates/stapel-cli/tests/golden/`), `crates/stapel-cli/tests/cli_config.rs`,
`crates/stapel-cli/tests/lsp.rs`, `crates/stapel-cli/tests/init.rs`, `crates/stapel-cli/tests/pilot.rs`,
and `crates/stapel-core/tests/page_hunks.rs`, which calls `stapel_core::page::hunks`. The editor command of the tests is
a shell script written into the temporary folder, which writes its arguments to a file and then sleeps,
writes a second file or exits with a given code. Light tests: `stapel cargo test -j 4 -p stapel-cli --test
page --test cli_config --test lsp --test init --test pilot --test ok_page -- --test-threads=4` and
`stapel cargo test -j 4 -p stapel-core --test page_hunks -- --test-threads=4`; before each GREEN also
`--test ticket_drift` (the ticket lint) and `--test fixtures` (the private-data test); step 5 also
`--test init_process`.

| Category | Cases | Tests |
|---|---|---|
| Editor runs | words in order; `{path}` alone and inside an argument, twice; the page exists when it runs; a page path with a space; the stdout lines | `page::opens_the_editor` |
| Editor keeps running | the script writes its arguments, waits up to 30 s for a file `go` and then writes `done`; `stapel page` returns in under 20 s with exit 0; then the test writes `go` and `done` appears, so the child outlived `stapel page` and ended by itself | `page::does_not_wait_for_the_editor` |
| Editor fails | a missing program; a script that exits 3 at once; a script that kills itself with signal 9; the warning lines; stdout only the `page:` line; the page written | `page::editor_failure_is_a_warning` |
| No page, no editor | `page.md` not ignored: exit 1, the script did not run; nothing waits: the script did not run; then a written page: it ran | `page::no_editor_without_a_page` |
| Editor config | no `open`, empty, white space only, no `{path}`, `{path}` only in the program, an integer, an extra key; a valid value loads | `cli_config::editor_open` |
| No editor | stdout is the `page:` line only; the page bytes with the new parts of Design, Proof and Plan | `page::writes_the_page` |
| Hunks | a changed line in the middle of a long Design; two changes far apart (two hunks); a deleted line; a change in the first and the last line; the `@@ line <n> @@` numbers; a line with a tab | `page::hunks_of_other_sections` |
| Hunk grouping | changes 5 lines apart (one hunk) and 6 lines apart (two hunks); only deleted lines at the end; an empty current text | `page_hunks::groups_near_changes` |
| Hunk lines | the heading at line 1 and at line 40 of `ticket.md`; a hunk at the first line of the section | `page_hunks::numbers_lines_from_the_heading` |
| Hunk at the end | a line appended after the last line and the last line deleted, with texts that end with no newline as `page_text` passes them: the old last line stays a context line | `page_hunks::appended_line_at_the_end` |
| New sections | Design, Proof and Plan with no confirmation shown in full, unmarked; an empty one has no part | `page::layout_of_a_new_ticket` |
| Unchanged section | Design stale by a Spec change with its text equal: no part; Proof changed: its part | `page::part_only_for_changed_sections` |
| Severity | waiting headings and changed lines with severity 2, told apart by their messages | `lsp::waiting_headings`, `lsp::changed_lines` |
| Starter | the commented lines; the starter loads | `init::starter_names_the_editor` |
| This repository | the value of `[editor] open` | `pilot::editor_opens_zed` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `page_hunks::groups_near_changes`, `page_hunks::numbers_lines_from_the_heading`, `page_hunks::appended_line_at_the_end` |
| system | example | `page::opens_the_editor`, `page::does_not_wait_for_the_editor`, `page::editor_failure_is_a_warning`, `page::no_editor_without_a_page`, `cli_config::editor_open`, `page::part_only_for_changed_sections`, `lsp::waiting_headings`, `lsp::changed_lines`, `init::starter_names_the_editor`, `pilot::editor_opens_zed` |
| system | golden | `page::writes_the_page`, `page::hunks_of_other_sections`, `page::layout_of_a_new_ticket` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[editor] open` | string | two words, one with `{path}` / any length | absent, empty or white space: exit 1 | no `{path}` in an argument, not a string, an extra key: exit 1; quotes: split as plain words, not promised | words byte for byte; every `{path}` of an argument replaced | `cli_config::editor_open`, `page::opens_the_editor` |
| `KEY` of `stapel page` | ticket key | as STP-32 | the ticket of the branch | an unknown key: as STP-32 | — | `page::writes_the_page` |
| section text | Markdown lines | 0 lines / not bounded | empty: no part | — | normal-form lines, control characters as one space | `page::hunks_of_other_sections`, `page::layout_of_a_new_ticket`, `page_hunks::groups_near_changes`, `page_hunks::appended_line_at_the_end` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| editor program | not found on `PATH` | warning, exit 0 | `page::editor_failure_is_a_warning` |
| editor program | exits 0 at once (`open -a Zed`) | `editor: started` line | `page::opens_the_editor` |
| editor program | exits non-zero inside the wait window | warning, exit 0 | `page::editor_failure_is_a_warning` |
| editor program | keeps running (a terminal editor, `zed --wait`) | left running, exit 0 | `page::does_not_wait_for_the_editor` |
| editor program | exits non-zero after the wait window | not promised | not promised |
| editor program | reads stdin or writes to the terminal | its stdin, stdout and stderr are null | not promised |
| os | a kill of the process group of `stapel page` (Ctrl-C, the timeout of the agent's shell) | the child has a process group of its own | not promised |
| os | working folder and environment of the child | the folder and the environment of `stapel page` | not promised |
| os | the child outlives `stapel page` | it is not waited for; the system reaps it | `page::does_not_wait_for_the_editor` |
| file system | a page path with spaces | one argument, no shell | `page::opens_the_editor` |
| file system | a page path that is not UTF-8 | not promised | not promised |
| git | the page not ignored | refused as STP-32, the editor does not run | `page::no_editor_without_a_page` |
| Zed | default settings show Warning diagnostics | checked at the Zed stand | not promised (stand) |

**Review Focus:** a section that changes only in white space at the end of a line (no change: the normal-form
lines trim it; not promised beyond it); a long editor command with many words (no bound; not
promised); a `{path}` written as `{PATH}` (no placeholder, so malformed: `cli_config::editor_open`).

**Author self-check.** Done on 2026-12-14, again after spec review round 1 (2026-12-15): each promise
item maps to a criterion (1: AC-1, AC-2, AC-5, AC-11, AC-12; 2: AC-3, AC-4; 3: AC-6 to AC-8; 4: AC-9 and
the Zed stand; 5: AC-10 and the docs of step 5).

## Design

### Facts

- F-1: `stapel page` (`crates/stapel-cli/src/page.rs`) writes the page with
  `stapel_core::page::page_text` and prints `page: <rel> (<short hash>)`; it refuses a page that git does
  not ignore and writes nothing when nothing waits (STP-32).
- F-2: `page_text` shows the parts Frame, Criteria and Decisions with marks from `marked_diff` on joined
  logical lines; every waiting section has one line in `## Sections` from `section_line`, which reads
  `ticket.md` of `Prepared::dir` (STP-32).
- F-3: the summary of `stapel ok` and the guard bind the page by `page_hash(page_text(..))`; a new part
  changes the hash for every caller in the same way.
- F-4: `stapel lsp` sends Information (3) for a waiting heading and Hint (4) for a changed line
  (`crates/stapel-lsp/src/lib.rs`); Zed 1.29.3 shows neither with its default settings (STP-39 ST-1).
- F-5: a config error exits 1 (`cli_config::process_dialogs`); config tables use
  `deny_unknown_fields`.
- F-6: `Prepared` (`crates/stapel-core/src/confirm.rs`) holds the section text but not its line in
  `ticket.md`; `ticket::scan` of the text of `ticket.md` gives the heading lines.

### Shape

- `crates/stapel-core/src/config.rs`: `pub editor: Option<Editor>`, `Editor { open: toml::Value }` with
  `deny_unknown_fields`; the check of `validate` gives `editor.open must be a command with {path} in an
  argument`; a method `editor_command(&self, path: &str) -> Option<Vec<String>>`. `starter_toml` gets the
  commented `[editor]` lines.
- `crates/stapel-cli/src/page.rs`: after the write, `std::process::Command` with the words, stdin, stdout and stderr null and `process_group(0)`, `spawn`; then `try_wait`
  every 20 ms up to the wait window; a start error or a status other than 0 is the warning of AC-3; a
  child still running, or one that exited 0, gives the line `editor: started`; a running child is dropped
  without a wait.
- `crates/stapel-core/src/page.rs`: a function `hunks(old: &str, new: &str, first_line: usize) ->
  Vec<String>` from `similar::TextDiff::from_lines(..).grouped_ops(2)`; `page_text` reads `ticket.md` of
  `Prepared::dir` once, finds each heading line with `ticket::scan`, and adds one part per other section
  in the order of `waiting` after the three parts.
- `crates/stapel-core/tests/page_hunks.rs`: library tests of the public `stapel_core::page::hunks`.
- `crates/stapel-lsp/src/lib.rs`: both severities become `DiagnosticSeverity::WARNING`; the test helpers
  `waiting_lines` and `hint_lines` of `lsp.rs` tell them apart by the message.

### As built

- `crates/stapel-cli/src/page.rs`: `spawn_editor` splits `[editor] open` with `split_whitespace`, replaces
  `{path}` in the arguments only, passes the canonical page path (`to_string_lossy`), sets stdin, stdout
  and stderr null and `process_group(0)`. It sets no working folder: the child inherits the folder of
  `stapel page`. `wait_window` polls `try_wait` every 20 ms
  for 1 s; `program_name` turns each control character into a space.
- `crates/stapel-core/src/page.rs`: `first_body_line` finds the level-2 heading of the section title in
  `ticket.md` and returns the line of the first non-blank line after it, or 1 when there is none; the
  part of a changed section is `hunks(old, text, first_body_line(..))`.
- `hunks` diffs texts with no newline after the last line, so a line appended at the end of a section
  showed the old last line as deleted and added again (found in step 6, XRM-1); step 9 ends both texts
  with a newline before the diff.
- Not promised (XRM-4): a failed `try_wait` counts as a running editor and gives `editor: started`; an exit
  with neither a code nor a signal gives `warning: editor: <program name>: ended abnormally`; no test
  holds the process group or the null stdin, stdout and stderr.
- Step 4: the RED put the tests first in `src/page_hunks.rs`; `stapel check` reads RED tests only from
  `crates/<dir>/tests/` (`steps::test_file`), so the step was rebuilt with the tests in
  `crates/stapel-core/tests/page_hunks.rs` and a RED that does not compile (no stub in `src`).
- Step 5: two old tests of `crates/stapel-cli/tests/ok_page.rs` (`description_without_headings`,
  `decisions_boundaries`) hold the page end and changed in the RED.
- Step 7: the RED changed the helpers and added a severity assert to `lsp::waiting_headings` and
  `lsp::changed_lines`, since a RED that changes only helpers counts as no-tests; `crlf_confirmed_text`
  and `save_refreshes_diagnostics` use the helpers and changed with them.
- Step 8: `init_process::skill_text_names_the_page` holds the exact `write-page` bullet of STP-32, so the
  skill keeps that bullet and adds the sentence `When [editor] open is set, stapel page also opens the
  page in the editor.` after it; the skill was installed with the branch binary (`stapel init`).
- The check of `4ddae17a` passed: every step RED then GREEN, the ticket suite of 1613 tests in 946 s.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `page::opens_the_editor` |
| AC-2 | `page::does_not_wait_for_the_editor` |
| AC-3 | `page::editor_failure_is_a_warning` |
| AC-4 | `cli_config::editor_open` |
| AC-5 | `page::writes_the_page` |
| AC-6 | `page::hunks_of_other_sections`, `page_hunks::groups_near_changes`, `page_hunks::numbers_lines_from_the_heading`, `page_hunks::appended_line_at_the_end` |
| AC-7 | `page::layout_of_a_new_ticket` |
| AC-8 | `page::part_only_for_changed_sections` |
| AC-9 | `lsp::waiting_headings`, `lsp::changed_lines` |
| AC-10 | `init::starter_names_the_editor` |
| AC-11 | `pilot::editor_opens_zed` |
| AC-12 | `page::no_editor_without_a_page` |

## Plan

Route: full (tag `interface`), auto. Each step names its files by path. Before step 1 the branch merges
main with the close of STP-67 (the ticket lint).

1. The `[editor]` table (AC-4; test `cli_config::editor_open`): RED in
   `crates/stapel-cli/tests/cli_config.rs`; GREEN in `crates/stapel-core/src/config.rs`.
2. Start the editor (AC-2, AC-12; tests `page::does_not_wait_for_the_editor`,
   `page::no_editor_without_a_page`): RED in `crates/stapel-cli/tests/page.rs`; GREEN in
   `crates/stapel-cli/src/page.rs` spawns the command after the write and does not wait; it prints no
   `editor:` line and no warning yet.
3. The editor lines (AC-1, AC-3; tests `page::opens_the_editor`, `page::editor_failure_is_a_warning`):
   RED in `crates/stapel-cli/tests/page.rs`; GREEN in `crates/stapel-cli/src/page.rs` adds the wait
   window, the `editor: started` line and the warnings.
4. The hunks (AC-6, library part; tests `page_hunks::groups_near_changes`,
   `page_hunks::numbers_lines_from_the_heading`): RED adds `crates/stapel-core/tests/page_hunks.rs` and a stub `hunks` in `crates/stapel-core/src/page.rs` that
   returns no line; GREEN in `crates/stapel-core/src/page.rs`.
5. Full parts of new sections (AC-5, AC-7; tests `page::writes_the_page`, `page::layout_of_a_new_ticket`):
   RED changes the expected page of `page::writes_the_page` and the golden file
   `crates/stapel-cli/tests/golden/page_new.md`, and every other old test that holds the page bytes
   (`ok_page.rs` and its golden files); GREEN in `crates/stapel-core/src/page.rs`.
6. Hunk parts of changed sections (AC-6, AC-8; tests `page::hunks_of_other_sections`,
   `page::part_only_for_changed_sections`): RED adds `crates/stapel-cli/tests/golden/page_sections.md`
   and the tests in `crates/stapel-cli/tests/page.rs`; GREEN in `crates/stapel-core/src/page.rs`.
7. Warning severity (AC-9; tests `lsp::waiting_headings`, `lsp::changed_lines`): RED changes the helpers
   `waiting_lines` and `hint_lines` of `crates/stapel-cli/tests/lsp.rs` to severity 2 and tells the two
   kinds apart by their messages; GREEN in `crates/stapel-lsp/src/lib.rs`.
8. The starter, the docs and this repository (AC-10, AC-11; tests `init::starter_names_the_editor`,
   `pilot::editor_opens_zed`): RED in `crates/stapel-cli/tests/init.rs` and
   `crates/stapel-cli/tests/pilot.rs`; GREEN in `crates/stapel-core/src/config.rs` (`starter_toml`),
   `crates/stapel-cli/assets/skill.md`, `editors/zed/README.md` (how the page opens and that the
   highlights are Warnings); the orchestrator adds `[editor]` to `.stapel/stapel.toml` and runs `stapel
   init` for the installed skill in the same GREEN.
9. Fix step of the merge round (XRM-1, XRM-2, XRM-3, XRM-4, ORM-2; test
   `page_hunks::appended_line_at_the_end`): RED adds the test to `crates/stapel-core/tests/page_hunks.rs`
   with texts that end with no newline, as `page_text` passes them; GREEN in
   `crates/stapel-core/src/page.rs` ends both texts of `hunks` with a newline before the diff, and
   `editors/zed/README.md` says to install the dev extension from a folder that stays, such as the main
   checkout, not a worktree.

After step 8 and before code review the orchestrator runs the Zed stand of promise item 4: Zed with its
default settings, `stapel lsp` of this branch and a ticket with a changed confirmed section; Review
records the Zed version, what was shown and a screenshot path.

## Review

Zed stand, 2026-12-15, Zed 1.32.0 with its default settings, `stapel` of this branch (4ddae17) on `PATH`:

- `stapel page STP-66` printed `editor: started open`, and Zed opened `page.md` in a tab by itself (seen by the person).
- With `ticket.md` of STP-66 open after the As built edit, Zed showed Warning underlines on `## Design` and the
  changed lines (seen by the person).
- No screenshot: the person declined screen access for this session, so the person looked and reported.
- First attempt showed nothing: the dev extension was a link to the removed worktree of STP-39 and Zed failed to
  load it (`extension.wasm: No such file or directory`). After `zed: install dev extension` from the main checkout
  the diagnostics showed. The README does not say to install from a folder that stays.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 1 | 6 | 4 | 0 | defer 1, patch 10 |
| spec-review | 2 | external | 0 | 3 | 7 | 0 | defer 1, patch 9 |
| code-review | merge:a8c471d6 | drift, external, reviewer | 0 | 1 | 6 | 0 | defer 2, patch 5 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | c9e9b96 | 2026-12-15T17:06:45Z | cached 8, pass 1 |
<!-- stapel:review:end -->

## Summary

Done: `stapel page` opens the page with `[editor] open` (this repository: `open -a Zed {path}`) without a
shell and without waiting, and warns when the editor fails; a malformed `[editor]` is refused at load; the
page shows the changed lines of every other section as hunks with `@@ line <n> @@`; `stapel lsp` sends
Warning diagnostics, which Zed 1.32.0 shows with its default settings (Zed stand, 2026-12-15). Nine
steps, each RED then GREEN; the check of step 9 passed with the ticket suite of 1614 tests.

Review: spec review rounds 1 and 2 (one HIGH, patched); code review round `merge` with stapel-reviewer
(no finding), the external reviewer (XRM-1 MEDIUM, XRM-2 to XRM-4 LOW) and drift (drift-1 LOW); fix step
9 patched XRM-1 to XRM-4 and ORM-2.

Agent decisions for the person to overrule: the library tests of `hunks` live in
`crates/stapel-core/tests/` (step 4); stdout names the editor only on success (SR1-5); `{path}` only in an
argument (SR1-6); a process group of its own (SR1-8); the fate patch of XRM-1 and of the inside LOWs.

Deferred, for the person at the close or a later ticket:

- SR1-11 and SR2-10 (outside): the editor command comes from the tracked `stapel.toml`, so a checked-out
  foreign branch runs its program on `stapel page`; a proposal is a local-only config key.
- drift-1 (outside, the person: defer): the page path is canonical, so through a symlinked worktree the
  editor gets another path than the `page:` line; the `ended abnormally` warning is not in AC-3.
- ORM-1 (outside, the person: defer): `stapel check` reads RED tests only from `crates/<dir>/tests/`, so
  a unit test in `src` can never be RED; a pyramid with a unit share cannot be built RED-first.
