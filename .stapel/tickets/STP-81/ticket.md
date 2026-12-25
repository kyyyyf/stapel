# STP-81 — Review records and the close: a fast hook, an honest close, answers that stay

## Description

Source: `docs/PLAN.md`, phase 3b, item 3b-8 (ledger 2026-12-23): the deferred findings of STP-75 that disturb the daily work.
Lane C: the spec was written while STP-79 built and STP-80 waited. Both are merged. 3b-8e came into the plan item later (ledger
2026-12-24, STP-79 CX1-2).

### Frame

**Problem.** `stapel next` judges the history of every step again when no passing check covers the newest step commit. On
a copy of STP-75 (23 steps, 81 commits) that starts 6725 `git` processes and takes about a minute, against a hook limit of
10 seconds, and of 8 seconds after STP-80, which then denies the call. A close asks the person and then refuses over a broken `findings.jsonl`, or names a report that the close
commit leaves out. A question about a criterion comes back after the criterion was put back, and a late record of an old
review round hides a finding of a merge round. The ids of the second criteria review collide with those of the first. An edit of a Plan that is not committed starts a
new dependency round for the other ticket at once, and each further edit starts one more.

**Plan item:** 3b-8.

**Risk tags:** `guard` (the denial of a close, the questions that stop code writes), `interface` (lines of the close, the
pack, the agent text), `data` (two fields of a Criteria record).

**Non-goals.** Another judgment of a step; a cache on the disk; fewer `git` processes in the parts of `stapel check` that
run tests, in the trial merge or in the lint; a new dialog; the other deferred findings of STP-75.

**Promise (closed list).**

1. The history (3b-8a). `stapel next`, `stapel check --history` and the hooks judge the history of the steps with a number
   of `git` processes that does not grow with the files and the tests of the commits. The result stays the same, except that the `git` setting
   `log.follow` no longer counts.
2. The close (3b-8b). A `findings.jsonl` that the close refuses is refused before the dialog. The close does not name a
   report as part of the close commit when `git` did not take it.
3. The answers (3b-8c). A question about a criterion stops nothing while that criterion has its Confirmed text; a
   confirmation of the Spec answers the earlier questions also when the text is an earlier one again; a late record of an
   old round answers no finding of a merge round.
4. The ids (3b-8d). The criteria pack names the first free finding id, and the reviewer agent uses it.
5. The drafts (3b-8e). The dependency round reads the Plan of each ticket at the `HEAD` of its checkout, so an edit that is
   not committed starts no new round once `ticket.md` is in a commit; the judgment and the pack of `stapel depends` and the
   import of its records read the same Plan.

**Not promised.** A time limit in seconds on a slow machine; a Criteria record that names no change (it waits as today); a
reviewer that names the wrong criterion; ids of the other review stages; a late record of an old round for a finding of a
whole round; a repair of a broken `findings.jsonl`; a close commit that the agent writes by hand with other paths; a
Confirmed Contract read at `HEAD` (a confirmation counts at once, as today).

**Prior art.** STP-75 (the Criteria round, the mark `confirmed_spec`, the open patches, `covered` in `stapel next`, which
stays), STP-14 (the commit hook), STP-28 and STP-30 (the merges of the base branch in the history),
STP-79 (the Round and the Named files).

**Size.** About 500 source and 800 test lines; 10 Plan steps. Route: full, auto (risk tags).

