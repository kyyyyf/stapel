# STP-83 — The kind refactor: a step with no RED and GREEN, proved by the suite before and after

## Description

Source: `docs/PLAN.md`, phase 5, item 5.15a (ledger 2026-12-22): the kind `refactor` in its simple form. It comes first of
item 5.15, because 5.15b to 5.15d are built as tickets of this kind.
Lane C: the spec was written while STP-82 ran. STP-82 changes no file of stapel, so no ticket waits for the other.

### Frame

**Problem.** A step of a ticket is proved by a test that fails at RED and passes at GREEN. A refactoring has no such test:
its promise is that nothing changes. Today `stapel check` refuses a ticket with no RED and GREEN commit, and an agent that must
have a RED writes an artificial test. `stapel next` takes a step as done after any commit `<KEY> step <n> <word>:`, but
nothing then proves that commit.

**Plan item:** 5.15a.

**Risk tags:** `guard` (a step without a failing test), `interface` (the Frame, a commit subject, `stapel check`, the agent
texts).

**Non-goals.** The full form of the kind (a candidate of phase 4); the kinds `bug` and `feature`; any refactoring of stapel
itself (5.15b to 5.15d); a new dialog; a faster suite.

**Promise (closed list).**

1. The kind. A line `**Kind:** refactor` in the Frame makes a refactor ticket. It is a part of the Contract, so only the
   person's `stapel ok` lets it in, out or changed.
2. The step. In a refactor ticket a Plan step marked `Refactor:` is built by commits `<KEY> step <n> refactor: <short>`, with no
   RED and no GREEN. A step without the mark needs RED and GREEN as today, so one ticket can hold both.
3. The old tests. A commit of a refactor ticket that changes or removes an old test, a test helper or a test data file
   says why in a line `history: <reason>`; without it `stapel check` fails. The check, the review
   pack and the report list the changed tests. The person is not asked.
4. The suite before and after. `stapel check` runs one suite at the start commit and at the checked one. Both must pass,
   and each test that passed before must pass after, except the tests that item 3 explains.
5. The agent texts. The brief, the skill, the builder and the reviewer cover refactor steps.

**Not promised.** A proof that behaviour no test covers stays the same; a judgment by the program whether a changed test
still means the same (the reviewer judges it); a change hidden in the conflict resolution of a merge; a test helper inside
`src/`; tests of another language than the runner's; a changed dependency under junit (both runs use the `node_modules` of
the working tree); a commit `refactor:` in a ticket without the kind (as today); a result line that a test breaks with its
own output; a test that passes only sometimes; a kept result written by hand, or made under other
environment variables; a reason for a test that a RED changes.

**Prior art.** STP-4 and STP-6 (the judgment of RED and GREEN), STP-35 (the levels, the step cache, and test-refactor steps
that had to land on `main`), STP-37 (the line `history:`), STP-63 (the ticket suite), STP-75 (the Contract), STP-81 (the reader
of the history). The ledger of 2026-11-20 on STP-35 shows the need. Mutation tools and
approval tests were considered for the full form and left out here.

**Size.** About 600 source and 1000 test lines; 12 Plan steps. Route: full, auto (risk tags).

<!-- stapel:places:begin -->
- places: 16 indexed, 0 unknown, 2 new, 4 not indexed
- new: crates/stapel-core/src/refactor.rs
- new: crates/stapel-cli/src/before.rs
- place: crates/stapel-core/src/contract.rs
- place: crates/stapel-core/src/steps.rs
- place: crates/stapel-core/src/outcomes.rs
- place: crates/stapel-core/src/rust_tests.rs
- place: crates/stapel-core/src/ts_tests.rs
- place: crates/stapel-core/src/records.rs
- place: crates/stapel-core/src/review.rs
- place: crates/stapel-core/src/report.rs
- place: crates/stapel-core/src/brief.rs
- place: crates/stapel-core/src/lib.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/src/next.rs
- place: crates/stapel-cli/src/lint.rs
- place: crates/stapel-cli/src/review.rs
- place: crates/stapel-cli/src/close.rs
- place: crates/stapel-cli/src/main.rs
- place: crates/stapel-cli/assets/skill.md
- place: crates/stapel-cli/assets/agents/builder.md
- place: crates/stapel-cli/assets/agents/reviewer.md
- place: crates/stapel-cli/assets/config/process-rules.toml
- radius: 53 dependent, 1 unit, 16 test, 105 system

```
unit crates/stapel-cli/src/table_props.rs
system crates/stapel-cli/tests/answer.rs
system crates/stapel-cli/tests/answer_permit.rs
system crates/stapel-cli/tests/attention.rs
system crates/stapel-cli/tests/brief.rs
system crates/stapel-cli/tests/brief_places.rs
system crates/stapel-cli/tests/build_permit.rs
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
system crates/stapel-cli/tests/check_queue.rs
system crates/stapel-cli/tests/check_spec.rs
system crates/stapel-cli/tests/check_target_change.rs
system crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
system crates/stapel-cli/tests/close_agent.rs
test crates/stapel-cli/tests/close_delta.rs
system crates/stapel-cli/tests/close_ledger.rs
system crates/stapel-cli/tests/close_report.rs
system crates/stapel-cli/tests/closed_pipe.rs
system crates/stapel-cli/tests/contract.rs
test crates/stapel-cli/tests/criteria_review.rs
system crates/stapel-cli/tests/decisions.rs
system crates/stapel-cli/tests/depends.rs
system crates/stapel-cli/tests/e2e_cargo.rs
system crates/stapel-cli/tests/export.rs
system crates/stapel-cli/tests/flow.rs
system crates/stapel-cli/tests/grammar_build.rs
system crates/stapel-cli/tests/guard_forms.rs
system crates/stapel-cli/tests/guard_programs.rs
```
- left out: 135 of 175 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-25: Decision (person): a refactor step that changes or removes an old test gives the reason in its commit; the
  check fails without it, and the reviewer and the report show the list. Rejected: to forbid each change, because 5.15d
  moves test helpers; to ask the person, because 3b-6 took such dialogs away.
- 2026-12-25: Decision (agent): 5.15 is split here as the plan says: this ticket is 5.15a only. 5.15b is the next ticket and
  the first one of this kind.
- 2026-12-25: Decision (agent): the reason is the line `history: <reason>` that exists, not a new word. It also covers a
  changed build input, so one line says why a commit of the ticket touches what proves it.
- 2026-12-25: Decision (agent): a refactor ticket may hold steps with RED and GREEN, because 5.15b names steps that change
  behaviour. The mark `Refactor:` stands in the Plan, so the spec review sees which steps have no failing test.
- 2026-12-25: Decision (agent): the kind is a part of the Contract. Rejected: a field of `state.json` or an option of
  `stapel new`, which the person does not read on the page.
- 2026-12-25: Decision (agent): names of passing tests are compared, not only counts. A test file that the split of a source file
  leaves out of the build is not run, and its text did not change; only the names show it.
- 2026-12-25: Decision (agent): the start commit is the newest merged commit of the base branch, else the base of the
  ticket. Rejected: `git merge-base` with the base branch, which gives the checked commit itself once the ticket is merged.
- 2026-12-25: Decision (agent): a passing run at the start commit is kept in the git folder and used again, because the
  suite takes about 12 minutes here. At the level `full` it runs anew, as the steps do.
- 2026-12-25: Decision (agent): a start commit whose suite fails stops the ticket. A suite that fails before proves
  nothing after.
- 2026-12-25: Decision (agent, SR1-3): a criterion that describes one line of output or one text keeps its forms together,
  and its test has a case for each form. The criteria that joined two behaviours are split (AC-27, AC-28).
- 2026-12-25: Decision (agent, SR1-7): the program does not judge whether a step rightly has the mark `Refactor:`. The spec
  review reads the mark first and the code reviewer again.
- 2026-12-25: Assumption (agent): a criterion of a refactor step names an existing test that guards the behaviour. So the
  ticket lint, the Kinds table and the brief need no exception.
