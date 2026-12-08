# STP-60 — The places block in the Frame

## Description

Source: `docs/PLAN.md`, phase 5, item 5.3 (ledger 2026-12-04: taken in parallel with 5.2d, no MCP
server); ticket 3 of `.stapel/features/blast-radius.md`, requirements R3, R4, R6 (the Frame and pack part
of the skill), R7 (the block part) and R8 (its own measure).

### Frame

**Problem.** The person confirms a Frame that names the changed files in words, without the files and
tests that depend on them; `stapel q impact` output is not kept in the ticket, and a radius that changed
since the Frame was written goes unseen.

**Plan item:** 5.3.

**Risk tags:** `interface` (the command `stapel places`, the Frame block, a `stapel lint` warning, the
skill text).

**Non-goals.** The places of a step in the brief (ticket 4); unnamed radius tests (STP-59); the merge
pack; a more precise radius (5.2f, 5.5); a stale block during the build; a lint failure for it; a
change of `crates/stapel-cli/tests/ticket_drift.rs`.

**Promise (closed list).**

1. `stapel places KEY PATH...` writes a block between two marker lines at the end of the Frame; a rerun
   replaces it, and the text outside it does not change. The brief leaves the block out of its Frame,
   and keeps the Frame whole when the markers are broken or indented.
2. The block lists each place once, in the order given; a PATH is read from the current folder; a PATH
   that does not exist is listed as new.
3. Then it gives the radius of the existing places in the form of the section `## Blast radius` of
   `pack.md` (STP-55), cut at `[review] radius_lines`.
4. A missing or refused grammar library, or an index that cannot be built, gives an unknown line, a
   warning and exit 0.
5. Exit 2 and no change for: no ticket, a closed, legacy or unreadable ticket, a ticket of another branch, no Frame, no PATH, a
   PATH that is absolute, has a `..` part, names a folder or holds a control character, broken markers.
6. `stapel lint [KEY]` on an open ticket with no step commit warns once when the block differs from a
   new computation or cannot be read, also for a block at the end of the file with no newline; exit
   code and other output do not change.
6a. A `ticket.md` with CRLF line endings is read as with LF, and the block is written with the line
   ending of the file; a marker line inside a code fence is no marker for `places`, `lint` and the brief.
7. The installed skill says to run `stapel places` before the Frame is confirmed and that the packs
   carry the radius.
8. The Summary records the measure of R8 against STP-58.

Not promised: the precision of `stapel q impact`; globs; symlinks; linked worktrees beyond
`index::radius`; the time of the index build; hand edits inside the markers.

**Prior art.** STP-55 (`index::radius`, the section `## Blast radius`); STP-59 (`stapel lint` reads the
radius); STP-38 (the generated block of the Review section, `review_block`); STP-28 (`stapel lint`).

**Size.** About 260 source and 550 test lines; 10 Plan steps. Route: full, auto (risk tag).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-07: Decision (command, the human, recommended): a new command `stapel places KEY PATH...`;
  a second run replaces the block; a path that does not exist is listed as `new` with no radius.
  Rejected: an option `stapel new --places`; a subcommand `stapel q places`.
- 2026-12-07: Decision (content, the human, recommended): the places, then the radius in the form of the
  section `## Blast radius` of `pack.md`, cut at `[review] radius_lines`. Rejected: only the dependents;
  only the counts.
- 2026-12-07: Decision (stale block, the human, recommended): `stapel lint` prints a warning; its exit
  code does not change. Rejected: exit 1.
- 2026-12-07: Decision (when, the human, recommended): `stapel lint` compares the block only before the
  first step commit of the ticket, since the ticket's own code changes the radius during the build.
  Rejected: at every run.
- 2026-12-07: Decision (agent): the block is part of the Frame and of its section hash, so a block
  written or refreshed after the Frame was confirmed makes that confirmation stale; the person confirms
  the places they see.