<!-- stapel:places:begin -->
- places: 17 indexed, 0 unknown, 1 new, 1 not indexed
- new: crates/stapel-core/src/git_read.rs
- place: crates/stapel-core/src/lib.rs
- place: crates/stapel-core/src/steps.rs
- place: crates/stapel-core/src/includes.rs
- place: crates/stapel-core/src/outcomes.rs
- place: crates/stapel-core/src/build_inputs.rs
- place: crates/stapel-core/src/review.rs
- place: crates/stapel-core/src/contract.rs
- place: crates/stapel-core/src/triage.rs
- place: crates/stapel-core/src/records.rs
- place: crates/stapel-core/src/dialog.rs
- place: crates/stapel-core/src/close_ledger.rs
- place: crates/stapel-core/src/tickets.rs
- place: crates/stapel-core/src/depends.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/src/review.rs
- place: crates/stapel-cli/src/close.rs
- place: crates/stapel-cli/src/depends.rs
- place: crates/stapel-cli/assets/agents/spec-reviewer.md
- radius: 49 dependent, 1 unit, 11 test, 106 system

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
system crates/stapel-cli/tests/criteria_review.rs
system crates/stapel-cli/tests/decisions.rs
system crates/stapel-cli/tests/depends.rs
system crates/stapel-cli/tests/e2e_cargo.rs
system crates/stapel-cli/tests/export.rs
system crates/stapel-cli/tests/flow.rs
system crates/stapel-cli/tests/grammar_build.rs
system crates/stapel-cli/tests/guard_forms.rs
system crates/stapel-cli/tests/guard_programs.rs
```
- left out: 127 of 167 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-23: Decision (agent): no question to the person before the spec: the plan item fixes what each part does, and
  the choices below change no promise of it.
- 2026-12-23: Decision (agent): the history is read with fewer processes and judged as before. Rejected: to judge only the
  steps after the last passing check, because a later commit can change a protected test of an earlier step; a cache on
  the disk, which can be stale. Measured on the copy of STP-75: one `git cat-file --batch` reads the 2409 different files in
  0.4 s, and one `git log` over the range takes 0.07 s.
- 2026-12-23: Decision (agent, SR1-2): the reader belongs to one thread and one judgment, and its process ends with it. A
  process of `stapel` that ends closes the pipe, so its `git` ends too.
- 2026-12-23: Decision (agent, SR1-7): the denial before the dialog covers `findings.jsonl` only; a broken ledger is refused
  by the close as today.
- 2026-12-23: Decision (agent): the criterion counts processes and not seconds, because a time fails on a loaded machine.
  The time is measured once on copies of closed tickets and written into the Review.
- 2026-12-23: Decision (agent): a Criteria record names the changes it speaks of in a field `changes`. Rejected: to read
  `AC-<n>` out of the claim, which may name other criteria too.
- 2026-12-23: Decision (agent): a Criteria record of HIGH or MEDIUM without `changes` is imported and waits as today: one
  question more is the safe side.
- 2026-12-23: Decision (agent): when a criterion was put back and is then changed again, its unanswered question waits
  again, because the person never answered it.
- 2026-12-23: Decision (agent): the mark of a confirmation is the count of the Spec confirmations. `confirmed_spec` stays
  for the records that were imported before.
- 2026-12-23: Decision (agent): when `git` does not take the report, the ticket stays closed and the close warns with the
  command to run. Rejected: to undo the close for a lock file of `git`.
- 2026-12-24: Decision (agent): 3b-8e joins this ticket as promise item 5, as the ledger of 2026-12-24 says. The judgment and
  the pack read the committed Plan too; rejected: only the Round reads it, because the record of a Round would then speak of
  another Plan than the Round.
- 2026-12-24: Assumption (agent): a ticket whose `ticket.md` is not in `HEAD` yet is read from its file, as today, so that a
  missing commit hides no dependency.
- 2026-12-24: Decision (agent, SR2-1): the import checks `steps` against the committed Plan, which the reviewer read. The
  guard and `stapel next` keep the file: a stopped step that the file no longer has stops the whole ticket, as today.
- 2026-12-24: Decision (agent, SR2-2): when `git` itself fails, the file is read: one review more is the safe side.
- 2026-12-25: Decision (agent, CX1-2): the changes that `git diff-tree` gave come from a second walk whose diff settings are
  fixed, one process for the whole judgment. Rejected: the calls of today when a setting is there, because their number grows.
- 2026-12-25: Decision (the person, CX1-5 and CR2): the setting `log.follow` no longer counts for the history of a protected
  path. With it the old call missed a change after a rename to that path. Rejected: the old calls under that setting, whose
  number grows with the files.
- 2026-12-25: Decision (agent, CX2-1 and CX3-1): the changed inputs under the runner `junit` come from a walk of their own,
  `git log --name-only --no-renames` with the settings of the user, so that the order stays the one of `git`. Rejected: a
  `git diff` for each commit when `diff.orderFile` is set, because a step then costs 3 processes and AC-2 allows 2.

## Spec

Terms (Criteria round, Criteria record, Confirmed Spec, Open patch and Held are those of STP-75):

- **History judgment**: what `stapel check --history` prints about the steps of a ticket; `stapel next` and the hooks
  `pre-tool-use`, `post-tool-use` and `session-start` use it too.
- **Changes of a round**: `AC-<n>` for each criterion whose row differs between the Confirmed and the current Spec, an added
  or removed one too, and `rest` when the section `## Rest of the Spec` of the criteria pack is not `none`. While a
  confirmed criterion is removed no pack is written, as today: the ticket waits for `stapel ok`.
- **Unanswered record**: a Criteria record of another round than the current one, with the severity HIGH or MEDIUM, a
  verdict other than `false` and the fate `open` or `intent_gap`; it stops the build and the close, as today.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a step has more test files, or a commit has more changed files, THE number of `git` processes of `stapel check --history`, of `stapel next` and of the hooks `post-tool-use` and `session-start` stays the same. | `history_speed::files_start_no_git` |
