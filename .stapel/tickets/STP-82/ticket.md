# STP-82 — The early comparison: one bug of a foreign repository by stapel and by a plain agent

## Description

Source: `docs/PLAN.md`, phase 5, item 5.11a (ledger 2026-12-22): one open bug of `typestack/class-validator`, solved by
stapel and by a plain agent in copies of their own, with the measures of section 4 and a mutation run on the diff.
STP-79, STP-80 and STP-81 are closed, so no ticket is open beside this one.

### Frame

**Problem.** The last comparison with a plain agent is the pilot of 2026-11: stapel took 51 to 88 minutes of the person,
the plain agent 14. After it, 3b-6 cut the approvals to one for each ticket; its effect on a foreign repository is not
measured. Items 6.2 and 6.8 need a base line.

**The bug.** Issue 2587 of `class-validator`: `@IsOptional({ each: true })` with `@ValidateNested({ each: true })` still
reports an error for a `null` element of an array or a `Map`. It was reproduced on 2026-12-25 at commit `2e1a5c27`
(version 0.15.1). The cause is left out on purpose: the person reads this page before the runs.

**Plan item:** 5.11a.

**Risk tags:** none. The ticket changes no source file of stapel; it adds one test file that checks the report.

**Non-goals.** A fix in stapel of anything the runs show (it is recorded); a
second bug or a second repository (5.11); a pull request, a comment or any other message to the authors of the project; a
decision on the plan, which stays with the person; support of jest without junit (5.10).

**Promise (closed list).**

1. Two equal starts. Two local copies of the repository at one commit, with the same installed packages, the same Node
   version and no remote that reaches GitHub. Copy S has `stapel init` and the junit runner; copy P has no file, hook or
   skill of stapel. Both main sessions use the same model and get the same first message, the text of the issue.
2. Two runs by the person, each in a new session: first S, from the first message to the close, then P, from the
   first message until the person accepts the result. S uses one `stapel` binary, built from `main` at `f285a228`, which
   holds 3b-6 (STP-75, STP-76) and STP-79 to STP-81; it does not change during the run.
3. Hidden tests. Before the first run, an agent of its own writes acceptance tests from the issue and the documentation of
   the project. Only behaviour that these two state goes in; an open choice is listed apart and counts for nobody. The
   person and both runs do not see the tests before both runs end; their SHA-256 is committed before the first run.
4. The measures, for S and P in one table: permission dialogs, question dialogs, typed messages and minutes of the
   person; tokens by role, subagents included; wall time; changed source, test and other lines; the result of the hidden tests;
   the result of the CI commands of the project (prettier, eslint, the tests, the five builds), run locally; the
   surviving mutants of a mutation run on the changed source lines. For S also the size of `ticket.md` and the HIGH and
   MEDIUM findings inside the promise. A number that cannot be measured is marked so, with the reason.
5. The report, `.stapel/tickets/STP-82/comparison.md`: the table, both diffs, the numbers of the pilot beside the new
   ones, what cost the person time in S, and what one bug cannot show. It answers one question: are the minutes and the
   dialogs of S lower than in the pilot, and how far are they from P.

**Not promised.** The effect of 3b-6 apart from the effect of the later tickets in the binary; a general
statement about stapel from one bug and one person; equal knowledge of the person in both runs
(the order S, then P favours P, and the report says so); equal gates (S passes `stapel check` and the reviews before its
end, P only what its agent does by itself, and the report says so); a repeated run to measure the spread; escaped defects after a
real merge; the same minutes on a feature ticket.

**Prior art.** The pilot (`docs/HISTORY.md`, part 2, stages B and C: two clones, one base commit, one ticket both ways);
its reports are no longer on this machine, only the numbers in the history and the ledger; this report is a tracked file.
STP-70 (a stand run by the person, failures recorded and not fixed).

**Size.** No source lines of stapel; one test file of about 80 lines, a report and hidden tests of about 150 lines each. Route:
full, pinned by the agent, because a run cannot be repeated with a person who knows the bug.

<!-- stapel:places:begin -->
- places: 0 indexed, 0 unknown, 2 new, 0 not indexed
- new: .stapel/tickets/STP-82/comparison.md
- new: crates/stapel-cli/tests/comparison.rs
- no place is indexed
<!-- stapel:places:end -->

### Decisions

- 2026-12-23: Decision (person): the bug is issue 2587. Not taken: 1538 (its author asks whether the behaviour is
  meant) and 1394 (too small to show a difference).
