# STP-62 — The places of a step in the brief

## Description

Source: `docs/PLAN.md`, phase 5, item 5.3 (ledger 2026-12-04: taken in parallel with 5.2d, no MCP
server); ticket 4 of `.stapel/features/blast-radius.md`, requirements R5, R6 (the brief part of the
skill), R7 (the brief part) and R8 (its own measure). Built in parallel with STP-63 (5.2d ticket 6).

### Frame

**Problem.** The brief leaves the places block out of its Frame (STP-60), so a builder does not see
which places belong to its step and finds its files by reading the code.

**Plan item:** 5.3.

**Risk tags:** `interface` (a new part of the `stapel brief` output, the skill and builder texts).

**Non-goals.** A lint rule for steps and places; a change of the block format; the packs; a change of
`crates/stapel-cli/tests/ticket_drift.rs`.

**Promise (closed list).**

1. `stapel brief KEY STEP` prints a part `## Places` with the place lines of the places block that the
   step names in backticks, by path or file name (a shared file name names each place), in block order.
2. The part ends with a `stapel q impact` command line for its existing places whose extension a
   language adapter owns, left out when it has none.
3. A radius unknown line of the block is carried into the part.
4. A step that names no place gets the first 10 places, a line that says so and a left-out count.
5. No block, broken markers, or a block with no place line: the brief is as before. A backticked path
   that is not a place is ignored.
6. The size limit counts the new part.
7. The installed skill says that steps name their files in backticks; the builder text names the part.
8. The Summary records the R8 measure against STP-61 (`stapel tokens`, builder turns to the first
   passing GREEN); a record, not a test.

Not promised: a radius of one step (the brief does not read the index); places named only in words or
as a module path; backticks inside a code fence of a step; a stale block (STP-60); hand edits inside
the markers.

**Prior art.** STP-60 (`stapel places`, `places_block.rs`, `brief::frame_of` leaves the block out);
STP-21 (the brief and its parts, the size limit); STP-55 (the radius text).

**Size.** About 130 source and 660 test lines; 13 Plan steps. Route: full, auto (risk tag).

<!-- stapel:places:begin -->
- places: 5 indexed, 0 unknown, 0 new, 5 not indexed
- place: crates/stapel-core/src/brief.rs
- place: crates/stapel-cli/src/brief.rs
- place: crates/stapel-cli/src/next.rs
- place: crates/stapel-cli/tests/brief_places.rs
- place: crates/stapel-cli/tests/places.rs
- place: crates/stapel-cli/tests/golden/brief_places.txt
- place: crates/stapel-cli/assets/skill.md
- place: crates/stapel-cli/assets/agents/builder.md
- place: .claude/skills/stapel/SKILL.md
- place: .claude/agents/stapel-builder.md
- radius: 46 dependent, 0 unit, 2 test, 79 system

```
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
system crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
system crates/stapel-cli/tests/close_ledger.rs
system crates/stapel-cli/tests/closed_pipe.rs
system crates/stapel-cli/tests/decisions.rs
system crates/stapel-cli/tests/depends.rs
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
system crates/stapel-cli/tests/init.rs
system crates/stapel-cli/tests/init_elaborate.rs
system crates/stapel-cli/tests/init_local.rs
system crates/stapel-cli/tests/init_process.rs
```
- left out: 87 of 127 lines
<!-- stapel:places:end -->

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-08: Decision (scope, the human): this ticket is ticket 4 of 5.3, taken in parallel with
  STP-63 (5.2d ticket 6), each in its own worktree.
- 2026-12-08: Decision (naming, the human, recommended): a step names a place by its path or its file
  name in backticks; a shared file name names every place with it. Rejected: the full path only; a new
  `places:` line in the step.
- 2026-12-08: Decision (content, the human, recommended): the places of the step and a ready
  `stapel q impact` command line; the brief does not read the index. Rejected: the places only; a radius
  of the step computed by the brief.