- 2026-12-25: Decision (agent, SR2-2): a Reason does not lift the protection of a RED. Rejected: to lift it in a refactor
  ticket, because a helper changed after the GREEN can make a step test pass; 5.15d can move the helpers first.
- 2026-12-25: Decision (agent, SR2-3): the lint reads the tests from the text of the step, as for every step. A Marked step with
  no test there is a finding of the spec review, not of the lint, as today.
- 2026-12-25: Assumption (agent): a commit `refactor:` in a ticket without the kind stays as it is. STP-49 has one after a
  finished step, and a new refusal there would fail closed tickets.
- 2026-12-29: Decision (agent): the check record names the kind of the ticket in the field `ticket_kind`. AC-20 said `kind`,
  but that field is the journal kind of a record, always `check`, and readers depend on it.
- 2026-12-29: Decision (agent): a Marked step may have a label with a letter, as `4a`, because the Plan allows such labels for
  repairs.
- 2026-12-29: Decision (agent): in a mixed step the faulty commit is the first one that makes the mix, so the hook advises to amend
  it while it is `HEAD`.
- 2026-12-29: Decision (agent): the steps 12a to 12c repair what the orchestrator's own reading found after step 12. They
  widen nothing, so the ticket is not split.
- 2026-12-29: Decision (agent, CX1-1): an explained test is subtracted from the before run by count. The Run name has no package, so
  to leave out the whole name would hide the loss of another test with that name.
- 2026-12-29: Decision (agent, R1-2): both runs take the suite table and the test kinds of the checked commit. A ticket that adds or changes
  the table is then compared by one rule; the tests to choose from are still those of each commit.
- 2026-12-30: Decision (person, CR5): the number of ignored tests is kept with the result of the before run, so the record of a kept
  result is true. Rejected: a fixed 0.
- 2026-12-30: Decision (person, CR4): AC-2 has the exact rule of the kind line, as the term.
- 2026-12-30: Decision (agent, R2-1, CX3-1): a reason excuses at most as many results of a name as live tests of that name are gone from the
  sources. Rejected: a list of exceptions for each explained test; two reviews found a new hole in it each time. A `#[cfg]` counts only when
  the ticket adds it (CX4-1), so that a test such as one with `#[cfg(unix)]` can be removed with a reason. Not covered: a removed
  test that did not run before (not selected, not in the build, or off by its `#[cfg]`) can still hide the loss of another one with its name, and a test that is switched off by its
  `describe` or its module is called lost.
- 2026-12-30: Decision (person, CR17): the rule by count stays. A test that is removed with no reason beside an explained one of its name is
  not in the line `lost tests:`, but AC-7 fails the check and names it.
- 2026-12-30: Decision (person, CR9): an after run that does not pass has a criterion of its own, AC-30.
- 2026-12-29: Decision (agent, CX1-3): the label is the whole word `Kind`, so a line `**Kinds:**` or `**Kind of change:**` of another
  project is no kind line.

## Spec

Terms:

- **Refactor ticket**: a ticket whose Frame has the line `**Kind:** refactor`. A kind line starts with `**Kind` and then `:` or `*`.
- **Marked step**: a step of the Plan of a Refactor ticket whose text starts with `Refactor:` after its label, as in
  `1. Refactor: split it (AC-1; test a::b)`; it names a criterion as any step does.
- **Range**: the first-parent commits after the base of the ticket up to the checked commit, as today. A commit that a merge brings
  in is not in it; the merge itself is.
- **Base merge**: a merge with two parents whose second parent is in the local base branch.
- **Refactor commit**: a commit in the Range of a Refactor ticket with the subject `<KEY> step <n> refactor: <short>`. The first
  of ` RED: `, ` GREEN: ` and ` refactor: ` after the key decides what the commit is.
- **Refactor step**: a step label with one or more Refactor commits and no RED or GREEN commit.
- **Old test**: a test that the first parent of a commit has. Under cargo it is a test function of a `.rs` file, also in an inline module
  and with an attribute path that ends in `test`; under junit it is a test call of a test file. Its text has no
  comments and no difference in blanks.
- **Test support**: under cargo the text of a `.rs` file under `crates/*/tests/` without its tests, and each other file
  there; under junit the text of a test file without its test calls, and each other file that matches a test glob.
- **Changed old test**: an Old test that a commit changes or removes. The commit is compared as a whole: a test with the
  same name and text in another file that the commit changes is a moved test and no Changed old test. Test support is a Changed old test
  too when the commit changes or removes it; a file that the commit adds, or renames with the same content, is not.
- **Reason**: the text of the line `history: ` of the commit message, else `spec change` when the message holds
  `spec change:`. A RED has the Reason `RED`.
- **Start commit**: the second parent of the newest Base merge in the Range, else the base in
  `state.json`, else the first parent of the oldest commit of the ticket.
- **Before run** and **after run**: the suite run of `stapel check` at the Start commit and at the checked commit.
- **Run name**: the part of a libtest name after its last `::`, of a doc test the same part of its item without the line
  number; under junit the name of the test case.
- **Lost test**: a Run name with more passing results in the before run than in the after run plus its Explained number.
- **Explained number** of a Run name: how many tests of that name are changed or removed with their reason under item 3 of the
  Promise, but at most the number by which its live tests in the files that differ between the Start commit and the checked commit
  went down. A test with `#[ignore]` is not live, under junit one with `.skip` or `.todo`. Of the tests of a name with
  `#[cfg]`, those at the checked commit that are more than at the Start commit are not live; all others are.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN the line `**Kind:** refactor` is added to a confirmed Frame, removed or changed THE Contract waits with the fact `contract: kind changed since confirmed`, and the guard denies code until `stapel ok`. | `contract::kind_is_a_contract_part` |