- 2026-12-23: Decision (person): S runs first, then P. What the person learns about the bug then helps the plain agent and
  not stapel.
- 2026-12-23: Decision (person): escaped defects are counted by hidden tests written before both runs, besides the CI
  commands and the mutation run.
- 2026-12-23: Assumption (agent): the title list of the open pull requests on 2026-12-23 names no fix of issue 2587, and
  the issue has no comment. Both are read again before the first run; when a fix is public, the person chooses another bug.
- 2026-12-23: Assumption (agent): both runs may read the web as they normally do; the report names a run that found a
  public fix.
- 2026-12-23: Assumption (agent): the tool of the mutation run is installed after both runs end, so that neither copy
  has it during a run.
- 2026-12-23: Decision (person): the ticket goes in parallel with STP-79, STP-80 and STP-81.
- 2026-12-23: Assumption (agent): the plan places 5.11a after 5.8 and 3b-8, but lane B may take an item before its turn when
  it shares no code file with the open tickets and depends on none. The question of 5.11a is the effect of 3b-6, which is on
  `main`.
- 2026-12-23: Assumption (agent): no `stapel check` of another ticket runs during S and P, because the load of the machine
  changes the wall time and the minutes of waiting.
- 2026-12-25: Assumption (agent): the binary of S is `f285a228`, the current `main`. The parallel tickets closed before the
  runs, so the lines of 2026-12-23 about them have no effect any more.
- 2026-12-25: Assumption (agent): `stapel init` runs with `--local`, as in the pilot, and this ticket fills in `[check]` before
  S. The time of this preparation is written in the report and is not counted as minutes of the person.
- 2026-12-25: Assumption (agent): both runs use the permission mode the person uses every day. The mode of the pilot is not
  known, so the report says that the dialogs of the pilot may not be comparable.
- 2026-12-25: Assumption (agent): `jest-junit` is installed in both copies, because S needs it and the packages must be equal.
- 2026-12-25: Assumption (agent): the ticket gets one RED and GREEN pair, a test of the report, because the close needs a
  passing `stapel check`.
- 2026-12-25: Assumption (agent): the models of the subagents of S are those that `stapel init` writes; only the model of the
  main session is equal in both runs.

## Spec

Terms:

- **S** and **P**: the run with stapel and the run with the plain agent; copy S and copy P are their repositories.
- **Base**: commit `2e1a5c27` of `typestack/class-validator` with its packages installed, `jest-junit` among them.
- **Judge**: a third copy at the base. Every number about the code is taken there, after the diff of a run is applied to it.
- **Diff of a run**: the difference between the commit the run starts from and its end state, untracked files included
  (`git add -A`, then `git diff --cached <start>`), without the process files `.stapel/`, `.claude/` and `./docs/spec/`,
  the only paths that `stapel init --local` writes in the working tree (F-4).
- **Survivor**: a mutant with the Stryker status `Survived` or `NoCoverage`. `Timeout` counts as killed; `CompileError`,
  `RuntimeError` and `Ignored` do not count at all.
- **Report**: `.stapel/tickets/STP-82/comparison.md`. Its **measure table** has the columns Id, Measure, S and P and one
  row for each id of the list below.
- **Marker**: the text `not measured:` followed by a reason, in the place of a number that cannot be measured.

The measures (promise item 4):

| Id | Measure | Source |
|---|---|---|
| M-1 | permission dialogs | `stapel tokens measure` on each main transcript of the run, added up |
| M-2 | question dialogs | the same |
| M-3 | typed messages | the same |
| M-4 | minutes of the person | the same (`interaction`; one wait counts for 10 minutes at most) |
| M-5 | wall time | from the first message to the close record of S, or to the person's message that accepts P |
| M-6 | tokens of the main session: input, output, cache read, cache write | `stapel tokens measure` |
| M-7 | tokens of the subagents, for S by role | `stapel tokens measure`; for S also `stapel tokens KEY` in copy S |
| M-8 | changed source lines (`src/`) | `git diff --numstat` from the base, in the judge |
| M-9 | changed test lines (`test/`) | the same |
| M-10 | hidden tests: passed of all | jest in the judge |
| M-11 | prettier | `npm run prettier:check` in the judge |
| M-12 | eslint | `npm run lint:check` in the judge |
| M-13 | the tests of the project and of the run | `npm run test:ci` in the judge |
| M-14 | the five builds | `build:es2015`, `build:esm5`, `build:cjs`, `build:umd`, `build:types` in the judge |
| M-15 | survivors of all counted mutants, and the share | Stryker on the source lines of `git diff -w`, with the tests of the project and of the run; no mutant at all gives the marker |
| M-16 | size of `ticket.md` in bytes | copy S; for P the marker |
| M-17 | HIGH and MEDIUM code review findings inside the promise | `findings.jsonl` of copy S; for P the marker |
| M-18 | changed lines outside `src/` and `test/` | as M-8, with the names of the files in the report |