- 2026-12-08: Decision (no place named, the human, recommended): the brief lists every place of the
  block after a line that says the step names none. Rejected: no Places part; one "no places" line.
- 2026-12-08: Decision (path outside the block, the human, recommended): ignored; the completeness of
  the block is not promised. Rejected: a `- not in the places block:` line.
- 2026-12-08: Assumption: the measure compares with STP-61, the last closed ticket whose brief had no
  places; it is not a controlled run of the same ticket twice.
- 2026-12-08: Decision (agent, SR1-1): the fallback of a step that names no place lists at most the
  first 10 places and a `- left out:` line, so that a ticket with many places keeps its briefs under the
  size limit; this narrows the choice "every place of the block" of the person, listed in the Summary.
- 2026-12-08: Decision (agent, SR1-2): a block with no place line gives no part; a stray begin line
  inside a block is no place line and is ignored.
- 2026-12-08: Decision (agent, SR1-4, SR1-5): the command line starts with `- impact:`, not `- radius:`,
  so it differs from the radius count line of the block; its paths are from the top of the tree, and a
  `--` stands before them when a path starts with `-`.
- 2026-12-09: Decision (SR1-8, the human: widen the promise): the command line passes only the existing
  places whose extension an adapter of `stapel_index::adapters()` owns (`rs`, `ts`, `tsx`, ...), so a
  Markdown place stays in the part but not in the command. Rejected: defer; no change.
- 2026-12-09: Decision (agent): the extensions are compared byte for byte after the last `.` of the file
  name; `stapel brief` gives the list of `stapel_index::adapters()` to the core, which reads no index.
- 2026-12-09: Decision (agent, XR1-2, XR2-1): every brief of a ticket whose Frame holds one block with a
  place line now has the part `## Places`, also by the fallback when the step names no place; this
  narrows the STP-60 promise "the brief as before" to the Frame part, which is what its criteria say,
  and fix step 11 narrows its two tests to the Frame part.

## Spec

Terms:

- **Block**: the places block of STP-60, as the brief leaves it out of its Frame: whole unindented
  marker lines outside a code fence, the begin line first and the first end line after it. The brief
  reads places only when it leaves out exactly one block and that block holds a place line.
- **Place line**: a line of the block that starts with `- place: ` or `- new: `; the rest of the line,
  byte for byte, is the **path**. **Existing place**: a `- place:` line. **File name**: the part of the
  path after its last `/`. **Indexed place**: an existing place whose file name ends in `.` and an
  extension that an adapter of `stapel_index::adapters()` owns.
- **Named**: a place is named by the step when a backticked word of the step item, trimmed, equals its
  path or its file name.
- **Part**: the brief part `## Places`, printed after the part `## Step`, in this order: when the step
  names no place, the line `- the step names no place; the first places of the block:`, the first 10
  place lines of the block and, with more, `- left out: <k> of <n> places`; else the place lines of the
  named places, in block order, each once; the block's line that starts with `- radius unknown`, when
  it has one; the **command line** `- impact: stapel q impact <path> ...` with the indexed places of
  the part as quoted paths, left out when the part has none.
- **Quoted path**: a path of only `A-Z a-z 0-9 . _ / -` stands as it is; any other path stands in single
  quotes, each `'` written as `'\''`. When a path starts with `-`, the command line has `--` after
  `impact`.
- **Skill line**, a whole line of `crates/stapel-cli/assets/skill.md`:

```text
- Each Plan step names the files it changes in backticks, by path or by file name; `stapel brief KEY STEP` lists the places of the block that the step names in its part `## Places`.
```

- **Builder line**, a whole line of `crates/stapel-cli/assets/agents/builder.md`:

```text
The part `## Places` of the brief lists the places of your step from the places block of the Frame, and its line `- impact:` gives the command `stapel q impact` for their radius; run it from the top of the tree when you need the files and tests that depend on them.
```

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel brief KEY 1` runs on a ticket whose block lists `- place: src/a.rs`, `- place: src/b.rs` and `- new: src/c.rs`, and step 1 names `` `b.rs` `` and `` `src/c.rs` `` THE output equals the golden file `brief_places.txt`, whose part holds `- place: src/b.rs`, `- new: src/c.rs` and `- impact: stapel q impact src/b.rs`, and the exit code is 0. | `brief_places::names_places` |
| AC-2 | WHEN the block lists `- place: core/brief.rs` and `- place: cli/brief.rs` and the step names `` `brief.rs` `` twice and `` `cli/brief.rs` `` once THE part lists both places once each, in block order, and the command line names both. | `brief_places::shared_file_name` |
| AC-3 | IF the step names no place of a block of 12 places, all existing THEN the part is the line `- the step names no place; the first places of the block:`, the first 10 place lines in block order, `- left out: 2 of 12 places` and the command line with those 10 places; with 3 places it has the 3 lines and no `- left out:` line. | `brief_places::no_place_named` |
| AC-4 | IF every place the step names is a `- new:` place THEN the part has no command line. | `brief_places::only_new_places` |
| AC-5 | WHEN the block holds `- radius unknown: <reason>` or `- radius unknown for 1 paths: <reason>` THE part holds that line after the place lines and before the command line. | `brief_places::radius_unknown` |
| AC-6 | IF the ticket has no block, a lone begin marker, the end marker first, an indented marker pair, a marker pair inside a code fence, two blocks, or one block whose only line is `- radius unknown: x` THEN the brief holds no line `## Places` and exits 0. | `brief_places::no_block_no_part` |
| AC-7 | IF the step names in backticks a path that no place has (`src/d.rs`), a part of a place path that is neither the path nor its file name (`src`, `rc/a.rs`, `a`), the path with a leading `./` (`./src/a.rs`), or a module path (`a::run`) THEN that word names no place. | `brief_places::other_words` |
| AC-8 | IF an indexed place path holds a space or a `'`, or starts with `-` THEN the command line gives it as a quoted path, with `--` after `impact` for the leading `-`. | `brief_places::command_quotes` |
| AC-9 | IF the part makes the brief longer than 1600 estimated tokens THEN `stapel brief` exits with the size error of STP-21, whose list names `places <n>`. | `brief_places::size_counts_places` |
| AC-11 | IF a block holds a second begin line before its end line, or a place line with a trailing space THEN the second begin line is no place line; the path of that place keeps its trailing space, so no trimmed word names it, and the part of a step that names no place lists it with that space and leaves it out of the command line. | `brief_places::odd_block_lines` |
| AC-12 | WHEN the step names `- place: notes/a.md`, `- place: src/b.rs` and `- place: web/c.tsx` THE part lists all three and the command line is `- impact: stapel q impact src/b.rs web/c.tsx`; IF it names only `notes/a.md`, or a place with no `.` in its file name (`Makefile`) or with an extension in another letter case (`src/D.RS`) THEN the part has no command line. | `brief_places::command_indexed_only` |
| AC-10 | WHEN `stapel init` installs the process THE file `.claude/skills/stapel/SKILL.md` holds the Skill line and `.claude/agents/stapel-builder.md` holds the Builder line, each as a whole line. | `brief_places::skill_and_builder_lines` |

## Test plan

Integration tests in a new file `crates/stapel-cli/tests/brief_places.rs`, with the fixture of
`brief.rs` (`common::repo_with_ticket`, `set_section`) and a Frame that holds a hand-written block; the
brief does not read the index, so no grammar library and no nested build. Light tests: `stapel cargo
test -j 4 -p stapel-cli --test brief_places --test brief -- --test-threads=4`; before each GREEN also
`--test ticket_drift` (the ticket lint) and `--test fixtures` (the private-data test); step 9 also
`--test init_process`.