- 2026-12-07: Decision (agent): KEY is required, since the places are positional arguments.
- 2026-12-07: Decision (agent, SR1-7): the brief leaves the block out of the Frame, so that every brief
  does not carry up to 40 radius lines before ticket 4 picks the places of a step.
- 2026-12-07: Decision (agent, SR1-3, SR1-4, SR1-9): a PATH is read from the current folder; a `..`
  part and a control character are refused by the text, so the block keeps one place per line.
- 2026-12-07: Assumption: the measure compares with STP-58, the last closed ticket without the places
  block; it is not a controlled run of the same ticket twice.

## Spec

Terms:

- **Radius**, **unknown**, **cut**: as in STP-55, of the existing places together, on the working tree.
- **Frame**: from `### Frame` to the next heading, as `brief::frame_of` reads it.
- **Block**: the lines from `<!-- stapel:places:begin -->` to `<!-- stapel:places:end -->`; a first run
  puts it after the last non-empty Frame line, with one empty line before and after; a rerun replaces it
  in place. **Broken markers**: a lone marker, the end first, two blocks, or a block outside the Frame.
- **Block text**, paths without backticks: `- places: <i> indexed, <u> unknown, <n> new, <x> not
  indexed`; per place `- place: <path>` or `- new: <path>`; then either `- radius unknown: <reason>`
  (no index; `<i>`, `<u>` 0) or the section lines of STP-55 from its `- radius unknown for` line on
  without `- full list:`, with `- no place is indexed` for `<i>` = 0 and `- nothing depends on the
  places` for an empty radius. A newline in a reason is written as `; `.
- **Place**: a PATH from the current folder, empty and `.` parts removed (`./src//b.rs/` is
  `src/b.rs`), relative to the top; a repeat is dropped. A PATH that starts with `-` needs `--` (clap).
- **Output**: stdout `places: <p> places written to <ticket dir>/ticket.md` (dir relative to the top);
  an unknown radius adds on stderr `stapel: places: radius unknown for <u> paths: <reason>` or `stapel:
  places: radius unknown: <reason>`.
- **Lint warnings**, stderr, once, before every exit after the judgement: stale `stapel: lint: the
  places block differs from the index; run stapel places again`; unreadable `stapel: lint: the places
  block cannot be read: <cause>` (broken markers, no place line).
- **Skill lines**, whole lines of `crates/stapel-cli/assets/skill.md`:

```text
- Before the person confirms the Frame, run `stapel places KEY PATH...` with the paths the ticket changes; it writes the places and their radius into the Frame.
- The review and drift packs carry the blast radius of the diff in the section `## Blast radius` of pack.md; reviewers read it there.
```

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel places KEY src/b.rs` runs on a ticket with a Frame followed by `### Decisions`, in a fixture whose test root `tests/t.rs` and uncommitted file `src/a.rs` depend on `src/b.rs` THE Frame ends with the block of the golden file `places_block.md`, the text outside the block is byte for byte as before, the stdout is the Output line and the exit code is 0. | `places::writes_block` |
| AC-2 | WHEN the radius lines of the block and of the section `## Blast radius` of `pack.md` are compared for a ticket whose diff changes only `src/b.rs` of the fixture of AC-1 THE `- radius:` line, the empty line after it in the block and after `- full list:` in the pack, and the fenced lines to the closing fence are the same. | `places::same_as_pack` |
| AC-3 | WHEN `stapel places` runs again on the ticket of AC-1 with `./src/c.rs src/b.rs src/c.rs`, where `src/c.rs` exists, and from the folder `src` with `c.rs` THE one block is replaced where it stands, lists `src/c.rs` then `src/b.rs` once each, and the text outside it does not change. | `places::rerun_replaces` |
| AC-4 | WHEN a PATH does not exist THE block lists it as `- new: <path>` and counts it as new, the radius is that of the other places, and with no existing place the block says `- no place is indexed`. | `places::new_path` |
| AC-5 | WHEN the radius has more lines than `[review] radius_lines` THE block holds the counts, the first `radius_lines` lines, tests first, and `- left out: <k> of <n> lines`; with the key absent the cut is 40. | `places::block_limit` |
| AC-6 | IF the grammar library is missing or refused, or the index cannot be built (its reason has a newline) THEN the block holds the unknown line of the Spec on one line, stderr holds the matching warning and the exit code is 0. | `places::radius_unknown` |
| AC-7 | IF KEY names no ticket, a closed ticket or a ticket of another branch, the ticket has no Frame, no PATH is given, a PATH is absolute, has a `..` part (`src/../src/b.rs`, `../x`), is `.`, names a folder or holds a newline or a tab, or the markers are broken THEN `stapel places` exits 2 with a message that names the cause, and `ticket.md` is byte for byte as before. | `places::refusals` |
| AC-8 | WHEN a fixture file gets a new dependent after the block of AC-1 was written, and the open ticket has no step commit THE stderr of `stapel lint KEY` holds the stale warning once, and its stdout and exit code are those of the same run before the change; IF its markers are broken or it holds no place line THEN the stderr holds the unreadable warning once instead. | `places::lint_stale` |
| AC-9 | IF the block matches the index, the ticket has no block, the ticket is closed, or a RED commit of the ticket follows the change of AC-8 THEN `stapel lint KEY` prints neither warning and its output is as before this ticket, while the same stale block before that RED commit gives the stale warning. | `places::lint_quiet` |
| AC-10 | WHEN `stapel brief KEY 1` runs on a ticket whose Frame holds a block THE brief's Frame is that of the same ticket without the block. | `places::brief_leaves_block_out` |
| AC-11 | WHEN `stapel init` installs the skill THE file `.claude/skills/stapel/SKILL.md` holds both Skill lines of the Spec, each as a whole line. | `places::skill_names_places` |
| AC-12 | IF the Frame holds a lone begin marker, an end marker first, or a begin and an end marker with leading spaces THEN `stapel brief KEY 1` gives the whole Frame of the ticket, marker lines included. | `places::brief_broken_markers` |
| AC-13 | IF KEY names a ticket with a legacy (STP-1) `state.json` or an unreadable state THEN `stapel places` exits 2 with the cause and `ticket.md` is byte for byte as before. | `places::refuses_legacy` |
| AC-14 | WHEN the block of AC-1 ends the file with no newline after the end marker and matches the index THE stderr of `stapel lint KEY` holds no stale warning. | `places::lint_block_at_end` |
| AC-15 | IF a ticket with no step commit names both markers in running text before its block, or holds them only in running text or as an indented pair THEN `stapel lint KEY` gives neither warning for a matching block or for no block. | `places::inline_markers_lint`, `places::inline_markers_before_block_lint` |
| AC-16 | IF the Frame names both markers in running text or holds an indented pair THEN `stapel places` keeps that text byte for byte and puts or replaces only the block of whole unindented marker lines. | `places::inline_markers_places` |
| AC-17 | IF `ticket.md` has CRLF line endings THEN `stapel places` writes the block with CRLF, and `stapel lint KEY` gives no stale warning for a matching block. | `places::crlf_ticket` |
| AC-18 | IF a marker line stands inside a code fence, in the Frame or outside it THEN `stapel places` and `stapel lint KEY` do not take it as a marker, and `stapel brief KEY 1` keeps it in the Frame. | `places::fenced_markers` |

## Test plan

Integration tests in a new file `crates/stapel-cli/tests/places.rs`, with the fixture of
`review_radius.rs` (a Rust package and the grammar library from the dev-dependency `stapel-grammar-rust`,
copied by a fake `cargo` on `PATH`; no nested build). Light tests: `stapel cargo test -j 4 -p stapel-cli
--test places --test review_radius --test lint -- --test-threads=4`; before each GREEN also `--test
ticket_drift` (the ticket lint) and `--test fixtures` (the private-data test); step 9 also `--test
brief`, step 10 also `--test init_process`.

