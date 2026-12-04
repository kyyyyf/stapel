# STP-55 — The blast radius in the review pack

## Description

Source: `docs/PLAN.md`, phase 5, item 5.3 (ledger 2026-12-04: taken now in parallel with 5.2d, no MCP
server); ticket 1 of `.stapel/features/blast-radius.md`, requirements R1, R7 (the pack part) and R8 (its
own measure).

### Frame

**Problem.** A code reviewer and the drift agent get `pack.md` with the diff, its stat and the Spec. They
have no Bash, so they cannot run `stapel q impact`, and they find the files and tests that depend on the
changed code only by reading the code. A place that should have changed with the diff, or a test that
should have run, is easy to miss.

**Plan item:** 5.3.

**Risk tags:** `interface` (a new section of `pack.md`, a new file `radius.md` in the review folder, a new
key `[review] radius_lines` of `stapel.toml`, and a new warning line of `stapel review start`).

**Non-goals.** The radius in the pack of a merge round (`--round merge`), which stays as it is (the
person, 2026-12-04); the tests of the radius that no Plan step names (ticket 2 of the feature); the places
block in the Frame and the places in the brief (tickets 3 and 4); an MCP server; a radius more precise
than `stapel q impact` gives (plan items 5.2f, 5.5); the radius of the old paths of deleted files.

**Promise (closed list).**

1. The section: `stapel review start KEY --round N` writes a section `## Blast radius` into `pack.md`,
   after the section `## Stat`. The reviewers and the drift agent read `pack.md` (the agent files of
   `stapel init` say so in one line each).
2. The changed set: the paths that `git diff` of the pack base and HEAD gives as added, changed or with a
   changed type, with rename detection off, so a renamed file gives its new path. A deleted path, and the
   old path of a renamed file, is listed in the section as removed with no radius. The radius is computed over the tree of HEAD, which is the working tree, since `review
   start` refuses uncommitted and untracked changes.
3. The radius: the lines that `stapel q impact` prints for the indexed paths of the changed set taken
   together (`dependent`, `unit`, `test`, `system`), in its order. A changed path that no adapter owns
   (a document, `Cargo.toml`) is counted in one line and not listed.
4. The size: the section gives the count of each kind, then the first `[review] radius_lines` lines of the
   radius (default 40; 0 gives only the counts). The full radius is always written to `radius.md` in the
   review folder, and the section names its path and how many lines it left out.
5. No radius: IF no changed path is indexed, or nothing depends on the changed set THEN the section says
   so in one line. IF the index cannot answer (a grammar library missing or refused, an index failure)
   THEN the section says `radius unknown: <reason>`, `review start` prints a warning line with the same
   reason, the pack is still written and the command exits as it did before.
6. The measure (R8): the Summary records the tokens by role of this ticket and the builder turns to the
   first GREEN that passes `stapel check`, against STP-53.

Not promised: the precision of `stapel q impact` (structural, by name and import graph); the files the
index skips (over 1 MiB, syntax errors); the radius through a grammar library loaded for another worktree;
a radius line count in the stat of the review block.