| AC-2 | WHEN the range has one more commit THE number of `git` processes of `stapel check --history` grows by at most 2, and for a merge of the base branch by at most 8, whatever number of files the merge brings. | `history_speed::commits_start_few`, `history_speed::base_branch_starts_few`, `history_speed::order_file_starts_few` |
| AC-3 | THE History judgment is the one of today without the `git` setting `log.follow`, whatever that setting says, also for a path with a space, a line end or a byte that is not UTF-8, for a symbolic link, for a submodule, for a file that a later commit or a merge renames, and for a file that a merge of the base branch changed or deleted. | `history_speed::same_judgment`, `history_speed::git_settings_and_carriage_return`, `history_speed::log_follow_does_not_count`, `history_speed::submodule_ignore_and_junit_order`, `git_read::wider_walk_after_a_narrow_one` |
| AC-4 | WHEN a step commit that changes only `docs/` comes after the passing check and the agent runs `stapel close` THE hook asks with `work left: ` and the action of `stapel next`, and its number of `git` processes does not grow with the test files of the steps. | `close_agent::step_after_the_check` |
| AC-5 | IF `findings.jsonl` has a line for which `stapel close` refuses, or cannot be read, THEN the guard denies `stapel close` with the text of that refusal, `.stapel/tickets/<KEY>/findings.jsonl:<n>: <reason>` for a line, and writes no grant; a refusal that the guard gives today comes first, and a line of an unknown version is passed over as today. | `close_agent::broken_findings_ask_nobody` |
| AC-6 | IF `git` does not take `report.md` into the index THEN `stapel close` closes the ticket, exits 0 and prints on stdout, in place of the line `report: <path>`, `warning: report: <path> is not in the close commit: <error>; run git add -f <path>`, where `<error>` is the first line of the error of `git`, or `git add failed` when it gives none. | `close_report::git_refuses_the_report` |
| AC-7 | WHEN an Unanswered record has `changes` and none of them is a Change of the current round THE record stops nothing; IF one of them is THEN the record waits as today. | `criteria_review::put_back_change_asks_nothing` |
| AC-8 | IF `changes` of an imported Criteria record, of any severity, is not a list of 1 or more different texts `AC-<n>` or `rest` THEN `stapel findings import` exits 2 with `changes: must be a list of AC-<n> or rest`; else, IF any of its names is not a Change of the current round THEN it exits 2 with `changes: <name> did not change in this round` for the first such name. | `criteria_review::changes_are_checked` |
| AC-9 | WHEN an Unanswered record has no `changes` THE record waits as today. | `criteria_review::record_without_changes_waits` |
| AC-10 | WHEN the person confirms the Spec THE records imported before it stop nothing, also when a later confirmation has the text under which they were imported. | `criteria_review::earlier_text_confirmed_again` |
| AC-11 | WHEN `stapel findings import` writes a Criteria record THE record has `confirmed_spec` as today and `spec_confirmation`, the count of the confirmations of the Spec in `state.json`, which alone decides when both are there; IF the file has that field THEN it exits 2 with `spec_confirmation: written by stapel, not by the file`; a stored record without it is judged by `confirmed_spec` as today. | `criteria_review::mark_is_a_count` |
| AC-12 | WHEN a merge round has an Open patch THE record of a whole round answers it only when that round is higher than every whole round in the file up to the line that gave the fate `patch`; else `stapel next` names the round after the highest one. | `close_agent::late_record_answers_no_merge_finding` |
| AC-13 | WHEN `stapel review start <KEY> --stage criteria` writes the pack THE second line is `first id: CR<n>`, where `<n>` is 1 more than the highest number below 1000000 of an id `CR<number>` in `findings.jsonl`, and 1 when there is none. | `criteria_review::pack_names_the_first_id` |
| AC-14 | THE agent `stapel-spec-reviewer` that `stapel init` writes numbers its Criteria records from the `first id` of the pack on. | `init_process::spec_reviewer_uses_the_first_id` |
| AC-15 | THE same agent text says that `changes` of a HIGH or MEDIUM Criteria record names each changed criterion, or `rest`, that the claim is about. | `init_process::spec_reviewer_names_the_changes` |
| AC-16 | IF an imported record of another stage has `changes` THEN `stapel findings import` exits 2 with `changes: only the stage criteria-review has it`. | `criteria_review::changes_are_of_one_stage` |
| AC-17 | WHILE an edit of the Plan in `ticket.md` of the earlier or the later ticket is not committed and `HEAD` has that `ticket.md` THE Round stays and `stapel next` names no new `dependency-review`; WHEN a commit brings another set of Named files or Folders THE Round is a new one, as today. | `depends::draft_starts_no_round` |
| AC-18 | WHEN `stapel depends` runs THE judgment of the Areas and the parts `### Plan` and `### Named files` of the pack use the Plan at `HEAD` of each checkout, under the title that `stapel.toml` at `HEAD` gives it; IF `HEAD` does not have one of the two files THEN the file of the checkout takes its place, for the Round too. The other parts of the pack stay as today. | `depends::pack_has_the_committed_plan`, `depends::one_missing_file_is_replaced` |
| AC-19 | WHEN `stapel findings import` checks the `steps` of a record of the stage `dependency` THE labels are those of the Plan at `HEAD`, read as in AC-18; the text of the refusal stays. | `depends::steps_are_of_the_committed_plan` |

The orders of records that decide AC-12 (R is a record of a whole round, M a HIGH finding of a merge round):

| Order in `findings.jsonl` | Answer | Next |
|---|---|---|
| R1, M, `patch` of M, R1 (late) | none | round 2 |
| R1, M, `patch` of M, R2 | R2 | no round |
| R1, M, R2, `patch` of M, R2 (late) | none | round 3 |
| M, `patch` of M, R1 | R1 | no round |
| R1, M imported with the fate `patch`, R1 (late) | none | round 2 |

### Guarantees

- **Promised:** item 1 by AC-1 to AC-4; item 2 by AC-5 and AC-6; item 3 by AC-7 to AC-12, AC-15 and AC-16; item 4 by AC-13
  and AC-14; item 5 by AC-17 to AC-19.
  Unchanged: the lines and exit codes of `stapel check --history`; the current Criteria round, which stops the build as
  today; the rule of a finding of a whole round; the other lines of the close; which records
  of the stage `dependency` count; the Plan that the guard and the stops read, which is the file.
- **Not promised:** the Frame's list.
- **After the merge:** `stapel init` must run once in each project for the new agent text. An older agent text goes on
  working: its records have no `changes`.

## Test plan

Test files in `crates/stapel-cli/tests/`: the new file `history_speed.rs`, and `close_agent.rs`, `close_report.rs`,
`criteria_review.rs`, `init_process.rs` and `depends.rs`. The fixtures are temporary git repositories; the processes are counted from
`GIT_TRACE`, as in `close_agent::unfinished_work_asks`. A name that the file system
refuses comes into the index with `git update-index --cacheinfo`. Light tests through `stapel cargo` with `-j 4` and
`--test-threads=4`: the targets of these files, and `check_history`, `check_history_reason`, `check_junit`, `check`,
`hook_post`, `hook_session`, `next`, `parallel`, `review`, `triage`, `records`, `contract`, `inbox`, `step_stop` and `close_ledger` in
the steps that change their code; before each GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the private-data
test).

One old test changes in the RED of its step: `criteria_review::writes_the_pack` compares with
`crates/stapel-cli/tests/golden/criteria_pack.md`, which gets the line `first id: CR1` (step 7).
Old tests of `depends.rs` that write a Plan and do not commit it get a commit in their fixture; they pass before and after
it, so it is a commit of its own before the RED (`step 10 fixtures:`, with a `history:` line).