| Category | Cases | Tests |
|---|---|---|
| Block | the fixture of AC-1 with `src/a.rs` uncommitted against the golden file; the text before and after the block; the stdout line | `places::writes_block` |
| Same as pack | `review start` on a ticket whose diff changes `src/b.rs`, then `stapel places KEY src/b.rs`: the radius lines of both | `places::same_as_pack` |
| Rerun | a second run with `./`, `src//c.rs`, a duplicate and a new order, `src/c.rs` existing; a run from the folder `src`; a block moved by hand inside the Frame | `places::rerun_replaces` |
| New path | one new and one existing place; only new places; a place whose file has no dependent (`- nothing depends on the places`) | `places::new_path` |
| Limit | 5 radius lines with `radius_lines = 2` and `0`; the key absent | `places::block_limit` |
| Unknown | the library removed; the index cannot be built (a tracked file at `.stapel/index`), the reason with a newline replaced | `places::radius_unknown` |
| Refusals | each refusal of AC-7, `ticket.md` compared byte for byte | `places::refusals` |
| Lint stale | a new dependent after the block, no step commit; stdout and exit code against the run before; broken markers; a block with no place line | `places::lint_stale` |
| Lint quiet | a matching block; no block; a closed ticket with a stale block and no step commit; the stale block before (warning) and after (none) a RED commit | `places::lint_quiet` |
| Brief | `stapel brief KEY 1` of a ticket with a block against the same ticket without it | `places::brief_leaves_block_out` |
| Skill | `stapel init` in a fixture, then the installed skill read at run time | `places::skill_names_places` |
| Brief markers | a lone begin marker; the end marker first; both markers indented by two spaces | `places::brief_broken_markers` |
| Legacy | a legacy `state.json`; an unreadable `state.json` | `places::refuses_legacy` |
| Block at end | a ticket whose Frame and file end with the block and no newline; lint with the matching block | `places::lint_block_at_end` |
| Inline markers, lint | both markers in backticks in the Spec, no block; the same before a matching block; an indented pair only | `places::inline_markers_lint` |
| Inline markers above the block | both markers in backticks in the Frame above a matching block; lint gives neither warning | `places::inline_markers_before_block_lint` |
| CRLF | a CRLF ticket: a first run and a rerun write CRLF lines; lint with the matching block | `places::crlf_ticket` |
| Fenced markers | a fenced marker pair in the Design; a fenced pair in the Frame above a real block; places, lint and the brief | `places::fenced_markers` |
| Inline markers, places | a Frame line that names both markers; an indented pair in the Frame; a first run and a rerun | `places::inline_markers_places` |

