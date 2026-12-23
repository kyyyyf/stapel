# STP-79 — Fewer stops of parallel tickets

## Description

Source: `docs/PLAN.md`, phase 3b, item 3b-7, parts 3b-7a to 3b-7d (ledger 2026-12-22). Lane C: the spec is written
while STP-75 and STP-78 build. The build comes after the merges of STP-75 and STP-76.

### Frame

**Problem.** Two tickets that build at once stop each other more than they must. A stop blocks the whole later
ticket, also when only one of its steps depends on the earlier one. A plain merge conflict stops it too. Each new
confirmation of a Spec asks for a new dependency review, and more than half of the rounds found nothing. A second
`stapel check` is refused, so an agent has to try again.

**Plan item:** 3b-7.

**Risk tags:** `guard` (which code writes a stop denies), `interface` (`stapel next`, `stapel depends`, `stapel brief`,
`stapel check`, the fields of a finding), `data` (the stop file and the lock file).

**Non-goals.** A build of three tickets at once; a merge that `stapel` makes or solves itself; the order in which
tickets are merged; the cargo lock and its slots; one check for several repositories of the machine; a judgment by
`stapel` itself that there is a dependency.

**Promise (closed list).**

1. Kinds. A dependency has the kind `spec`, `code` or `merge`. `spec` stops until the Spec of the earlier ticket is
   confirmed, as today. `code` stops until the close of the earlier ticket is in the branch of the later one.
   `merge`, and a conflict of the trial merge, stop nothing: they are a warning in `stapel next` and in the brief of
   the step.
2. Steps. A dependency may name the Plan steps of the later ticket that it concerns. Then only these steps stop:
   `stapel next` names the first step that is free, and the guard denies only the files of the stopped steps. A
   dependency that names no step, a step that the Plan does not have, or a step without a file stops the ticket.
3. Rounds. A new dependency round starts only when the confirmed contract, or the set of files that the Plan names,
   changed in one of the two tickets.
4. No agent. When the two tickets have no common file and no common blast radius, `stapel depends` records
   `no dependency found` itself.
5. Queue. A second `stapel check` in the repository waits for the first one, and one line names the running check.
6. Texts. The skill and the agent `stapel-depends` of `stapel init` describe items 1 to 5.

**Not promised.** That the agent names every step a dependency concerns; a dependency that comes from a changed
criterion with the same contract and the same files; a Plan whose steps get other numbers after the review; the
order of several waiting checks; a file name that the agent moves from a stopped step to a free one; a common file that
no Plan names and that a branch changes only after the review of the pair; protection from an agent that edits a stop file or `findings.jsonl` on purpose (5.8).

**Prior art.** STP-27 (rounds, stops, the trial merge, the merge review), STP-42 (the cargo lock that waits), STP-4 (the
check lock), STP-49 (the blast radius), STP-75 (the contract), STP-60 (the places).

**Size.** About 500 source and 900 test lines; 10 Plan steps. Route: full, auto (risk tags). When the Plan needs more
than 12 steps, the queue (item 5) moves to a ticket of its own.