| AC-2 | IF the Frame has a kind line (`**Kind` and then `:` or `*`) whose value, up to a blank line or the next line that starts with `**`, is not `refactor`, or two such lines, THEN `stapel next` names `write-section Description` with `contract: kind unknown: <value>` or `contract: kind stands twice`, and `stapel check` exits 2 with the same text, whether `[process] dialogs` is `all`, `close` or `spec`. | `contract::unknown_kind`, `contract::other_words_are_no_kind`, `contract::kind_ends_at_its_line`, `contract::kind_is_read_at_its_line`, `contract::kind_before_a_label_is_read` |
| AC-3 | WHEN a Marked step, also one with a letter as `4a`, has Refactor commits THE commands `stapel check` and `stapel check --history` print `step <n>: refactor`, start no run for that step, and count it as passing; a ticket with Refactor steps only is no longer refused with `no step commits`. | `refactor::step_without_red_and_green`, `refactor::lettered_step_is_marked`, `refactor::refactor_step_starts_no_run` |
| AC-4 | IF a Refactor step is not marked in the Plan THEN its outcome is `not-refactor: the Plan does not mark step <n> with Refactor:`, the check fails, and `stapel next` names `fix-history`. | `refactor::only_a_marked_step` |
| AC-5 | IF a step label has a Refactor commit and a RED or GREEN commit THEN its outcome is `mixed: <a> refactor, <b> RED and <c> GREEN commits`, also when the step is not marked, and the check fails. | `refactor::mixed_step` |
| AC-6 | WHEN a Refactor step has no fault THE command `stapel next` takes it as done and names the next open step; a Marked step with no commit is `build-step`. | `refactor::next_goes_on` |
| AC-7 | IF a commit of a Refactor ticket has a Changed old test and no Reason THEN both check commands print `old tests: fail: <sha> changes <names>; add a line history: <reason>` and fail, and `stapel next` names `fix-history`. | `refactor::changed_old_test_needs_a_reason` |
| AC-8 | WHEN each commit with a Changed old test has a Reason THE commands print `old tests: <n> changed` and one line `  <path>::<name> by <sha>: <reason>` for each, `<path>` alone for Test support, at most 20 and then `  and <m> more`; with none they print `old tests: unchanged`. | `refactor::reasons_are_listed` |
| AC-9 | WHEN a commit moves an Old test with the same name and text to another file, renames a file, or changes only comments and blanks of a test THE judgment finds no Changed old test there. | `refactor::moved_test_is_unchanged` |
| AC-10 | THE judgment of the old tests reads each commit of the Range, whatever its subject; a Base merge is not judged, another merge is judged against its first parent, and a RED needs no line. The number of `git` processes does not grow with the changed files. | `refactor::red_and_base_merge`, `history_speed::old_tests_start_few` |
| AC-11 | WHEN the runner is `junit` THE rules of AC-7 to AC-10 hold for test calls and for files that match a test glob. | `refactor::junit_old_tests` |
| AC-12 | WHEN a commit of a Refactor ticket has the fault of AC-4, AC-5 or AC-7 THE hook `post-tool-use` reports it at that commit with the advice to amend it; in a mix that is the first commit that makes it. | `hook_post::refactor_faults`, `hook_post::mix_made_at_head` |
| AC-13 | WHEN a ticket with a Refactor step is checked at the level `head` or `full` THE before run has the same command, exclusions and selection rules (those of the checked commit) as the after run, selects among the tests of its own commit, and comes first; the check prints `suite before: <outcome>: <detail> at <sha>`; at the level `steps` it prints `suite before: skipped: level steps`. | `refactor_suite::before_and_after`, `refactor_suite::members_at_the_start`, `refactor_suite::rules_of_the_checked_commit` |
| AC-14 | IF the before run does not pass (the time limit holds for both runs together), or there is no Start commit, THEN the check prints the line that the table of causes gives, then `lost tests: not compared`, and fails. | `refactor_suite::before_must_pass`, `refactor_suite::one_limit_for_both_runs` |
| AC-15 | WHEN both runs pass THE check compares the Run names; with no Lost test it prints `lost tests: none`; IF there is one THEN it prints `lost tests: <names>`, at most 20 and then `and <m> more`, and fails. | `refactor_suite::lost_test` |
| AC-16 | WHEN a Run name has fewer passing results in the after run THE check does not call it lost as far as its Explained number goes, and an ignored test of the before run is not lost; another test with the same Run name that is gone is lost. | `refactor_suite::explained_names`, `refactor_suite::explained_by_count`, `refactor_suite::edited_test_hides_nothing`, `refactor_suite::live_tests_decide`, `refactor_suite::platform_test_is_removed` |
| AC-17 | WHEN a before run passed on this machine, for any ticket, THE check at the level `head` uses its result again for the same Start commit, suite command, selection, exclusions, toolchain and version of stapel, and prints `suite before: cached: <n> passed at <sha>`; at `full`, or when one of these differs, the before run starts. | `refactor_suite::before_is_kept`, `refactor_suite::kept_key`, `refactor_suite::kept_key_parts` |
| AC-18 | WHEN the Range has a Base merge THE Start commit is the merged commit, for a closed ticket too, and a test that the base branch removed is not lost. | `refactor_suite::base_merge_moves_the_start` |
| AC-19 | WHEN the runner is `junit` THE before run, the Lost tests and the kept result work as under cargo. | `refactor_suite::junit_before_and_after` |
| AC-20 | THE check record of a Refactor ticket has `ticket_kind` with the value `refactor`, `before` (`commit`, `outcome`, `passed`, `failed`, `ignored`, `cached`), `lost` and `old_tests`; its field `kind` stays `check`. `commit` is null when no before run was made; a kept result has the counts of its run. | `refactor_suite::record_fields`, `refactor_suite::record_names_the_kind`, `refactor_suite::record_without_a_run`, `refactor_suite::kept_ignored_count` |
| AC-21 | WHILE a ticket has no `**Kind` line THE output, the record and the number of suite runs of `stapel check` stay as today, also with a commit `refactor:`. | `refactor::ordinary_ticket_as_before`, `refactor::ordinary_ticket_has_no_new_line` |
| AC-22 | WHEN `stapel brief` prints a Marked step THE header has the line `kind: refactor`; a Marked step that names no criterion is refused as today, and the brief of any other step stays as today. | `brief::refactor_step` |
| AC-23 | WHEN a Refactor step has its commit THE command `stapel lint` checks that the tests which the step names exist, as for a step with a GREEN. | `lint::refactor_step_is_built` |
| AC-24 | WHEN `stapel review start --round N` writes the pack of a Refactor ticket THE pack has a section `## Changed old tests` with all lines of AC-8, or `none`, and `no reason` in the place of a Reason that is not there; the pack of another ticket stays as today. | `review::pack_lists_old_tests`, `review::pack_marks_a_missing_reason` |
| AC-25 | WHEN a Refactor ticket closes with a report THE `report.md` has a section `## Changed old tests` with the same lines, or `none`. | `close_report::lists_old_tests` |
| AC-26 | THE installed skill says when a ticket is of this kind, how a step is marked, that its text names a criterion and an existing test, and that steps which move test helpers come before a RED; the builder text says to make one or more Refactor commits, to run the step's tests before and after, and to write `history:` for a Changed old test; the reviewer text says to judge each entry of `## Changed old tests`. | `init_process::refactor_texts` |
| AC-27 | WHEN the Frame has the `**Kind` line THE criteria pack has a part `### kind` with it; without the line the pack and the Criteria round stay as today. | `contract::pack_shows_the_kind` |
| AC-28 | IF the before run, the Lost tests or the old tests fail beside the pyramid guard THEN `stapel next` names `fix-check` or `fix-history`, not `accept-pyramid`. | `refactor_suite::not_only_the_pyramid` |
| AC-29 | IF a commit after the RED of a RED and GREEN step changes a test helper or a data file that this RED protects THEN that step fails with `tests-changed` as today, also when the commit is a Refactor commit with a Reason. | `refactor::red_helper_stays_protected` |
| AC-30 | IF the before run passes and the after run does not, or the output of the after run reaches its limit and is cut, THEN the check prints `lost tests: not compared` and fails. | `refactor_suite::after_must_pass` |

The first line of the before run for each cause (AC-14); the words after the outcome are those of the after run today:

| Cause | Line |
|---|---|
| a test fails | `suite before: fail: <p> passed, <f> failed, <i> ignored at <sha>` |
| the build fails | `suite before: fail: 0 passed, 0 failed, 0 ignored; the workspace does not compile at <sha>` |
| old lock file | `suite before: unverified: Cargo.lock is out of date at <sha>` |
| time limit | `suite before: unverified: <the text of the limit today> at <sha>` |
| output cut | `suite before: unverified: the output was cut at <sha>` |
| no Start commit | `suite before: unverified: no start commit` |

### Guarantees

- **Promised:** item 1 by AC-1, AC-2 and AC-27; item 2 by AC-3 to AC-6, AC-12 and AC-29; item 3 by AC-7 to AC-12, AC-24 and AC-25; item 4
  by AC-13 to AC-20, AC-28 and AC-30; item 5 by AC-22, AC-23 and AC-26. Other tickets by AC-21.
  Unchanged: the judgment of RED and GREEN steps, also in a Refactor ticket: a Reason lifts the protection of a helper as little as today (AC-29), so the
  steps that move helpers come before the RED that uses them; a changed build input blocks the suite unless its commit has a `history:` line, as today.
- **Not promised:** the Frame's list.
- **After the merge:** `stapel init` must run once in each project for the new agent texts. `docs/PLAN.md` then says that
  5.15b to 5.15d are tickets of this kind.

## Test plan