Old fixtures: the tests of `lint.rs` read the stdout only, and their tickets have no block; the brief
tests have no block; no old test changes.

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| KEY | ticket key | — | refused by clap, exit 2 | no ticket, closed, another branch: exit 2 | exact | `places::refusals` |
| PATH... | paths from the current folder | 1 / any | none: exit 2 | absolute, a `..` part, `.`, a folder, a newline or tab: exit 2; non-UTF-8: refused by clap, exit 2 | `./` and trailing `/` removed; byte compare | `places::rerun_replaces`, `places::new_path`, `places::refusals` |
| `[review] radius_lines` | integer, as in STP-55 | 0 / 10000 | absent: 40 | as in STP-55 | exact | `places::block_limit` |
| the block markers in `ticket.md` | two comment lines | none / one block | no block: placed at the end of the Frame | broken: `places` exit 2, `lint` the unreadable warning | whole line | `places::rerun_replaces`, `places::refusals`, `places::lint_stale` |
| `stapel lint [KEY]` | as in STP-28 | — | the ticket of the branch | as in STP-28 | — | `places::lint_stale` |
| `stapel brief KEY STEP` | as before this ticket | — | as before | as before | — | `places::brief_leaves_block_out` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| stapel index | grammar library missing or refused | unknown line in the block, warning, exit 0 | `places::radius_unknown` |
| stapel index | the index cannot be built | `- radius unknown: <reason>`, warning, exit 0 | `places::radius_unknown` |
| file system | a PATH does not exist | listed as new, no radius | `places::new_path` |
| file system | a PATH is a folder | refused, exit 2 | `places::refusals` |
| file system | a PATH is a symlink | not promised | — |
| file system | a write of `ticket.md` cut short | not promised: written in place | — |
| git | dirty tree | the radius of the working tree, as `stapel q impact` gives it | `places::writes_block` |
| git | linked worktrees | not promised beyond `index::radius` (STP-44, STP-55) | — |
| git | paths with spaces, glob characters | written as given; with a newline or tab refused | `places::refusals` |
| git | non-UTF-8 paths | refused by clap, exit 2 | — |
| git | step commits of the ticket | `stapel lint` compares the block only with none | `places::lint_quiet` |
| os | CRLF in `ticket.md` | read as LF; the block written with CRLF | `places::crlf_ticket` |
| os | case-insensitive file systems | not promised | — |

**Review Focus:** a Frame that is the last section of the ticket (`places::writes_block` uses a ticket
with `### Decisions` after the Frame; not tested otherwise); markers inside a fenced block
(no marker, `places::fenced_markers`); the radius of the block against that of the pack after STP-59 merges
(`places::same_as_pack`); a lint run that fails while the block is stale (cannot happen with no step commit; no test).

**Author self-check.** Done on 2026-12-07: each promise item maps to a criterion (1: AC-1, AC-3, AC-10, AC-12, AC-16;
2: AC-3, AC-4; 3: AC-1, AC-2, AC-5; 4: AC-6; 5: AC-7, AC-13; 6: AC-8, AC-9, AC-14, AC-15; 6a: AC-17, AC-18; 7: AC-11; 8: the Summary, no test).

## Design

### Facts

- F-1: `crates/stapel-cli/src/index.rs` `radius` gives the radius of a set of paths, `Radius.lines` the
  `dependent` lines first, `Radius.kinds` the counts (STP-55).
- F-2: `crates/stapel-cli/src/review.rs` `radius_texts` renders the section `## Blast radius` from it;
  STP-59 changes this function in parallel.
- F-3: `crates/stapel-cli/src/lint.rs` `run` has the ticket, its text and its step commits (`commits`);
  STP-59 adds the radius warnings to it in parallel.
- F-4: `crates/stapel-core/src/review_block.rs` places the generated block of the Review section between
  two marker lines; the Frame is a `###` subsection of `## Description` and part of its section hash.
- F-5: `crates/stapel-cli/assets/skill.md` is installed by `stapel init` as
  `.claude/skills/stapel/SKILL.md`.
- F-6: `crates/stapel-core/src/brief.rs` `frame_of` gives the Frame of a brief and leaves out the
  paragraphs `**Prior art.**` and `**Size.**`; it ends the Frame at a heading of any level.

### Shape

- `crates/stapel-cli/src/places_block.rs` (new, as built in `stapel-cli`): the text work with no I/O:
  the markers `BEGIN` and `END`, `frame_range`, `check_markers` (the broken markers) and `place` (put or
  replace a block), and `block_range` and `has_marker_line`, which find the block by the same whole-line rule.
- `crates/stapel-cli/src/places.rs` (new): `run(key, paths)` (the refusals, the radius, the write),
  `places_of` (the PATH refusals and the places), `block_of(top, places, limit, loud)` (the block text;
  `loud` prints the radius warnings) and `lint_warning(top, radius_lines, text) -> Option<String>` (the
  stale or the unreadable warning) for the lint.