| Category | Cases | Tests |
|---|---|---|
| Files | 1 and 8 test files in a step; 1 and 8 changed files in a commit with no step; `stapel check --history`, `stapel next` and the two hooks with no check record | `history_speed::files_start_no_git` |
| Commits | 2 and 6 steps; a merge of the base branch with 1 and with 8 files | `history_speed::commits_start_few` |
| Commits of a ticket with a base branch | `base_branch` in `state.json`: 2 and 6 steps; a merge of that branch that changes 1 and 8 protected data files, and one that deletes them; the same with the runner of a JUnit report | `history_speed::base_branch_starts_few` |
| Same judgment | a data file with a space, a line end and a byte that is not UTF-8 in its name; a link and a submodule under `tests/`; a merge that changes and one that deletes a protected file; a changed protected test (`tests-changed`); a protected test file and a data file renamed by a commit and by a merge; `session-start` with a second open ticket in another worktree (each its own action) | `history_speed::same_judgment` |
| Settings and carriage return | `diff.ignoreSubmodules=all` with a submodule under `tests/` that a later commit moves; `diff.orderFile` that puts another changed input first; a protected data file whose name ends with a carriage return and that a later commit changes, with and without a file of the name without it | `history_speed::git_settings_and_carriage_return` |
| Commits under junit | the runner `junit`, with and without `diff.orderFile`: each commit of a RED, of a GREEN and of no step | `history_speed::order_file_starts_few` |
| Submodule settings and junit | a submodule under `tests/` with `ignore = all` in `.gitmodules` that a later commit moves (`tests-changed`); under the runner `junit`, `diff.orderFile` that puts another changed input first | `history_speed::submodule_ignore_and_junit_order` |
| Two ranges of one head | a narrow range read first, then a wider one: the commits that touch a path are those of `git log` for that path in both | `git_read::wider_walk_after_a_narrow_one` |
| `log.follow` | a protected data file that is deleted, whose name another file with the same text takes by a rename, and that a later commit changes: the output with `log.follow=true` is the one without it, and names the change (`tests-changed`) | `history_speed::log_follow_does_not_count` |
| Step after the check | a RED that changes only `docs/`, with 1 and 8 test files in the steps before it | `close_agent::step_after_the_check` |
| Broken findings | a cut line; a line that is no object; a folder in place of the file; the levels `spec` and `all`; a line with `"v":2` (the dialog as today); a section that waits too (the text of today first); a stale check too (this denial) | `close_agent::broken_findings_ask_nobody` |
| Report | `.git/index.lock` exists; the ticket folder is ignored; no fault (`report: <path>`) | `close_report::git_refuses_the_report` |
| Put back | AC-1 reported and put back while AC-3 stays changed; the whole Spec put back and AC-3 changed later; AC-1 worded in a third way (waits); AC-1 put back and changed again (waits); two names, one put back (waits); `rest`; an added criterion reported and taken out again; a reported criterion that is then removed (waits) | `criteria_review::put_back_change_asks_nothing` |
| `changes` | a text, an empty list, `AC-x`, a name twice, a criterion with no change, `rest` with no change, a changed and an unchanged name together, `AC-x` before an unchanged name, a LOW record with a good list (taken) | `criteria_review::changes_are_checked` |
| Other stage | a code review and a spec review record with `changes` | `criteria_review::changes_are_of_one_stage` |
| No `changes` | the first two cases of "Put back" without the field | `criteria_review::record_without_changes_waits` |
| Confirmed again | the texts A, B and A confirmed, a HIGH record imported between A and B, then another criterion changed | `criteria_review::earlier_text_confirmed_again` |
| Mark | one and three confirmations; the field in the file; a stored record without it | `criteria_review::mark_is_a_count` |
| Merge round | each row of the table of orders | `close_agent::late_record_answers_no_merge_finding` |
| First id | no file; `CR1` and `CR3`; only `CR1R-1` and `SR1-2`; `CR9` and `CR10`; `CR999999` and `CR1000000`; a number above 64 bits | `criteria_review::pack_names_the_first_id` |
| Agent text | the sentence of each; the installed file of this repository | `init_process::spec_reviewer_uses_the_first_id`, `init_process::spec_reviewer_names_the_changes` |
| Draft | an edit that adds a file, in the earlier and in the later ticket; the edit staged and not committed; the edit committed; the edit taken back; a Folder committed; a `ticket.md` in no commit (each edit starts a Round, as today) | `depends::draft_starts_no_round` |
| Committed Plan | a draft that names a common file (recorded as disjoint); a committed common file that the draft takes out (the agent); a draft with another title of the Plan in `stapel.toml`; a `ticket.md` and a `stapel.toml` that are in no commit; a committed `ticket.md` with no Plan section (no Plan step, as today) | `depends::pack_has_the_committed_plan` |
| One file in no commit | `stapel.toml` in no commit and a draft of the committed `ticket.md` (the Plan of the commit counts); `ticket.md` in no commit and a draft of the title in the committed `stapel.toml` (the title of the commit counts); a `git cat-file` that fails (the files count, the Round is not that of an empty Plan) | `depends::one_missing_file_is_replaced` |
| Steps of a record | a step that only the draft lacks (taken); a step that only the draft has (refused) | `depends::steps_are_of_the_committed_plan` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| component | example | `git_read::wider_walk_after_a_narrow_one` |
| system | example | `history_speed::files_start_no_git`, `history_speed::commits_start_few`, `history_speed::base_branch_starts_few`, `history_speed::same_judgment`, `history_speed::git_settings_and_carriage_return`, `history_speed::log_follow_does_not_count`, `history_speed::submodule_ignore_and_junit_order`, `history_speed::order_file_starts_few`, `close_agent::step_after_the_check`, `close_agent::broken_findings_ask_nobody`, `close_report::git_refuses_the_report`, `criteria_review::put_back_change_asks_nothing`, `criteria_review::changes_are_checked`, `criteria_review::record_without_changes_waits`, `criteria_review::earlier_text_confirmed_again`, `criteria_review::mark_is_a_count`, `close_agent::late_record_answers_no_merge_finding`, `criteria_review::pack_names_the_first_id`, `init_process::spec_reviewer_uses_the_first_id`, `init_process::spec_reviewer_names_the_changes`, `criteria_review::changes_are_of_one_stage`, `depends::draft_starts_no_round`, `depends::pack_has_the_committed_plan`, `depends::steps_are_of_the_committed_plan`, `depends::one_missing_file_is_replaced` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `changes` | list of texts | 1 / the Changes of the round | refused | refused | exact text | `criteria_review::changes_are_checked` |
| `spec_confirmation` | whole number, written by `stapel` | 1 / not bounded | judged by `confirmed_spec` | refused in an import; a stored value that is no whole number: judged by `confirmed_spec` | exact | `criteria_review::mark_is_a_count` |
| Ids in `findings.jsonl` | text | 0 / not bounded | `CR1` | an id of another form, or a number of 1000000 or more, is passed over | digits only after `CR` | `criteria_review::pack_names_the_first_id` |
| `findings.jsonl` at the close | JSON lines | 0 / 64 KiB a line, as today | no finding | denied before the dialog | the line number | `close_agent::broken_findings_ask_nobody` |
| Path of a file in the history | bytes | — | — | a path with a line feed or a carriage return is read with a process of its own | exact bytes, as today | `history_speed::same_judgment`, `history_speed::git_settings_and_carriage_return` |
| Plan at `HEAD` | text of `ticket.md` in a commit | 0 / not bounded | no Named file, as today | no `ticket.md` or no `stapel.toml` in `HEAD`: the file; no Plan section, or two: no Named file | exact bytes | `depends::pack_has_the_committed_plan` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | history shape: merge commits | a merge of the base branch costs at most 8 processes | `history_speed::commits_start_few` |
| git | history shape: rebased, squashed, amended | read anew at each run; nothing is kept on the disk | `history_speed::files_start_no_git` |
| git | shallow clone | refused as today, before the history is read | not promised |
| git | SHA-256 object format | ids of 40 and 64 digits are read alike | not promised |
| git | detached HEAD; linked worktrees | as today | not promised |
| git | submodules | an entry of a submodule is no file, as today, whatever `.gitmodules` says about it | `history_speed::same_judgment`, `history_speed::submodule_ignore_and_junit_order` |
| git | paths with spaces, newlines, glob characters or non-UTF-8 bytes; renames | the judgment of today | `history_speed::same_judgment` |
| git | commit messages with control bytes | a message ends at NUL, as today | not promised |
| git | dirty tree | the history is read from commits only; a Plan that is not committed starts no Round | `depends::draft_starts_no_round` |
| git | the read of the Plan at `HEAD` fails | the file is read; `stapel depends` then fails in its judgment, as today | `depends::one_missing_file_is_replaced` |
| git | configuration, hooks, GIT_* environment | as today, except `log.follow`, which no longer counts; a lock file of the index stops `git add` | `history_speed::git_settings_and_carriage_return`, `history_speed::log_follow_does_not_count`, `history_speed::submodule_ignore_and_junit_order`, `close_report::git_refuses_the_report` |
| cargo | every dimension | no cargo run changes | not promised |
| claude-code | permission mode | the denial of AC-5 comes in the dialog modes; without dialogs the denial of today | `close_agent::broken_findings_ask_nobody` |
| claude-code | hook environment, transcripts, settings, tool result | not read by this ticket | not promised |
| scip-indexer | every dimension | not started | not promised |
| os | file permissions | a `findings.jsonl` that cannot be read is refused before the dialog | `close_agent::broken_findings_ask_nobody` |
| os | processes: the batch process ends early | the file is read with a process of its own | not promised |
| os | case-insensitive names; symlinks; clock; time zones; WSL | not read, except a link in the history | `history_speed::same_judgment` |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| words the reported criterion in another weak way to lose the question | the question waits | `criteria_review::put_back_change_asks_nothing` |
| puts the criterion back, and changes it again later | the question waits again | `criteria_review::put_back_change_asks_nothing` |
| names a criterion that did not change, so that the record never waits | the import refuses it | `criteria_review::changes_are_checked` |
| writes `spec_confirmation` itself, so that the record counts as answered | the import refuses it | `criteria_review::mark_is_a_count` |
| imports a late record of round 1 after a merge finding and closes | `stapel next` names round 2, and the close asks | `close_agent::late_record_answers_no_merge_finding` |
| closes with a cut `findings.jsonl` | denied before the dialog | `close_agent::broken_findings_ask_nobody` |
| commits a step after the check and closes at once | the dialog names the work left | `close_agent::step_after_the_check` |
| edits the Plan to name a file of the other ticket and builds before the commit | no review until the commit; the commit starts the Round, and the guard then denies code until it has a record | `depends::draft_starts_no_round` |

