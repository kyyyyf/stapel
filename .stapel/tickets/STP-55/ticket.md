# STP-55 — The blast radius in the review pack

## Description

Source: `docs/PLAN.md`, phase 5, item 5.3 (ledger 2026-12-04: taken now in parallel with 5.2d, no MCP
server); ticket 1 of `.stapel/features/blast-radius.md`, requirements R1, R7 (the pack part) and R8 (its
own measure).

### Frame

**Problem.** The reviewers and the drift agent get `pack.md` and have no Bash, so they cannot run
`stapel q impact`; they find the files and tests that the diff reaches only by reading code, and miss some.

**Plan item:** 5.3.

**Risk tags:** `interface` (a section of `pack.md`, the file `radius.md`, the key `[review] radius_lines`,
warning lines of `stapel review start`).

**Non-goals.** The radius in the merge pack (the person, 2026-12-04); tests of the radius that no Plan step
names, the places block, the brief (tickets 2 to 4); an MCP server; a radius more precise than `stapel q
impact` (5.2f, 5.5); the old paths of deleted files.

**Promise (closed list).**

1. `stapel review start KEY --round N` writes the section `## Blast radius` into `pack.md` after `## Stat`;
   the reviewer and drift agent files of `stapel init` point to it.
2. The changed set is the diff of the pack base and HEAD with rename detection off; deleted paths are
   listed as removed with no radius. The radius is computed on the working tree, which equals HEAD.
3. The radius is what `stapel q impact` prints for the indexed changed paths together; other paths are
   only counted.
4. The section gives counts, then the first `[review] radius_lines` lines (default 40), tests first; the
   full radius goes to `radius.md` at each run, and the section names it and the count cut.
5. No indexed path or an empty radius gives one line. A missing or refused grammar library makes its
   paths unknown; an index that cannot be built gives one unknown line. Unknown prints a warning and the
   command exits as before.
6. The Summary records the measure of R8 (tokens by role, builder turns to the first passing GREEN)
   against STP-53.

Not promised: the precision of `stapel q impact`; files the index skips (counted not indexed); a bound on
the index build time or on the number of removed lines.

**Prior art.** STP-44 and STP-49 (`stapel q impact`); STP-27 (the review pack); STP-37 (counts first).

**Size.** About 200 source and 400 test lines; 10 Plan steps (three fix steps). Route: full, auto (risk tag).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-04: Decision (size, the human, recommended): counts per kind and the first N lines in `pack.md`,
  N from `[review] radius_lines`; the full list in `radius.md` beside it. Rejected: the whole list in the
  pack; only the tests.
- 2026-12-04: Decision (deleted files, the human, recommended): the radius over HEAD only; a deleted path
  is listed as removed with no radius; a renamed path by its new name. Rejected: a second index of the base
  tree for deleted files.
- 2026-12-04: Decision (merge round, the human, recommended): the merge pack gets no radius in this ticket.
- 2026-12-04: Decision (the human): no MCP server in 5.3; the reviewers get the radius from the pack.
- 2026-12-04: Decision (agent): the radius is computed by the same code as `stapel q impact` on the working
  tree, not on the review copy, because the copy has no index and no git, and `review start` already
  refuses a dirty tree.
- 2026-12-07: Decision (XMG-1, the human): fixed in this ticket, not deferred; `stapel pyramid` runs the
  config load of the other commands after its own `[pyramid]` refusals, so a bad `stapel.toml` (a typo
  in `[check]` included) now exits 1 there too. This changes the raw-TOML case of STP-54
  (`pyramid_rules::runner_of_raw_toml`). Rejected: narrowing AC-5 and a later ticket.
- 2026-12-07: Decision (XR3-3, the human): `stapel pyramid` keeps `Config::parse`, not `parse_at`, so a
  `[check] cargo` that names a missing file keeps exit 2 of STP-54 under `--time` and passes plain
  `stapel pyramid`. Rejected: `parse_at` (changes `pyramid_time::build_failure`), `parse_at` only without
  `--time`.
- 2026-12-04: Assumption: the measure compares with STP-53, the last closed ticket of a similar size and
  route without the feature; it is not a controlled run of the same ticket twice.

## Spec

Terms:

- **Changed set**: the paths of `git diff --name-status -z --no-renames <pack base> <head>` (pack base of
  STP-27) with status `A`, `M` or `T`; status `D` is **removed**.
- **Indexed**: a changed path the index holds (STP-44); **unknown**: one whose grammar library is missing
  or refused; **not indexed**: the others.
- **Radius**: the lines of `stapel q impact` on the indexed paths, in its order. **Section order**: its
  `unit`, `test` and `system` lines in the order of `stapel q impact`, then its `dependent` lines.
- **Section**: `- changed: <i> indexed, <k> unknown, <r> removed, <u> not indexed`; `- removed: <path>`
  per removed path in byte order; `- radius unknown for <k> paths: <reason>` when `<k>` > 0; then `- no
  changed path is indexed`, or `- nothing depends on the changed paths`, or `- radius: <d> dependent, <n>
  unit, <t> test, <s> system`, `- full list: <folder>/radius.md`, a fenced block of the first
  `radius_lines` lines in section order and, when cut, `- left out: <c> of <m> lines`. `<folder>`:
  `.stapel/scratch/review/<KEY>-r<N>`.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel review start KEY --round N` runs on a ticket whose diff changes `src/b.rs`, which `src/a.rs` depends on and the test root `tests/t.rs` reaches THE `pack.md` holds the section `## Blast radius` between `## Stat` and `## Spec`, equal to the golden file `review_radius_pack.md` with the folder of the round in place of `<folder>`: the count line, the kind line `- radius: 1 dependent, 0 unit, 1 test, 0 system`, the full-list line and the block with `test tests/t.rs` before `dependent src/a.rs`; `<folder>/radius.md` holds the radius lines in the order of `stapel q impact`; after the run `git status --porcelain` shows only the Review block of the ticket's `ticket.md` that `review start` already rewrites (STP-39), and a second run of the round writes the same section and `radius.md`. | `review_radius::section_of_round_one` |
| AC-2 | WHEN the indexed paths are `src/b.rs` and `src/c.rs` THE lines of `radius.md` are, in order, the stdout lines of `stapel q impact src/b.rs src/c.rs` run in the same tree, and the lines of the block are the same lines in section order. | `review_radius::same_as_impact` |
| AC-3 | WHEN the diff adds `src/n.rs`, changes `src/b.rs`, renames `src/o.rs` to `src/p.rs`, deletes `src/d.rs` and changes `README.md` and `src/s p.rs` with a space THE count line says `- changed: 4 indexed, 0 unknown, 2 removed, 1 not indexed`, one line `- removed: <path>` follows for `src/d.rs` and `src/o.rs` in byte order, and the radius is that of `stapel q impact` on `src/n.rs`, `src/b.rs`, `src/p.rs` and `src/s p.rs`; the same holds with `diff.renames = copies` in the git config. | `review_radius::changed_set` |
| AC-4 | WHEN the radius has more lines than `[review] radius_lines` THE block holds the first `radius_lines` lines in section order and the line `- left out: <c> of <m> lines` follows; with `radius_lines = 0` the block is empty and the left-out line says `<m> of <m>`; without the key the limit is 40; when the radius fits there is no left-out line; `radius.md` holds every line each time. | `review_radius::line_limit` |
| AC-5 | IF `[review] radius_lines` is negative, above 10000 or not a whole number, or `[review]` holds another key THEN every `stapel` command that loads `stapel.toml` exits 1 with `review.radius_lines must be a whole number from 0 to 10000` for each bad value, a string and a float included (or the unknown field error of the config load for another key); `stapel pyramid`, on each of its paths (`--list`, `--time`, the junit runner), checks the configuration so after its own `[pyramid]` refusals and before it reads the index or runs a test (XMG-1). | `review_radius::radius_lines_setting`, `review_radius::pyramid_checks_the_setting`, `review_radius::pyramid_checks_every_path` |
| AC-6 | IF no path of the changed set is indexed and none is unknown THEN the section holds the count line, the removed lines and `- no changed path is indexed`; IF the radius of the indexed paths is empty THEN it holds `- nothing depends on the changed paths` in place of the kind line, the full-list line and the block; in both cases `radius.md` holds that one line and the command exits 0. | `review_radius::no_radius` |
| AC-7 | IF the grammar library of the language of a changed path is missing or refused (STP-44) THEN the count line counts that path as unknown, the section holds `- radius unknown for <n> paths: <reason>` with the reason line of `stapel q`, the rest of the section is that of the other paths, `stapel review start` prints `stapel: review: radius unknown for <n> paths: <reason>` on stderr, writes `pack.md` and exits 0; IF the index cannot be built at all THEN the section and `radius.md` are the one line `- radius unknown: <reason>` and stderr has `stapel: review: radius unknown: <reason>`; no other `index:` line is printed. | `review_radius::radius_unknown`, `review_radius::unknown_beside_a_radius` |
| AC-8 | WHEN `stapel review start KEY --round merge` writes the merge pack THE merge pack holds no section `## Blast radius` and the folder holds no `radius.md`; a pack of round 2 holds the section as round 1 does. | `review_radius::merge_pack_unchanged` |
| AC-9 | WHEN `stapel init` installs the agents THE files `stapel-reviewer.md`, `stapel-external-reviewer.md` and `stapel-drift.md` each hold one line with the words `Blast radius`, `pack.md` and `radius.md` that says the section lists the files and tests the diff reaches and that the full list is in `radius.md`. | `review_radius::agents_read_the_radius` |