- `crates/stapel-cli/src/main.rs`: the command `places` with `key` and one or more `paths`.
- `crates/stapel-cli/src/lint.rs`: one call of `places::lint_warning` for an open ticket when `commits`
  is empty, printed with `warn!` before each exit after the judgement.
- `crates/stapel-core/src/brief.rs`: `frame_of` skips the lines from the begin marker to the end marker.
- `crates/stapel-cli/assets/skill.md`: the two lines; `stapel init` installs them.

### Decisions (before the build)

- 2026-12-07, agent: `places.rs` renders the radius lines itself from `index::radius`, in the form of
  `radius_texts`, and `review.rs` does not change, since STP-59 changes `radius_texts` in parallel;
  `places::same_as_pack` ties the two forms (SR1-8), and a shared helper is left for after both merge.
- 2026-12-07, agent: the block names paths with no backticks, so that the path checks of a ticket lint do
  not read a `new` place, which does not exist yet.
- 2026-12-07, agent: the lint reads the cut of `[review] radius_lines`; a `stapel.toml` that fails to
  load gives the cut 40, as in STP-59.

### Decisions (as built)

- 2026-12-07, agent: `places_block.rs` lives in `stapel-cli` beside `places.rs`, not in `stapel-core`;
  only the CLI uses it.
- 2026-12-07, agent: steps 3 and 5 became coverage commits, since the code of steps 1 and 2 already
  wrote the new places, the empty radius and the unknown lines.
- 2026-12-07, agent: when the index cannot be built, the counts line gives every existing place as not
  indexed (`<x>`), since only `<i>` and `<u>` are 0.
- 2026-12-07, agent: a reason with a newline cannot be made by the fixture; `places::radius_unknown`
  tests a one-line reason and the code writes a newline as `; `.
- 2026-12-07, agent: the case "a lint run that fails" of `places::lint_stale` is dropped, since an open
  ticket with no step commit cannot fail `stapel lint`.
- 2026-12-07, agent: `ticket.md` is written in place, not through a temporary file and a rename as
  planned for SR1-12; no step built it. A partial write is not promised.
- 2026-12-07, agent: step 12 was planned as a coverage commit, but `places::run` refused an unreadable
  ticket with exit 1; the step became a RED and a GREEN that give exit 2, as AC-13 says.
- 2026-12-07, agent: `check_markers`, `block_range`, `has_marker_line` and `brief::frame_of` share one
  rule: a marker is a whole line with no indentation (CR2-1, XR2-1, XR2-2, XR3-2).
- 2026-12-08, agent: the fence tracker of step 17 is written twice, in `places_block.rs` and in
  `brief::frame_of`, since the CLI crate has no public core helper for it; a heading line inside a fence
  still ends the Frame, as before this ticket.
- 2026-12-08, agent: `place` writes the block with CRLF when the file holds `\r\n`, and `lint_warning`
  compares with CRLF read as LF (step 16).

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `places::writes_block` |
| AC-2 | `places::same_as_pack` |
| AC-3 | `places::rerun_replaces` |
| AC-4 | `places::new_path` |
| AC-5 | `places::block_limit` |
| AC-6 | `places::radius_unknown` |
| AC-7 | `places::refusals` |
| AC-8 | `places::lint_stale` |
| AC-9 | `places::lint_quiet` |
| AC-10 | `places::brief_leaves_block_out` |
| AC-11 | `places::skill_names_places` |
| AC-12 | `places::brief_broken_markers` |
| AC-13 | `places::refuses_legacy` |
| AC-14 | `places::lint_block_at_end` |
| AC-15 | `places::inline_markers_lint`, `places::inline_markers_before_block_lint` |
| AC-16 | `places::inline_markers_places` |
| AC-17 | `places::crlf_ticket` |
| AC-18 | `places::fenced_markers` |

## Plan

Route: full (tag `interface`), auto.