<!-- stapel:places:begin -->
- places: 12 indexed, 0 unknown, 0 new, 2 not indexed
- place: crates/stapel-core/src/depends.rs
- place: crates/stapel-core/src/parallel.rs
- place: crates/stapel-core/src/records.rs
- place: crates/stapel-core/src/next.rs
- place: crates/stapel-core/src/guard.rs
- place: crates/stapel-core/src/worktree.rs
- place: crates/stapel-cli/src/depends.rs
- place: crates/stapel-cli/src/next.rs
- place: crates/stapel-cli/src/hook.rs
- place: crates/stapel-cli/src/brief.rs
- place: crates/stapel-cli/src/index.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/assets/skill.md
- place: crates/stapel-cli/assets/agents/depends.md
- radius: 42 dependent, 1 unit, 5 test, 93 system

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
system crates/stapel-cli/tests/check_spec.rs
system crates/stapel-cli/tests/check_target_change.rs
system crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
system crates/stapel-cli/tests/close_delta.rs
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
```
- left out: 101 of 141 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-23: Decision (the person): a third kind `code` stops the named steps until the earlier ticket is closed and
  merged into the branch; `spec` works as today and `merge` only warns. Today `merge` also means that a step needs the
  code of the earlier ticket (STP-40 step 8, STP-78 step 9). Rejected: two kinds, where `spec` waits for the merge;
  the text of the plan, where such a step only gets a warning. The plan item is changed by the ledger
  decision of 2026-12-23 on main.
- 2026-12-23: Decision (agent): a file that a stopped step and a free step both name stays writable; else the free
  step could not be built. Rejected: the guard finds the current step from the git history (slow in a hook).
- 2026-12-23: Decision (agent): a free step behind a stopped one is built first, as plan item 3b-7b says. The agent
  `stapel-depends` must therefore also name the later steps that need a stopped step.
- 2026-12-23: Decision (agent): the common blast radius leaves out `system` tests, because each code file here has
  about 93 of them, so every pair would have a common radius. Measured on the seven newest pairs, with the files their
  final Plans name: the two pairs of STP-77 have nothing in common, five need the agent.
- 2026-12-23: Decision (agent): the files that a branch changed count beside the files its Plan names. Older Plans did
  not name every file: STP-59 and STP-60 had a dependency in `lint.rs` and no common named file.
- 2026-12-23: Decision (agent): the contract in a round is the confirmed one, so an edit that waits for `stapel ok`
  starts no round.
- 2026-12-23: Decision (agent): the queue has no time limit, as the cargo lock has none; the check judges the commit
  that is `HEAD` when its turn comes.
- 2026-12-23: Assumption (agent): with a warning only, the ticket that merges second solves the conflict; the check and
  the merge review after that merge (STP-27) stay required.
- 2026-12-23: Decision (agent, SR1-5): a stopped step that names no file stops the whole ticket, because the guard
  cannot know its files. Rejected: a stop that the guard does not see.
- 2026-12-23: Decision (agent, SR1-17): when a stopped step already has an open RED, main is merged between this RED and
  its GREEN. It is the only exception from the rule of the plan: the GREEN needs the code that the merge brings.
- 2026-12-23: Decision (agent, SR1-6): a folder or an unknown bare name in a Plan step sends the pair to the agent.
- 2026-12-23: Decision (agent): while a merge that lifts a Stop is in progress, `stapel next` names `commit` in place of
  every build action, of `merge-main` and of `wait`, also when a free step is open: a step built on an unfinished merge would get into the merge
  commit.

## Spec

Terms (Contract and Confirmed are those of STP-75; earlier and later ticket, stop and trial merge are those of STP-27):

- **Named files**: the words of a Plan, or of one Plan step, that `stapel depends` reads as files today. A name
  without `/` stands for each file with that name. A leading `./` is dropped first.
- **Folder**: a word of a Plan with a final `/`, or a word with a `/` that is a directory in the checkout of the later
  ticket or holds a file that one of the two branches changed. A Folder is no file; the Half takes the word as it stands. A step
  names each file in its Folder.
- **Half**: the first 8 hex digits of a SHA-256 over the Confirmed Contract of a ticket and the sorted set of the Named
  files of its current Plan. When the Confirmed Description lacks a required Contract part or has a part twice, its
  whole text stands for the Contract; when its confirmation holds no text, the Half is the Spec hash of today.
- **Round**: `<EARLIER>:<Half of the earlier ticket>:<Half of the later ticket>`.
- **Touched files**: the Named files of a ticket and the files its branch changed since the merge base with the base
  branch, without `.stapel/tickets/` and `.stapel/process-ledger.jsonl`.
- **Area**: the Touched files and each `dependent`, `unit` and `test` file of their blast radius, read in the checkout of
  the later ticket; no `system` test. A file outside the index is there only by its own path.
- **Dependency**: a record of the stage `dependency` of a Round, with the current severity `HIGH` or `MEDIUM` and a
  verdict other than `false`. One without `waits` counts as `code`.
- **Stop**: a Dependency of the kind `spec` whose earlier ticket has no confirmed Spec and is not closed on the base
  branch, or one of the kind `code`; both end when `HEAD` holds the close of the earlier ticket.
  A dependency stop file that cannot be read is a Stop of the kind `code` without steps.
- **Warning**: a Dependency of the kind `merge`, or a conflict of the trial merge, until `HEAD` or the base branch holds
  that close.
- **Stopped step**: a step of the later Plan that a Stop names. A Stop that names no step, or a step that the Plan does
  not have or that has no Named file, stops the **whole ticket**: every step is a Stopped step. A **free step** is any
  other step.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a criterion, Design, Proof or the text of the Plan changes and is confirmed, and the Contract and the Named files stay, THE Round stays and `stapel next` asks for no new review; WHEN the Confirmed Contract or the set of Named files of one of the two tickets changes THE Round is a new one and `stapel next` names `dependency-review`. | `depends::round_follows_contract_and_files` |
| AC-2 | WHEN `stapel depends KEY` runs and the Areas of a pair have no common file THE command writes one LOW record with the claim `no dependency found` for the Round, removes the dependency stop file of the pair, writes no pack, and prints `round: <round>` and `recorded: no dependency found (no common file, no common blast radius)`; `stapel next` then asks for no review of the pair. | `depends::disjoint_pair_needs_no_agent` |
| AC-3 | IF one of these holds THEN the command writes the pack as today, records nothing, and prints after `round:` the first that holds: `agent: <KEY> has no Plan step`, `agent: <KEY> step <n> names no file`, `agent: <KEY> step <n> names <word>, which is no file` (a Folder, or a name without `/` that no file has), `agent: the index cannot answer: <reason>`, `agent: in common: <files>`, at most five joined by `, `, then ` and <n> more`. | `depends::agent_for_a_common_area` |
| AC-4 | WHEN `stapel depends KEY` runs again for a Round that has a record THE command records nothing more and writes the pack as today. | `depends::second_run_records_nothing` |
| AC-5 | WHEN `stapel findings import` reads a HIGH or MEDIUM record of the stage `dependency` THE `waits` is `spec`, `code` or `merge`, and `steps` is absent or a list of labels of the Plan, such as `["5","5a"]`, each once; IF not THEN it exits 2 with, after the place, `waits: must be spec, code or merge`, `waits: missing; HIGH and MEDIUM need spec, code or merge`, `steps: must be a list of step labels, each once` or `steps: the Plan has no step <label>`. | `depends::waits_and_steps_are_checked` |
| AC-6 | IF a LOW record or a record of another stage has `steps` THEN the import exits 2 with `steps: only a HIGH or MEDIUM record of the stage dependency has it`. | `depends::waits_and_steps_are_checked` |
| AC-7 | WHEN a pair has only Warnings THE `stapel next` names the action it names without them, `close` included, and the guard allows the code writes. | `parallel::warning_stops_nothing` |
| AC-8 | WHEN a pair has Warnings THE `stapel next` of the later ticket prints for each one `warning: <LATER> conflicts with <EARLIER> in <files>; the one merged second solves it` or `warning: <LATER> and <EARLIER>: <claim>`, the claim in one line of at most 200 characters, `(no text)` when the stop file has none; an unreadable conflict file gives `(unknown files)`; `--json` has the lines in `facts` with their `warning: `. | `parallel::warning_lines` |
| AC-9 | WHEN the hook after a commit finds a conflict THE context line is `stapel: <LATER> conflicts with <EARLIER> in <files>; the one merged second solves it`. | `parallel::conflict_stops_the_later` |
| AC-10 | WHEN a Stop of the kind `code` holds and the base branch has no close of the earlier ticket THE Stop stays, also when the Spec of the earlier ticket is confirmed, with the fact `blocked: <LATER> waits for <EARLIER> (needs its code)`. | `parallel::code_kind_waits_for_the_merge` |
| AC-11 | WHEN the base branch holds the close of a `code` Stop and `HEAD` does not THE Stop stays, also when the worktree and the branch of the earlier ticket are gone; `stapel next` names `merge-main` with `git merge <base>` where it would name `wait`; WHEN `HEAD` holds the close THE Stop is gone. | `parallel::code_kind_waits_for_the_merge` |
| AC-12 | WHEN Stops name steps THE `stapel next` prints for each `blocked: <LATER> step <labels> waits for <EARLIER> (<reason>)`, the labels joined by `, `, and passes over the Stopped steps when it looks for the next step; the `commit` and the `run-check` of the step point stay; IF only Stopped steps are left to build, or a Stopped step has an open RED, THEN `wait — <EARLIER>` of the first line, or `merge-main` when AC-11 holds for one of the Stops, takes the place of a build action, and of no other. | `step_stop::next_gives_the_free_step` |
| AC-13 | IF a Stop names no step, a step that the Plan does not have or a step without a Named file THEN the whole ticket stops: `stapel next` prints the `blocked:` line without steps and names `wait` in place of `build-step`, `green-step`, `run-check`, `code-review` and `close`, as today; WHEN every step is done and a Stop holds THE same five actions give way to `wait`. | `step_stop::whole_ticket_stops` |
| AC-14 | WHEN a Stop holds and the whole ticket does not stop THE guard denies an agent's write of a file that a Stopped step names and no free step names, with `writing <path> is denied: <the blocked line without its first word>; code of these steps waits`, and judges every other file as without the Stop; WHEN the whole ticket stops THE guard denies each code file with the ending `; code waits until the earlier ticket is merged`, as today; when AC-11 holds for the Stop the ending is `; merge <base> into the branch first`. | `step_stop::guard_denies_the_files_of_stopped_steps` |
| AC-15 | IF a dependency stop file cannot be read, is larger than 64 KiB or has an unknown kind THEN the whole ticket stops with the reason `unreadable stop file`; a stop file of an earlier version counts by its `kind`, without steps. | `step_stop::unreadable_and_old_stop_files` |
| AC-16 | WHEN `stapel brief KEY STEP` prints the brief of a step that a Warning or a Stop concerns THE last part is `## Parallel tickets` with the `warning:` and `blocked:` lines of that step; one that names no step concerns every step; the part does not count for the size limit; without such a line the brief is as before. | `brief::parallel_tickets_part` |
| AC-17 | WHEN `stapel check` finds the check lock held THE command prints `waiting for stapel check: <KEY>, pid <pid>, since <time>` once for each holder on stderr, waits with no time limit, and then judges everything again and checks the commit that is `HEAD` at that time; a holder file with only a pid gives `pid <pid>`; one that stays empty for a second gives `an unknown holder`. | `check_queue::second_check_waits` |
| AC-18 | IF a check has a refusal of its own (a dirty tree, no steps, no `[check]`) THEN it exits 2 before it waits; IF the refusal is there only when its turn comes THEN it exits 2 then and frees the lock. | `check_queue::refusals_do_not_wait` |
| AC-19 | IF `stapel check` starts inside a run of `stapel check` of the same repository THEN it exits 2 with `another stapel check runs in this repository (pid <pid>)` and does not wait; a check of another repository inside that run goes on; the notice of a dead holder stays `notice: took over the check lock of process <pid>, which is not running`, with the pid alone. | `check_queue::nested_check_is_refused`, `check_queue::dead_holder_is_named_by_its_pid` |
| AC-20 | THE skill that `stapel init` writes names the three kinds, the steps of a dependency, the warning, the record without an agent and the queue; THE agent `stapel-depends` gives `steps`, names also each later step that needs a stopped one, and takes `code` for a step that needs the merged code and `merge` only for a conflict. | `init_process::texts_name_the_kinds_and_steps` |
| AC-21 | WHEN a merge is in progress whose `MERGE_HEAD` holds the close of the earlier ticket THE guard judges a write as without the Stop of that ticket, so that the conflicts can be solved, and `stapel next` names `commit` with `git status` in place of `merge-main`. | `step_stop::merge_in_progress_lifts_the_denial` |