## Test plan

Integration tests in a new file `crates/stapel-cli/tests/review_radius.rs` and the golden file
`crates/stapel-cli/tests/golden/review_radius_pack.md`, which the test reads at run time (no
`include_str!`). The fixtures are git repositories in a temporary folder with a ticket open, a Rust
package and the grammar library from the dev-dependency `stapel-grammar-rust`, copied by a fake `cargo` on
`PATH` as in `impact_query.rs`; no test runs a nested cargo build. The golden files `review_pack_r1.md`
and `review_pack_r2.md` of `review::pack_of_round_one` and `review::pack_of_round_two` get the section of
a diff with no indexed path. Light tests: `stapel cargo test -j 4 -p stapel-cli --test review_radius
--test review -- --test-threads=4`; before each GREEN also `--test ticket_drift` (the ticket lint) and
`--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Section | the fixture of AC-1 in a linked worktree of the fixture repository, round 1: the section against the golden file, its place after `## Stat`, `radius.md`, a clean `git status` after the run; a second run of the round gives the same section and `radius.md` | `review_radius::section_of_round_one` |
| Same answer | two changed files, one with a dependent and one with an inline test module: section lines and `radius.md` lines against the stdout of `stapel q impact` | `review_radius::same_as_impact` |
| Changed set | the diff of AC-3: the count line, the `removed` lines, the radius of the four paths; `diff.renames = copies` in the git config changes nothing | `review_radius::changed_set` |
| Limit | a radius of 5 lines with `radius_lines = 2`, `0`, absent (all 5 listed), and a radius of 45 lines with the key absent (40 listed, `left out: 5`); `radius.md` full each time | `review_radius::line_limit` |
| Setting | `radius_lines = -1`, `10001`, `"4"`, `1.5`, and `[review] other = 1`: exit 1 and the message, through `stapel next` | `review_radius::radius_lines_setting` |
| Setting in `stapel pyramid` (XMG-1) | `radius_lines = -1` and `[review] other = 1`: `stapel pyramid` and `stapel pyramid --list` exit 1 with the message of the config load and print no report; a valid `stapel.toml` and a repository with no `stapel.toml` keep the report of STP-51 | `review_radius::pyramid_checks_the_setting` |
| Every path of `stapel pyramid` (CR3-1, XR3-4) | `radius_lines = -1` with `--time` (a stand-in cargo that logs: no build line) and under `[check] runner = "junit"` (no command run): exit 1 and the message; a valid `stapel.toml` and no `stapel.toml`: exit 0 and the report | `review_radius::pyramid_checks_every_path` |
| No radius | a diff of only `.md` and `.txt` files; a diff of a Rust file nothing depends on and no test reaches | `review_radius::no_radius` |
| Unknown | the grammar library removed from the common folder; a library file of another content (STP-44 refusal): the section line, the stderr line, exit 0, `pack.md` written; a diff of a Rust and a `.txt` file with no library: `- changed: 0 indexed, 1 unknown, 0 removed, 1 not indexed`; a tracked regular file at `.stapel/index`, so the index folder cannot be made: the one line `- radius unknown: <reason>` in the section and in `radius.md`; a first run with a radius and a second run of the same round after the library is removed: `radius.md` holds only the unknown text | `review_radius::radius_unknown` |
| Unknown beside a radius (XR1-1) | a changed `.rs` file with the rust library removed beside a changed `.ts` file that a `.ts` test imports, with a working typescript library: `- changed: 1 indexed, 1 unknown, 0 removed, 0 not indexed`, the unknown line before the kind line and the block, and `radius.md` that starts with the unknown line and then holds the radius lines | `review_radius::unknown_beside_a_radius` |
| Merge and round 2 | a merge of a closed ticket's base branch into the ticket branch, `--round merge`: no section, no `radius.md`; round 2 after round 1 findings: the section | `review_radius::merge_pack_unchanged` |
| Agents | `stapel init` in a fixture, then the three agent files read at run time | `review_radius::agents_read_the_radius` |
| Old packs | the golden files of round 1 and round 2 with `- changed: 0 indexed, 0 unknown, 0 removed, 2 not indexed` and `- no changed path is indexed` | `review::pack_of_round_one`, `review::pack_of_round_two` |