1. The block (AC-1, AC-2; tests `places::writes_block`, `places::same_as_pack`): the RED adds the test
   file with its fixture and the golden file `places_block.md`; the GREEN adds the command,
   `places_block.rs` with `frame_range` and `place` for a ticket with no block, and `places.rs`, uncut.
2. The rerun (AC-3; test `places::rerun_replaces`): the RED adds the test; the GREEN replaces a block
   where it stands, reads a PATH from the current folder, and normalizes and dedupes the places.
3. The new places (AC-4; test `places::new_path`): the RED adds the test; the GREEN lists a missing path
   as new and writes the lines for no existing place and for an empty radius.
4. The cut (AC-5; test `places::block_limit`): the RED adds the test; the GREEN cuts the radius lines at
   `[review] radius_lines`.
5. The unknown radius (AC-6; test `places::radius_unknown`): the RED adds the test; the GREEN writes the
   unknown lines on one line and the warnings.
6. The refusals (AC-7; test `places::refusals`): the RED adds the test; the GREEN adds the refusals and
   `places_of` with the marker checks.
7. The stale block (AC-8; test `places::lint_stale`): the RED adds the test; the GREEN adds
   `lint_warning` and its call in `lint::run` for every ticket with a block.
8. The quiet lint (AC-9; test `places::lint_quiet`): the RED adds the test, whose cases after a RED
   commit and of a closed ticket fail after step 7; the GREEN limits the call to an open ticket with no
   step commit.
9. The brief (AC-10; test `places::brief_leaves_block_out`): the RED adds the test; the GREEN makes
   `frame_of` skip the block.
10. The skill (AC-11; test `places::skill_names_places`): the RED adds the test; the GREEN adds the two
    lines to `crates/stapel-cli/assets/skill.md` and runs `stapel init`, so
    `init_process::this_repository_has_the_current_files` passes.
11. Fix DR-2, the brief and broken markers (AC-12; test `places::brief_broken_markers`): the RED adds the
    test; the GREEN makes `frame_of` skip only a block of whole unindented markers in order.
12. Fix DR-4, the legacy refusal (AC-13; test `places::refuses_legacy`): the RED adds the test, which
    fails on the unreadable ticket (exit 1); the GREEN refuses it with exit 2.
13. Fix DR-4, the block at the end of the file (AC-14; test `places::lint_block_at_end`): the RED adds
    the test; the GREEN makes `lint_warning` compare the block without its last newline.
14. Fix CR2-1, XR2-1, XR2-2, markers in running text (AC-15, AC-16; tests `places::inline_markers_lint`,
    `places::inline_markers_places`): the RED adds the tests; the GREEN makes `place` and `lint_warning`
    find the block by the whole marker lines that `check_markers` reads.
15. Fix XR3-1, running text in the Frame above the block (AC-15; test
    `places::inline_markers_before_block_lint`): a coverage test, one commit, since step 14 already
    finds the block by whole lines.
16. Fix CR3-1, XR3-4, CRLF tickets (AC-17; test `places::crlf_ticket`): the RED adds the test; the
    GREEN makes `lint_warning` compare without CR and `place` write the block with the line ending of
    the file.
17. Fix XR3-3, fenced markers (AC-18; test `places::fenced_markers`): the RED adds the test; the GREEN
    makes `check_markers`, `block_range`, `has_marker_line` and `brief::frame_of` skip lines inside a
    code fence.

## Review