New test files `crates/stapel-cli/tests/refactor.rs` (the history) and `crates/stapel-cli/tests/refactor_suite.rs` (the
runs); the other tests go into `contract.rs`, `hook_post.rs`, `brief.rs`, `lint.rs`, `review.rs`, `close_report.rs` and `init_process.rs`
of the same folder. The fixtures are temporary git repositories; the runs use the fake cargo of `tests/common` and, under
junit, the fake runner of `check_junit.rs`, so no real build starts. Light tests through `stapel cargo` with `-j 4` and
`--test-threads=4`: the targets of these files, and `check`, `check_history`, `check_history_reason`, `check_junit`, `check_cache`,
`check_levels`, `check_failing`, `suites`, `next`, `next_points`, `pyramid_accept`, `criteria_review`, `history_speed`, `hook_session` and
`close_agent` in the steps that change their code. Before each GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the
private-data test).

No old test changes: the golden files of the packs, the check and the report are those of tickets without the kind.

| Category | Cases | Tests |
|---|---|---|
| Kind in the Contract | the line added, removed and changed after `stapel ok`; the guard on a code file | `contract::kind_is_a_contract_part` |
| Kind in the pack | with and without the line; the round of a ticket without it | `contract::pack_shows_the_kind` |
| Unknown kind | `bug`, `Refactor`, an empty value, `refactor` with more words, two lines, a line inside a code fence (no kind), a line outside the Frame (no kind); the levels `all`, `close` and `spec` | `contract::unknown_kind` |
| Other words | `**Kinds:** x` and `**Kind of change:** cleanup` (no kind line, and they end no part) | `contract::other_words_are_no_kind` |
| End of the kind | the line and then: plain text after a blank line; an unknown label such as `**Reviewers:**`; the forms `**Kind**: bug` and `**Kind** bug` (refused) | `contract::kind_ends_at_its_line` |
| No run | a Marked step with its commit at the level `steps`: no test run starts | `refactor::refactor_step_starts_no_run` |
| Refactor step | one and two Refactor commits; only Refactor steps; both sorts of step in one ticket; `--history`, `--level steps` and `head` | `refactor::step_without_red_and_green` |
| Mark | no mark; `refactor:` in lower case (no mark); the label not in the Plan (the fact of today) | `refactor::only_a_marked_step` |
| Mixed | a Refactor commit after a GREEN, in a marked and in an unmarked step; a RED after a Refactor commit | `refactor::mixed_step` |
| Protected helper | a helper and a golden file of an earlier RED, each changed by a Refactor commit with a Reason (`tests-changed`); the same helper moved before the RED (passes) | `refactor::red_helper_stays_protected` |
| Next | the Marked step first, in the middle and last; the point `step` of `[check]` | `refactor::next_goes_on` |
| No Reason | a changed test, a removed test, a removed file, `#[ignore]` added, a test in an inline module of `src/`, a helper, a golden file, a changed file mode, an empty `history:` line; the same change in a commit `step 1 cleanup:` and in a commit with no step | `refactor::changed_old_test_needs_a_reason` |
| Reasons | none; 1, 20 and 21 changed tests; two commits that change one test; `spec change:`; a RED | `refactor::reasons_are_listed` |
| Moved | a test moved to another file, into an inline module, and to another crate; one of two equal tests removed (changed); a renamed golden file; a renamed and changed one (changed); comments only | `refactor::moved_test_is_unchanged` |
| RED and merge | a RED that changes an old test; a merge of the base branch that brings a commit with a changed test and no `history:` line (no fault); a merge of another branch that brings one (judged) | `refactor::red_and_base_merge` |
| junit | a changed, removed and moved test call; a changed comment and changed blanks in one (no change); changed blanks in a string (changed); a changed helper file and snapshot under a test glob | `refactor::junit_old_tests` |
| Hook | the three faults at `HEAD` and below it | `hook_post::refactor_faults` |
| Mix at HEAD | a RED and a GREEN after a Refactor commit, each at `HEAD` (amend); a Refactor commit after a GREEN at `HEAD` (amend); a later commit of the step after the mix (no amend) | `hook_post::mix_made_at_head` |
| Lettered step | `4a. Refactor:` with its commit; `4a` without the mark (`not-refactor`); the mark of `4` alone does not count for `4a` | `refactor::lettered_step_is_marked` |
| Few processes | the number of `git` processes of `check --history` with 1 and with 40 changed test files in one commit, and with 2 and 20 commits | `history_speed::old_tests_start_few` |
| Runs | the arguments and the order of both runs; `suite_exclude`; the level `steps`; no Refactor commit yet (no before run) | `refactor_suite::before_and_after` |
| Members | a ticket suite whose members differ at the two commits | `refactor_suite::members_at_the_start` |
| Rules | the ticket adds the suite table; removes it; changes its levels: no test is called lost | `refactor_suite::rules_of_the_checked_commit` |
| Before | a failing test, a build that fails, an old lock file, the time limit, a ticket whose first commit is the root commit | `refactor_suite::before_must_pass` |
| One limit | each run alone is inside the limit, both together are not | `refactor_suite::one_limit_for_both_runs` |
| Lost | a test that no longer builds in; one of two results with the same Run name; 21 names; a doc test whose line moved (not lost) | `refactor_suite::lost_test` |
| After | a failing test, a build that fails and an output that is cut, each in the after run only | `refactor_suite::after_must_pass` |
| Explained | a removed test with a Reason; a renamed test with a Reason; an ignored test | `refactor_suite::explained_names` |
| Explained by count | two tests with one Run name in two packages: one renamed with a Reason and the other gone (lost); the other still there (not lost); one test changed in two commits and another of the name gone (lost) | `refactor_suite::explained_by_count` |
| Edited | two tests with one Run name: one edited with a Reason and still there, the other gone (lost); one switched off with a Reason, the other there (not lost); the same under junit | `refactor_suite::edited_test_hides_nothing` |
| Live tests | two tests with one Run name, the second gone with no word (lost), and the first: ignored before the ticket and removed with a Reason; edited and moved to another file, and to another module of its file; added by the ticket and removed with a Reason; given `#[cfg_attr(miri, ignore)]`. The first given `#[cfg(any())]`, and under junit `.todo`, with the second still there (not lost) | `refactor_suite::live_tests_decide` |
| Platform test | a test with `#[cfg(unix)]` that is removed with a Reason (not lost); edited and moved to another file beside another test of its name that is gone (lost) | `refactor_suite::platform_test_is_removed` |
| Kept result | a second check; another exclusion; `full`; a cut or missing file (runs); a failing before run (not kept) | `refactor_suite::before_is_kept` |
| Key | another Start commit; another toolchain; a second ticket with the same Start commit (used). Another version of stapel has no test: one binary has one version | `refactor_suite::kept_key` |
| Parts of the key | at one Start commit: another selection of the ticket suite; another command under junit (each runs anew) | `refactor_suite::kept_key_parts` |
| Merge | no merge, one and two merges of the base branch; a closed ticket that is merged into the base branch | `refactor_suite::base_merge_moves_the_start` |
| junit runs | both pass; a lost test case; the kept result | `refactor_suite::junit_before_and_after` |
| Record | each field, of a pass, a fail and a kept result | `refactor_suite::record_fields` |
| Kind in the record | a pass, a fail, no Refactor commit yet; a ticket without the kind (no field) | `refactor_suite::record_names_the_kind` |
| Record without a run | no Start commit; the level `steps` | `refactor_suite::record_without_a_run` |
| Kept counts | a before run with one ignored test, then the kept result (1 both times); a kept file of the old form (runs anew) | `refactor_suite::kept_ignored_count` |
| Pyramid | the pyramid is worse and: the before run fails; a test is lost; an old test has no reason; none of these (`accept-pyramid`) | `refactor_suite::not_only_the_pyramid` |
| Ordinary output | the check of a ticket without the kind: no line `step 1: refactor`, `old tests:`, `suite before:` or `lost tests:`, and no field `ticket_kind`, `before`, `lost` or `old_tests` | `refactor::ordinary_ticket_has_no_new_line` |
| Kind is read | the pack shows the kind `refactor` when a label, a blank line and text follow it | `contract::kind_is_read_at_its_line` |
| Kind before a label | the pack shows the kind `refactor` when a label is on the next line | `contract::kind_before_a_label_is_read` |
| Ordinary ticket | a RED and GREEN step and a commit `step 1 refactor:` after it: one suite run, no new line and no new field | `refactor::ordinary_ticket_as_before`, `refactor::ordinary_ticket_has_no_new_line` |
| Brief | a Marked step; a Marked step with no criterion (refused); another step of the same ticket; the mark in a ticket without the kind | `brief::refactor_step` |
| Lint | a Refactor step that names a missing and an existing test, before and after its commit | `lint::refactor_step_is_built` |
| Pack | two changed tests in two commits; none; a ticket without the kind | `review::pack_lists_old_tests` |
| Pack without a Reason | a commit with no Reason beside one with a Reason | `review::pack_marks_a_missing_reason` |
| Report | two changed tests; none; a ticket without the kind | `close_report::lists_old_tests` |
| Texts | the sentences of each text; the installed files of this repository | `init_process::refactor_texts` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `contract::kind_is_a_contract_part`, `contract::unknown_kind`, `refactor::step_without_red_and_green`, `refactor::only_a_marked_step`, `refactor::mixed_step`, `refactor::next_goes_on`, `refactor::changed_old_test_needs_a_reason`, `refactor::reasons_are_listed`, `refactor::moved_test_is_unchanged`, `refactor::red_and_base_merge`, `refactor::junit_old_tests`, `hook_post::refactor_faults`, `refactor_suite::before_and_after`, `refactor_suite::before_must_pass`, `refactor_suite::lost_test`, `refactor_suite::explained_names`, `refactor_suite::before_is_kept`, `refactor_suite::base_merge_moves_the_start`, `refactor_suite::junit_before_and_after`, `refactor_suite::record_fields`, `refactor_suite::not_only_the_pyramid`, `contract::pack_shows_the_kind`, `refactor::ordinary_ticket_as_before`, `refactor::red_helper_stays_protected`, `brief::refactor_step`, `lint::refactor_step_is_built`, `review::pack_lists_old_tests`, `close_report::lists_old_tests`, `init_process::refactor_texts`, `refactor::lettered_step_is_marked`, `hook_post::mix_made_at_head`, `refactor_suite::record_names_the_kind`, `history_speed::old_tests_start_few`, `refactor_suite::members_at_the_start`, `refactor_suite::kept_key`, `contract::other_words_are_no_kind`, `refactor_suite::rules_of_the_checked_commit`, `refactor_suite::one_limit_for_both_runs`, `refactor_suite::explained_by_count`, `refactor_suite::record_without_a_run`, `review::pack_marks_a_missing_reason`, `refactor_suite::kept_ignored_count`, `refactor_suite::after_must_pass`, `refactor_suite::edited_test_hides_nothing`, `refactor_suite::kept_key_parts`, `contract::kind_ends_at_its_line`, `refactor::refactor_step_starts_no_run`, `refactor_suite::live_tests_decide`, `refactor::ordinary_ticket_has_no_new_line`, `contract::kind_is_read_at_its_line`, `refactor_suite::platform_test_is_removed`, `contract::kind_before_a_label_is_read` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `**Kind:**` line | one word | 0 / 1 line in the Frame | an empty value: refused | another word, more words or two lines: refused | exact, lower case; blanks around it do not count | `contract::unknown_kind` |
| Mark `Refactor:` | text at the start of a Plan step | — | no mark: RED and GREEN | another case: no mark | exact | `refactor::only_a_marked_step` |
| Subject of a commit | text | — | as today | another word: no Refactor commit | ` refactor: ` exact | `refactor::step_without_red_and_green` |
| `history:` line | text | 1 character / shown up to 200 | no Reason | another case: no Reason | the first line that has a text | `refactor::changed_old_test_needs_a_reason` |
| Test file at a commit | text | 0 / not bounded | no test | not UTF-8: compared as Test support, by bytes | words of the code, without comments and blanks | `refactor::changed_old_test_needs_a_reason`, `refactor::moved_test_is_unchanged` |
| Output of a suite run | text | 0 / the limit of today | no passing name | output that was cut: `unverified` | one line for each test | `refactor_suite::before_must_pass`, `refactor_suite::lost_test` |
| Kept result | text file in the git folder | 1 / not bounded names | runs anew | cut or changed: runs anew | the hash in its first line | `refactor_suite::before_is_kept` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | history shape: merge commits | a Base merge moves the Start commit; another merge, one with three parents too, is judged by its first parent | `refactor::red_and_base_merge`, `refactor_suite::base_merge_moves_the_start` |
| git | history shape: rebased, squashed, amended | read anew at each run from the base in `state.json`, which a rebase does not move: the commits of the base branch are then in the Range (not promised); the kept result belongs to a commit id | `refactor_suite::before_is_kept` |
| git | shallow clone | refused as today | not promised |
| git | object format; detached HEAD; linked worktrees | as today; the kept result is in the common git folder, for all worktrees | not promised |
| git | submodules | a changed submodule under the tests folder is Test support | not promised |
| git | renames; paths with spaces, newlines or non-UTF-8 bytes | renames as `git diff -M` finds them; paths as today | `refactor::moved_test_is_unchanged` |
| git | commit messages with control bytes | shown with blanks in their place, as today | not promised |
| git | dirty tree | refused as today | not promised |
| git | configuration, hooks, GIT_* environment | as today | not promised |
| cargo | several packages; another package name | the Run name has no package, so a test may move between crates | `refactor::moved_test_is_unchanged` |
| cargo | custom targets | a target that is taken out loses its tests | `refactor_suite::lost_test` |
| cargo | configuration, environment | as today; the toolchain is a part of the key of the kept result, the environment is not; the files of the repository belong to the Start commit | `refactor_suite::before_is_kept` |
| cargo | `Cargo.lock` out of date at the Start commit | `unverified`, the check fails | `refactor_suite::before_must_pass` |
| cargo | build scripts, `include!` | a changed build input needs a `history:` line, as today | not promised |
| cargo | output of libtest | the reader of the ticket suite; an ignored test is no passing one | `refactor_suite::explained_names` |
| claude-code | tool call succeeded | the hook after a commit, as today | `hook_post::refactor_faults` |
| claude-code | permission mode, environment, transcripts, settings | not read by this ticket | not promised |
| scip-indexer | every dimension | not started | not promised |
| os | file permissions: the kept result cannot be written | a warning; the check goes on | `refactor_suite::before_is_kept` |
| os | processes: the time limit | the limit of `[check]` holds for both runs together | `refactor_suite::one_limit_for_both_runs` |
| os | case-insensitive names; symlinks; clock; time zones; WSL | as today | not promised |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| writes `**Kind:** refactor` into a confirmed ticket to skip a RED | the Contract waits, the guard denies code | `contract::kind_is_a_contract_part` |
| commits a behaviour step of a refactor ticket as `refactor:` | `not-refactor`, the check fails | `refactor::only_a_marked_step` |
| marks a behaviour step as `Refactor:` in the Plan after the spec review | the program passes it; the code reviewer reads the Plan and the diff | `init_process::refactor_texts` |
| changes the expected value of an old test so that it passes | fails without a reason; with one, the reviewer sees the test in the pack | `refactor::changed_old_test_needs_a_reason`, `review::pack_lists_old_tests` |
| updates a golden file in a commit `cleanup:` | fails without a reason | `refactor::changed_old_test_needs_a_reason` |
| adds `#[ignore]` to a failing test | fails without a reason | `refactor::changed_old_test_needs_a_reason` |
| forgets the `mod` line of a moved test module | the test is lost, the check fails | `refactor_suite::lost_test` |
| accepts the pyramid while the before run fails | `accept-pyramid` is not offered | `refactor_suite::not_only_the_pyramid` |