### Guarantees

- **Promised:** item 1 by AC-5, AC-7 to AC-11, AC-15, AC-16 and AC-21; item 2 by AC-5, AC-6 and AC-12 to AC-16; item 3 by
  AC-1; item 4 by AC-2 to AC-4; item 5 by AC-17 to AC-19; item 6 by AC-20. Unchanged: which of two tickets is the
  earlier one; the denial of code while a round has no record; `can go on:`; the removal of an
  obsolete stop, except the `code` stop of AC-11; the
  merge review and the check after a merge of main; the exit codes and the records of `stapel check`.
- **Not promised:** the Frame's list; a folder of a Plan that changes meaning; an effect through a file outside the
  index, such as `Cargo.toml` or a toolchain file, that the other ticket does not touch.
- **One more round:** the form of a Half is new, so each pair that is open at the merge of this ticket gets one new
  round.

## Test plan

Test files in `crates/stapel-cli/tests/`: the new files `step_stop.rs` and `check_queue.rs`, and `depends.rs`,
`parallel.rs`, `brief.rs`, `check.rs` and `init_process.rs`. The fixtures are the two ticket worktrees of
`two_ticket_worktrees` in temporary git repositories. A held check lock is a file that the test locks itself; the
test frees it after it has read the waiting line, so no test sleeps for a fixed time. Each wait of a test ends after 60
seconds with a failure. Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: the targets of these
files, and `check_times`, `next`, `next_points`, `next_provisional`, `hook`, `hook_post`, `findings`, `triage`, `contract`, `close`,
`close_agent`, `check_failing`, `check_levels` and `flow` in the steps that change their code; before each GREEN also
`ticket_drift` (the ticket lint) and `fixtures` (the private-data test).