| Category | Cases | Tests |
|---|---|---|
| Named places | a file name; a full path; a `- new:` place; a place not named | `brief_places::names_places` |
| Shared file name | two places with one file name; a name twice in the step; a place `b.rs` at the top and a place `src/b.rs`, both named by `b.rs` | `brief_places::shared_file_name` |
| No place named | a step with backticked test names only; 12 places; 3 places; exactly 10 places: no `- left out:` line | `brief_places::no_place_named` |
| Only new places | one `- new:` place named | `brief_places::only_new_places` |
| Unknown radius | `- radius unknown: <reason>`; `- radius unknown for 1 paths: <reason>` | `brief_places::radius_unknown` |
| No part | no block; a lone begin; the end first; an indented pair; a fenced pair; two blocks; a block with only `- radius unknown: x` | `brief_places::no_block_no_part` |
| Other words | `src/d.rs`; `src`; `rc/a.rs`; `a`; `./src/a.rs`; `a::run`; `` ` b.rs ` `` with spaces inside the backticks names `b.rs` | `brief_places::other_words` |
| Quoting | `src/my file.rs`; `src/it's.rs`; `-x.rs` | `brief_places::command_quotes` |
| Odd block lines | a second begin line inside the block; `- place: src/t.rs ` with a trailing space | `brief_places::odd_block_lines` |
| Indexed only | `notes/a.md`, `src/b.rs`, `web/c.tsx`; only `notes/a.md`; `Makefile`; `src/D.RS` | `brief_places::command_indexed_only` |
| Size | a block of 400 places that share one file name, named by the step | `brief_places::size_counts_places` |
| Skill and builder | the installed files | `brief_places::skill_and_builder_lines` |
| STP-60 brief tests (fix XR1-1) | the Frame part of a brief with a block, a fenced pair and a block | `places::brief_leaves_block_out`, `places::fenced_markers` |
| Empty word (fix CR1-1) | a step with an empty backtick pair; a place `src/` and a place `- place: ` with an empty path | `brief_places::empty_word` |
| Next size (fix CR1-3) | a build step whose brief is under the limit without its Places part and over it with the part | `brief_places::next_counts_places` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| block | Markdown lines in the Frame | 1 place line / any, up to the size limit | no block or no place line: no part | broken markers: no part; a second begin line: ignored | lines byte for byte | `brief_places::no_block_no_part`, `brief_places::odd_block_lines`, `brief_places::size_counts_places` |
| place line | `- place: <path>` or `- new: <path>` | 1 byte path / any | — | another line form: not a place | path byte for byte, case and trailing space kept | `brief_places::names_places`, `brief_places::odd_block_lines` |
| backticked word of the step | text | 1 byte / any | empty: names nothing | a module path, a part of a path, a `./` path: names nothing | trimmed, then byte for byte | `brief_places::other_words`, `brief_places::empty_word` |
| `stapel brief STEP` | as STP-21 | — | — | as STP-21 | — | `brief_places::names_places` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | dirty tree: an uncommitted `ticket.md` | read from the working tree, as before | `brief_places::names_places` |
| git | paths with spaces, quotes or a leading `-` | quoted in the command line, `--` for a leading `-` | `brief_places::command_quotes` |
| git | paths with newlines or control characters | refused by `stapel places` (STP-60) | not promised |
| os | case-insensitive file system: a file name in another letter case | names no place | not promised |
| index | missing grammar library or no index when the block was written | the unknown line is carried | `brief_places::radius_unknown` |
| ticket.md | CRLF line endings | not promised (the brief reads LF tickets) | not promised |

**Review Focus:** a place path that is also another place's file name (`brief_places::shared_file_name`);
a fallback of exactly 10 places (`brief_places::no_place_named`); a block whose first line after the
begin marker is the end marker of a second pair (`brief_places::no_block_no_part`, two blocks).

**Author self-check.** Done on 2026-12-08, again after spec review round 1: each promise item maps to a
criterion (1: AC-1, AC-2, AC-7, AC-11; 2: AC-1, AC-4, AC-8, AC-12; 3: AC-5; 4: AC-3; 5: AC-6, AC-7; 6: AC-9;
7: AC-10; 8: the Summary, a record with no test).