**Review Focus:** two tests with the same name and one of them removed (`refactor::moved_test_is_unchanged`); a doc test whose
line number moves (`refactor_suite::lost_test`); a ticket suite that selects other tests at the Start commit
(`refactor_suite::members_at_the_start`); a closed ticket that is already in the base branch
(`refactor_suite::base_merge_moves_the_start`); a RED and GREEN step beside a Refactor step that changes its helper
(`refactor::red_helper_stays_protected`).

**Author self-check.** Done on 2026-12-25, and again after spec review rounds 1 and 2: each promise item maps to criteria in Guarantees, each criterion to a test in the Test
plan, the Proof and the Plan.

## Design

### Facts read in the code

- `closes_step` in `crates/stapel-core/src/next.rs` takes a step with any word commit as done; `stapel check` refuses when no
  RED or GREEN exists (`no_steps` in `crates/stapel-cli/src/check.rs`).
- `parse_subject` in `crates/stapel-core/src/steps.rs` is the one reader of subjects; `Marker` is matched in `steps.rs`,
  `outcomes.rs`, `build_inputs.rs`, `check.rs` and `next.rs`.
- `Runner::suite` checks out `self.head` and reads the members from the copy; a build input changed by a commit with no
  `history:` line makes the suite `unverified` before any run.