Old tests that ask for the old behaviour change in the RED of their step (`depends::dependency_review_named` stays: its
fixture confirms no Description text, so its Half is the Spec hash); `parallel::stopped_ticket_waits` again in step 4 (the reason text)
and in step 5 (a file of 5 KiB is now read);
`depends::confirmed_dependency_stops` and `depends::false_verdict_lifts_the_stop` (step 3); `parallel::conflict_stops_the_later`,
`parallel::stopped_ticket_waits`, `parallel::trial_merge_edges` and
`hook_post::config_fault_with_parallel_conflict` (step 3);
`check::refuses_a_second_check_and_takes_over_a_dead_lock` and `check_times::no_clean_without_a_cargo_check`, which
start the check with the lock held, expect the waiting line and then end that check (step 9). `check::cargo_runs_with_the_allow_list_only` and
`check::cargo_runs_see_every_allowed_variable_and_one_cargo` expect the mark of the held lock (step 9), and
`init_process::depends_agent_fields` the three kinds (step 10). The Plans of
`depends::pack_holds_both_tickets` and `depends::pack_cut` have no common file; they get one in a commit of its own
before the RED of step 8, with a `history:` line, because both tests pass before and after. `check_queue::nested_check_is_refused`
passes today, so it is a coverage test: it guards the new wait against a check that waits for itself.