**Review Focus:** a second `git` process that waits for the first one and hangs (`history_speed::same_judgment`); a revision
that is no full commit id, such as `HEAD`, kept in memory after it moved (`history_speed::same_judgment`); a record that
names a removed criterion (`criteria_review::put_back_change_asks_nothing`); a merge round before the first whole round
(`close_agent::late_record_answers_no_merge_finding`); a broken `findings.jsonl` together with a refusal that comes earlier
in the close (`close_agent::broken_findings_ask_nobody`).

**Author self-check.** Done on 2026-12-23, again after spec review round 1, and on 2026-12-24 for item 5 and spec review round 2: each promise item maps to criteria in Guarantees, each criterion to a test in the
Test plan, the Proof and the Plan.

## Design

### Measured

A copy of the repository at the commit before the close of STP-75, `stapel check --history` with a `git` that logs its calls:
6725 processes, of them 3033 `show` (2409 different), 1985 `log` (1843 for one path each, 139 for one message each), 746
`cat-file`, 465 `rev-parse`, 340 `ls-tree` (153 different), 92 `diff` and 58 `diff-tree`. The run took 62 s while another
ticket built on the machine.

### Shape

- `crates/stapel-core/src/git_read.rs` (new): a reader of one repository that belongs to one thread and lives as long as one History judgment: a
  value on the stack opens and closes it, also when the judgment fails. It holds
  one `git cat-file --batch` process for file contents, the first-parent walk of the range (parents, messages and raw
  changes with `-M`; a rename touches its old and its new path) from one read, and the tree of each commit it was asked for. Only answers for full commit ids are kept, and the id of the base branch, which is resolved once for each judgment. A path
  with a line end, an entry that is no blob, and a batch process that ended go to `git show`, as today.