**Prior art.** STP-44 and STP-49 (`stapel q impact`, its lines and its failures); STP-27 (the review
pack, its folder and the merge pack); STP-21 (the brief's size limit, a model for a line limit); the
review block of STP-37 (counts first, details elsewhere).

**Size.** About 200 source and 400 test lines; 5 to 6 Plan steps. Route: full, auto (risk tag).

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
- 2026-12-04: Assumption: the measure compares with STP-53, the last closed ticket of a similar size and
  route without the feature; it is not a controlled run of the same ticket twice.

## Spec

Terms:

- **Pack base**: the base of the diff of `pack.md` (STP-27): the merge base with the base branch, or the
  ticket base.
- **Changed set**: the paths of `git diff --name-status -z --no-renames <pack base> <head>` with the status
  `A`, `M` or `T`. A path with the status `D` is **removed**. Rename detection is off, so a renamed file is
  a removed old path and an added new path.
- **Indexed**: a path of the changed set that the index holds after its build over the working tree
  (`stapel q`, STP-44); the other paths of the changed set are **not indexed**.
- **Radius**: the lines that `stapel q impact` prints for the indexed paths taken together, in its order:
  `dependent <path>`, `unit <path>[:<line>]`, `test <path>`, `system <path>`.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel review start KEY --round N` runs on a ticket whose diff changes `src/b.rs`, which `src/a.rs` depends on and the test root `tests/t.rs` reaches THE `pack.md` holds the section `## Blast radius` between `## Stat` and `## Spec`, equal to the golden file `review_radius_pack.md` with the folder of the round in place of `<folder>`; `git status --porcelain` is empty after the run. | `review_radius::section_of_round_one` |
| AC-2 | WHEN the indexed paths are `src/b.rs` and `src/c.rs` THE radius lines of the section and of `radius.md` are, in order, the stdout lines of `stapel q impact src/b.rs src/c.rs` run in the same tree. | `review_radius::same_as_impact` |
| AC-3 | WHEN the diff adds `src/n.rs`, changes `src/b.rs`, renames `src/o.rs` to `src/p.rs`, deletes `src/d.rs` and changes `README.md` and `a b.rs` with a space THE count line says `- changed: 4 indexed, 2 removed, 1 not indexed`, one line `- removed: <path>` follows for `src/d.rs` and `src/o.rs` in byte order, and the radius is that of `src/n.rs`, `src/b.rs`, `src/p.rs` and `a b.rs`. | `review_radius::changed_set` |
| AC-4 | WHEN the radius has more lines than `[review] radius_lines` THE section lists the first `radius_lines` lines and then `- left out: <n> lines, see radius.md`; with `radius_lines = 0` it lists no radius line and gives the left-out line; without the key the limit is 40; `radius.md` in the folder of the round always holds every line. | `review_radius::line_limit` |
| AC-5 | IF `[review] radius_lines` is negative, above 10000 or not a whole number, or `[review]` holds another key THEN every `stapel` command that loads `stapel.toml` exits 1 with `review.radius_lines must be a whole number from 0 to 10000` (or the unknown field error of the config load). | `review_radius::radius_lines_setting` |
| AC-6 | IF no path of the changed set is indexed THEN the section holds the count line and `- no changed path is indexed`; IF the radius of the indexed paths is empty THEN it holds `- nothing depends on the changed paths`; in both cases `radius.md` holds the same line and the command exits 0. | `review_radius::no_radius` |
| AC-7 | IF the grammar library of the language of an indexed path is missing or refused (STP-44) THEN the section holds `- radius unknown for <n> paths: <reason>` with the reason line of `stapel q`, the radius of the other paths follows, `stapel review start` prints `stapel: review: radius unknown for <n> paths: <reason>` on stderr, writes `pack.md` and exits 0. | `review_radius::radius_unknown` |
| AC-8 | WHEN `stapel review start KEY --round merge` writes the merge pack THE merge pack holds no section `## Blast radius` and the folder holds no `radius.md`; a pack of round 2 holds the section as round 1 does. | `review_radius::merge_pack_unchanged` |
| AC-9 | WHEN `stapel init` installs the agents THE files `stapel-reviewer.md`, `stapel-external-reviewer.md` and `stapel-drift.md` say in one line that the section `Blast radius` of `pack.md` lists the files and tests the diff reaches, and that the full list is in `radius.md`. | `review_radius::agents_read_the_radius` |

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
| Section | the fixture of AC-1, round 1: the section against the golden file, its place after `## Stat`, a clean `git status` after the run; a second run of the round gives the same section | `review_radius::section_of_round_one` |
| Same answer | two changed files with a shared dependent and an inline test module: section lines and `radius.md` lines against the stdout of `stapel q impact` | `review_radius::same_as_impact` |
| Changed set | the diff of AC-3: the count line, the `removed` lines, the radius of the four paths; `diff.renames = copies` in the git config changes nothing | `review_radius::changed_set` |
| Limit | a radius of 5 lines with `radius_lines = 2`, `0`, absent (all 5 listed), and a radius of 45 lines with the key absent (40 listed, `left out: 5`); `radius.md` full each time | `review_radius::line_limit` |
| Setting | `radius_lines = -1`, `10001`, `"4"`, `1.5`, and `[review] other = 1`: exit 1 and the message, through `stapel next` | `review_radius::radius_lines_setting` |
| No radius | a diff of only `.md` and `.txt` files; a diff of a Rust file nothing depends on and no test reaches | `review_radius::no_radius` |
| Unknown | the grammar library removed from the common folder; a library file of another content (STP-44 refusal): the section line, the stderr line, exit 0, `pack.md` written; a diff of a Rust and a `.txt` file with no library: the count line still counts the `.txt` path | `review_radius::radius_unknown` |
| Merge and round 2 | a merge of a closed ticket's base branch into the ticket branch, `--round merge`: no section, no `radius.md`; round 2 after round 1 findings: the section | `review_radius::merge_pack_unchanged` |
| Agents | `stapel init` in a fixture, then the three agent files read at run time | `review_radius::agents_read_the_radius` |
| Old packs | the golden files of round 1 and round 2 with `- changed: 0 indexed, 0 removed, 2 not indexed` and `- no changed path is indexed` | `review::pack_of_round_one`, `review::pack_of_round_two` |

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
  a set of indexed paths and its printing; a new `pub(crate) fn radius` builds the index once and gives
  the indexed paths, the not indexed count, the paths of a failed library with the reason, and the lines.
- `crates/stapel-cli/src/review.rs`: `write_pack` reads the changed set, calls `index::radius`, writes
  `radius.md` and passes the section text to `Pack`.
- `crates/stapel-core/src/review.rs`: `Pack` gains the section text, placed after the stat.
- `crates/stapel-core/src/config.rs`: `Config` gains `review` with `radius_lines`.
- `crates/stapel-cli/assets/agents/reviewer.md` and `drift.md`: one line each.

### Decisions (before the build)

- 2026-12-04, agent: the radius runs on the working tree with the index of the worktree, since `review
  start` refuses a dirty tree; the review copy has no index.
- 2026-12-04, agent: rename detection is off for the changed set, so a renamed file is counted the same
  way under any git configuration.

### Decisions (as built)

None yet.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `review_radius::section_of_round_one` |
| AC-2 | `review_radius::same_as_impact` |
| AC-3 | `review_radius::changed_set` |
| AC-4 | `review_radius::line_limit` |
| AC-5 | `review_radius::radius_lines_setting` |
| AC-6 | `review_radius::no_radius` |
| AC-7 | `review_radius::radius_unknown` |
| AC-8 | `review_radius::merge_pack_unchanged` |
| AC-9 | `review_radius::agents_read_the_radius` |

## Plan

Route: full (tag `interface`), auto.

1. The section (AC-1, AC-6; tests `review_radius::section_of_round_one`, `review_radius::no_radius`,
   `review::pack_of_round_one`, `review::pack_of_round_two`): the RED adds the test file with its fixture,
   the golden file, and the section of no indexed path to the two old golden files; the GREEN splits
   `impact_answer`, adds `index::radius`, writes the section and `radius.md`.
2. The same answer as `stapel q impact` (AC-2; test `review_radius::same_as_impact`): a coverage test, one
   commit, since step 1 takes the lines from the code of `stapel q impact`.
3. The changed set (AC-3; test `review_radius::changed_set`): the RED adds the test; the GREEN reads the
   diff with `--name-status -z --no-renames`, counts and lists removed and not indexed paths.
4. The line limit (AC-4, AC-5; tests `review_radius::line_limit`, `review_radius::radius_lines_setting`):
   the RED adds the tests; the GREEN adds `[review] radius_lines` and cuts the list.
5. Radius unknown (AC-7; test `review_radius::radius_unknown`): the RED adds the test; the GREEN writes
   the unknown line for the paths of a failed library and prints the warning.
6. The merge pack (AC-8; test `review_radius::merge_pack_unchanged`): a coverage test, one commit.
7. The agents (AC-9; test `review_radius::agents_read_the_radius`): the RED adds the test; the GREEN adds
   the line to `reviewer.md` and `drift.md` and runs `stapel init` in this repository.

## Review

TODO

## Summary

TODO