- `pyramid_only` in `crates/stapel-core/src/records.rs` lists the parts that must pass; a part it does not know would be
  hidden by `accept-pyramid`.
- `test_functions` reads no inline module; the scan behind `test_details` does.

### Shape

- `crates/stapel-core/src/refactor.rs` (new): the kind of a Description, the marks of a Plan, the Changed old tests of a
  range and the Start commit. The Changed old tests of a commit are the multiset of (name, text) of the tests in the files it changes, before
  minus after, and the Test support by path. As built, it reads through `parent_and_changes`, `plain_changes` and `blob` of
  `crates/stapel-core/src/git_read.rs`, each with the plain `git` call as the fallback, so the number of `git` processes does not grow
  with the files. A rename of `git` is taken apart into a removal and an addition before the comparison.
- `crates/stapel-core/src/contract.rs`: `kind` is one more optional part, with its label among the Frame labels. The pack
  and the Contract text name it only when it is there, so the Criteria rounds of other tickets stay.
- `crates/stapel-core/src/steps.rs`: `Marker::Refactor`. `step_commits` takes the kind of the ticket and gives Refactor commits only
  for a Refactor ticket, so every other ticket keeps its steps.
- `crates/stapel-core/src/outcomes.rs`: a label with a Refactor commit gets `refactor`, `mixed` or `not-refactor` before
  the RED and GREEN rules; `passing` takes `refactor`. The faulty commit of a mix is the first one that makes it.
- `crates/stapel-core/src/rust_tests.rs`: one function more, the name and the text of each test, inline modules too.
- `crates/stapel-core/src/ts_tests.rs`: `test_calls` gives the text as written, with comments and blanks; one function more
  gives the name and the words of each test call, and the words of the rest of the file. `test_calls` itself stays, because
  the RED and GREEN rules use it.
- `crates/stapel-cli/src/before.rs` (new): the before run, the Run names, the Lost tests and the kept result in
  `<git common dir>/stapel/before/`. The first line of a kept file is the hash of the key, the number of ignored tests and the names. `check.rs`
  starts the run (`before_suite`), reads the suite table and the test kinds at the checked commit, builds the key and prints the lines; the rules are in `before.rs`, because 5.15c splits `check.rs`.
- `crates/stapel-cli/src/check.rs`: `Runner::suite` takes the commit and gives the passing names back; the before run comes
  after the steps and before the after run. The history report carries the Changed old tests for `next.rs` and the hook. An after run that fails, or whose output is cut, gives
  `lost tests: not compared`, and the check fails.
- `crates/stapel-core/src/refactor.rs` gives the Explained number (`OldTests::explained`) from one difference of the Start commit and the
  checked commit; `check.rs` asks for it only when both runs passed.
- `crates/stapel-core/src/records.rs`: `pyramid_only` also asks for a passing `before`, no `lost` and no failing `old_tests`.
  The record has `old_tests` as `changed` and `unexplained`, and no `lost` when nothing was compared.
- `crates/stapel-core/src/review.rs` and `crates/stapel-core/src/report.rs` get the lines as an argument. `brief.rs` asks
  `refactor.rs` for the mark; `lint.rs` and `next.rs` take a step with a Refactor commit as built. `process-rules.toml` did not change: a
  test holds the closed list of its rules, and no criterion needs a new one.

Cost: the first check of a Refactor ticket runs the suite twice, here about 12 minutes more; later checks use the kept
result until the base branch is merged again. A fresh clone in CI has no kept result and always runs both.

Rejected: a comparison of the two trees only, which loses who changed a test and why; a run of the old test files on the new
code, because the tests that did not change are the same files; counts in place of names (see Decisions).

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `contract::kind_is_a_contract_part` |
| AC-2 | `contract::unknown_kind`, `contract::other_words_are_no_kind`, `contract::kind_ends_at_its_line`, `contract::kind_is_read_at_its_line`, `contract::kind_before_a_label_is_read` |
| AC-3 | `refactor::step_without_red_and_green`, `refactor::lettered_step_is_marked`, `refactor::refactor_step_starts_no_run` |
| AC-4 | `refactor::only_a_marked_step` |
| AC-5 | `refactor::mixed_step` |
| AC-6 | `refactor::next_goes_on` |
| AC-7 | `refactor::changed_old_test_needs_a_reason` |
| AC-8 | `refactor::reasons_are_listed` |
| AC-9 | `refactor::moved_test_is_unchanged` |
| AC-10 | `refactor::red_and_base_merge`, `history_speed::old_tests_start_few` |
| AC-11 | `refactor::junit_old_tests` |
| AC-12 | `hook_post::refactor_faults`, `hook_post::mix_made_at_head` |
| AC-13 | `refactor_suite::before_and_after`, `refactor_suite::members_at_the_start`, `refactor_suite::rules_of_the_checked_commit` |
| AC-14 | `refactor_suite::before_must_pass`, `refactor_suite::one_limit_for_both_runs` |
| AC-15 | `refactor_suite::lost_test` |
| AC-16 | `refactor_suite::explained_names`, `refactor_suite::explained_by_count`, `refactor_suite::edited_test_hides_nothing`, `refactor_suite::live_tests_decide`, `refactor_suite::platform_test_is_removed` |
| AC-17 | `refactor_suite::before_is_kept`, `refactor_suite::kept_key`, `refactor_suite::kept_key_parts` |
| AC-18 | `refactor_suite::base_merge_moves_the_start` |
| AC-19 | `refactor_suite::junit_before_and_after` |
| AC-20 | `refactor_suite::record_fields`, `refactor_suite::record_names_the_kind`, `refactor_suite::record_without_a_run`, `refactor_suite::kept_ignored_count` |
| AC-21 | `refactor::ordinary_ticket_as_before`, `refactor::ordinary_ticket_has_no_new_line` |
| AC-22 | `brief::refactor_step` |
| AC-23 | `lint::refactor_step_is_built` |
| AC-24 | `review::pack_lists_old_tests`, `review::pack_marks_a_missing_reason` |
| AC-25 | `close_report::lists_old_tests` |
| AC-26 | `init_process::refactor_texts` |
| AC-27 | `contract::pack_shows_the_kind` |
| AC-28 | `refactor_suite::not_only_the_pyramid` |
| AC-29 | `refactor::red_helper_stays_protected` |
| AC-30 | `refactor_suite::after_must_pass` |

Before code review, on a copy of this repository: a small refactor ticket that moves one function between two source files is
taken through `stapel check --level head` with the real cargo, once as it is and once with a test module left out. The
Review gives the output and the time of both runs.

## Plan

Route: full (tags `guard`, `interface`), auto.

1. The kind in the Contract (AC-1, AC-2, AC-27; tests `contract::kind_is_a_contract_part`, `contract::unknown_kind`,
   `contract::pack_shows_the_kind`): RED in
   `crates/stapel-cli/tests/contract.rs`; GREEN in `crates/stapel-core/src/contract.rs`,
   `crates/stapel-core/src/refactor.rs`, `crates/stapel-core/src/lib.rs` and `crates/stapel-cli/src/check.rs`.