Reviewers: stapel-spec-reviewer twice (round 1 had one HIGH, SR1-1, a step test that passed at RED);
stapel-drift once before code review (four LOW; DR-2 and DR-4 got fix steps 11 to 13 at the person's
word); code review rounds 2 to 4 with stapel-reviewer and stapel-external-reviewer (opus), and the merge
round `merge:595bc0d9` after main brought STP-59. No HIGH finding in code review. Round 2: CR2-1, XR2-1
and XR2-2 (MEDIUM, one cause: the block found by substring) got fix step 14. Round 3: XR3-1 (MEDIUM, a
test gap) got coverage step 15, XR3-2 a Design text; the LOW CR3-1, XR3-4 and XR3-3 got fix steps 16 and
17 at the person's word. Round 4 and the merge round left only LOW findings. The merge of main had no
conflict. Full checks: 8039bb5 pass (1467 tests), after step 13 pass (1470), after step 14 pass (1472),
after step 17 pass (1475), after the main merge pass (1492).

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 1 | 10 | 4 | 0 | defer 1, patch 14 |
| spec-review | 2 | reviewer | 0 | 1 | 3 | 0 | defer 1, patch 3 |
| code-review | 1 | drift | 0 | 0 | 4 | 0 | open 2, patch 2 |
| code-review | 2 | external, reviewer | 0 | 3 | 0 | 0 | patch 3 |
| code-review | 3 | external, reviewer | 0 | 1 | 4 | 0 | patch 5 |
| code-review | 4 | external, reviewer | 0 | 0 | 5 | 0 | open 5 |
| code-review | merge:595bc0d9 | external, reviewer | 0 | 0 | 4 | 0 | open 4 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 595bc0d | 2026-12-08T09:11:32Z | cached 14 |
<!-- stapel:review:end -->

## Summary

`stapel places KEY PATH...` writes a generated block of the places and their radius at the end of the
Frame and replaces it on a rerun; the brief leaves the block out; `stapel lint` warns, before the first
step commit of an open ticket, when the block differs from the index or cannot be read; the installed
skill tells the orchestrator to run it before the Frame is confirmed. A marker is a whole unindented line
outside a code fence; CRLF tickets keep CRLF. 17 Plan steps (eight fix steps), steps 3, 5 and 15 as
coverage commits.

Measure of R8 (promise 8), from `stapel tokens`; no controlled run, and stapel records no builder turns.
STP-58 was a light ticket of two steps built by the orchestrator, so the comparison says little:

| Ticket | Steps | Builder out | Reviewer out | External out | Orchestrator out | Wall time |
|---|---|---|---|---|---|---|
| STP-58 | 2 | — | 11 337 | — | 66 182 | 6 h 42 min |
| STP-60 | 17 | 121 197 | 36 861 | 34 709 | 116 733 | 17 h 24 min |

HIGH and MEDIUM inside-promise code review findings: 4 (CR2-1, XR2-1, XR2-2, XR3-1), all from one class
(where a marker line counts). This ticket did not use its own block: `stapel places` did not exist when
its Frame was written.

For the person to decide at the close:

- Decisions by the agent: `places_block.rs` in `stapel-cli`; KEY required; the block is part of the Frame
  hash; the brief leaves it out (SR1-7); `ticket.md` written in place, not through a rename (SR1-12, not
  built); step 12 became a RED and a GREEN.
- Deferred, outside the promise: SR1-14 (refuse or warn on `stapel places` after the Frame is
  confirmed), SR2-4 (a skill line to rerun `stapel places` after a main merge).
- LOW, inside, not fixed: DR-1 (only new places and an unbuildable index say radius unknown), DR-3 (no
  test of a refused library or a reason with a newline), CR4-1 and XR4-1 (a heading inside a fence ends
  the Frame, so the block lands inside the fence and a rerun adds a second one), CR4-2 and XR4-2 (the
  fence state starts at the file for lint and at the Frame for the brief), XR4-3 (no stale fenced or
  CRLF block that must warn), CMR-1 and XMR-2 (`stapel lint` builds the index twice after the merge with
  STP-59), CMR-2 (no test of both warning sets in one lint run), XMR-1 (the skill line says the packs
  carry `## Blast radius`, the merge pack does not; STP-59 XMG-5).
- The LOW findings DR-2, DR-4, CR3-1, XR3-3 and XR3-4 got fix steps 11 to 13, 16 and 17 at the person's
  word (2026-12-07).
