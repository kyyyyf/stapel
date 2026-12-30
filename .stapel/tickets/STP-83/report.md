# Report STP-83

## Decisions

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
- 2026-12-30: Decision (agent, R2-1, CX3-1): a reason excuses at most as many results of a name as live tests of that name are gone from the
  sources. Rejected: a list of exceptions for each explained test; two reviews found a new hole in it each time. A `#[cfg]` counts only when
  the ticket adds it (CX4-1), so that a test such as one with `#[cfg(unix)]` can be removed with a reason. Not covered: a removed
  test that did not run before (not selected, not in the build, or off by its `#[cfg]`) can still hide the loss of another one with its name, and a test that is switched off by its
  `describe` or its module is called lost.
- 2026-12-29: Decision (agent, CX1-3): the label is the whole word `Kind`, so a line `**Kinds:**` or `**Kind of change:**` of another
  project is no kind line.

## Spec changes

```diff
- - **Refactor ticket**: a ticket whose Frame has the line `**Kind:** refactor`.
+ - **Refactor ticket**: a ticket whose Frame has the line `**Kind:** refactor`. A kind line starts with `**Kind` and then `:` or `*`.
- - **Lost test**: a Run name with more passing results in the before run than in the after run, except the name of a test
-   whose change or removal has its reason under item 3 of the Promise.
+ - **Lost test**: a Run name with more passing results in the before run than in the after run plus its Explained number.
+ - **Explained number** of a Run name: how many tests of that name are changed or removed with their reason under item 3 of the
+   Promise, but at most the number by which its live tests in the files that differ between the Start commit and the checked commit
+   went down. A test with `#[ignore]` is not live, under junit one with `.skip` or `.todo`. Of the tests of a name with
+   `#[cfg]`, those at the checked commit that are more than at the Start commit are not live; all others are.
- | AC-2 | IF the Frame has a `**Kind` line whose value is not `refactor`, or two such lines, THEN `stapel next` names `write-section Description` with `contract: kind unknown: <value>` or `contract: kind stands twice`, and `stapel check` exits 2 with the same text, whether `[process] dialogs` is `all`, `close` or `spec`. | `contract::unknown_kind` |
- | AC-3 | WHEN a Marked step has Refactor commits THE commands `stapel check` and `stapel check --history` print `step <n>: refactor`, start no run for that step, and count it as passing; a ticket with Refactor steps only is no longer refused with `no step commits`. | `refactor::step_without_red_and_green` |
+ | AC-2 | IF the Frame has a kind line (`**Kind` and then `:` or `*`) whose value, up to a blank line or the next line that starts with `**`, is not `refactor`, or two such lines, THEN `stapel next` names `write-section Description` with `contract: kind unknown: <value>` or `contract: kind stands twice`, and `stapel check` exits 2 with the same text, whether `[process] dialogs` is `all`, `close` or `spec`. | `contract::unknown_kind`, `contract::other_words_are_no_kind`, `contract::kind_ends_at_its_line`, `contract::kind_is_read_at_its_line`, `contract::kind_before_a_label_is_read` |
+ | AC-3 | WHEN a Marked step, also one with a letter as `4a`, has Refactor commits THE commands `stapel check` and `stapel check --history` print `step <n>: refactor`, start no run for that step, and count it as passing; a ticket with Refactor steps only is no longer refused with `no step commits`. | `refactor::step_without_red_and_green`, `refactor::lettered_step_is_marked`, `refactor::refactor_step_starts_no_run` |
- | AC-10 | THE judgment of the old tests reads each commit of the Range, whatever its subject; a Base merge is not judged, another merge is judged against its first parent, and a RED needs no line. | `refactor::red_and_base_merge` |
+ | AC-10 | THE judgment of the old tests reads each commit of the Range, whatever its subject; a Base merge is not judged, another merge is judged against its first parent, and a RED needs no line. The number of `git` processes does not grow with the changed files. | `refactor::red_and_base_merge`, `history_speed::old_tests_start_few` |
- | AC-12 | WHEN a commit of a Refactor ticket has the fault of AC-4, AC-5 or AC-7 THE hook `post-tool-use` reports it at that commit with the advice to amend it. | `hook_post::refactor_faults` |
- | AC-13 | WHEN a ticket with a Refactor step is checked at the level `head` or `full` THE before run has the same command, selection rules and exclusions as the after run and comes first; the check prints `suite before: <outcome>: <detail> at <sha>`; at the level `steps` it prints `suite before: skipped: level steps`. | `refactor_suite::before_and_after` |
- | AC-14 | IF the before run does not pass, or there is no Start commit, THEN the check prints the line that the table of causes gives, then `lost tests: not compared`, and fails. | `refactor_suite::before_must_pass` |
+ | AC-12 | WHEN a commit of a Refactor ticket has the fault of AC-4, AC-5 or AC-7 THE hook `post-tool-use` reports it at that commit with the advice to amend it; in a mix that is the first commit that makes it. | `hook_post::refactor_faults`, `hook_post::mix_made_at_head` |
+ | AC-13 | WHEN a ticket with a Refactor step is checked at the level `head` or `full` THE before run has the same command, exclusions and selection rules (those of the checked commit) as the after run, selects among the tests of its own commit, and comes first; the check prints `suite before: <outcome>: <detail> at <sha>`; at the level `steps` it prints `suite before: skipped: level steps`. | `refactor_suite::before_and_after`, `refactor_suite::members_at_the_start`, `refactor_suite::rules_of_the_checked_commit` |
+ | AC-14 | IF the before run does not pass (the time limit holds for both runs together), or there is no Start commit, THEN the check prints the line that the table of causes gives, then `lost tests: not compared`, and fails. | `refactor_suite::before_must_pass`, `refactor_suite::one_limit_for_both_runs` |
- | AC-16 | WHEN a test that a commit of the Range changed or removed with its reason, or a test that is ignored in the before run, does not pass in the after run THE check does not call it lost. | `refactor_suite::explained_names` |
- | AC-17 | WHEN a before run passed on this machine THE check at the level `head` uses its result again for the same Start commit, suite command, selection, exclusions, toolchain and version of stapel, and prints `suite before: cached: <n> passed at <sha>`; at `full`, or when one of these differs, the before run starts. | `refactor_suite::before_is_kept` |
+ | AC-16 | WHEN a Run name has fewer passing results in the after run THE check does not call it lost as far as its Explained number goes, and an ignored test of the before run is not lost; another test with the same Run name that is gone is lost. | `refactor_suite::explained_names`, `refactor_suite::explained_by_count`, `refactor_suite::edited_test_hides_nothing`, `refactor_suite::live_tests_decide`, `refactor_suite::platform_test_is_removed` |
+ | AC-17 | WHEN a before run passed on this machine, for any ticket, THE check at the level `head` uses its result again for the same Start commit, suite command, selection, exclusions, toolchain and version of stapel, and prints `suite before: cached: <n> passed at <sha>`; at `full`, or when one of these differs, the before run starts. | `refactor_suite::before_is_kept`, `refactor_suite::kept_key`, `refactor_suite::kept_key_parts` |
- | AC-20 | THE check record has `kind`, `before` (`commit`, `outcome`, `passed`, `failed`, `ignored`, `cached`), `lost` and `old_tests`. | `refactor_suite::record_fields` |
- | AC-21 | WHILE a ticket has no `**Kind` line THE output, the record and the number of suite runs of `stapel check` stay as today, also with a commit `refactor:`. | `refactor::ordinary_ticket_as_before` |
+ | AC-20 | THE check record of a Refactor ticket has `ticket_kind` with the value `refactor`, `before` (`commit`, `outcome`, `passed`, `failed`, `ignored`, `cached`), `lost` and `old_tests`; its field `kind` stays `check`. `commit` is null when no before run was made; a kept result has the counts of its run. | `refactor_suite::record_fields`, `refactor_suite::record_names_the_kind`, `refactor_suite::record_without_a_run`, `refactor_suite::kept_ignored_count` |
+ | AC-21 | WHILE a ticket has no `**Kind` line THE output, the record and the number of suite runs of `stapel check` stay as today, also with a commit `refactor:`. | `refactor::ordinary_ticket_as_before`, `refactor::ordinary_ticket_has_no_new_line` |
- | AC-24 | WHEN `stapel review start --round N` writes the pack of a Refactor ticket THE pack has a section `## Changed old tests` with all lines of AC-8, or `none`; the pack of another ticket stays as today. | `review::pack_lists_old_tests` |
+ | AC-24 | WHEN `stapel review start --round N` writes the pack of a Refactor ticket THE pack has a section `## Changed old tests` with all lines of AC-8, or `none`, and `no reason` in the place of a Reason that is not there; the pack of another ticket stays as today. | `review::pack_lists_old_tests`, `review::pack_marks_a_missing_reason` |
+ | AC-30 | IF the before run passes and the after run does not, or the output of the after run reaches its limit and is cut, THEN the check prints `lost tests: not compared` and fails. | `refactor_suite::after_must_pass` |
-   by AC-13 to AC-20 and AC-28; item 5 by AC-22, AC-23 and AC-26. Other tickets by AC-21.
+   by AC-13 to AC-20, AC-28 and AC-30; item 5 by AC-22, AC-23 and AC-26. Other tickets by AC-21.
```

## Deferred findings

- CX1-9 LOW outside: Under cargo, Test support is only `crates/<pkg>/tests/` (under_crate_tests). In a single-crate project, the helpers and golden files under the root `tests/` are never Test support, so a change to them needs no history line. This follows the Spec, but stapel serves other projects.
- CXM-1 MEDIUM outside: The merge moved the reader of the pyramid note (STP-84) from the body of the old test pilot::target_is_the_program_proposal, where a change was a Changed old test, to crates/stapel-testkit/src/lib.rs::read_note. refactor.rs counts as Test support only files under crates/<package>/tests/ (line 346, Lang::support), and read_note is no test function. So a Refactor commit in a 5.15b-d ticket that makes read_note return the configured target unchanged makes that old test always pass. It prints `old tests: unchanged`, needs no history: line, and no test is lost, because the test still runs and passes. This repository puts shared test helpers in stapel-testkit on purpose (STP-77, STP-84), so the Refactor tickets that come next have exactly this case. It is not CX1-9, which is about a project with one crate at the root.