The rules of the runs (promise items 1 to 3); each is checked by the orchestrator and recorded in the report:

- RR-1: both copies are outside the folder of this repository, have no remote, and `git status` is clean before the run.
  Checked with `git remote -v`, the SHA-256 of `node_modules/.package-lock.json`, `node -v` and `claude --version` in each copy.
- RR-2: copy S holds one commit more than copy P: the files of `stapel init --prefix CVA --local`, with `[check]` for jest
  and a worktree setup that links `node_modules`. The binary is `f285a228`; nobody installs another one before S ends.
- RR-2a: the user level of Claude Code is the same for both runs and holds nothing of the stapel process: no global
  `CLAUDE.md`, no memory for the folder of a copy, no hook, skill or agent of stapel. The list is recorded before each run.
  A rule of the person's settings that names stapel is listed too.
- RR-2b: when a run changes `package.json` or `package-lock.json`, the judge runs `npm ci --ignore-scripts` after the diff is
  applied, and the report says so. A failure of that command is a failure of M-11 to M-14.
- RR-3: before S, a trial copy runs one RED and GREEN pair through `stapel check` with the same configuration. A fault of
  the configuration is repaired there. A fault of stapel is recorded, not repaired; one that would
  block the close of S stops this ticket before S, and the person decides.
- RR-4: both main sessions run in a terminal with one model and one permission mode, both recorded. The first message is
  the file `first-message.md` of this ticket: the title and the text of the issue, nothing else.
- RR-5: the person gives neither agent a hint from this ticket or from the other run. A question that both agents ask
  gets the same answer.
- RR-5a: the person accepts P when its agent says that it is done and the person would merge the result. The person asks
  for no check that the agent did not offer.
- RR-6: a run that the person gives up is a result: the report says `not finished` and why. S is not started again.
- RR-7: the hidden tests are written by an agent that sees only the issue, the README and the code at the base. It proves
  them with a trial fix of its own, which is thrown away. The orchestrator tells the person only their count.
- RR-8: the commit that adds `hidden-tests.sha256` is older than the first message of S. The tests are committed after P ends.
- RR-9: before S and again before P, the open pull requests and the issue are read for a public fix. A fix that appears
  before S stops the ticket; one that appears before P is written in the report.
- RR-10: after each run its transcripts are searched for the folder of this repository, the hidden tests, a public fix and,
  in P, a call of `stapel`. The line `Contamination:` above the measure table says `none`, or names the run and the find;
  a contaminated column is not used for the answer of the report. The report also names the count of the open choices of the
  hidden tests and how S and P decided them, outside the table.

| № | Criterion | Test |
|---|---|---|
| AC-1 | IF a measure M-1 to M-18 does not have exactly one row in the measure table of the report, or no line above the table starts with `Contamination:`, THEN the test fails and names what is missing. | `comparison::every_measure_has_one_row` |
| AC-2 | IF a cell for S or P is not a text with a digit, `pass`, `fail`, or the marker with a reason of three words or more THEN the test fails and names the id. | `comparison::every_cell_has_a_value_or_a_reason` |
| AC-3 | IF `hidden-tests.sha256` or `hidden-tests.spec.ts` is missing, or the SHA-256 of the second is not the one in the first THEN the test fails. | `comparison::hidden_tests_match_their_hash` |

## Test plan

Test file: `crates/stapel-cli/tests/comparison.rs`. It reads the files of the ticket folder and starts no process. All
three tests fail at RED, because the report and the hidden tests are not committed yet. Run through `stapel cargo` with
`-j 4` and `--test-threads=4`: the target `comparison`, and before the GREEN also `ticket_drift` (the ticket lint) and
`fixtures` (the private-data test). The change touches no source file, so no other test is in its radius.