## Design

### Facts

- F-1: `crates/stapel-core/src/brief.rs` `assemble` prints the parts of the brief; its closure `part`
  records the size of each part, and the size error lists them (STP-21 AC-15).
- F-2: `crates/stapel-core/src/brief.rs` `frame_of` finds the block lines and leaves them out of the
  Frame (STP-60 AC-10, AC-12, AC-18).
- F-3: `crates/stapel-cli/src/places.rs` `block_of` writes the place lines and the unknown lines.
- F-4: `crates/stapel-cli/assets/skill.md` and `crates/stapel-cli/assets/agents/builder.md` are
  installed by `stapel init`; `init_process::this_repository_has_the_current_files` compares them.

### Shape

- `crates/stapel-core/src/brief.rs`: `frame_of` is split so that one function finds the block lines and
  returns them with the Frame; a new `places_part(description, item, extensions)` gives the text of the part; `assemble`
  prints it after the part `## Step` through `part`, so the size error counts it; `assemble` takes the
  adapter extensions as a new argument.
- `crates/stapel-cli/src/brief.rs`: gives the extensions of `stapel_index::adapters()` to `assemble`.
- `crates/stapel-cli/assets/skill.md`, `crates/stapel-cli/assets/agents/builder.md`: the two lines; the
  installed copies `.claude/skills/stapel/SKILL.md` and `.claude/agents/stapel-builder.md` are refreshed
  with the built `stapel init`.

### As built

- `crates/stapel-core/src/brief.rs`: `frame_lines` gives the Frame lines up to the next heading;
  `block_ranges` gives the begin and end index of each block (whole unindented markers outside a code
  fence, the begin first and the first end after it); `frame_of` hides every block of `block_ranges`;
  `places_part(description, item, extensions)` returns `None` unless `block_ranges` gives exactly one
  block with a place line, matches each place against the trimmed backticked words of the step by path
  or file name, takes the first 10 places when none is named, carries the first `- radius unknown` line,
  and builds the command line from the shown `- place:` paths whose file name ends in `.` and an adapter
  extension; `quoted` quotes a path for the shell. `assemble` takes `extensions: &[&str]` last and prints
  the part after `## Step` through `part`.
- `crates/stapel-cli/src/brief.rs` and `crates/stapel-cli/src/next.rs` (which builds the brief to check
  its size) pass the extensions of every adapter of `stapel_index::adapters()`.
- The step 1 GREEN built the whole part, so steps 2 to 8 and 10 are coverage commits of tests only;
  step 9 is a RED and a GREEN.

### Decisions

- 2026-12-08: Decision (agent): the part stands after the part `## Step`, so the Frame and the Step stay
  at the top of the brief as before.
- 2026-12-08: Decision (agent): the brief does not read the file system for the places; an existing
  place is a `- place:` line of the block as written.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `brief_places::names_places` |
| AC-2 | `brief_places::shared_file_name` |
| AC-3 | `brief_places::no_place_named` |
| AC-4 | `brief_places::only_new_places` |
| AC-5 | `brief_places::radius_unknown` |
| AC-6 | `brief_places::no_block_no_part` |
| AC-7 | `brief_places::other_words` |
| AC-8 | `brief_places::command_quotes` |
| AC-9 | `brief_places::size_counts_places` |
| AC-10 | `brief_places::skill_and_builder_lines` |
| AC-11 | `brief_places::odd_block_lines` |
| AC-12 | `brief_places::command_indexed_only` |

## Plan

Route: full (tag `interface`), auto. Each step names its files by path, as the Skill line asks. As
built: the step 1 GREEN built the whole part, so the tests of steps 2 to 8 and 10 passed before any
code and each of these steps is one coverage commit.