| Category | Cases | Tests |
|---|---|---|
| Round stays | a changed criterion, Design, Proof; a Plan with other words and the same files, in another order; a file named twice; an edited promise before its ok | `depends::round_follows_contract_and_files` |
| Round changes | a confirmed new promise, in the earlier and in the later ticket; a file added to a Plan and one taken out; a Folder with a final `/` added; a Description with no Frame labels that changed; a confirmation with no text (the Spec hash) | `depends::round_follows_contract_and_files` |
| No agent | two Plans with other files and no common dependent; a common `system` test only (still recorded); two earlier tickets, one disjoint and one not (one record, one pack); a stop file of an older round (removed) | `depends::disjoint_pair_needs_no_agent` |
| Agent | one file in both Plans; `lint.rs` in one Plan and its full path in the other; a file of one in the radius of the other; two files with one common dependent; a file changed on the branch and in no Plan; a step without a file; a step with a file and a folder; a folder without a final `/`, with files in the checkout and with files of a branch only; the same new file by its bare name in both Plans; no Plan steps; no grammar library; six common files | `depends::agent_for_a_common_area` |
| Second run | after the record of `stapel`; after a record of the agent | `depends::second_run_records_nothing` |
| Fields | each kind; `steps` with `5` and `5a`; an empty list, a number, a label twice, a label the Plan lacks; `steps` in a LOW record and in a code-review record; `waits` missing and `other` | `depends::waits_and_steps_are_checked` |
| Warning | a `merge` record; a conflict; both; at `build-step`, `run-check`, `code-review` and `close` | `parallel::warning_stops_nothing` |
| Warning lines | one and two files; a claim of 201 characters with a line end; an unreadable conflict file; an old stop file without a claim; `--json`; the lines gone when the base branch holds the close | `parallel::warning_lines` |
| Hook line | a conflict after a commit | `parallel::conflict_stops_the_later` |
| Code kind | the earlier Spec confirmed and stale; the close on the base branch only, with the worktree and branch of the earlier ticket there and removed; the close in `HEAD`; a `spec` and a `code` record of one pair; a record without `waits` | `parallel::code_kind_waits_for_the_merge` |
| Free step | a stop of step 2 of three with step 1 open, done, and with an open RED; a stop of step 2 with its RED open; all free steps done; two stops of two earlier tickets (`wait` names the first, `merge-main` when one close is on the base branch); step 1 GREEN with the step point on (`run-check --level steps`, then step 3) and with a dirty tree (`commit`); the last free step GREEN with a dirty tree (`commit`, not `wait`); a Stopped step that is already GREEN | `step_stop::next_gives_the_free_step` |
| Whole ticket | a stop of step 2 and a second one without steps (both lines, the first with its step); no `steps`; a step that left the Plan; a step without a file; a step with only a folder, with and without the final `/`; a Plan section with another title in `stapel.toml` (a stop with steps stays one); every step done and a stop of step 1 | `step_stop::whole_ticket_stops` |
| Guard files | a file of the stopped step only; of both; of no step; a new test file; a name without `/`; `.stapel/` and `docs/`; a name with `./`; a folder beside a file in the stopped step, with and without the final `/`, also one that does not exist yet (its files are denied); the same folder in a free step (writable); no build permit (denied as today); the whole ticket; the close on the base branch (the ending with `merge`) | `step_stop::guard_denies_the_files_of_stopped_steps` |
| Merge in progress | a conflicted merge of the base branch: a file of the Stopped step and, with a whole-ticket stop, any file (both allowed, `next` names `commit`, with every step built, with an open step and with an open RED); a merge of another branch (denied) | `step_stop::merge_in_progress_lifts_the_denial` |
| Stop files | a valid file of 10 KiB with steps (its steps count); not JSON; over 64 KiB; an unknown kind; not JSON with the close on the base branch and the earlier worktree and branch gone (still stopped); an old file of the kind `merge` (a Warning) and of the kind `spec` (the whole ticket) | `step_stop::unreadable_and_old_stop_files` |
| Brief | a warning without steps; a warning and a stop of this step; of another step only (no part); a KEY that is not the branch ticket (no part); a brief at 1600 tokens with a warning (printed) | `brief::parallel_tickets_part` |
| Queue | one holder; a second holder after the first (two lines); a holder file with a pid only and an empty one; an empty file that gets its text at once (one line); a commit made during the wait (the new `HEAD` is checked) | `check_queue::second_check_waits` |
| Queue refusals | a dirty tree and no steps with a held lock; a tree that gets dirty during the wait, then a next check that runs | `check_queue::refusals_do_not_wait` |
| Nested | a step test that runs `stapel check` in its own copy; one that runs it in another repository | `check_queue::nested_check_is_refused` |
| Dead holder | a file with the new holder text and one with a pid only | `check_queue::dead_holder_is_named_by_its_pid` |
| Texts | the sentences of the skill and the lines of the agent; the installed files of this repository | `init_process::texts_name_the_kinds_and_steps` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `parallel::wait_edges`, `parallel::trial_merge_edges`, `hook_post::config_fault_with_parallel_conflict`, `step_stop::merge_in_progress_lifts_the_denial`, `check_queue::dead_holder_is_named_by_its_pid`, `check::refuses_a_second_check_and_takes_over_a_dead_lock`, `depends::round_follows_contract_and_files`, `depends::disjoint_pair_needs_no_agent`, `depends::agent_for_a_common_area`, `depends::second_run_records_nothing`, `depends::waits_and_steps_are_checked`, `parallel::warning_stops_nothing`, `parallel::warning_lines`, `parallel::conflict_stops_the_later`, `parallel::code_kind_waits_for_the_merge`, `step_stop::next_gives_the_free_step`, `step_stop::whole_ticket_stops`, `step_stop::guard_denies_the_files_of_stopped_steps`, `step_stop::unreadable_and_old_stop_files`, `brief::parallel_tickets_part`, `check_queue::second_check_waits`, `check_queue::refusals_do_not_wait`, `check_queue::nested_check_is_refused`, `init_process::texts_name_the_kinds_and_steps` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `waits` | `spec`, `code`, `merge` | — | absent: exit 2 for HIGH and MEDIUM | another word: exit 2 | exact word | `depends::waits_and_steps_are_checked` |
| `steps` | list of step labels | 1 / the steps of the Plan | absent: the whole ticket; an empty list: exit 2 | not a list, a number, twice, not in the Plan: exit 2 | exact label | `depends::waits_and_steps_are_checked` |
| Named files of a Plan | words in backticks | 0 / not bounded | a step without one: the agent; for a stop the whole ticket | a test name or a command is no file, as today | exact path; a name without `/` by file name | `depends::agent_for_a_common_area` |
| Stop file | JSON written by `stapel` | — / 64 KiB | the whole ticket stops | the whole ticket stops | exact labels | `step_stop::unreadable_and_old_stop_files` |
| Holder text of the check lock | one line | — | `an unknown holder` | printed as it is, in one line of at most 200 characters | exact text | `check_queue::second_check_waits` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | history shape: merge commits, rebased, squashed or amended history | the close is read at `HEAD` and at the base branch, as today | `parallel::code_kind_waits_for_the_merge` |
| git | shallow clone; SHA-256; submodules | as today | not promised |
| git | detached HEAD; linked worktrees, also gone ones | such a checkout is no parallel ticket, as today | `parallel::wait_edges` |
| git | paths with spaces, newlines, glob characters; renames | a changed path counts as git names it, both sides of a rename; a Plan names no path with a space | not promised |
| git | commit messages with control bytes; configuration | not read | not promised |
| git | a merge in progress | `MERGE_HEAD` is read; it lifts the denial when it holds the close | `step_stop::merge_in_progress_lifts_the_denial` |
| git | dirty tree | uncommitted code files do not count as Touched; the check refuses them | `check_queue::refusals_do_not_wait` |
| cargo | every dimension | no change of a cargo run; the cargo lock is taken after the check lock, as today | not promised |
| claude-code | permission mode; settings; transcripts | not read by this ticket | not promised |
| claude-code | environment of hook processes; the time limit of a hook | the guard reads the two tickets and the stop files, never the index | `step_stop::guard_denies_the_files_of_stopped_steps` |
| claude-code | the time limit of a Bash call ends a waiting check | the wait holds no lock, so nothing is left; the skill says to run the check in the background | `init_process::texts_name_the_kinds_and_steps` |
| os | processes: a killed holder, pid reuse | the lock of the system is free when its holder ends; the notice of a taken-over lock stays | `check::refuses_a_second_check_and_takes_over_a_dead_lock` |
| os | case-insensitive names; symlinks; permissions; time zones; WSL | as today | not promised |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| builds a stopped step because `stapel next` offered another one | the guard denies the files that only this step names | `step_stop::guard_denies_the_files_of_stopped_steps` |
| moves a file name from the stopped step to a free one | the file is writable; no new round | not promised |
| takes the stopped step out of the Plan | the stop then holds the whole ticket | `step_stop::whole_ticket_stops` |
| names no file in the Plan, so that nothing is in common | the agent is needed, the record is not written | `depends::agent_for_a_common_area` |
| calls a needed piece of code a `merge` dependency | a warning only; the texts of the agent say which kind to take | `init_process::texts_name_the_kinds_and_steps` |
| imports `no dependency found` itself, without a review | as today, the record names the agent | not promised |
| deletes a stop file or the lock file with a shell command | — | not promised |
| starts a check again and again while one runs | each one waits; one runs at a time | `check_queue::second_check_waits` |

**Review Focus:** a stop that comes while a step is half built (`step_stop::next_gives_the_free_step`); a round that
becomes new while a stop of the old round is on disk (the review comes first and then writes the stop again:
`depends::confirmed_dependency_stops`); a ticket that has two earlier tickets with different kinds
(`step_stop::next_gives_the_free_step`); an open ticket whose stop file an older `stapel` wrote
(`step_stop::unreadable_and_old_stop_files`); a step test that starts a check inside a check
(`check_queue::nested_check_is_refused`).