- `history_report` in `crates/stapel-cli/src/check.rs` opens the reader, so `stapel next` and the hooks get it with no change
  of their own. `show`, `parent` and `changes` in `crates/stapel-core/src/steps.rs`, `Includes` in
  `crates/stapel-core/src/includes.rs`, `touching` in `crates/stapel-core/src/outcomes.rs`, and the range, the messages, the
  merge parents and the trees in `crates/stapel-core/src/build_inputs.rs` ask it. Outside a History judgment they start
  `git` as today, so no process stays in a server.
- `crates/stapel-core/src/contract.rs`: `Round` gets the Changes of the round and the count of the Spec confirmations;
  `unanswered_old` in `crates/stapel-core/src/triage.rs` is the one place that reads them, so `stapel next`, the guard, the
  inbox and the close agree. `crates/stapel-core/src/records.rs` checks and writes the fields.
- `open_patches` in `crates/stapel-core/src/review.rs`: for a merge round the lower limit is the highest whole round up to the
  line of the fate.
- `crates/stapel-core/src/dialog.rs`: the close asks for the refusal of `findings.jsonl`, a part of `close_records` in
  `crates/stapel-core/src/close_ledger.rs` that becomes a function of its own, before the judgment.
- `crates/stapel-cli/src/close.rs`: the result of `git add` decides between the two lines.
- `crates/stapel-core/src/tickets.rs`: `Ticket` gets a reader of the Plan at `HEAD` of its checkout beside `plan_body`; it reads
  `stapel.toml` and `ticket.md` with one `git cat-file --batch`, so a Round costs one process more for each open ticket. `half` in `crates/stapel-core/src/depends.rs`, `side` and
  `ticket_part` in `crates/stapel-cli/src/depends.rs`, and the check of `steps` in `crates/stapel-core/src/records.rs` use it. The guard and the stops keep `plan_body`.

### As built

- `history_report` opens the reader and calls `prefetch` with the base of the ticket at once, so that one `git log` over the
  range gives the parents, messages and raw changes of each commit. A commit outside the range, or a ticket with no `base`,
  costs a process of its own. The tree of a commit is one `git ls-tree -r`, kept for the judgment; the entry of a path and
  the files of a folder come from it. Up to four walks read the same range: the one with the settings of the user gives parents,
  messages and the changes that `git diff` gave; the one with fixed diff settings the changes that `git diff-tree` gave; the
  one that ignores no submodule the paths that each commit touches; the one of names, only under the runner `junit`, the
  changed inputs in the order of `git`. A walk that is replaced by a wider one takes the walks derived from it with it; a
  narrower one that starts elsewhere is kept beside the wide one.
  `merge-base` and the question for an ancestor are asked once for each pair.
- `spec_blocks` in `crates/stapel-core/src/contract.rs` finds the changed criteria for the criteria pack and for the Changes
  of a round, so the two cannot disagree; `round_changes` adds the removed criteria.
- `findings_records` in `crates/stapel-core/src/close_ledger.rs` reads `findings.jsonl` for the close and for its dialog.
- `plan_body_at_head` in `crates/stapel-core/src/tickets.rs` replaces a file that `HEAD` does not have by that file of the
  checkout, and both files when `git` gives no answer.

Rejected: a library that reads git objects (a new dependency for one reader); the reader as an argument of every function
(about 20 signatures, many of them used by the lint and the check too).

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `history_speed::files_start_no_git` |
| AC-2 | `history_speed::commits_start_few`, `history_speed::base_branch_starts_few`, `history_speed::order_file_starts_few` |
| AC-3 | `history_speed::same_judgment`, `history_speed::git_settings_and_carriage_return`, `history_speed::log_follow_does_not_count`, `history_speed::submodule_ignore_and_junit_order`, `git_read::wider_walk_after_a_narrow_one` |
| AC-4 | `close_agent::step_after_the_check` |
| AC-5 | `close_agent::broken_findings_ask_nobody` |
| AC-6 | `close_report::git_refuses_the_report` |
| AC-7 | `criteria_review::put_back_change_asks_nothing` |
| AC-8 | `criteria_review::changes_are_checked` |
| AC-9 | `criteria_review::record_without_changes_waits` |
| AC-10 | `criteria_review::earlier_text_confirmed_again` |
| AC-11 | `criteria_review::mark_is_a_count` |
| AC-12 | `close_agent::late_record_answers_no_merge_finding` |
| AC-13 | `criteria_review::pack_names_the_first_id` |
| AC-14 | `init_process::spec_reviewer_uses_the_first_id` |
| AC-15 | `init_process::spec_reviewer_names_the_changes` |
| AC-16 | `criteria_review::changes_are_of_one_stage` |
| AC-17 | `depends::draft_starts_no_round` |
| AC-18 | `depends::pack_has_the_committed_plan`, `depends::one_missing_file_is_replaced` |
| AC-19 | `depends::steps_are_of_the_committed_plan` |

Before code review, on copies of STP-75, STP-76 and STP-78 before their closes: the output of `stapel check --history` of the
old and the new binary is the same byte for byte, and the Review gives the processes and the time of both. The time of
the PreToolUse hook for `stapel close` on these copies is compared with the 8 seconds of STP-80; a longer time stops the
close of this ticket and goes to the person.

## Plan

Route: full (tags `guard`, `interface`, `data`), auto. STP-79 and STP-80 are on main, and main is merged into the
branch (2c709747).

1. File contents from one process (AC-1, AC-4; tests `history_speed::files_start_no_git`,
   `close_agent::step_after_the_check`): RED in `crates/stapel-cli/tests/history_speed.rs` and
   `crates/stapel-cli/tests/close_agent.rs`; GREEN in `crates/stapel-core/src/git_read.rs`, `crates/stapel-core/src/lib.rs`,
   `crates/stapel-core/src/steps.rs`, `crates/stapel-core/src/includes.rs`, `crates/stapel-core/src/outcomes.rs`,
   `crates/stapel-core/src/build_inputs.rs` and `crates/stapel-cli/src/check.rs`. The walk for `touching` is a part of this
   step, because each test file starts a `git log` today.