2. The Refactor step (AC-3, AC-4, AC-5; tests `refactor::step_without_red_and_green`, `refactor::only_a_marked_step`,
   `refactor::mixed_step`): RED in `crates/stapel-cli/tests/refactor.rs`; GREEN in `crates/stapel-core/src/steps.rs`,
   `crates/stapel-core/src/outcomes.rs`, `crates/stapel-core/src/refactor.rs` and `crates/stapel-cli/src/check.rs`. After
   the GREEN, a coverage commit `step 2 coverage:` adds only `refactor::ordinary_ticket_as_before` (AC-21), which passes
   before the code too.
3. The next action and the lint (AC-6, AC-23; tests `refactor::next_goes_on`, `lint::refactor_step_is_built`): RED in
   `crates/stapel-cli/tests/refactor.rs` and `crates/stapel-cli/tests/lint.rs`; GREEN in `crates/stapel-cli/src/next.rs`
   and `crates/stapel-cli/src/lint.rs`. After the GREEN, a coverage commit `step 3 coverage:` adds only
   `refactor::red_helper_stays_protected` (AC-29), which passes before the code of the step too.
4. The old tests under cargo (AC-7, AC-8; tests `refactor::changed_old_test_needs_a_reason`,
   `refactor::reasons_are_listed`): RED in `crates/stapel-cli/tests/refactor.rs`; GREEN in
   `crates/stapel-core/src/refactor.rs`, `crates/stapel-core/src/rust_tests.rs`, `crates/stapel-cli/src/check.rs` and
   `crates/stapel-cli/src/next.rs`. This step compares each file with itself.
5. Moves, RED and merges (AC-9, AC-10; tests `refactor::moved_test_is_unchanged`, `refactor::red_and_base_merge`): RED in
   `crates/stapel-cli/tests/refactor.rs`; GREEN in `crates/stapel-core/src/refactor.rs`.
6. The old tests under junit and the hook (AC-11, AC-12; tests `refactor::junit_old_tests`, `hook_post::refactor_faults`):
   RED in `crates/stapel-cli/tests/refactor.rs` and `crates/stapel-cli/tests/hook_post.rs`; GREEN in
   `crates/stapel-core/src/ts_tests.rs`, `crates/stapel-core/src/refactor.rs` and `crates/stapel-cli/src/check.rs`.
7. The before run (AC-13, AC-14; tests `refactor_suite::before_and_after`, `refactor_suite::before_must_pass`): RED in
   `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in `crates/stapel-cli/src/before.rs`,
   `crates/stapel-cli/src/check.rs`, `crates/stapel-cli/src/main.rs` and `crates/stapel-core/src/refactor.rs`.
8. The Lost tests (AC-15, AC-16, AC-18; tests `refactor_suite::lost_test`, `refactor_suite::explained_names`,
   `refactor_suite::base_merge_moves_the_start`): RED in `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in
   `crates/stapel-cli/src/before.rs`, `crates/stapel-cli/src/check.rs` and `crates/stapel-core/src/refactor.rs`.
9. The kept result and junit (AC-17, AC-19; tests `refactor_suite::before_is_kept`,
   `refactor_suite::junit_before_and_after`): RED in `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in
   `crates/stapel-cli/src/before.rs` and `crates/stapel-cli/src/check.rs`.
10. The record (AC-20, AC-28; tests `refactor_suite::record_fields`, `refactor_suite::not_only_the_pyramid`): RED in `crates/stapel-cli/tests/refactor_suite.rs`;
    GREEN in `crates/stapel-core/src/records.rs` and `crates/stapel-cli/src/check.rs`.
11. The pack and the report (AC-24, AC-25; tests `review::pack_lists_old_tests`, `close_report::lists_old_tests`): RED in
    `crates/stapel-cli/tests/review.rs` and `crates/stapel-cli/tests/close_report.rs`; GREEN in
    `crates/stapel-core/src/review.rs`, `crates/stapel-core/src/report.rs`, `crates/stapel-cli/src/review.rs` and
    `crates/stapel-cli/src/close.rs`.
12. The brief and the agent texts (AC-22, AC-26; tests `brief::refactor_step`, `init_process::refactor_texts`): RED in
    `crates/stapel-cli/tests/brief.rs` and `crates/stapel-cli/tests/init_process.rs`; GREEN in
    `crates/stapel-core/src/brief.rs`, `crates/stapel-cli/assets/skill.md`, `crates/stapel-cli/assets/agents/builder.md`,
    `crates/stapel-cli/assets/agents/reviewer.md`, `crates/stapel-cli/assets/config/process-rules.toml` and the installed
    files that `stapel init` of the branch writes.
12a. Repairs of the mark and the mix (AC-3, AC-12; tests `refactor::lettered_step_is_marked`,
    `hook_post::mix_made_at_head`): RED in `crates/stapel-cli/tests/refactor.rs` and `crates/stapel-cli/tests/hook_post.rs`;
    GREEN in `crates/stapel-core/src/refactor.rs` and `crates/stapel-core/src/outcomes.rs`.
12b. The old tests with the shared reader (AC-10; test `history_speed::old_tests_start_few`): RED in
    `crates/stapel-cli/tests/history_speed.rs`; GREEN in `crates/stapel-core/src/refactor.rs`, which reads commits and files through
    `crates/stapel-core/src/git_read.rs` and `crates/stapel-core/src/steps.rs`.
12c. The kind in the record (AC-20; test `refactor_suite::record_names_the_kind`): RED in
    `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in `crates/stapel-cli/src/check.rs`. After the GREEN, a coverage commit
    `step 12c coverage:` adds only `refactor_suite::members_at_the_start` (AC-13) and `refactor_suite::kept_key` (AC-17).
13. Fix after code review round 1: the rules of the before run (AC-13; test `refactor_suite::rules_of_the_checked_commit`): RED in
    `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in `crates/stapel-cli/src/check.rs` and `crates/stapel-cli/src/suites.rs`. After
    the GREEN, a coverage commit `step 13 coverage:` adds only `refactor_suite::one_limit_for_both_runs` (AC-14).
14. Fix after code review round 1: the explained tests by count (AC-16; test `refactor_suite::explained_by_count`): RED in
    `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in `crates/stapel-cli/src/before.rs`, `crates/stapel-cli/src/check.rs` and
    `crates/stapel-core/src/refactor.rs`.
15. Fix after code review round 1: the label, the entries and the record (AC-2, AC-20, AC-24; tests
    `contract::other_words_are_no_kind`, `refactor_suite::record_without_a_run`, `review::pack_marks_a_missing_reason`): RED in
    `crates/stapel-cli/tests/contract.rs`, `crates/stapel-cli/tests/refactor_suite.rs` and `crates/stapel-cli/tests/review.rs`; GREEN in
    `crates/stapel-core/src/contract.rs`, `crates/stapel-core/src/refactor.rs` and `crates/stapel-cli/src/before.rs`.
16. Fix after the criteria review: the kept number of ignored tests (AC-20; test `refactor_suite::kept_ignored_count`): RED in
    `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in `crates/stapel-cli/src/before.rs` and `crates/stapel-cli/src/check.rs`.
17. Coverage after the criteria review: an after run that does not pass (AC-30; test `refactor_suite::after_must_pass`). Tests only, in
    `crates/stapel-cli/tests/refactor_suite.rs`, in a commit `step 17 coverage:`; the code does it already.
18. Fix after code review round 2: an edited test hides no loss (AC-16; test `refactor_suite::edited_test_hides_nothing`): RED in
    `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in `crates/stapel-core/src/refactor.rs` and `crates/stapel-cli/src/check.rs`.
19. Fix after code review round 2: the end of the kind (AC-2; test `contract::kind_ends_at_its_line`): RED in
    `crates/stapel-cli/tests/contract.rs`; GREEN in `crates/stapel-core/src/contract.rs`.