**Author self-check.** Done on 2026-12-23, again after spec review rounds 1 and 2: each promise item maps to criteria in Guarantees, each criterion to a test in
the Test plan, the Proof and the Plan.

## Design

### Facts

- F-1: `depends::earlier_pairs` (`crates/stapel-core/src/depends.rs`) builds the round from `records::spec_hash8`, the hash
  of the last Spec confirmation; the guard, `stapel next`, the import and `stapel depends` all read this function.
- F-2: `depends::sync_stops` writes one stop file for a pair, `<LATER>/<EARLIER>-dependency.json`, with one `kind`, and
  `merge` wins over `spec`. `parallel::trial_merges` (`crates/stapel-core/src/parallel.rs`) writes
  `<EARLIER>-conflict.json`.
- F-3: `parallel::waits` ends a stop when the close is in `HEAD` or on the base branch. For the kind `code` the second is
  too early: the branch does not have the code yet. `stapel next` names `merge-main` today only after the last step.
- F-4: `guard::decide_write` (`crates/stapel-core/src/guard.rs`) denies every code file at the first wait.
- F-5: `Lock::take` (`crates/stapel-core/src/worktree.rs`) locks `check.lock` in the common git folder, so it covers every
  worktree of the repository; the file holds only the pid.
- F-6: the copy in which `stapel check` runs the tests is a worktree of the same repository, so a check that a test
  starts there would wait for its own parent.
- F-7: `index::radius` (`crates/stapel-cli/src/index.rs`) gives `dependent`, `unit`, `test` and `system` lines. Only the
  binary can read it, not `stapel-core`.
- F-8: STP-75 has `contract::contract_text` in the new file contract.rs of `stapel-core`.

### Shape

- `crates/stapel-core/src/depends.rs`: the Half from the Confirmed Description of `state.json` and the Plan of the
  `ticket.md` of each worktree; `sync_stops` writes the file with `stops`, a list of objects with `kind`, `steps` and `claim`,
  beside the old `kind`, which is the strongest one of the pair: `code`, then `spec`, then `merge`; a function for the Named files of one step; Stopped steps and Warnings of a ticket.
- `crates/stapel-core/src/parallel.rs`: `waits` gives the Stops with their steps; a new function gives the Warnings; a
  conflict file is only a Warning; the read limit is 64 KiB. `prune_stops` keeps a `code` stop whose close is on the base
  branch, also without a worktree and a branch; an unreadable file counts as `code`. A Stop has the mark `close on base`, and `MERGE_HEAD` is read with
  `closed_at`.
- `crates/stapel-core/src/records.rs`: `check_record` takes `code` and `steps`, with the labels of the Plan as an argument.
- `crates/stapel-core/src/next.rs`: `History` gets the Stopped steps, and `history_action` passes over them; when only
  Stopped steps are left it gives a `wait` that the binary turns into `merge-main` when the base branch has the close.
- `crates/stapel-core/src/guard.rs`: with steps, the file against the Named files of the Stopped and the free steps.
- `crates/stapel-cli/src/next.rs`, `crates/stapel-cli/src/hook.rs`, `crates/stapel-cli/src/brief.rs`: the lines. The brief
  adds its part after `assemble`, so the size limit does not see it.
- `crates/stapel-cli/src/depends.rs`: the Areas of a pair and the record, written through the same function as an import,
  with the id `D-<round>`.
- `crates/stapel-core/src/worktree.rs` and `crates/stapel-cli/src/check.rs`: `Lock::take` gives the holder text; the check
  judges its refusals, tries the lock, waits when it is held, and after a wait starts its judgment again
  from the reading of `stapel.toml`. The holder text is `<KEY>, pid <pid>, since <time>`. A mark in the environment, the path of the held lock,
  tells a nested check of the same repository to refuse, as the cargo lock does with its mark.

As built, beyond the lines above:

- Half: the Contract, an empty line and the sorted Named files and Folders, one in a line, are hashed. A `.` part of a
  word is dropped at every place.
- Stops: the entries of one kind and one pair are one Stop with the steps of all; one entry without a usable step makes it
  a Stop of the whole ticket. A Stop has `close_on_base`, the name of the base branch. A Warning has its steps too.
- `merge_lifts_stop` in parallel.rs says that a merge in progress holds the close of an earlier ticket with a stop file.
- `History` has `stopped` and `stop_for` only when every Stop names steps; else the binary replaces the action.
- The record without an agent is written by `append` in `crates/stapel-cli/src/findings.rs`, as an import; its role is
  `depends` and its importer `stapel`. `Radius` has `area`, the paths without `system` tests.
- The order of the reasons in `stapel depends` is that of AC-3 over both tickets, the earlier one first.
- The mark of the held lock is `STAPEL_CHECK_LOCK_HELD` in `crates/stapel-core/src/runner.rs`, in the list of variables that
  reach a cargo run. A mark counts only while the lock is held. The waiting check tries again every 50 ms.
- After a wait the lines of the spec tree are printed again only when they hold a finding.
- `Ticket::plan_body` in `crates/stapel-core/src/tickets.rs` reads the Plan under the title that the `stapel.toml` of the checkout of that
  ticket gives it; without a readable Plan a Stop holds the whole ticket.
- The guard compares by path parts: a word with a `/` names the file and every file below it. The scan makes no git call, so a
  Folder that only the earlier branch has counts there as a word of the step, and the guard denies the files below it.