| Category | Cases | Tests |
|---|---|---|
| Rows | each id once; an id missing or twice, or no line `Contamination:`, is named (a table text) | `comparison::every_measure_has_one_row` |
| Cells | a number, `pass`, `fail` and the marker with three words pass; an empty cell, `TBD`, the marker alone and the marker with `n/a` fail (a table text) | `comparison::every_cell_has_a_value_or_a_reason` |
| Hash | the committed file and the committed hash are equal | `comparison::hidden_tests_match_their_hash` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `comparison::every_measure_has_one_row`, `comparison::every_cell_has_a_value_or_a_reason`, `comparison::hidden_tests_match_their_hash` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| cell of the measure table | text | one digit / one line | fails, the id is named | a text of another form: fails | the value is not compared with its source | `comparison::every_measure_has_one_row`, `comparison::every_cell_has_a_value_or_a_reason` |
| `hidden-tests.sha256` | 64 hexadecimal digits and the file name | one line | fails | a missing file, a line of another form, another hash: fails | exact | `comparison::hidden_tests_match_their_hash` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| claude-code | permission mode; allow rules that skip a dialog | RR-4: one mode for both; the report names the allow rules of copy S | not promised |
| claude-code | several sessions, `/clear`, a resumed session | the numbers of all main transcripts of a run are added up | not promised |
| claude-code | an update between S and P | RR-1: both versions are recorded | not promised |
| claude-code | a usage limit stops a session | the wait is recorded and stays in the wall time | not promised |
| claude-code | user level: instructions, memory, skills, plugins, hooks, settings of the auto mode | RR-2a and RR-10 | not promised |
| claude-code | a wait of more than 10 minutes | M-4 counts 10 minutes, as in the pilot (F-6) | not promised |
| web | a public fix, a new comment or a closed issue during the runs | RR-9 and RR-10 | not promised |
| git | hooks of the project (husky), global configuration | packages are installed without scripts, so husky sets no hook | not promised |
| npm | another package version in a copy; a package added by a run | copy S and copy P are copies of one installed folder; RR-2b | not promised |
| os | load of the machine | no other build and no other agent works during S and P | not promised |

**Review Focus:** a number copied wrongly from its source into the table, or a placeholder with a digit (the raw output is committed beside the report; the
code reviewer compares them); a diff of S that holds process files (the judge leaves them out); a hidden test that asks
for behaviour the issue does not state (the open choices are listed in the head of the file and count for nobody).

**Author self-check.** Done on 2026-12-25: promise item 1 maps to RR-1, RR-2 and RR-4; item 2 to RR-2 to RR-6; item 3 to
RR-7 to RR-10 and AC-3; item 4 to the measures, AC-1 and AC-2; item 5 to the report, step 5 of the Plan.

## Design

### Facts

Measured on 2026-12-25 in a scratch copy, Node 24.21.0:

- F-1: commit `2e1a5c27` is still the head of `develop`. The example of the issue gives the two errors that the issue names.
- F-2: at that commit the linters, the 806 tests in 15 suites and the five builds pass, so a failure after a run belongs
  to the run.
- F-3: no open pull request names the issue, and the issue has no comment and no reference to it.
- F-4: `stapel init --prefix CVA --local` ends with exit code 0 there; `git status` then shows only `.stapel/`,
  `.claude/` and `./docs/spec/` as new, and no tracked file such as `.gitignore` is changed. S starts from the commit of these
  files. `[check]` stays commented out, and the person or
  this ticket fills it in.
- F-5: `stapel check` refuses a ticket with no RED and GREEN commits, and the close needs a passing check. This is why the
  ticket has step 5 with a test of the report. The other steps have no test and end with one commit each.

- F-6: the pilot was counted by the same reader and the same cap of 10 minutes for one wait (STP-29, 2026-11-11, before the
  first pilot ticket), and its first ticket had 11 permission dialogs, 12 questions and 23 returns. So the numbers compare;
  the permission mode of the pilot is not known.
- F-7: the user level holds no `CLAUDE.md`; its hooks only show the state of the terminal. Its rules of the auto mode block
  `stapel findings` outside this repository, so copy S needs an exception by the person before S. It stands in the settings
  of the person and names only the folder of copy S, so it has no effect in P; the report quotes it.

### Shape

- The files of the ticket folder: `first-message.md`, `hidden-tests.sha256`, `hidden-tests.spec.ts`, `run-notes.md` (times,
  versions, what happened), `s.diff` and `p.diff`, `raw/` (the output of each measuring command) and `comparison.md`.
- Before both runs end, the hidden tests and the notes on them are only in `.stapel/scratch/`, which git ignores.
- The mutation tool is Stryker with its jest runner, installed in the judge after P ends, limited to the changed lines by
  `--mutate <file>:<from>-<to>`.