1. Named places (AC-1; test `brief_places::names_places`): the RED adds
   `crates/stapel-cli/tests/brief_places.rs` with its fixture and the golden file
   `crates/stapel-cli/tests/golden/brief_places.txt`; the GREEN reads the block in
   `crates/stapel-core/src/brief.rs` and prints the part with the places named by path or file name,
   shared names included, and the command line.
2. Shared file name (AC-2; test `brief_places::shared_file_name`): the step 1 GREEN names every place
   of a file name, so one coverage commit in `crates/stapel-cli/tests/brief_places.rs` when the test
   passes before any code, else a RED and a GREEN in `crates/stapel-core/src/brief.rs`.
3. No place named (AC-3; built as a coverage commit; test `brief_places::no_place_named`): the RED adds the test to
   `crates/stapel-cli/tests/brief_places.rs`; the GREEN prints the first 10 places and the left-out line
   in `crates/stapel-core/src/brief.rs`.
4. Only new places (AC-4; test `brief_places::only_new_places`): the step 1 GREEN gives the command line
   only existing places, so one coverage commit in `crates/stapel-cli/tests/brief_places.rs` when the
   test passes before any code, else a RED and a GREEN in `crates/stapel-core/src/brief.rs`.
5. Unknown radius (AC-5; built as a coverage commit; test `brief_places::radius_unknown`): the RED adds the test to
   `crates/stapel-cli/tests/brief_places.rs`; the GREEN carries the unknown line of the block in
   `crates/stapel-core/src/brief.rs`.
6. No part and other words (AC-6, AC-7; tests `brief_places::no_block_no_part`,
   `brief_places::other_words`): the RED adds the tests to `crates/stapel-cli/tests/brief_places.rs`; the
   GREEN in `crates/stapel-core/src/brief.rs` gives no part for a block with no place line; a test that
   passes before any code goes in a coverage commit of its own.
7. Quoting and size (AC-8, AC-9; tests `brief_places::command_quotes`,
   `brief_places::size_counts_places`): the RED adds the tests that fail to
   `crates/stapel-cli/tests/brief_places.rs`; the GREEN quotes the paths of the command line and adds
   `--` in `crates/stapel-core/src/brief.rs`; a test that passes before any code goes in a coverage
   commit of its own.
8. Odd block lines (AC-11; test `brief_places::odd_block_lines`): one coverage commit in
   `crates/stapel-cli/tests/brief_places.rs` when the test passes before any code, else a RED and a
   GREEN in `crates/stapel-core/src/brief.rs`.
9. Skill and builder lines (AC-10; test `brief_places::skill_and_builder_lines`): the RED adds the test
   to `crates/stapel-cli/tests/brief_places.rs`; the GREEN adds the lines to
   `crates/stapel-cli/assets/skill.md` and `crates/stapel-cli/assets/agents/builder.md` and refreshes
   `.claude/skills/stapel/SKILL.md` and `.claude/agents/stapel-builder.md` with the built `stapel init`.
10. Indexed places only (AC-12; built as a coverage commit; test `brief_places::command_indexed_only`): the RED adds the test to
    `crates/stapel-cli/tests/brief_places.rs`; the GREEN passes the extensions of
    `stapel_index::adapters()` from `crates/stapel-cli/src/brief.rs` to `assemble` in
    `crates/stapel-core/src/brief.rs`, which keeps only the indexed places in the command line.
11. Fix XR1-1 (tests `places::brief_leaves_block_out`, `places::fenced_markers`): one commit of tests
    only in `crates/stapel-cli/tests/places.rs` that compares the Frame part of the brief, not the whole
    brief, since the STP-60 criteria of these tests promise only the Frame; with a `history:` line, because the
    tests of a closed ticket change.
12. Fix CR1-1 (test `brief_places::empty_word`): the RED adds the test to
    `crates/stapel-cli/tests/brief_places.rs`; the GREEN in `crates/stapel-core/src/brief.rs` lets no
    empty backticked word name a place.