Rejected: a stop file for each step (many files to remove); a hash of each step in the round (a fix step after a code
review would start a round); the index in the guard (too slow for a hook); a queue with tickets in a file (a killed
waiter would leave its entry).

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `depends::round_follows_contract_and_files` |
| AC-2 | `depends::disjoint_pair_needs_no_agent` |
| AC-3 | `depends::agent_for_a_common_area` |
| AC-4 | `depends::second_run_records_nothing` |
| AC-5 | `depends::waits_and_steps_are_checked` |
| AC-6 | `depends::waits_and_steps_are_checked` |
| AC-7 | `parallel::warning_stops_nothing` |
| AC-8 | `parallel::warning_lines` |
| AC-9 | `parallel::conflict_stops_the_later` |
| AC-10 | `parallel::code_kind_waits_for_the_merge` |
| AC-11 | `parallel::code_kind_waits_for_the_merge` |
| AC-12 | `step_stop::next_gives_the_free_step` |
| AC-13 | `step_stop::whole_ticket_stops` |
| AC-14 | `step_stop::guard_denies_the_files_of_stopped_steps` |
| AC-15 | `step_stop::unreadable_and_old_stop_files` |
| AC-16 | `brief::parallel_tickets_part` |
| AC-17 | `check_queue::second_check_waits` |
| AC-18 | `check_queue::refusals_do_not_wait` |
| AC-19 | `check_queue::nested_check_is_refused`, `check_queue::dead_holder_is_named_by_its_pid` |
| AC-20 | `init_process::texts_name_the_kinds_and_steps` |
| AC-21 | `step_stop::merge_in_progress_lifts_the_denial` |

## Plan

Route: full (tags `guard`, `interface`, `data`), auto. The build starts when STP-75 and STP-76 are on main and main is
merged into the branch.

1. The round (AC-1; test `depends::round_follows_contract_and_files`): RED in `crates/stapel-cli/tests/depends.rs`; GREEN
   in `crates/stapel-core/src/depends.rs` and `crates/stapel-core/src/records.rs`.
2. The fields of a record (AC-5, AC-6; test `depends::waits_and_steps_are_checked`): RED in
   `crates/stapel-cli/tests/depends.rs`; GREEN in `crates/stapel-core/src/records.rs`.
3. The warning (AC-7, AC-8, AC-9; tests `parallel::warning_stops_nothing`, `parallel::warning_lines`,
   `parallel::conflict_stops_the_later`): RED in `crates/stapel-cli/tests/parallel.rs`,
   `crates/stapel-cli/tests/hook_post.rs` and `crates/stapel-cli/tests/depends.rs`; GREEN in `crates/stapel-core/src/parallel.rs`,
   `crates/stapel-core/src/depends.rs`, `crates/stapel-cli/src/next.rs` and `crates/stapel-cli/src/hook.rs`.
4. The kind `code` (AC-10, AC-11; test `parallel::code_kind_waits_for_the_merge`): RED in
   `crates/stapel-cli/tests/parallel.rs`; GREEN in `crates/stapel-core/src/parallel.rs`,
   `crates/stapel-core/src/guard.rs` and `crates/stapel-cli/src/next.rs`.
4a. The merge while a step is open (AC-11; test `parallel::code_kind_waits_for_the_merge`): step 4 named `merge-main` only
   after the last step. RED in `crates/stapel-cli/tests/parallel.rs`; GREEN in `crates/stapel-core/src/parallel.rs` and
   `crates/stapel-cli/src/next.rs`.
5. The free step (AC-12, AC-13, AC-15; tests `step_stop::next_gives_the_free_step`, `step_stop::whole_ticket_stops`,
   `step_stop::unreadable_and_old_stop_files`): RED in `crates/stapel-cli/tests/step_stop.rs`; GREEN in
   `crates/stapel-core/src/depends.rs`, `crates/stapel-core/src/parallel.rs`, `crates/stapel-core/src/next.rs` and
   `crates/stapel-cli/src/next.rs`.
6. The guard (AC-14, AC-21; tests `step_stop::guard_denies_the_files_of_stopped_steps`,
   `step_stop::merge_in_progress_lifts_the_denial`): RED in
   `crates/stapel-cli/tests/step_stop.rs`; GREEN in `crates/stapel-core/src/guard.rs` and
   `crates/stapel-core/src/parallel.rs`.
6a. The commit of a merge while a step is open (AC-21; test `step_stop::merge_in_progress_lifts_the_denial`): step 6 named
   `commit` only after the last step. RED in `crates/stapel-cli/tests/step_stop.rs`; GREEN in
   `crates/stapel-core/src/parallel.rs` and `crates/stapel-cli/src/next.rs`.
7. The brief (AC-16; test `brief::parallel_tickets_part`): RED in `crates/stapel-cli/tests/brief.rs`; GREEN in
   `crates/stapel-cli/src/brief.rs`.
8. First the commit with the `history:` line that the Test plan names. The record without an agent (AC-2, AC-3, AC-4; tests `depends::disjoint_pair_needs_no_agent`,
   `depends::agent_for_a_common_area`, `depends::second_run_records_nothing`): RED in
   `crates/stapel-cli/tests/depends.rs`; GREEN in `crates/stapel-cli/src/depends.rs`, `crates/stapel-cli/src/index.rs`
   and `crates/stapel-core/src/records.rs`.
9. The queue (AC-17, AC-18, AC-19; tests `check_queue::second_check_waits`, `check_queue::refusals_do_not_wait`,
   `check_queue::dead_holder_is_named_by_its_pid`, `check_queue::nested_check_is_refused`): RED in
   `crates/stapel-cli/tests/check_queue.rs`, `crates/stapel-cli/tests/check.rs` and
   `crates/stapel-cli/tests/check_times.rs`; GREEN in `crates/stapel-core/src/worktree.rs` and
   `crates/stapel-cli/src/check.rs`. After the GREEN, a coverage commit `step 9 coverage:` adds only
   `check_queue::nested_check_is_refused`.