2. Commits and merges (AC-2, AC-3; test `history_speed::commits_start_few`): RED in
   `crates/stapel-cli/tests/history_speed.rs`; GREEN in `crates/stapel-core/src/git_read.rs`,
   `crates/stapel-core/src/steps.rs` and `crates/stapel-core/src/build_inputs.rs`. After the GREEN, a coverage commit
   `step 2 coverage:` adds only `history_speed::same_judgment` (AC-3), which passes before the code too.
2a. The base branch in the history (AC-2; test `history_speed::base_branch_starts_few`): with `base_branch` in
   `state.json`, which each ticket of `stapel new` has, step 2 starts a process for each parent asked and each file of a merge.
   RED in `crates/stapel-cli/tests/history_speed.rs`; GREEN in `crates/stapel-core/src/git_read.rs`,
   `crates/stapel-core/src/build_inputs.rs`, `crates/stapel-core/src/outcomes.rs` and `crates/stapel-core/src/steps.rs`: the
   parents, messages and raw changes of the range come from one walk, as Design says, and the entries of a merge from the trees
   that the reader has.
3. A late record and a merge finding (AC-12; test `close_agent::late_record_answers_no_merge_finding`): RED in
   `crates/stapel-cli/tests/close_agent.rs`; GREEN in `crates/stapel-core/src/review.rs`.
4. The mark is a count (AC-10, AC-11; tests `criteria_review::earlier_text_confirmed_again`,
   `criteria_review::mark_is_a_count`): RED in `crates/stapel-cli/tests/criteria_review.rs`; GREEN in
   `crates/stapel-core/src/contract.rs`, `crates/stapel-core/src/triage.rs` and `crates/stapel-core/src/records.rs`.
5. The field `changes` (AC-8, AC-16; tests `criteria_review::changes_are_checked`,
   `criteria_review::changes_are_of_one_stage`): RED in
   `crates/stapel-cli/tests/criteria_review.rs`; GREEN in `crates/stapel-core/src/contract.rs` and
   `crates/stapel-core/src/records.rs`.
6. A change that was put back (AC-7, AC-9; test `criteria_review::put_back_change_asks_nothing`): RED in
   `crates/stapel-cli/tests/criteria_review.rs`; GREEN in `crates/stapel-core/src/triage.rs`. After the GREEN, a coverage
   commit `step 6 coverage:` adds only `criteria_review::record_without_changes_waits` (AC-9).
7. The first free id (AC-13; test `criteria_review::pack_names_the_first_id`): RED in
   `crates/stapel-cli/tests/criteria_review.rs` and `crates/stapel-cli/tests/golden/criteria_pack.md`; GREEN in
   `crates/stapel-cli/src/review.rs`.
8. The agent text (AC-14, AC-15; tests `init_process::spec_reviewer_uses_the_first_id`,
   `init_process::spec_reviewer_names_the_changes`): RED in
   `crates/stapel-cli/tests/init_process.rs`; GREEN in `crates/stapel-cli/assets/agents/spec-reviewer.md` and the installed
   file `.claude/agents/stapel-spec-reviewer.md` that `stapel init` of the branch writes.
9. The honest close (AC-5, AC-6; tests `close_agent::broken_findings_ask_nobody`,
   `close_report::git_refuses_the_report`): RED in `crates/stapel-cli/tests/close_agent.rs` and
   `crates/stapel-cli/tests/close_report.rs`; GREEN in `crates/stapel-core/src/dialog.rs`,
   `crates/stapel-core/src/close_ledger.rs` and `crates/stapel-cli/src/close.rs`.
10. The committed Plan (AC-17, AC-18, AC-19; tests `depends::draft_starts_no_round`,
    `depends::pack_has_the_committed_plan`, `depends::steps_are_of_the_committed_plan`): RED
    in `crates/stapel-cli/tests/depends.rs`; GREEN in `crates/stapel-core/src/tickets.rs`,
    `crates/stapel-core/src/depends.rs`, `crates/stapel-core/src/records.rs` and `crates/stapel-cli/src/depends.rs`.
10a. One file in no commit (AC-18; test `depends::one_missing_file_is_replaced`): step 10 takes both files from the
    checkout when one is missing in `HEAD`, and an empty Plan when `git` fails. RED in `crates/stapel-cli/tests/depends.rs`,
    where the case of a missing `stapel.toml` of `depends::pack_has_the_committed_plan` gets the outcome of AC-18; GREEN in
    `crates/stapel-core/src/tickets.rs`.
11. Settings of git and the carriage return, CX1-1 and the other `patch` findings of round 1 (AC-3; test `history_speed::git_settings_and_carriage_return`): RED in
    `crates/stapel-cli/tests/history_speed.rs`; GREEN in `crates/stapel-core/src/git_read.rs`,
    `crates/stapel-core/src/build_inputs.rs`, `crates/stapel-core/src/steps.rs` and `crates/stapel-core/src/review.rs`.
    The commit `step 11 coverage:` adds only `history_speed::log_follow_does_not_count` (AC-3), which passes before it too.
12. Submodule settings, the junit order and a wider range, CX2-1 and the other `patch` findings of round 2 (AC-3; tests
    `history_speed::submodule_ignore_and_junit_order`, `git_read::wider_walk_after_a_narrow_one`): RED in
    `crates/stapel-cli/tests/history_speed.rs` and `crates/stapel-core/tests/git_read.rs`; GREEN in
    `crates/stapel-core/src/git_read.rs` and `crates/stapel-core/src/build_inputs.rs`.