13. Fix CR1-3 (test `brief_places::next_counts_places`): the test in
    `crates/stapel-cli/tests/brief_places.rs` checks that `stapel next` refuses the build step whose
    Places part makes the brief too long, as `crates/stapel-cli/src/next.rs` passes the extensions; one
    coverage commit when it passes before any code, else a RED and a GREEN in
    `crates/stapel-cli/src/next.rs`.

## Review

Reviewers: stapel-spec-reviewer once (round 1, no HIGH); stapel-drift once before code review (no
finding); code review rounds 1 and 2 with stapel-reviewer and stapel-external-reviewer (opus). Round 1
found one HIGH (XR1-1: two STP-60 tests in `places.rs` that no step ran now failed; the head check
confirmed it), fixed by step 11; fix steps 12 and 13 closed CR1-1 and CR1-3. Round 2 found no HIGH; its
MEDIUM XR2-1 and the LOWs XR2-2 to XR2-4 were text fixes of the ticket. Checks ran with a case-sensitive
TMPDIR image; the head check at 97d5114 passed 1539 tests.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 0 | 4 | 6 | 0 | patch 10 |
| code-review | 1 | external, reviewer | 1 | 1 | 11 | 0 | defer 1, no-change 4, patch 8 |
| code-review | 2 | external, reviewer | 0 | 1 | 6 | 0 | no-change 3, patch 4 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | 97d5114 | 2026-12-09T06:59:28Z | cached 2, pass 1 |
| head | pass | 14a7c68 | 2026-12-09T08:27:56Z | cached 3 |
<!-- stapel:review:end -->

## Summary

`stapel brief KEY STEP` prints a part `## Places` after the part `## Step`: the place lines of the
Frame's places block that the step names in backticks by path or file name, the block's radius unknown
line, and a `- impact: stapel q impact ...` command line with the named places whose extension a
language adapter owns. A step that names no place gets the first 10 places and a left-out count. The
skill asks each Plan step to name its files; the builder text names the part. 13 Plan steps: the step 1
GREEN built the whole part, so steps 2 to 8, 10 and 13 are coverage commits; step 11 narrowed two
STP-60 tests to the Frame part.

Measure of R8, from `stapel tokens` (output tokens) against STP-61, the last ticket whose brief had no
places; not a controlled run:

| Ticket | Steps | Builder | Reviewer | External | Orchestrator | Wall time |
|---|---|---|---|---|---|---|
| STP-61 | 24 | 190 629 | 31 295 | 51 650 | 136 093 | 10 h 43 min |
| STP-62 | 13 | 63 624 | 17 989 | 27 828 | 76 179 | 10 h 7 min |

Builder turns to the first GREEN that passed `stapel check`: one (the step 1 GREEN passed the first
steps check). The briefs of this ticket did not yet carry the part when step 1 was built, so the
measure says little about the part itself; the next tickets measure it.

HIGH and MEDIUM inside-promise code review findings: 1 HIGH (XR1-1), 2 MEDIUM (XR1-2, XR2-1, one class:
the narrowed STP-60 promise had no Decision). Better: fewer builder tokens per step and one fix round.
Not better: the Test plan did not run the tests of the radius (`places.rs`), which the lint listed.

For the person to decide at the close:

- Decisions by the agent: the fallback lists at most 10 places (SR1-1, narrows "every place"); the
  command line starts with `- impact:` and has `--` for a leading `-` (SR1-4, SR1-5); the part stands
  after `## Step`; every brief of a ticket with one sound block has the part, and the STP-60 promise is
  its Frame part (XR1-2).
- Deferred by the person, outside the promise: XR1-4 (a `.rs` or `.ts` place that the index does not
  hold makes `stapel q impact` fail).
- No change: CR1-2, XR1-5 (the Skill line stands between numbered items, as the STP-60 lines do);
  CR1-4, CR2-1 (hand-edited blocks); CR2-2 (a file named `.rs`); CR2-3 (double-backtick spans); the
  wrong criterion comments of two tests (XR2-4).