Old fixtures (SR1-13): the other tests that run `review start` (`review.rs`, `depends.rs`,
`new_branch.rs`, `review_block.rs`, `next*.rs`, `parallel.rs`, `init_process.rs`) have their own
repository with no grammar library in its common folder, so a `.rs` path in their diff is unknown and
step 5 adds a stderr line for it. Each step that changes the output runs these test files; a test that
asserts the whole stderr or the whole `pack.md` and breaks is changed in the RED of that step and named in
its Plan step with a `history:` line.

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[review] radius_lines` | integer | 0 / 10000 | absent: 40 | negative, above 10000, a string, a float: exit 1 | exact | `review_radius::radius_lines_setting`, `review_radius::line_limit` |
| the changed set | paths of `git diff` | 0 paths / any | no indexed path: one line | — | byte order of paths | `review_radius::changed_set`, `review_radius::no_radius` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | renames and similarity; `diff.renames` config | rename detection off: old path removed, new path added | `review_radius::changed_set` |
| git | paths with spaces | `-z` output, kept whole | `review_radius::changed_set` |
| git | paths with newlines or non-UTF-8 bytes | not promised (the index of STP-44 does not hold them) | — |
| git | dirty tree | refused by `review start` before the radius (STP-27) | `review::refuses_a_dirty_tree` |
| git | merge history: a base branch merged into the ticket | the pack base of STP-27; the merge pack gets no radius | `review_radius::merge_pack_unchanged` |
| git | submodules: a changed gitlink | not promised | — |
| git | linked worktrees | the radius uses the top folder of the worktree that `review start` runs in, and the grammar library of the common folder (STP-44) | `review_radius::section_of_round_one` (its fixture is a linked worktree) |
| git | shallow clone: no merge base | the pack base falls back to the ticket base as for `diff.patch` (STP-27); not promised further | — |
| git | paths with glob characters | not promised | — |
| stapel index | grammar library missing or refused | `radius unknown for <n> paths`, exit 0 | `review_radius::radius_unknown` |
| stapel index | an index written by another stapel version | rebuilt by the build (STP-44); not promised here | — |
| os | case-insensitive file systems | not promised | — |

**Review Focus:** a changed path that the index skips (over 1 MiB, a syntax error) counts as not indexed
(refused: not promised, no test); a radius line that names a path of the review folder (`.stapel/scratch/`
is ignored, so the index holds none; the second run of `review_radius::section_of_round_one`); the order
when the radius has more lines than the limit (the first N in `stapel q impact` order,
`review_radius::line_limit`).

**Author self-check.** Done on 2026-12-04: each promise item maps to a criterion (1: AC-1, AC-9; 2: AC-3;
3: AC-2, AC-3; 4: AC-4, AC-5; 5: AC-6, AC-7; the merge non-goal: AC-8; 6: the Summary, no test).

## Design

### Facts

- F-1: `crates/stapel-cli/src/review.rs` `write_pack` computes the pack base, writes `diff.patch` and
  calls `stapel_core::review::pack_text` with a `Pack`; `write_merge_pack` writes the merge pack.
- F-2: `crates/stapel-cli/src/index.rs` `impact` calls `build(&top, true)` and `impact_answer`, which
  prints the lines and fails the whole answer when one PATH is not indexed.
- F-3: `crates/stapel-core/src/config.rs` `Config` has one optional struct per table, checked in
  `validate`.
- F-4: `crates/stapel-cli/assets/agents/reviewer.md` is the body of the reviewer and the external
  reviewer; `drift.md` is the body of the drift agent.

### Shape

- `crates/stapel-cli/src/index.rs`: `impact_answer` splits into a function that gives the radius lines of
  a set of indexed paths and its printing; a new `pub fn radius` builds the index once and gives
  the indexed paths, the not indexed count, the paths of a failed library with the reason, and the lines.
- `crates/stapel-cli/src/review.rs`: `write_pack` reads the changed set, calls `index::radius`, writes
  `radius.md` and passes the section text to `Pack`.
- `crates/stapel-core/src/review.rs`: `Pack` gains the section text, placed after the stat.
- `crates/stapel-core/src/config.rs`: `Config` gains `review` with `radius_lines`, kept as read (a TOML
  value, as `cargo.slots`), so a string, a float or a negative number is refused by `Config::validate`
  with the one message of AC-5 (SR1-7).
- `crates/stapel-cli/assets/agents/reviewer.md` and `drift.md`: one line each.

### Decisions (before the build)

- 2026-12-04, agent: the radius runs on the working tree with the index of the worktree, since `review
  start` refuses a dirty tree; the review copy has no index.
- 2026-12-04, agent: rename detection is off for the changed set, so a renamed file is counted the same
  way under any git configuration.
- 2026-12-04, agent (SR1-11): the block lists the test lines before the dependent lines, so a cut keeps
  the tests a reviewer most needs; `radius.md` keeps the order of `stapel q impact`.
- 2026-12-04, agent (SR1-6): `radius.md` is written at each run of a round; `review start` already
  removes the folder of the round before the copy, so no file of an earlier run stays.
- 2026-12-04, agent (SR1-10): `index::radius` prints no `index: <n> parsed` line; only the unknown
  warnings go to stderr.
- 2026-12-04, agent (SR1-15): the Rust adapter owns every tracked `.rs` file by its extension, inside a
  crate or not (STP-44); AC-3 uses `src/s p.rs`, which the test first finds with `stapel q impact`.

### Decisions (as built)

- 2026-12-05, agent (step 1, intent_gap of the builder): `review start` already rewrites the Review
  block of the ticket's `ticket.md` (STP-39), so AC-1 checks that this is the only change `git status`
  shows (spec change of AC-1, wording only).
- 2026-12-05, agent (step 1): `index.rs` splits `impact_answer`; the shared reach is `reach_of`, and
  `index::radius(top, changed)` returns a `Radius` with the counts `indexed`, `unknown`, `not_indexed`,
  the counts of each kind, the lines, the reason of failed libraries and the reason when the index cannot
  be built. It prints no `index:` line.
- 2026-12-05, agent (step 2): the fixture of `review_radius::same_as_impact` has one dependent of
  `src/b.rs` and an inline test module in `src/c.rs`, not a dependent shared by both: a shared one needs a
  change of a base file, which would make it a changed path itself.
- 2026-12-05, agent (step 3): `review_radius::changed_set` merges the ticket files into the base branch
  first, so the diff holds only the paths of AC-3.
- 2026-12-05, agent (after step 4, DP-1): the field `review` of `struct Config` and `ReviewSettings` sit
  next to `[worktree]`, away from the `pyramid` field of STP-54, so the branches merge with no conflict.
- 2026-12-05, agent (step 5): with unknown paths, `radius.md` starts with the line `- radius unknown for
  <k> paths: <reason>`, then the radius of the other paths; with no indexed path left the section gives
  the unknown line and `- no changed path is indexed`.
- 2026-12-05, agent: the ticket text of STP-53 is changed as STP-54 changed it (`cli::y` and
  `pyramid::report_text` no longer read as test names), since `ticket_drift` failed on main.
- 2026-12-07, agent (step 9, XMG-1): `crates/stapel-cli/src/pyramid.rs` gains `validate_config`, called
  in `run` after `runner_of` and `test_kinds::load` (the `[pyramid]` refusals, exit 2) and before the
  index read, on every path; it does nothing when `stapel.toml` is missing.
- 2026-12-07, agent (XMG2-1): after the merge of STP-56, `ticket_drift` failed on main because the
  closed ticket STP-56 named `rust_tests::test_details` and `rust_tests::test_functions` in its table rows,
  which read as tests of `crates/stapel-core/tests/rust_tests.rs`; its text now names them
  `stapel_core::rust_tests::…` (commit 45ddd94). Its `state.json` keeps the hashes of the old text.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `review_radius::section_of_round_one` |
| AC-2 | `review_radius::same_as_impact` |
| AC-3 | `review_radius::changed_set` |
| AC-4 | `review_radius::line_limit` |
| AC-5 | `review_radius::radius_lines_setting`, `review_radius::pyramid_checks_the_setting`, `review_radius::pyramid_checks_every_path` |
| AC-6 | `review_radius::no_radius` |
| AC-7 | `review_radius::radius_unknown`, `review_radius::unknown_beside_a_radius` |
| AC-8 | `review_radius::merge_pack_unchanged` |
| AC-9 | `review_radius::agents_read_the_radius` |

## Plan

Route: full (tag `interface`), auto.

1. The section (AC-1, AC-6; tests `review_radius::section_of_round_one`, `review_radius::no_radius`,
   `review::pack_of_round_one`, `review::pack_of_round_two`): the RED adds the test file with its fixture,
   the golden file, and the section of no indexed path to the two old golden files; the GREEN splits
   `impact_answer`, adds `index::radius`, writes the section and `radius.md`. It uses `git diff
   --name-only -z` (no removed paths), no line limit, and counts failed-library paths and a failed build
   as not indexed; steps 3, 4 and 5 replace these, so their tests fail at RED.
2. The same answer as `stapel q impact` (AC-2; test `review_radius::same_as_impact`): a coverage test, one
   commit, since step 1 takes the lines from the code of `stapel q impact`.
3. The changed set (AC-3; test `review_radius::changed_set`): the RED adds the test; the GREEN reads the
   diff with `--name-status -z --no-renames`, counts and lists removed paths.
4. The line limit (AC-4, AC-5; tests `review_radius::line_limit`, `review_radius::radius_lines_setting`):
   the RED adds the tests; the GREEN adds `[review] radius_lines` and cuts the block.
5. Radius unknown (AC-7; test `review_radius::radius_unknown`): the RED adds the test and changes any old
   test of the old-fixtures list whose whole stderr now gets the warning; the GREEN counts unknown paths,
   writes the unknown lines and prints the warnings.
6. The merge pack (AC-8; test `review_radius::merge_pack_unchanged`): a coverage test, one commit.
7. The agents (AC-9; test `review_radius::agents_read_the_radius`): the RED adds the test; the GREEN adds
   the line to `reviewer.md` and `drift.md` and runs `stapel init` in this repository.
8. Fix step, code review round 1 (XR1-1; test `review_radius::unknown_beside_a_radius`): a coverage
   test, one commit with a `history:` line: an unknown `.rs` path beside an indexed `.ts` path with a
   radius, through the typescript library of the dev-dependency.
9. Fix step, merge review (XMG-1; tests `review_radius::pyramid_checks_the_setting`,
   `pyramid_rules::runner_of_raw_toml`): the RED adds the first test and makes the `[check]` typo case
   of the second expect exit 1 (the person, 2026-12-07: strict config load in `stapel pyramid`); the
   GREEN makes `stapel pyramid` parse and validate `stapel.toml`, when the file exists, after its own
   `[pyramid]` refusals and before it reads the index.
10. Fix step, code review round 3 (CR3-1, XR3-1, XR3-4; test
   `review_radius::pyramid_checks_every_path`): a coverage test, one commit with a `history:` line, of
   every path of AC-5's `stapel pyramid` clause; the same commit corrects the doc comment of
   `validate_config` (after the `[pyramid]` refusals). `validate_config` keeps `Config::parse` (the
   person, 2026-12-07), so `pyramid_time::build_failure` of STP-54 keeps exit 2.

## Review

Reviewers: stapel-spec-reviewer (external) once; stapel-drift once before code review; code review
rounds 1 to 3 with stapel-reviewer and stapel-external-reviewer (opus); two merge reviews (the merge of
STP-54, the merge of STP-56); two dependency rounds against STP-54. No HIGH finding in code review. The
MEDIUM findings got fix steps 8 (XR1-1), 9 (XMG-1) and 10 (CR3-1, XR3-1); XMG2-1 was a text change of
Design "as built". The open LOW findings of round 2 and of the merge round need no change; they are
listed in the Summary.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 2 | 8 | 5 | 0 | patch 15 |
| code-review | 1 | drift, external, reviewer | 0 | 1 | 9 | 0 | defer 2, no-change 7, patch 1 |
| code-review | 2 | external, reviewer | 0 | 0 | 5 | 0 | open 5 |
| code-review | 3 | external, reviewer | 0 | 2 | 8 | 0 | defer 3, no-change 1, open 2, patch 4 |
| code-review | merge:8bfe7b58 | external | 0 | 1 | 0 | 0 | patch 1 |
| code-review | merge:d8102667 | external | 0 | 1 | 3 | 0 | defer 1, no-change 1, open 2 |
| dependency | STP-54:7ea5725d:73503125 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-54:7ea5725d:a057ae9e | depends | 0 | 0 | 1 | 0 | open 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 3b9c567 | 2026-12-07T08:05:51Z | cached 6 |
<!-- stapel:review:end -->

## Summary

The review pack of rounds 1 and later now has the section Blast radius: the counts of the changed set,
the removed paths, the unknown paths and a cut block of the `stapel q impact` lines, with the full list in
`radius.md`; `[review] radius_lines` sets the cut (default 40). The merge pack is unchanged. The reviewer
and drift agents are told to read it. `stapel pyramid` now refuses a bad `stapel.toml` with exit 1, after
its own `[pyramid]` refusals (the person, 2026-12-07); this changes the `[check]` typo case of STP-54.

Measure (promise item 6, R8), against STP-53, from `stapel tokens`:

| Role | STP-55 output | STP-53 output |
|---|---|---|
| builder | 105 448 (10 steps) | 163 618 (15 steps) |
| reviewer + external | 82 507 | 57 256 |
| drift | 2 544 | 10 871 |
| orchestrator | 136 250 | 110 413 |

Builder output per step is about the same (10.5 k against 10.9 k). This ticket gives the radius only to
reviewers, so no builder effect is expected yet; the places block in the brief (ticket 4 of the draft)
is where it should show. Reviewer and external output is higher, with three code review rounds and two
merge reviews against two rounds and one; this is no sign that the radius saves review tokens. The
number of builder turns to the first passing GREEN is not recorded by stapel, so it is not given. Escaped
defects are not known yet. Returns to the person: 21 against 11, most of them from the two merges.

For the person to decide (deferred or agent decisions):
- CR1-1, XR1-7: the unknown reason lists every failed library, also one no changed path needs;
  `no_radius` has no removed path; the unavailable reason holds an absolute path.
- XR3-3, CR3-4 (the person kept `Config::parse`): a `[check] cargo` that names a missing file passes
  plain `stapel pyramid`, unlike the other commands.
- CR3-2: the closed text of STP-54 (AC-19 and its Test plan row) still says a `[check]` typo does not
  change `stapel pyramid`.
- XMG2-3: the ticket lint reads a library function in an AC row as a test name when its module is named
  like a test file (STP-53, STP-56); proposal: read test names only from the Test column, Proof and Test
  plan, or run the lint of a ticket at its close.
- LOW, no change: CR2-1, XR2-2 (the coverage test of step 8 has its own stand-in cargo script), CR2-2
  (AC-6 says one line where unknown paths add one), XR2-1 (the kind line is checked by its start),
  XR2-3 (the Size is now 10 steps), XMG2-2, XMG2-4, XR3-2, XR3-6.