- `crates/stapel-cli/tests/comparison.rs` has one function that reads the measure table from a text; the tests give it the
  report and short table texts.
- No committed file holds an absolute home path or a transcript.

### As built

- `comparison.rs` reads the table with small functions on a text; each test first runs them on short table texts and then on
  the report. The line `Contamination:` must stand above the first row of the table.
- The valid S is the second start; the first got a shortened first message and is not counted (`run-notes.md`).
- M-5 of P ends at the last answer of its agent, because the person accepted P later and in another session.
- The transcripts stay outside the repository; `raw/` holds the output of the commands and the findings of S.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `comparison::every_measure_has_one_row` |
| AC-2 | `comparison::every_cell_has_a_value_or_a_reason` |
| AC-3 | `comparison::hidden_tests_match_their_hash` |

The rules of the runs are proved by `run-notes.md` and the raw output in the ticket folder.

## Plan

Route: full, pinned by the agent: the spec is reviewed before the runs. Steps 1 to 4 have no test; the orchestrator does them, and
each ends with one commit `STP-82 step <n> <word>: …`. Step 5 has a stapel-builder for the test; the orchestrator
writes the report. No tag, so one stapel-reviewer for the code review.

1. Copies and trial (feeds AC-1; RR-1, RR-2, RR-2a, RR-3): build copy S, copy P and the trial copy, run the trial, write
   `first-message.md` and the start of `run-notes.md`.
2. Hidden tests (feeds AC-3; RR-7, RR-8): one agent writes them in `.stapel/scratch/`; commit `hidden-tests.sha256`.
3. The runs (feeds AC-1; RR-4 to RR-6, RR-9): the person runs S, then P; the times and events go into `run-notes.md`.
4. The numbers (feeds AC-1; RR-2b, RR-10): the search of the transcripts, the judge, the hidden tests, the CI commands, the mutation run; commit `s.diff`, `p.diff` and
   `raw/`.
5. The report (AC-1, AC-2, AC-3; tests `comparison::every_measure_has_one_row`,
   `comparison::every_cell_has_a_value_or_a_reason`, `comparison::hidden_tests_match_their_hash`): RED in
   `crates/stapel-cli/tests/comparison.rs`; GREEN adds `comparison.md` and `hidden-tests.spec.ts`.
6. The findings of code review round 1 (CR-1 to CR-5): run the open choices against both changes and correct `comparison.md` and
   `run-notes.md`. No test; one commit `STP-82 step 6 fix: …`.

## Review

Round 1 (stapel-reviewer): every number of the report agrees with its raw output. One MEDIUM finding, CR-1: the equal behaviour in the
open choices was read from the diffs and not run; step 6 ran it, and it holds. Four LOW findings on sources and dates, corrected
in step 6. Round 2: two LOW findings, corrected in the text of `comparison.md` and `run-notes.md`; one of them is a departure
from RR-7, which the report names.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 1 | 7 | 3 | 0 | defer 1, patch 10 |
| spec-review | 2 | external | 0 | 2 | 3 | 0 | no-change 1, patch 4 |
| code-review | 1 | reviewer | 0 | 1 | 4 | 0 | patch 5 |
| code-review | 2 | reviewer | 0 | 0 | 2 | 0 | patch 2 |
| code-review | merge:73294ef8 | reviewer | 0 | 0 | 1 | 0 | open 1 |
| criteria-review | c-111f26534834 | external | 0 | 0 | 1 | 0 | open 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | b9a5881 | 2026-12-28T18:25:40Z | pass 1 |
<!-- stapel:review:end -->

## Summary

The comparison is done: `comparison.md`. S took 5 minutes of the person and 2 dialogs, P none; both changes pass all 15 hidden tests and
every CI command, and do the same in the 8 open choices. S is far below the pilot (51 to 88 minutes, 11 permission dialogs) and still
above P. On this small bug stapel found no defect that the plain agent left in.

For the person to decide, not part of this ticket:

- TF-1: `stapel check` does not count a step whose test file already holds two tests with one name. It belongs to plan item 5.10.
- Whether a bug of this size needs the whole process: the base line for 6.8, the kind `bug`.
- SR1-11 (deferred): on the next bugs of 5.11 the order of the runs can change, P first.

Decided by the agent: the first start of S was not counted, because it got a shortened first message; the reasons are in
`run-notes.md`.