13. The changed inputs of junit in one walk, CX3-1 and CX3-3 of round 3 (AC-2; test `history_speed::order_file_starts_few`):
    RED in `crates/stapel-cli/tests/history_speed.rs`; GREEN in `crates/stapel-core/src/git_read.rs` and
    `crates/stapel-core/src/build_inputs.rs`.

## Review

Spec review by `stapel-spec-reviewer`, two rounds; criteria review by `stapel-spec-reviewer`, four rounds.
Code review: rounds 1 to 3 by `stapel-reviewer`, `stapel-external-reviewer` and `stapel-drift`; round 4, on step 13 only, by
`stapel-reviewer` and `stapel-external-reviewer`, and so the merge round of the merge 2c709747.

Measured on 2026-12-24, before steps 11 to 13, on copies of closed tickets at the commit before their close, with the base branch at its last merge.
`stapel` of 2a6c8b6f is the old one. The outputs of the old and the new one are the same byte for byte in each row.

| Command | Copy | `git` processes, old | new | Time, old | new |
|---|---|---|---|---|---|
| `stapel check --history` | STP-75 | 7062 | 100 | 50 s | 3 s |
| `stapel check --history` | STP-76 | 3685 | 68 | 27 s | 2 s |
| `stapel check --history` | STP-78 | 4159 | 66 | 31 s | 2 s |
| `stapel next` after a new step commit | STP-75 | 7273 | 282 | 150 s | 2.4 s |
| `stapel next` after a new step commit | STP-76 | 3904 | 258 | 36 s | 1.9 s |
| `stapel next` after a new step commit | STP-78 | 4376 | 254 | 131 s | 2.0 s |

The old runs of the three copies ran at the same time, so their times are high. The new `check --history` was an
unoptimized build, the new `stapel next` an optimized one. The hook of `stapel close` itself was not timed: it refuses a
call from an agent's shell. `stapel next` is the part of it that reads the history; it stays below the 8 seconds of STP-80.

Measured again on 2026-12-25 on the code of step 13, `stapel check --history`: STP-75 7093 to 104 processes, STP-76 3716 to 72,
STP-78 4190 to 70 (each copy has one commit more than before), again with the same output byte for byte.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 6 | 3 | 0 | defer 1, patch 8 |
| spec-review | 2 | external | 0 | 2 | 3 | 0 | patch 5 |
| code-review | 1 | drift, external, reviewer | 0 | 2 | 9 | 1 | no-change 6, patch 6 |
| code-review | 2 | drift, external, reviewer | 0 | 4 | 10 | 0 | no-change 1, patch 13 |
| code-review | 3 | drift, external, reviewer | 0 | 1 | 6 | 1 | defer 2, no-change 2, patch 4 |
| code-review | 4 | external, reviewer | 0 | 0 | 3 | 0 | defer 2, no-change 1 |
| code-review | merge:2c709747 | external, reviewer | 0 | 0 | 3 | 0 | defer 1, no-change 1, open 1 |
| criteria-review | c-752dee94722c | external | 0 | 0 | 1 | 0 | open 1 |
| criteria-review | c-79547ab68af3 | external | 0 | 1 | 1 | 0 | open 1, patch 1 |
| criteria-review | c-7c8b75a2efba | external | 0 | 0 | 1 | 0 | open 1 |
| criteria-review | c-7e5bcf95b828 | external | 0 | 0 | 1 | 0 | open 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | bdecb79 | 2026-12-25T06:38:13Z | cached 12, pass 3 |
<!-- stapel:review:end -->

## Summary

The review records and the close (plan item 3b-8 with 3b-8e):

- The history of the steps is judged with a few reads of the whole range. `stapel check --history` of STP-75 starts 104 `git`
  processes, not 7093; `stapel next` after a new commit needs about 2 seconds, not 36 to 150.
- A `findings.jsonl` that the close refuses is refused before the dialog, and the close warns when `git` did not take `report.md`.
- A question about a criterion stops nothing while that criterion has its Confirmed text. A late record of an old round answers
  no finding of a merge round.
- The criteria pack names the first free finding id.
- An edit of the Plan that is not committed starts no new dependency round.

What a person notices: `stapel init` runs once in each clone, for the new text of the spec reviewer.

Decided by the person during the review: the `git` setting `log.follow` no longer counts for the history.

Proposals outside the promise, for the person:

- SR1-6: a measured bound of 8 seconds for the hook of the close as a part of the promise.
- A defect older than this ticket, found by the measurement for CX3-2: with `log.showSignature=true` and signed commits
  `stapel check --history` ends with an error (`git diff ... No signature`).

Decisions of the agent, for the person to overrule: all are in Decisions with the mark `agent`. Those of the review: a second walk
with fixed diff settings (CX1-2), and a walk of names for the changed inputs under junit (CX2-1, CX3-1).

Deferred, all LOW, one small ticket together with the defect above:

- Tests to add: CX3-4 (`log.showRoot`, signatures, a failed walk), DR3-2 (a narrow range that starts elsewhere), CX4-2 (names of a
  commit outside the range and of a merge).
- CX4-1: file names that the reader of names takes apart wrongly, a name in the form of a commit header and a name that begins
  with a line feed.
- CXM-2: a `ticket.md` that is committed as a symbolic link is read at `HEAD` as the path of its target.

Measures: 15 steps; 10 were planned, 2 came from the orchestrator's own checks and 3 from code review. Four code review rounds
against 6 in STP-80, with 6 different MEDIUM defects inside the promise and no HIGH. `ticket.md` has about 50 KB against
65 KB. The wall time is about 36 h against 24 h. The builder used about 320 000 output tokens against 490 000. The change has
about 1360 source and 2430 test lines; the Frame estimated 500 and 800. What did not improve: all MEDIUM findings of code review
were in one file, the reader of the history, and four of them came from a setting of `git`. The spec said `as today` for the
configuration and named no setting. A ticket that replaces calls of a tool needs a table of the settings that each call reads.
Steps 11 and 12 each brought a defect that the next round found.