10. The texts (AC-20; test `init_process::texts_name_the_kinds_and_steps`): RED in
    `crates/stapel-cli/tests/init_process.rs`; GREEN in `crates/stapel-cli/assets/skill.md`,
    `crates/stapel-cli/assets/agents/depends.md`, `crates/stapel-cli/src/depends.rs` (the task text of the pack) and the
    installed files under `.claude/` that `stapel init` of the branch writes.
11. A merge that lifts one of two Stops (AC-21; test `step_stop::merge_in_progress_lifts_the_denial`): `commit` also in
    place of the `wait` for the other earlier ticket. RED in `crates/stapel-cli/tests/step_stop.rs`; GREEN in
    `crates/stapel-cli/src/next.rs`.
12. The title of the Plan (CR1-1; tests `step_stop::whole_ticket_stops`, `depends::round_follows_contract_and_files`): RED in
    `crates/stapel-cli/tests/step_stop.rs` and `crates/stapel-cli/tests/depends.rs`; GREEN in
    `crates/stapel-core/src/depends.rs`, `crates/stapel-core/src/parallel.rs` and `crates/stapel-core/src/guard.rs`.
13. A folder is no file (CX1-1, CX1-3; tests `depends::agent_for_a_common_area`, `step_stop::whole_ticket_stops`,
    `step_stop::guard_denies_the_files_of_stopped_steps`): RED in `crates/stapel-cli/tests/depends.rs` and
    `crates/stapel-cli/tests/step_stop.rs`; GREEN in `crates/stapel-cli/src/depends.rs`,
    `crates/stapel-core/src/depends.rs`, `crates/stapel-core/src/parallel.rs` and `crates/stapel-core/src/guard.rs`.
14. The Folder in the round (CX2-1, CX2-4; test `depends::round_follows_contract_and_files`): RED in
    `crates/stapel-cli/tests/depends.rs`; GREEN in `crates/stapel-core/src/depends.rs` and `crates/stapel-cli/src/depends.rs`.

## Review

Reviewers: spec review by `stapel-spec-reviewer`, two rounds; criteria review by `stapel-spec-reviewer`, two rounds. Code
review:

| Round | Scope | Reviewers |
|---|---|---|
| 1 | steps 1 to 11 | reviewer, external, drift |
| 2 | steps 12 and 13, the whole ticket | reviewer, external |
| 3 | step 14, the whole ticket | external |
| merge | the merge b976b94a of STP-75, STP-76 and STP-78 | reviewer |

Round 1 found that a folder without a final `/` counted as a file, so that `stapel depends` could miss a dependency and the
guard could allow a write; and that the new readers of the Plan took a fixed title. Round 2 found that a folder with a final
`/` was not in the round. Round 3 has no HIGH and no MEDIUM finding, and the merge round has no finding.

The first criteria review said that the repair of round 1 was wider than the promise. The person decided on 2026-12-23: a
folder of a stopped step stops only the files of that folder.

The full check at `a67ee615` passes: 16 steps, 1840 tests, 0 failed, the pyramid holds; the tests ran 1176 s.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 3 | 11 | 9 | 0 | defer 1, patch 22 |
| spec-review | 2 | external | 0 | 4 | 3 | 0 | patch 7 |
| code-review | 1 | drift, external, reviewer | 0 | 3 | 7 | 0 | defer 3, no-change 4, patch 3 |
| code-review | 2 | external, reviewer | 0 | 2 | 5 | 0 | defer 2, no-change 3, patch 2 |
| code-review | 3 | external | 0 | 0 | 1 | 0 | defer 1 |
| code-review | merge:b976b94a | reviewer | 0 | 0 | 1 | 0 | no-change 1 |
| criteria-review | c-702cad3badc9 | external | 0 | 1 | 2 | 0 | no-change 1, patch 2 |
| criteria-review | c-c325a97fba48 | external | 0 | 0 | 2 | 0 | no-change 2 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | a67ee61 | 2026-12-23T21:28:36Z | cached 15, pass 1 |
<!-- stapel:review:end -->

## Summary

Two parallel tickets stop each other less (plan item 3b-7):

- A dependency has the kind `spec`, `code` or `merge`. `merge` and a conflict of the trial merge only warn.
- A dependency can name steps. Then only these steps stop: `stapel next` gives the first free step, and the guard denies
  only the files and folders of the stopped steps.
- A new dependency review is asked only when the confirmed contract or the files of a Plan change.
- `stapel depends` records `no dependency found` itself when the two tickets have nothing in common.
- A second `stapel check` waits for the first one and names it.
- The skill and the agent `stapel-depends` describe this.

What a person notices: each pair of tickets that is open at the merge gets one new review round. A check that waits has no
time limit, so it runs in the background.

Decisions of the agent, for the person to overrule: all are in Decisions with the mark `agent`. The one of the build: while a
merge that lifts a stop is in progress, `stapel next` names `commit` in place of every other build action.

A proposal outside the promise, for the person: CX1-2 (MEDIUM). The round reads the Plan as it is in the worktree of the
other ticket, also before its commit; a draft there can ask for a review too early. The Plan at the `HEAD` of the branch would
be steadier.

Deferred, all LOW:

- SR1-23: a stop that keeps the text of its step.
- CR1-4: a notice can stand twice after a wait for another check.
- CX1-4: small points on stops without a base branch and on several earlier tickets.
- CR2-3: three older readers take the fixed title Plan.
- CX2-3: a folder in the text of a Plan before its first step asks for no agent.
- CX3-1: a `.` part in the middle of a path is tested only through the round.

Measures: 16 steps; 10 were planned, 3 repaired a gap that the orchestrator saw during the build, and 3 came from code review.
Three code review rounds, as in STP-78. `ticket.md` has about 48 KB against 39 KB. The wall time is about 8 h against 22 h, with
6 returns of the person against 14. The builder used 388 000 output tokens against 147 000. The three gaps of the build had
one cause: the fixture of the test had every step built, so the state in the middle of a build was not tested. A test of
`stapel next` needs a case with an open step.