20. Coverage after code review round 2: the parts of the key and no run for a step (AC-3, AC-17; tests
    `refactor::refactor_step_starts_no_run`, `refactor_suite::kept_key_parts`). Tests only, in `crates/stapel-cli/tests/refactor.rs`
    and `crates/stapel-cli/tests/refactor_suite.rs`, in a commit `step 20 coverage:`; the code does it already.
21. Fix after code review round 3: the live tests decide (AC-16; test `refactor_suite::live_tests_decide`): RED in
    `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in `crates/stapel-core/src/refactor.rs` and `crates/stapel-cli/src/check.rs`.
22. Coverage after code review round 3: an ordinary ticket and the kind that is read (AC-2, AC-21; tests
    `refactor::ordinary_ticket_has_no_new_line`, `contract::kind_is_read_at_its_line`). Tests only, in `crates/stapel-cli/tests/refactor.rs`
    and `crates/stapel-cli/tests/contract.rs`, in a commit `step 22 coverage:`; the code does it already.
23. Fix after code review round 4: a test with `#[cfg]` (AC-16; test `refactor_suite::platform_test_is_removed`): RED in
    `crates/stapel-cli/tests/refactor_suite.rs`; GREEN in `crates/stapel-core/src/refactor.rs`. After the GREEN, a coverage commit
    `step 23 coverage:` adds only `contract::kind_before_a_label_is_read` (AC-2) to `crates/stapel-cli/tests/contract.rs`.

## Review

**Stand with the real cargo** (Proof, CX1-2), on a clone of this repository at 095a78ea, a ticket with `**Kind:** refactor` and one step
marked `Refactor:`. The step moves `now_rfc3339` and `rfc3339` with their unit test `known_dates` from
`crates/stapel-core/src/time.rs` to a new file of the same folder. Level `head`, 1945 tests in the ticket suite.

| Run | Binary | Output | Result | Time |
|---|---|---|---|---|
| the move as it is | 12c | `step 1: refactor`, `old tests: unchanged`, `suite before: pass: 1945 passed, 0 failed, 0 ignored at 095a78e`, `suite: pass: 1945 passed`, `lost tests: none` | pass | 87 min for both runs, while the machine built other steps; the after run alone 1305 s |
| the test moved to a file with no `mod` line | 15 | `old tests: unchanged`, `suite before: cached: 1945 passed at 095a78e`, `suite: pass: 1944 passed`, `lost tests: known_dates` | fail | 23 min; the before run was kept |

The first start of the stand ended after 4 s with `unverified: the ticket suite cannot be read: no grammar library for rust`: a clone needs
`stapel grammar build` once, as today. The stand has no doc test and no ignored test; those forms are proved with scripted output only.

**Criteria reviews.** Four rounds; three MEDIUM findings (CR4, CR5, CR9), each decided by the person on 2026-12-30.

**Code review round 1.** Reviewer, external reviewer and drift. No HIGH; three MEDIUM: R1-2 (step 13), CX1-1 (step 14), CX1-2 (the stand
above). The first answers of the reviewer and of drift covered one file each and were sent back with a list of files.

**Code review round 2.** The same three. No HIGH; three MEDIUM: R2-1 and CX2-1, one defect (step 18), and DR2-2 (step 20). Drift was sent
back once more, because it had not read the tests.

**Code review round 3.** The same three. No HIGH; three MEDIUM: CX3-1 (step 21, the third hole in the rule for an explained test, so the
rule was replaced), DR3-1 (step 21) and DR3-2 (step 22).

**Code review round 4.** The same three. No HIGH; two MEDIUM: CX4-1 (step 23) and DR4-1 (no change: one path for both runners).

**Code review round 5.** The same three, on step 23. No HIGH and no MEDIUM.

**Merge round** (merge:17e355ac). The same three. No conflict with main; one proposal outside the promise, CXM-1.

**Check.** `stapel check STP-83` at 39139a9: every step passes, `suite: pass: 1962 passed, 0 failed, 0 ignored; run 1274 s`, pyramid pass.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 1 | 4 | 3 | 0 | patch 8 |
| spec-review | 2 | external | 0 | 2 | 2 | 0 | patch 4 |
| code-review | 1 | drift, external, reviewer | 0 | 3 | 15 | 0 | defer 1, no-change 5, patch 12 |
| code-review | 2 | drift, external, reviewer | 0 | 3 | 13 | 0 | no-change 9, patch 7 |
| code-review | 3 | drift, external, reviewer | 0 | 3 | 12 | 0 | no-change 8, patch 7 |
| code-review | 4 | drift, external, reviewer | 0 | 2 | 8 | 0 | no-change 6, patch 4 |
| code-review | 5 | drift, external, reviewer | 0 | 0 | 4 | 0 | no-change 4 |
| code-review | merge:17e355ac | drift, external, reviewer | 0 | 1 | 3 | 0 | defer 1, no-change 3 |
| criteria-review | c-1820076ebfda | external | 0 | 0 | 2 | 0 | no-change 2 |
| criteria-review | c-40152921dad9 | external | 0 | 0 | 1 | 0 | no-change 1 |
| criteria-review | c-7044d9aadc6b | external | 0 | 1 | 3 | 0 | no-change 4 |
| criteria-review | c-a03787527038 | external | 0 | 1 | 4 | 0 | no-change 4, patch 1 |
| criteria-review | c-b752aede8d39 | external | 0 | 2 | 3 | 0 | no-change 2, patch 3 |
| criteria-review | c-c6e7bbddcecc | external | 0 | 0 | 3 | 0 | no-change 3 |
| criteria-review | c-dd9ac087d3b7 | external | 0 | 0 | 5 | 0 | no-change 5 |
| dependency | STP-82:f1dcee9d:dcd3c94e | depends | 0 | 0 | 1 | 0 | open 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 39139a9 | 2026-12-30T10:34:01Z | cached 15, pass 8 |
<!-- stapel:review:end -->

## Summary

A ticket can now have the kind `refactor`. Its marked steps need no RED and GREEN: `stapel check` runs the suite at the Start commit and at
the checked commit, names each lost test, and asks for a reason for each changed old test. On a clone of this repository, with real builds,
a clean move passed, and a move that left a test out of the build failed with `lost tests: known_dates`.

For the person to decide, not part of this ticket:

- CX1-9 (deferred): with the Rust runner, Test support is read only under `crates/*/tests/`. A project with one crate at the root has no such
  folder, so a changed helper there needs no reason.
- CXM-1 (deferred, outside the promise): the same gap for a crate that holds test helpers. This repository has one, `stapel-testkit`, so in
  5.15b to 5.15d a changed helper there needs no reason, and the reviewer has to look at it.

Limits that stay:

- A test that did not run before (not selected, not in the build, or off by its `#[cfg]`) and is removed with a reason can hide the loss of
  another test with its name.
- A test that is switched off by its `describe` or its module is called lost, also with a reason.
- A changed file under a tests folder still needs its `history:` line as a build input, also when a test is only moved.

Decided by the agent: the field `ticket_kind` in the record, because `kind` was taken; lettered steps such as `4a`; the rule that counts live
tests (step 21) in place of exceptions for each test. The person decided CR4, CR5, CR9 and CR17.

Measures, with STP-82 as the ticket before (a comparison with one step, so the numbers do not compare well):

- Code review: 63 records in five rounds, 11 MEDIUM and no HIGH inside the promise. Six of the MEDIUM records were defects of the code, and
  five of these six were one rule, the explained tests, in four forms. The spec should have tried its term on two tests with one name.
- Work: 23 numbered steps and three lettered ones, in place of the 12 that were planned.
- Time: about 57 minutes of the person; `ticket.md` has 63 KB (STP-82: 24 KB).
- What did not go well: reviewers answered several times without reading their files, and three full checks were stopped because the code
  changed while they ran. A full check belongs after the last review round.
