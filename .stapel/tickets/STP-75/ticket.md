# STP-75 — One approval per ticket

## Description

Source: `docs/PLAN.md`, phase 3b, item 3b-6, parts 3b-6a, 3b-6b, 3b-6c, 3b-6e and 3b-6f (ledger 2026-12-22).
Lane C: the spec is written while STP-73 and STP-74 build.

### Frame

**Problem.** A confirmation covers the text of every section, so each change of a criterion, of Design or of
the Plan asks the person again: STP-66 to STP-72 took 3 to 10 `stapel ok` each. The person wants to approve what
the ticket promises, once.

**Plan item:** 3b-6.

**Risk tags:** `guard` (the build permit, a close with no dialog), `interface` (a level of `[process] dialogs`,
a stage of `stapel review start`, `report.md`, `stapel next`).

**Non-goals.** An answer to a question that permits its ledger decision (3b-6d); fixed ids of the process rules
(3b-6g); fewer stops of parallel tickets (3b-7); a change of the levels `all` and `close`; the dialogs of
`.stapel/stapel.toml`, the guards folder, `stapel pyramid` and `stapel ledger add --kind decision`; a judgment
by `stapel` itself whether a criterion is weaker.

**Promise (closed list).** Items 2 to 6 hold only at the level `spec`.

1. Level. `[process] dialogs` may be `spec`. An absent key still means `all`. The starter `stapel.toml` of
   `stapel init` and the one of this repository set `spec`.
2. Contract. The contract is the promise, the non-goals and the risk tags of the Frame, and the
   `### Spec delta` when there is one. The first `stapel ok KEY` confirms every section, as today. After it, on
   every route, a change outside the contract needs no `stapel ok`: the build goes on. A change of the contract,
   or a contract part that is missing or doubled, stops the build until `stapel ok KEY`.
3. Changed criteria. A change of the Spec section (criteria, terms, guarantees) since the person's last
   confirmation needs an independent review against the contract, from a pack of
   `stapel review start KEY --stage criteria`. `stapel next` asks for it before code review and before the
   close. A
   review counts only for the text it read.
4. Criteria for the person. A removed criterion, and a changed one that the reviewer reports as weaker or
   outside the contract, waits for the person; the build stops until the person answers.
5. Close. `stapel close` by the main agent runs with no dialog when the contract is the confirmed one, no
   changed criterion waits for a review or for the person, no HIGH or MEDIUM finding inside the promise is
   open or deferred, every step of the confirmed Plan is still in the Plan, and `stapel next` names the close, so
   the work is finished. With such a finding, a missing step or work left, it asks and names it. Every refusal of today stays, the current
   passing check included; the records name a close with no dialog as the agent's.
6. Report. The close writes `.stapel/tickets/<KEY>/report.md`: the Decisions lines marked `agent`, the criteria
   changed since the confirmation with their diff, and the deferred findings. No answer is needed. A ticket that
   never had a `stapel ok` closes with no report. The guard denies an agent's edit of the report.
7. Skill. The skill of `stapel init` describes the level: one dialog of at most four questions before the
   spec, every other choice an assumption of the agent on the page, one `stapel ok`, the criteria review and
   the report.

**Not promised.** Protection from an agent that forges a review record or a confirmation on purpose (5.8); that
the reviewer finds every weaker criterion; a notice of a changed Test plan, Design or Plan outside git history, apart from a removed step (item 5).

**Prior art.** STP-2 (grants, the close), STP-36 (`dialogs = "close"`, the provisional permit, the close
refusal), STP-32 (the page), STP-72 (the delta and its Base record), `stapel depends` (a review round bound
to a text).

**Size.** About 550 source and 1000 test lines; 10 to 12 Plan steps. Route: full, auto (risk tags). When the
Plan needs more than 12 steps, the report (item 6) moves to the next ticket. The build took 11 steps; code review
round 1 added five fix steps, round 2 three, round 3 two and round 4 two.

<!-- stapel:places:begin -->
- places: 14 indexed, 0 unknown, 0 new, 2 not indexed
- place: crates/stapel-core/src/config.rs
- place: crates/stapel-core/src/stage.rs
- place: crates/stapel-core/src/next.rs
- place: crates/stapel-core/src/confirm.rs
- place: crates/stapel-core/src/dialog.rs
- place: crates/stapel-core/src/guard.rs
- place: crates/stapel-core/src/review.rs
- place: crates/stapel-core/src/inbox.rs
- place: crates/stapel-core/src/page.rs
- place: crates/stapel-cli/src/close.rs
- place: crates/stapel-cli/src/ok.rs
- place: crates/stapel-cli/src/review.rs
- place: crates/stapel-cli/src/next.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/assets/skill.md
- place: .stapel/stapel.toml
- radius: 46 dependent, 1 unit, 14 test, 88 system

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
test crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
test crates/stapel-cli/tests/close_delta.rs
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
- left out: 109 of 149 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-22: Decision (the person): the contract also holds the risk tags, because they set the number of
  reviewers. Rejected: the plan's text (promise, non-goals, spec delta); the whole Frame.
- 2026-12-22: Decision (the person): the criteria review runs before code review and before the close, and the
  build does not wait for it. Rejected: after each change; only before the close.
- 2026-12-22: Decision (the person): the level is set in this repository and in the starter `stapel.toml`; an
  absent key keeps `all`. Rejected: only here; `spec` as the default of an absent key.
- 2026-12-22: Decision (the person): 3b-6 is split: this ticket has 3b-6a, b, c, e and f; a second ticket,
  taken before 3b-7, has 3b-6d and g. Rejected: one ticket (15 to 18 steps by estimate, and 3b-6d is not
  verified); three tickets (a weaker criterion has no reviewer between the first two).
- 2026-12-22: Decision (agent): the contract is computed from the confirmed Description text that `state.json`
  already keeps; no new stored hash. Rejected: a second hash beside the section hash.
- 2026-12-22: Decision (agent): the agent `stapel-spec-reviewer` does the criteria review. Rejected: a new agent.
- 2026-12-22: Decision (agent, SR1-5): the close with no dialog uses the hook answer `allow` with a replaced
  command; it was tried with Claude Code 2.1.355 and works in the mode `default`. When it fails in `auto`, the
  guard
  asks there as today.
- 2026-12-22: Decision (agent, SR1-2, SR1-4): only a weaker criterion or a change outside the contract gets HIGH
  or
  MEDIUM in the criteria review; a contract part ends only at a known Frame label, so an unknown bold line asks
  more.
- 2026-12-22: Decision (agent): a close asks in a project with no `[check]`, because nothing proves the ticket
  there.
- 2026-12-22: Assumption (agent): the stored transcript of a question dialog holds the person's answers, but the
  hook documentation does not say that a PostToolUse hook gets them. 3b-6d verifies it first, in its ticket.
- 2026-12-22: Decision (agent): a ticket with a section that has no usable confirmation closes with no report at
  the level `spec`: AC-7 says that such a close is as at the level `all`, and AC-18 now says it too. Rejected: a
  report for every close (the old outputs of AC-7 would change).
- 2026-12-22: Decision (agent): a ticket that is not Held while every section is fresh (its Description was
  confirmed without a required Contract part) is refused at the close with the id `description` (AC-17).
  Rejected: the close goes on (AC-17 refuses every ticket that is not Held).
- 2026-12-22: Decision (agent): the close with no dialog does not trust a `findings.jsonl` that it cannot read or
  that has a broken line; it asks the person.
- 2026-12-23: Decision (the person, CR1-1): a ticket that never had a `stapel ok` closes with no report.
- 2026-12-23: Decision (the person, CR1X-1): the close needs no dialog only when `stapel next` names the close.
  Rejected: a later ticket (an unfinished ticket could close with no answer until then).
- 2026-12-23: Decision (the person, CR1X-11): the guard protects `report.md` now. Rejected: a later ticket.
- 2026-12-23: Decision (agent, CR1X-2): a HIGH or MEDIUM Criteria record without an answer waits also after the Spec
  changed again, until its triage or until the Spec is the Confirmed one. Rejected: only a line in the next pack
  (the build would go on with no answer, against promise item 4).
- 2026-12-23: Decision (agent, CR1X-5): a missing or doubled Contract part is written before it is confirmed.
  Rejected: `stapel ok`, which has nothing to confirm when every section is fresh.
- 2026-12-23: Decision (agent, step 12): the close dialog names the work left only with a current passing check of
  `head` or `full`. Rejected: always (41 s in the hook, whose limit is 10 s; such a close is refused anyway).
- 2026-12-23: Decision (agent, step 16): the close marks a new `report.md` for git, so that the named close commit
  takes it. Rejected: another command in `stapel next` (it changes the line of STP-27).
- 2026-12-23: Decision (agent, CR2X-1): at the level `spec` a written Review section is no proof of a code review; a
  round needs a finding record, and a HIGH or MEDIUM `patch` needs a later whole round. Rejected: the same at the levels `all` and
  `close` (they do not change).
- 2026-12-23: Decision (the person, CR4-1): AC-26 is accepted under promise item 5.
- 2026-12-23: Decision (the person, CR2X-4): a close with no dialog needs every step of the confirmed Plan. Rejected: a
  later plan item. The rule asks for a built step too (agent): it needs no history, and a renamed step is rare.
- 2026-12-23: Decision (agent, CR2X-2): `stapel ok` of a changed Spec answers the criteria records before it. Rejected:
  a triage beside each ok (the person would answer twice).

## Spec

Terms (Delta, Base record and Delta finding are those of STP-72; dialog mode is that of STP-36):

- **Frame label**: a line of the Frame outside code fences and HTML comments that starts with `**Problem`,
  `**Plan item`, `**Risk tags`, `**Non-goals`, `**Promise`, `**Not promised`, `**Prior art` or `**Size`.
- **Contract part**: the lines of the Frame (from `### Frame` to the next heading) from the Frame label of the risk
  tags, the non-goals, the promise or the not promised up to the next Frame label, heading or places block; other
  bold text does not end it, and the lines of an HTML comment inside it belong to it. Its name is
  `risk tags`, `non-goals`, `promise` or `not promised`. The first three are required.
- **Contract**: the Contract parts of a Description, and its whole Delta when it has one, each with every run of
  blanks and line ends as one space. **Confirmed**: in the text that the latest confirmation of the section
  holds.
- **Spec change**: the text of the section Spec differs from the Confirmed one when each run of blanks and line
  ends counts as one space. A **removed criterion** is an `AC-<n>` row of the Confirmed Spec whose id has no row
  in the current one.
- **Criteria round**: `c-` and the first 12 hex digits of the SHA-256 of the Contract, the Confirmed Spec and the
  current Spec. **Criteria record**: a finding record with the stage `criteria-review`.
  The reviewer gives `HIGH` or `MEDIUM` only to a change that weakens a criterion or leaves the Contract. A
  record of an older round is **unanswered** while there is a Spec change, its current severity is `HIGH` or
  `MEDIUM`, its verdict is not `false` and its current fate is `open` or `intent_gap`, and the Confirmed
  Spec is still the one of its import (a record without that mark counts as such); any other record of an older
  round stops nothing and is no Open finding.
- **Rejected change**: an unanswered record of an older round, or a Criteria record of the current Criteria round
  whose current severity is `HIGH` or `MEDIUM`, whose verdict is not `false` and whose current fate is not
  `no-change`.
- **Held**: the level is `spec`; every section whose owner is not `generated` has a confirmation with a text
  and the current normal form, and waits, if it waits, only because a text changed; the Contract equals the
  Confirmed one, with each required part exactly
  once; there is no removed criterion and no Rejected change.
- **Settled**: Held, and there is no Spec change or the current Criteria round has a Criteria record.
- **Open finding**: a finding of any stage except `dependency`, with the promise `inside`, the current severity
  `HIGH` or `MEDIUM`, a verdict other than `false` and the current fate `open`, `intent_gap` or `defer`.
- **Finished**: `stapel next KEY` names the action `close`.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `[process] dialogs` is `spec` THE `stapel.toml` loads; IF it is another word than `all`, `close` and `spec` THEN loading fails with `process.dialogs must be all, close or spec: <value>`; WHEN the key is absent THE level is `all`. | `cli_config::process_dialogs` |
| AC-2 | WHEN `stapel_core::contract` compares two Description texts THE result names each Contract part that changed, is missing or stands twice, and `spec delta` when the Delta differs; a text that differs only in line breaks, in the rest of the Frame, in Decisions or in the places block gives no name, also when a line there starts with a Frame label; a changed HTML comment inside a part is a change of the part. | `contract_read::parts_and_changes`, `contract_read::comments_and_other_headings` |
| AC-3 | WHEN a ticket is Held and a required section waits THE guard allows code writes, and `stapel status` prints `waiting for: none` and `build: allowed (contract of <KEY>)`. | `contract::permit_holds` |
| AC-4 | WHEN a ticket is Held THE `stapel next` names the action its history gives, `write-summary` and `close` included, never `write-page` or `confirm`, and prints no `provisional:` fact. | `contract::next_goes_on` |
| AC-5 | IF the level is `spec` and the Contract is not the Confirmed one THEN the guard denies code writes and `stapel next` names `write-page` or `confirm` with a fact `contract: <part> changed since confirmed` for each part, after the confirmation facts of today; IF a required part is missing or stands twice, before the first `stapel ok` or after it, THEN `stapel next` names `write-section Description` with the fact `contract: <part> missing: a line of the Frame must start with <label>` (the label is `**Risk tags`, `**Non-goals` or `**Promise`) or `contract: <part> stands twice`, and the guard denies code writes. | `contract::change_stops_the_build`, `contract::broken_part_is_written_first`, `contract::missing_part_names_its_label` |
| AC-6 | IF the level is `spec` and a criterion is removed THEN the guard denies code writes and `stapel next` names `write-page` or `confirm` with the fact `criterion AC-<n> removed since confirmed`; WHEN `stapel ok KEY` confirms the Spec THE build goes on. | `contract::removed_criterion_waits` |
| AC-7 | WHEN the level is `all`, `close` or absent THE permit, `stapel next`, `stapel status` and `stapel close` are as before; WHEN the level is `spec` and a section has no confirmation, a confirmation with no text or another normal form, or a heading that is missing or stands twice THE four are as at the level `all`, except `write-section Description` of AC-5 and the code review of AC-26. | `contract::other_levels_as_before` |
| AC-8 | WHEN a ticket is Held THE inbox lists no confirmation of it, the LSP server shows no `waiting for confirmation` in its `ticket.md`, and a later parallel ticket judges its Spec as confirmed. | `contract::other_readers` |
| AC-9 | WHEN `stapel review start KEY --stage criteria` runs on a Held ticket with a Spec change THE command writes `.stapel/scratch/review/<KEY>-criteria/pack.md` with the Criteria round, the Contract parts, the Delta, the old and new row of each changed or added criterion, and a line diff of the rest of the Spec, equal to the golden file `criteria_pack.md`; it prints `pack: <path>` and the `reviewer:` line of `stapel-spec-reviewer`. | `criteria_review::writes_the_pack` |
| AC-10 | IF the level is not `spec`, the ticket is not Held, or there is no Spec change THEN that command exits 2, writes nothing and says `the criteria review needs [process] dialogs = "spec"`, `<KEY> waits for stapel ok <KEY>; the criteria review comes after it` or `the Spec of <KEY> did not change since confirmed`; the first that holds, in this order; with `--round` it exits 2 with `--round is not used with --stage criteria`; a closed ticket is refused as at `--stage spec`. | `criteria_review::refusals` |
| AC-11 | WHEN `stapel findings import` reads a Criteria record THE record needs the role `external` and the current Criteria round; IF not THEN it exits 2 with the first that holds of `role: must be external for the stage criteria-review`, with no Spec change `round: the Spec did not change since confirmed`, `round: must be the current criteria round <round>`, `fate: must be open for the stage criteria-review`, and with a verdict `verdict: not allowed in an import of the stage criteria-review`. | `criteria_review::import_rules`, `criteria_review::import_is_unanswered` |
| AC-12 | WHEN every Plan step is done and a Held ticket is not Settled THE `stapel next` names `criteria-review` with `stapel review start <KEY> --stage criteria`, before `run-check`, `code-review`, `write-summary` and `close`; WHEN the round has a record THE next action follows; WHEN the Spec changes again THE action comes back. | `criteria_review::asked_once_per_text` |
| AC-13 | IF a Rejected change has the fate `open` or `intent_gap` THEN `stapel next` names `ask-human` and the guard denies code writes; WHEN its triage gives `no-change` with a note THE build goes on; IF its fate is `patch`, `bad_plan` or `defer` THEN `stapel next` names `write-section` of the Spec with the fact `criteria finding <id>: <fate>` until the Spec changes or is confirmed; IF a triage line of a Criteria record that was imported as `HIGH` or `MEDIUM` has no note THEN the triage refuses it as today for a finding of the person; WHEN the person confirms the changed Spec THE records imported before it stop nothing, also after a later Spec change. | `criteria_review::rejected_change_waits`, `criteria_review::unanswered_change_waits`, `criteria_review::ok_answers_older_records` |
| AC-14 | WHEN the main agent runs `stapel close` in a dialog mode on a Settled and Finished ticket with no Open finding, in a project with `[check]`, THE guard answers `allow` with the command and its grant, no dialog comes, and the close records `"via":"agent"` in `closed` of `state.json` and in its `decisions.jsonl` record. | `close_agent::closes_without_a_dialog` |
| AC-15 | IF the level is `spec` and there is an Open finding, the ticket is not Finished, the project has no `[check]`, or a subagent runs the command THEN the guard asks as today; with Open findings the reason has `open findings: <id> (<severity>, <fate>)`, at most five joined by `, `, then ` and <n> more`; when a Held ticket with a current passing check of the level `head` or `full` is not Finished the reason has `work left: <action>`, the action line of `stapel next` without `next: `, or `work left: unknown` when it cannot be read; without such a check the reason names the state of the check as today; the close after such a dialog records no `via`. | `close_agent::asks_the_person`, `close_agent::unfinished_work_asks` |
| AC-16 | IF a grant of AC-14 is used when the ticket is no longer Settled, has an Open finding, or passes every check that a close needs today and is not Finished THEN `stapel close` exits 1 with `stapel: the close of <KEY> needs the person now; run the command again` and writes nothing; every check that a close needs today refuses it as today. | `close_agent::judged_again`, `close_agent::unfinished_work_asks` |
| AC-17 | IF the level is `spec` and a Held ticket is not Settled THEN `stapel close` exits 1 with `stapel: close needs the criteria review: run stapel review start <KEY> --stage criteria` and the guard denies it with the same text before a grant; IF the ticket is not Held THEN both refuse with `<ids joined by ", "> wait for stapel ok <KEY>` as today, with the id `description` when no section waits. | `close_agent::refusals` |
| AC-18 | WHEN `stapel close` closes a ticket at the level `spec`, except the tickets that AC-7 treats as at the level `all`, THE file `.stapel/tickets/<KEY>/report.md` equals the golden file `close_report.md`: the Decisions bullets whose text after the date starts with `Decision (agent` or `Assumption (agent`, the diff of the Spec since the Confirmed one, and one line for each finding with the fate `defer`; an empty part says `none`; the close prints `report: <path>`. | `close_report::writes_the_report` |
| AC-19 | IF the report cannot be written THEN `stapel close` exits 1 with `stapel: close: cannot write <path>: <error>; nothing changed` and the ticket stays open; IF a later write of the close fails THEN the report is as it was before; at the levels `all` and `close` no report is written. | `close_report::failure_and_other_levels`, `close_report::later_failure_puts_it_back` |
| AC-20 | WHEN `stapel init` writes a new `stapel.toml` THE file has `[process]` with `dialogs = "spec"`; an existing file keeps its level. | `init_process::starter_has_the_spec_level` |
| AC-21 | THE `stapel.toml` of this repository has the level `spec`. | `init_process::this_repository_has_the_spec_level` |
| AC-22 | THE skill that `stapel init` writes names the level `spec`, the Contract, the criteria review, the close with no dialog, `report.md`, and one dialog of at most four questions before the spec, every other choice an assumption of the agent on the page; it gives the labels of the required Contract parts, and says that the close with no dialog needs `close` as the next action and that the dialog names the work left; it says that a clean code review gives one LOW record and when a next round is due. | `init_process::skill_names_the_spec_level`, `init_process::skill_names_the_labels`, `init_process::skill_names_the_clean_round` |
| AC-23 | THE agent `stapel-spec-reviewer` that `stapel init` writes has the task of the criteria pack: a Criteria record with the round of the pack and the role `external`; `HIGH` or `MEDIUM` only for a weaker criterion or a change outside the Contract; one LOW record `no departure found` when there is none. | `init_process::spec_reviewer_judges_the_criteria` |
| AC-24 | IF an agent's write tool names `.stapel/tickets/<KEY>/report.md` THEN the guard denies it as for `state.json`; WHEN that file is changed and not committed THE tree is not dirty for `stapel next` and `stapel check`; WHEN the close wrote the report THE close commit that `stapel next` names holds it. | `close_report::only_stapel_writes_it` |
| AC-25 | WHEN a ticket at the level `spec` waits for its Contract, a removed criterion or a Rejected change THE denial of the guard names each fact of `stapel next` about it, and `stapel status` prints a line `waits: <fact>` for each. | `contract::the_denial_names_the_facts` |
| AC-26 | WHILE the level is `spec` and every step is built THE action of `stapel next` is `code-review`, also with a written Review section: with round 1 until a finding record of a whole round exists (a pack or a merge round alone is no review; a clean one gives one LOW record), and with the whole round after the highest one while there is an open patch: a HIGH or MEDIUM finding of a code review, a merge round included, with the fate `patch` and a verdict other than `false`, and no record of a higher whole round after the line that gave the fate; the pack of the round lists each open patch. | `close_agent::review_text_is_no_review`, `close_agent::newest_round_decides`, `close_agent::late_patch_is_due`, `review::pack_lists_open_patches` |
| AC-27 | WHEN the Frame has a line that starts with `**Risk tags` THE choice of the reviewers of `stapel review start` reads the known tags of that paragraph, whatever follows the label. | `contract_read::tags_have_one_label` |
| AC-28 | IF the level is `spec` and a step label of the Confirmed Plan is not in the current Plan THEN the guard asks before the close and the reason has `steps gone from the plan: <labels>`, at most five joined by `, `, then ` and <n> more`; a grant of AC-14 is refused as in AC-16. | `close_agent::removed_steps_ask` |

### Guarantees

- **Promised:** item 1 by AC-1, AC-20 and AC-21; item 2 by AC-2 to AC-5, AC-7, AC-8 and AC-25; item 3 by AC-9 to
  AC-12 and AC-23; item 4 by AC-6, AC-13 and AC-25; item 5 by AC-14 to AC-17, and AC-26 to AC-28; item 6 by AC-7, AC-18, AC-19 and
  AC-24; item 7 by AC-22. Unchanged: the
  first `stapel ok KEY`, its page and its grant; the current passing check, the merge review and the delta checks
  of the close; a requirement of the delta that changed in the tree (STP-72: `stapel next` asks for the ok, the
  close refuses).
- **Not promised:** the Frame's list; an `ask` or `deny` rule of the Claude Code settings for `stapel close`,
  which
  still applies after the hook's `allow`; a criterion whose id was given to another text (a changed criterion for
  the reviewer, not a removed one).

## Test plan

Test files in `crates/stapel-cli/tests/`: the new files `contract.rs`, `criteria_review.rs` (golden file
`criteria_pack.md`), `close_agent.rs` and `close_report.rs` (golden file `close_report.md`), and `cli_config.rs`
and
`init_process.rs`; in `crates/stapel-core/tests/` the new file `contract_read.rs`. The fixtures are temporary git
repositories with an open, confirmed ticket whose Frame has the Contract parts, as in `next_provisional.rs`; a
close
through the guard runs the hook with a payload and then the command it returns. Light tests through `stapel
cargo`
with `-j 4` and `--test-threads=4`: the targets of these files, and `next_provisional`, `next`, `close`,
`close_ledger`, `close_delta`, `hook`, `ok`, `inbox`, `parallel`, `review`, `findings` and `flow` in the steps
that
change their code; before each GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the private-data
test).
Coverage tests, which pass when they are added: `contract::other_levels_as_before` and
`close_report::later_failure_puts_it_back`. The RED of step 11 also changes the fixtures of `next_provisional.rs`,
`cli_config.rs` and `hook.rs`, which add a `[process]` table, to replace one that is there, and the fixtures of
`check.rs`, `check_guards.rs`, `check_history.rs`, `check_junit.rs`, `close_delta.rs`, `review_block.rs` and `spec_delta.rs`, which
start from the starter file, to keep the level `all`; those tests pass before and after, and the new tests of the
step fail.

| Category | Cases | Tests |
|---|---|---|
| Level | `spec`, `all`, `close`, absent, `Spec`, an empty word | `cli_config::process_dialogs` |
| Contract text | each part changed; a rewrapped promise; a changed Size, Problem, Decisions and places block; `**Promise.**` and `**Promise (closed list).**`; `**Not promised.**` added and removed; a part in a code fence; a part twice; a part missing; a promise line that starts with other bold text (the part goes on); a Delta changed, added and removed; a list item with bold text inside the promise | `contract_read::parts_and_changes` |
| Contract text, round 1 | a comment of one line with text behind it inside the promise, changed and added; the last line of a longer comment with text behind it; a line that starts with `**Promise` in Decisions and in the Delta (no name) | `contract_read::comments_and_other_headings` |
| Broken part | no non-goals and the promise twice, each before the first ok and after an ok of every section; the repair frees the ticket | `contract::broken_part_is_written_first` |
| Missing part | each of the three required parts: the fact names its label, and a Frame with that line has no fact | `contract::missing_part_names_its_label` |
| Denial | a changed contract; a removed criterion; a Rejected change `open` and `patch` | `contract::the_denial_names_the_facts` |
| Permit | Held with a changed Spec, Design, Proof, Plan and Size of the Frame; route light and route full | `contract::permit_holds` |
| Next | Held with a changed Plan in the build; at `write-summary`; at `close`; route light | `contract::next_goes_on` |
| Contract change | a promise item added; a risk tag removed; a non-goal removed; the promise missing; the promise twice; the ok after it frees the build | `contract::change_stops_the_build` |
| Removed criterion | one row deleted; one row renumbered; a row moved to another place (not removed); the ok after it | `contract::removed_criterion_waits` |
| Other levels | `all`, `close` with a light Plan, absent; `spec` with no confirmation, with one unconfirmed section, a doubled heading, a confirmation with no `text`, and another `normal_form` | `contract::other_levels_as_before` |
| Other readers | the inbox, the diagnostics of the LSP server, and a later parallel ticket with a stop of kind `spec`, each with a Held ticket and with a changed contract | `contract::other_readers` |
| Pack | one criterion changed, one added, one only rewrapped (not listed), a Term changed, a Delta | `criteria_review::writes_the_pack` |
| Pack refusals | level `all`; a changed contract; no Spec change; a rewrapped Spec; `--round 1`; a closed ticket | `criteria_review::refusals` |
| Import | the current round; an old round; the role `reviewer`; no Spec change; a LOW record `no departure found` | `criteria_review::import_rules` |
| Asked once | a change during the build (not asked before the last step); after the last step; after the record; after a second change; a Spec put back to the Confirmed text (not asked) | `criteria_review::asked_once_per_text` |
| Rejected change | MEDIUM and HIGH `open`; LOW `open` (goes on); verdict `false` (goes on); `no-change` with a note; `patch` before and after the edit; `defer`; `stapel ok KEY` in place of an edit | `criteria_review::rejected_change_waits` |
| Unanswered change | a HIGH and a MEDIUM `open` of an older round after another criterion changed: the person is asked, the guard denies, no new pack; the triage with a note frees it; the Spec put back to the Confirmed text frees it; a LOW, a `patch` and a `no-change` of an older round (go on); a second triage after `patch` with no note (refused) | `criteria_review::unanswered_change_waits` |
| Answer by ok | a HIGH `open` record, then `stapel ok KEY`, then another criterion changed: no question, the guard allows, a new pack; the same with a record imported after the ok (waits); a record without the mark (waits) | `criteria_review::ok_answers_older_records` |
| Import, round 1 | the fate `no-change`; the fate `defer`; the verdict `false` with evidence; each exits 2 and writes nothing | `criteria_review::import_is_unanswered` |
| Quiet close | the hook answer, the close, the two records; a LOW finding open; a `patch` MEDIUM; a deferred MEDIUM `outside` | `close_agent::closes_without_a_dialog` |
| Asked close | a deferred MEDIUM `inside`; an open HIGH; seven Open findings; no `[check]`; a subagent; the mode `bypassPermissions` (denied as today); an allow rule in the settings (denied as today); a `findings.jsonl` with a broken line, and one that cannot be read | `close_agent::asks_the_person` |
| Review by text only | a written Review with no record and no pack; a pack with no record (due); one LOW record of round 1 (finished); round 1 with a MEDIUM `patch` and no round 2; round 2 after it (finished); round 2 with a HIGH `patch` and no round 3; a LOW `patch` in round 2 (finished); the level `all` as before | `close_agent::review_text_is_no_review` |
| Newest round | a pack of round 2 with no record after a HIGH `patch` of round 1 (due); a merge round with a HIGH `patch` after a clean round 1 (round 2 is due); a record of round 2 after it (finished); a clean merge round after a HIGH `patch` of round 1 (round 2 is due); a clean merge round and no whole round (round 1 is due); a HIGH of round 1 triaged to `patch` after round 2 (round 3 is due); a late record of round 1 after a `patch` of round 2 (round 3 is due); the pack of the due round lists the finding of the merge round | `close_agent::newest_round_decides`, `close_agent::late_patch_is_due`, `review::pack_lists_open_patches` |
| Removed steps | a step with no GREEN removed; six steps removed (five and ` and 1 more`); a step added or its text changed (quiet); the step removed and `stapel ok` given (quiet); a step removed after the grant (refused); the level `all` | `close_agent::removed_steps_ask` |
| Tag label | `**Risk tags:**`, `**Risk tags.**` and `**Risk tags**` with `guard` (the same tag); no such line (no tag) | `contract_read::tags_have_one_label` |
| Unfinished work | a step with no GREEN; no code review; no Summary: each asks and names the work left, and the close after the dialog has no `via`; a changed file that is not committed: asks with the stale check and no `work left`, and the close refuses with the text of the check; an open finding outside the promise imported between the hook and the command (refused); with a current pass the git calls of the hook do not grow with the size of the steps | `close_agent::unfinished_work_asks` |
| Judged again | a finding imported, and a criterion changed, between the hook and the command; a failing check; a used grant | `close_agent::judged_again` |
| Close refusals | an unreviewed change; a Rejected change; a changed contract; a Description confirmed with no risk tags or with the promise twice; a reviewed change (not refused); a person's terminal as well as the guard | `close_agent::refusals` |
| Report | two agent bullets over several lines and one of the person; an Assumption; a changed criterion; two deferred findings; a ticket with none of them | `close_report::writes_the_report` |
| Report failure | a folder at the path of `report.md`; the levels `all` and `close` | `close_report::failure_and_other_levels` |
| Later failure | the ledger cannot be written: with an old report, and with none | `close_report::later_failure_puts_it_back` |
| Report, protected | Write and Edit of `report.md` of an open and of a closed ticket (denied); `report.md` changed and not committed: `stapel next` and `stapel check` as with a clean tree; a `report.md` in another folder (allowed); a close on a ticket branch and then `git commit` of the ticket folder: the report is in the commit | `close_report::only_stapel_writes_it` |
| Install | a new file; an existing file with `close` and with no table | `init_process::starter_has_the_spec_level` |
| Texts | the sentences of the skill; the sentences of the spec reviewer | `init_process::skill_names_the_spec_level`, `init_process::skill_names_the_labels`, `init_process::skill_names_the_clean_round`, `init_process::spec_reviewer_judges_the_criteria` |
| This repository | the level in `.stapel/stapel.toml` | `init_process::this_repository_has_the_spec_level` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `contract_read::tags_have_one_label`, `contract_read::parts_and_changes`, `contract_read::comments_and_other_headings` |
| system | example | `close_agent::late_patch_is_due`, `close_agent::removed_steps_ask`, `review::pack_lists_open_patches`, `close_agent::newest_round_decides`, `init_process::skill_names_the_clean_round`, `close_agent::review_text_is_no_review`, `criteria_review::ok_answers_older_records`, `contract::missing_part_names_its_label`, `init_process::skill_names_the_labels`, `contract::broken_part_is_written_first`, `contract::the_denial_names_the_facts`, `criteria_review::unanswered_change_waits`, `criteria_review::import_is_unanswered`, `close_agent::unfinished_work_asks`, `close_report::only_stapel_writes_it`, `cli_config::process_dialogs`, `contract::permit_holds`, `contract::next_goes_on`, `contract::change_stops_the_build`, `contract::removed_criterion_waits`, `contract::other_levels_as_before`, `contract::other_readers`, `criteria_review::refusals`, `criteria_review::import_rules`, `criteria_review::asked_once_per_text`, `criteria_review::rejected_change_waits`, `close_agent::closes_without_a_dialog`, `close_agent::asks_the_person`, `close_agent::judged_again`, `close_agent::refusals`, `close_report::failure_and_other_levels`, `close_report::later_failure_puts_it_back`, `init_process::starter_has_the_spec_level`, `init_process::skill_names_the_spec_level`, `init_process::spec_reviewer_judges_the_criteria`, `init_process::this_repository_has_the_spec_level` |
| system | golden | `criteria_review::writes_the_pack`, `close_report::writes_the_report` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[process] dialogs` | word | — | an empty word: load error | another word, another case: load error | exact text | `cli_config::process_dialogs` |
| Contract part | paragraph group of the Frame | one line / not bounded | a label with no text: a part with that text | missing or twice: AC-5 | runs of blanks count as one | `contract_read::parts_and_changes` |
| criterion row | `AC-<n>` row of the Spec | one / not bounded | no row left: each is removed | an id twice: both rows are its text | runs of blanks count as one | `contract::removed_criterion_waits` |
| `--stage criteria` | option of `stapel review start` | — | — | with `--round`: exit 2 | exact word | `criteria_review::refusals` |
| Criteria record | finding record | one / as `findings import` | no record: the review is due | a wrong round or role: exit 2 | exact round | `criteria_review::import_rules` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| claude-code | permission mode; whether the dialog is offered | a close with no dialog runs only in a dialog mode; another mode is denied as today | `close_agent::asks_the_person` |
| claude-code | the hook's `allow` with a replaced command | tried on 2026-12-22 with 2.1.355 in the mode `default`: the replaced command ran with no prompt; the tests see the hook's answer only; tried the same day with 2.1.356 in the mode `auto` (`claude -p`, with a stand-in hook and a stand-in `stapel` that gave the same answer): the replaced command ran with no prompt | `close_agent::closes_without_a_dialog` |
| claude-code | allow rules that skip the dialog | the refusal of today stays for both answers | not promised |
| claude-code | hook environment against the agent's shell | the refusal of a hook run from Bash stays | `close_agent::judged_again` |
| claude-code | transcripts; PostToolUseFailure | not read | not promised |
| git | dirty tree | the Contract and the Spec are read from the working tree, as the confirmations are | `contract::change_stops_the_build` |
| git | history shape, shallow clone, SHA-256, detached HEAD, worktrees, submodules, odd paths, messages, configuration | not read by this ticket; `stapel next` as before | not promised |
| os | a write of the close that fails | AC-19: the files already written are put back | `close_report::failure_and_other_levels`, `close_report::later_failure_puts_it_back` |
| os | case-insensitive names, symlinks, processes, time, WSL | as before | not promised |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| widens the promise and goes on building | the guard denies the write | `contract::change_stops_the_build` |
| removes the tag `guard` to get one reviewer | a contract change: the guard denies the write | `contract::change_stops_the_build` |
| deletes a criterion it cannot meet | the person is asked | `contract::removed_criterion_waits` |
| weakens a criterion and closes with no review | the close refuses | `close_agent::refusals` |
| changes the Spec after the criteria review | the record of the old round does not count | `criteria_review::asked_once_per_text` |
| defers a MEDIUM finding to close with no dialog | the close asks and names the finding | `close_agent::asks_the_person` |
| closes from a subagent | the dialog of today | `close_agent::asks_the_person` |
| closes before every step is built or before code review | the close asks and names the work left | `close_agent::unfinished_work_asks` |
| writes the Review text with no code review, or leaves a HIGH finding with the fate `patch` | the close asks and names the code review | `close_agent::review_text_is_no_review` |
| deletes the steps it did not build from the Plan | the close asks and names the steps | `close_agent::removed_steps_ask` |
| makes the pack of a round and starts no reviewer | the close asks and names the code review | `close_agent::newest_round_decides` |
| edits another criterion to get past an open criteria finding | the person is still asked | `criteria_review::unanswered_change_waits` |
| imports a criteria finding as already answered | the import refuses | `criteria_review::import_is_unanswered` |
| puts a promise into a comment line | a contract change: the guard denies the write | `contract_read::comments_and_other_headings` |
| edits the report after the close | the guard denies the write | `close_report::only_stapel_writes_it` |
| forges a review record or edits `state.json` on purpose | — | not promised |

**Review Focus:** a Frame with no `**Risk tags` line in an older ticket (it waits as at `all`:
`contract::change_stops_the_build`); a ticket confirmed before the level was set (Held when its Confirmed text
has
the parts: `contract::permit_holds`); a level `spec` read by an older installed `stapel` (the file does not load;
Design, not promised); a merge of main that changes the Frame of the ticket (a contract change:
`contract::change_stops_the_build`); a Criteria round after a new `stapel ok` (no Spec change is left:
`criteria_review::asked_once_per_text`).

**Author self-check.** Done on 2026-12-22, again after spec review round 1 and on 2026-12-23 after code review
round 1: each promise item maps to criteria
in Guarantees, each criterion to a
test in the Test plan, the Proof and the Plan.

## Design

### Facts

- F-1: `Confirmation.text` (`crates/stapel-core/src/state.rs`) holds the normal form of the latest confirmation
  of
  each section, so the Confirmed contract and Spec need no new field.
- F-2: `stage::build_permit` (`crates/stapel-core/src/stage.rs`) gives `Computed`, `Provisional` or `ByHand`; it
  reads `findings.jsonl` through `dir_patch_round`. The guard asks only whether a permit exists.
- F-3: `next::decide` (`crates/stapel-core/src/next.rs`) puts the confirmation before the history, and
  `after_the_steps` orders the actions once every Plan step is done.
- F-4: `stage::close_refusal` is the refusal of waiting sections for `crates/stapel-cli/src/close.rs` and for the
  guard (`crates/stapel-core/src/dialog.rs`).
- F-5: `stage::is_fresh` is also read by `parallel::earlier_spec_fresh` and by the diagnostics of
  `crates/stapel-lsp/src/lib.rs`; `inbox::waiting_sections` reads `stage::freshness`.
- F-6: `guard::Decision` has no form for `allow` with another command; the hook
  (`crates/stapel-cli/src/hook.rs`) writes `updatedInput` only with `ask`.
- F-7: a finding that a fix step repaired keeps the fate `patch`, so `patch` is not an Open finding, nor is
  `bad_plan`, whose
  repair is a change of the Plan. The stage `dependency` has its own stops.
- F-8: an installed `stapel` before this ticket refuses a `stapel.toml` with `dialogs = "spec"`, and its guard
  then
  allows writes only under `.stapel/`.
- F-9: tests append `[process]` to the starter `stapel.toml` (`next_provisional.rs`, `cli_config.rs`); a live
  table
  in the starter makes theirs a second one.

### Shape

- `crates/stapel-core/src/contract.rs` (new): the Contract parts, the changes between two Descriptions, the Spec
  change, the removed criteria, the Criteria round, the Rejected changes, and one judgment `Standing`
  (`NotSpec`, `Waits(facts)`, `Held { settled }`) of a config, sections, state and finding records. Every reader
  below asks it, so the rule stands in one place.
- `crates/stapel-core/src/stage.rs`: `Permit::Contract(key)`; `close_refusal` asks `Standing`.
- `crates/stapel-core/src/next.rs`, `crates/stapel-cli/src/next.rs`: Held gives no confirmation; the facts of
  `Waits`; the action `criteria-review` in `after_the_steps` after `merge-main` and before `run-check`.
- `crates/stapel-core/src/inbox.rs`, `crates/stapel-core/src/parallel.rs`, `crates/stapel-lsp/src/lib.rs`: Held
  counts as confirmed.
- `crates/stapel-cli/src/review.rs`: the stage `criteria`; the pack text in `crates/stapel-core/src/contract.rs`.
- `crates/stapel-core/src/records.rs`: the stage `criteria-review` with its rules, as the stage `dependency`.
- `crates/stapel-core/src/triage.rs`: an open HIGH or MEDIUM Criteria record waits for the person;
  `crates/stapel-cli/src/next.rs` leaves out the records of older Criteria rounds before it asks.
- `crates/stapel-core/src/guard.rs`, `crates/stapel-cli/src/hook.rs`: `Decision::AllowAs(command)`; the agent id
  goes to `dialog::ask`. `crates/stapel-core/src/dialog.rs`: the quiet close issues a grant with the action
  `close-agent`; a close with a dialog keeps `close`.
- `crates/stapel-cli/src/close.rs`: takes the grant of either action, judges the quiet one again, writes the
  report
  with the other files, so a failure puts all back. `crates/stapel-core/src/state.rs`: `Closed.via`.
- `crates/stapel-core/src/report.rs` (new): the text of `report.md`.
- As built: `contract::standing` gets the finding records from `triage::ticket_records`, which skips what it cannot
  read; `dialog::judge_close`, the one judgment of the close with no dialog, reads the file strictly.
  `contract::current_round` gives the Criteria round, and `triage::without_old_criteria` drops the records of
  older rounds for `stapel next` and the inbox. A Rejected change is a fact of `Waits` only when no other fact
  waits.
- As built: `crates/stapel-core/src/grant.rs` has `present`, which looks for a grant and does not use it: the close
  learns the action from the grant itself. A refused second judgment leaves the grant unused.
- As built: a ticket that waits gives no permit of another kind, and a requirement of the Delta that changed in the
  tree stays a fact of `stapel next` for a Held ticket.
- As built: in the report a Decisions bullet ends at a blank line, a heading, a code fence or an HTML comment; the
  diff has only the changed lines; a claim is one line.
- As built: the comment of `[process]` in the starter stands behind the value, because `stapel init` takes the
  `# ` off the comment lines after `# [check]`.
- Fix of CR1X-1 (step 12): `dialog::judge_close` also asks for the next action. The core cannot gather the history, so the
  binary registers a function that gives the action line of `stapel next KEY`, as it does for `SET_PROPOSER`; no
  function or an error means not Finished. The hook and the close both use it. The close asks it last, after every
  check of today, so that each check keeps its own text.
  `stapel next` took 41 s on this ticket (4580 git processes, 38 s of it the history of the steps), and the hook has
  10 s. So the history of the steps is not judged again when a current pass covers the last step commit: `stapel
  check` judges it at every level. Without a current pass of `head` or `full` the hook does not ask for the action.
- Fix of CR1X-2 and CR1X-3 (step 13): `contract::standing`, `stapel next` and the inbox take the unanswered records of older
  rounds with those of the current one, by one function in `crates/stapel-core/src/triage.rs` (`unanswered_old`).
  `stapel review start --stage criteria` refuses while such a record waits: the person answers first.
- Fix of CR1X-4 and CR1D-1 (step 14): a part is read only in the Frame, with its comment lines.
- Fix of CR1X-5 and CR1X-6 (step 15): `Standing::Waits` keeps its facts, and `stage::permit_report` and
  `crates/stapel-cli/src/status.rs` print them.
- Fix of CR1X-11 (step 16): `report.md` is in both lists of machine files (`crates/stapel-core/src/guard.rs`,
  `crates/stapel-core/src/worktree.rs`).
  `git commit <folder>` takes no new file, so the close runs `git add --intent-to-add` for `report.md` after its last
  write; an error of git there stops nothing.
- Fix of CR2X-1 (step 17): `next.rs` gives the round that is due at the level `spec` before it looks at the text of
  Review; the close follows, because it asks `stapel next`.
- Fix of CR2X-2 (step 18): `stapel findings import` adds the hash of the Confirmed Spec to a Criteria record, as it adds
  `imported_by`; `triage::unanswered_old` compares it with the latest confirmation.
- Fix of CR3X-1 and CR3X-2 (step 20): `review::due_round` reads only the finding records, in file order; a clean
  merge round after an open `patch` does not end the duty (step 21). The packs count only for the levels `all` and `close`.
- Fix of CR4X-1 to CR4X-5 (step 22): one function of `crates/stapel-core/src/review.rs` gives the open patches; the due
  round and the pack use it.
- Fix of CR2X-4 (step 23): `dialog::judge_close` compares the step labels of the Confirmed Plan with the current ones.
- Fix of CR3X-3 (step 21): `review::frame_tags` starts at the label of the Contract part.
- Measured on this ticket with a current pass: `stapel next` 3 to 4 s in place of 41 s.
- Before step 11 the orchestrator installs `stapel` from the branch (F-8), and again from main after the merge,
  before another worktree merges main.

Rejected: a new hash field in `state.json` (a second truth beside the text); a separate agent for the criteria
review (the spec reviewer knows the job); a verdict of `stapel` on a weaker criterion (it cannot judge words);
a permit that ignores Rejected changes (the build would go on past the person's question).

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `cli_config::process_dialogs` |
| AC-2 | `contract_read::parts_and_changes`, `contract_read::comments_and_other_headings` |
| AC-3 | `contract::permit_holds` |
| AC-4 | `contract::next_goes_on` |
| AC-5 | `contract::change_stops_the_build`, `contract::broken_part_is_written_first`, `contract::missing_part_names_its_label` |
| AC-6 | `contract::removed_criterion_waits` |
| AC-7 | `contract::other_levels_as_before` |
| AC-8 | `contract::other_readers` |
| AC-9 | `criteria_review::writes_the_pack` |
| AC-10 | `criteria_review::refusals` |
| AC-11 | `criteria_review::import_rules`, `criteria_review::import_is_unanswered` |
| AC-12 | `criteria_review::asked_once_per_text` |
| AC-13 | `criteria_review::rejected_change_waits`, `criteria_review::unanswered_change_waits`, `criteria_review::ok_answers_older_records` |
| AC-14 | `close_agent::closes_without_a_dialog` |
| AC-15 | `close_agent::asks_the_person`, `close_agent::unfinished_work_asks` |
| AC-16 | `close_agent::judged_again`, `close_agent::unfinished_work_asks` |
| AC-17 | `close_agent::refusals` |
| AC-18 | `close_report::writes_the_report` |
| AC-19 | `close_report::failure_and_other_levels`, `close_report::later_failure_puts_it_back` |
| AC-20 | `init_process::starter_has_the_spec_level` |
| AC-21 | `init_process::this_repository_has_the_spec_level` |
| AC-22 | `init_process::skill_names_the_spec_level`, `init_process::skill_names_the_labels`, `init_process::skill_names_the_clean_round` |
| AC-23 | `init_process::spec_reviewer_judges_the_criteria` |
| AC-24 | `close_report::only_stapel_writes_it` |
| AC-25 | `contract::the_denial_names_the_facts` |
| AC-26 | `close_agent::review_text_is_no_review`, `close_agent::newest_round_decides`, `close_agent::late_patch_is_due`, `review::pack_lists_open_patches` |
| AC-27 | `contract_read::tags_have_one_label` |
| AC-28 | `close_agent::removed_steps_ask` |

## Plan

Route: full (tags `guard`, `interface`), auto. Each step names its files by path. Held grows with the
steps, so that no RED passes: step 2 leaves out the removed criterion (step 4) and the Rejected change (step 7).

1. The level and the contract text (AC-1, AC-2; tests `cli_config::process_dialogs`,
   `contract_read::parts_and_changes`): RED in `crates/stapel-cli/tests/cli_config.rs` and
   `crates/stapel-core/tests/contract_read.rs`; GREEN in `crates/stapel-core/src/config.rs`,
   `crates/stapel-core/src/contract.rs` and `crates/stapel-core/src/lib.rs`.
2. The permit (AC-3; test `contract::permit_holds`): RED in `crates/stapel-cli/tests/contract.rs`; GREEN in
   `crates/stapel-core/src/contract.rs`, `crates/stapel-core/src/stage.rs` and
   `crates/stapel-cli/src/status.rs`.
3. The next action (AC-4, AC-5; tests `contract::next_goes_on`, `contract::change_stops_the_build`): RED in
`crates/stapel-cli/tests/contract.rs`; GREEN in
   `crates/stapel-core/src/next.rs` and `crates/stapel-cli/src/next.rs`. After the GREEN, a coverage commit
   `step 3 coverage:` adds only `contract::other_levels_as_before` (AC-7).
4. The removed criterion and the other readers (AC-6, AC-8; tests `contract::removed_criterion_waits`,
   `contract::other_readers`): RED in `crates/stapel-cli/tests/contract.rs`; GREEN in
   `crates/stapel-core/src/contract.rs`, `crates/stapel-core/src/inbox.rs`, `crates/stapel-core/src/parallel.rs`
   and
   `crates/stapel-lsp/src/lib.rs`.
5. The criteria pack (AC-9, AC-10; tests `criteria_review::writes_the_pack`, `criteria_review::refusals`): RED in
   `crates/stapel-cli/tests/criteria_review.rs`; GREEN in `crates/stapel-core/src/contract.rs` and
   `crates/stapel-cli/src/review.rs`.
6. The criteria records (AC-11, AC-23; tests `criteria_review::import_rules`,
   `init_process::spec_reviewer_judges_the_criteria`): RED in `crates/stapel-cli/tests/criteria_review.rs` and
   `crates/stapel-cli/tests/init_process.rs`; GREEN in `crates/stapel-core/src/records.rs`,
   `crates/stapel-cli/assets/agents/spec-reviewer.md` and, written by `stapel init` of the branch,
   `.claude/agents/stapel-spec-reviewer.md`.
7. The review in the next action (AC-12, AC-13; tests `criteria_review::asked_once_per_text`,
   `criteria_review::rejected_change_waits`): RED in `crates/stapel-cli/tests/criteria_review.rs`; GREEN in
   `crates/stapel-core/src/next.rs`, `crates/stapel-core/src/triage.rs` and `crates/stapel-core/src/contract.rs`.
8. The close refusals (AC-17; test `close_agent::refusals`): RED in `crates/stapel-cli/tests/close_agent.rs`;
GREEN
   in `crates/stapel-core/src/stage.rs`, `crates/stapel-cli/src/close.rs` and `crates/stapel-core/src/dialog.rs`.
9. The close with no dialog (AC-14, AC-15, AC-16; tests `close_agent::closes_without_a_dialog`,
   `close_agent::asks_the_person`, `close_agent::judged_again`): RED in `crates/stapel-cli/tests/close_agent.rs`;
   GREEN in `crates/stapel-core/src/dialog.rs`, `crates/stapel-core/src/guard.rs`,
   `crates/stapel-core/src/state.rs`, `crates/stapel-cli/src/hook.rs` and `crates/stapel-cli/src/close.rs`.
10. The report (AC-18, AC-19; tests `close_report::writes_the_report`,
    `close_report::failure_and_other_levels`): RED in `crates/stapel-cli/tests/close_report.rs`; GREEN in
    `crates/stapel-core/src/report.rs`, `crates/stapel-core/src/lib.rs` and `crates/stapel-cli/src/close.rs`.
    A coverage commit `step 10 coverage:` adds only `close_report::later_failure_puts_it_back` (AC-19).
11. The starter, the skill and this repository (AC-20, AC-21, AC-22; tests
    `init_process::starter_has_the_spec_level`, `init_process::this_repository_has_the_spec_level`,
    `init_process::skill_names_the_spec_level`): RED in `crates/stapel-cli/tests/init_process.rs`,
    `crates/stapel-cli/tests/cli_config.rs` and `crates/stapel-cli/tests/next_provisional.rs`; GREEN in
    `crates/stapel-core/src/config.rs`, `crates/stapel-cli/assets/skill.md`, `.claude/skills/stapel/SKILL.md` and
    `.stapel/stapel.toml`.
12. The first fix of code review round 1: no dialog only for a Finished ticket (AC-14, AC-15, AC-16; test
    `close_agent::unfinished_work_asks`): RED in `crates/stapel-cli/tests/close_agent.rs`; GREEN in
    `crates/stapel-core/src/dialog.rs`, `crates/stapel-cli/src/next.rs`, `crates/stapel-cli/src/hook.rs` and
    `crates/stapel-cli/src/close.rs`.
13. An unanswered record waits, and the import takes only unanswered records (AC-11, AC-13; tests `criteria_review::unanswered_change_waits`, `criteria_review::import_is_unanswered`): RED in
    `crates/stapel-cli/tests/criteria_review.rs`; GREEN in `crates/stapel-core/src/triage.rs`
    and `crates/stapel-core/src/records.rs`. A coverage commit `step 13 coverage:` answers the records in
    `criteria_review::import_rules`.
14. The text of a Contract part (AC-2; test `contract_read::comments_and_other_headings`): RED in
    `crates/stapel-core/tests/contract_read.rs`; GREEN in `crates/stapel-core/src/contract.rs`.
15. The broken part and the denial (AC-5, AC-25; tests `contract::broken_part_is_written_first`,
    `contract::the_denial_names_the_facts`): RED in `crates/stapel-cli/tests/contract.rs`; GREEN in
    `crates/stapel-core/src/contract.rs`, `crates/stapel-core/src/next.rs`, `crates/stapel-core/src/stage.rs` and
    `crates/stapel-cli/src/status.rs`.
16. Fix of CR1X-11: only `stapel` writes `report.md` (AC-24; test `close_report::only_stapel_writes_it`): RED in
    `crates/stapel-cli/tests/close_report.rs`; GREEN in `crates/stapel-core/src/guard.rs`,
    `crates/stapel-core/src/worktree.rs` and `crates/stapel-cli/src/close.rs`.
17. Fix of CR2X-1: a Review text is no code review (AC-26; test `close_agent::review_text_is_no_review`): RED in
    `crates/stapel-cli/tests/close_agent.rs`; GREEN in `crates/stapel-core/src/next.rs` and
    `crates/stapel-core/src/review.rs`.
18. A confirmation of the Spec answers the older records (AC-13; test
    `criteria_review::ok_answers_older_records`): RED in `crates/stapel-cli/tests/criteria_review.rs`; GREEN in
    `crates/stapel-core/src/triage.rs`, `crates/stapel-core/src/contract.rs` and
    `crates/stapel-core/src/records.rs`.
19. The labels in the fact and in the skill (AC-5, AC-22; tests
    `contract::missing_part_names_its_label`, `init_process::skill_names_the_labels`): RED in
    `crates/stapel-cli/tests/contract.rs` and `crates/stapel-cli/tests/init_process.rs`; GREEN in
    `crates/stapel-core/src/contract.rs`, `crates/stapel-cli/assets/skill.md` and
    `.claude/skills/stapel/SKILL.md`.
20. Only a record is a review round (AC-22, AC-26; tests
    `close_agent::newest_round_decides`, `close_agent::review_text_is_no_review`,
    `init_process::skill_names_the_clean_round`): RED in `crates/stapel-cli/tests/close_agent.rs`,
    `crates/stapel-cli/tests/contract.rs` and `crates/stapel-cli/tests/init_process.rs`; GREEN in
    `crates/stapel-core/src/review.rs`, `crates/stapel-core/src/next.rs`, `crates/stapel-cli/assets/skill.md` and
    `.claude/skills/stapel/SKILL.md`.
21. The reviewer choice reads the label of the Contract part, and a merge round ends no open `patch` (AC-26, AC-27;
    tests `contract_read::tags_have_one_label`, `close_agent::newest_round_decides`): RED in
    `crates/stapel-core/tests/contract_read.rs` and `crates/stapel-cli/tests/close_agent.rs`; GREEN in
    `crates/stapel-core/src/review.rs`.
22. Every open patch gets a later review (AC-26; tests `close_agent::newest_round_decides`,
    `close_agent::late_patch_is_due`, `review::pack_lists_open_patches`): RED in
    `crates/stapel-cli/tests/close_agent.rs` and `crates/stapel-cli/tests/review.rs`; GREEN in
    `crates/stapel-core/src/review.rs`, `crates/stapel-cli/src/review.rs`, `crates/stapel-cli/assets/skill.md` and
    `.claude/skills/stapel/SKILL.md`.
23. A removed step asks the person (AC-28; test `close_agent::removed_steps_ask`): RED in
    `crates/stapel-cli/tests/close_agent.rs`; GREEN in `crates/stapel-core/src/dialog.rs`,
    `crates/stapel-cli/assets/skill.md` and `.claude/skills/stapel/SKILL.md`.

## Review

Reviewers: spec review by `stapel-external-reviewer`; four rounds of the criteria review, the last departure from the
promise (CR4-1) accepted by the person. Code review:

| Round | Scope | Reviewers |
|---|---|---|
| 1 | steps 1 to 11 | reviewer, external, drift |
| 2 | steps 12 to 16 | reviewer, external, drift |
| 3 | steps 17 to 19 | reviewer, external |
| 4 | steps 20 and 21 | external |
| 5 | steps 22 and 23 | external |
| merge | the merge 14d6b635 of STP-77; the criteria against the code | reviewer, external, drift |

Round 5 has no HIGH and no MEDIUM finding. The merge round has no finding. CR5X-1 is no defect: the pack made again with the branch build lists the
finding; the first pack came from an older installed build.

The full check at `0f5e17be` passes: 23 steps, 1786 tests, 0 failed, the pyramid holds; the tests ran 1043 s.

Time of `stapel next` on this ticket with a current passing check: 3.4 to 4.2 s in three runs (39 to 41 s before the
repair in step 12); the limit of the hook is 10 s.


<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 8 | 6 | 0 | defer 2, patch 12 |
| code-review | 1 | drift, external, reviewer | 1 | 5 | 12 | 1 | defer 10, no-change 1, patch 8 |
| code-review | 2 | drift, external, reviewer | 0 | 4 | 9 | 0 | defer 8, patch 5 |
| code-review | 3 | external, reviewer | 0 | 3 | 6 | 0 | defer 3, patch 6 |
| code-review | 4 | external | 0 | 3 | 4 | 0 | defer 1, patch 6 |
| code-review | 5 | external | 0 | 0 | 5 | 0 | defer 4, no-change 1 |
| code-review | merge:14d6b635 | drift, external, reviewer | 0 | 0 | 4 | 0 | no-change 4 |
| criteria-review | c-29ba59d25362 | external | 0 | 1 | 4 | 0 | no-change 5 |
| criteria-review | c-452dc1cd3a58 | external | 0 | 0 | 3 | 0 | no-change 3 |
| criteria-review | c-71081daa5169 | external | 0 | 0 | 1 | 0 | no-change 1 |
| criteria-review | c-9c9e718c2165 | external | 0 | 1 | 1 | 0 | no-change 2 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | f169ab9 | 2026-12-23T11:17:35Z | cached 10, pass 6 |
| head | pass | ce26269 | 2026-12-23T06:21:51Z | cached 11 |
| full | pass | 0f5e17b | 2026-12-23T13:38:01Z | pass 23 |
<!-- stapel:review:end -->

## Summary

At the level `spec` the person approves the contract of a ticket once: the promise, what is not promised and the risk
tags. The build stops only when the contract changes, or when a criteria review says that a criterion became weaker.
Finished work closes with no dialog, and the close writes `report.md`. The dialog stays when an important finding is
open or deferred, work is left, or a step of the confirmed Plan is gone; it names them.

Decisions of the agent, for the person to overrule: all are in Decisions with the mark `agent`. The ones a person
notices most:

- The dialog names the work left only with a current passing check; else it shows the state of the check.
- A project with no `[check]` always gets the dialog.
- A `stapel ok` of a changed Spec answers the older questions of the criteria review.
- A written Review section is no proof of a code review; a finding record is.

Deferred, for the person:

- CR1R-1 (MEDIUM, outside): an agent can write a false review record and so close with no dialog. This is plan item
  5.8.
- CR2X-7 (LOW): after a passing check, a new step commit makes the hook judge the whole history again. On a ticket of
  this size that took about 40 s against the limit of 10 s.
- CR1X-7 (LOW): the criteria reviewer numbers its findings from CR1 again in a second round, and the import refuses
  them until the ids are changed.
- CR1X-9 (LOW): with a broken line in `findings.jsonl` the person answers the dialog and the close then refuses.
- CR1R-5, CR1X-8 (LOW): the build permit skips a broken line of `findings.jsonl`; only the close is strict.
- CR2X-9 (LOW): after the answer `patch` to a criteria finding, any edit of the Spec counts as the repair.
- CR3R-1, CR3X-4, CR3X-5 (LOW): a Spec put back to an earlier confirmed text can bring old questions back.
- CR5X-2 to CR5X-5 (LOW): a late record of an old round can answer a finding of a merge round; with a broken
  `findings.jsonl` the dialog does not name removed steps; AC-7 does not name AC-28 as an exception; the skill does not
  say that the dialog names removed steps.
- The other LOW findings: SR1-13, SR1-14, CR1R-3, CR1R-4, CR1R-6, CR1X-10, CR1X-12, CR2D-1, CR2R-1 to CR2R-3, CR2X-6,
  CR2X-8, CR4X-6.

Measures:

- Worse than STP-74: 23 steps against 5; the Plan had 11, and 12 came from code review. `ticket.md` has about 63 KB
  against 24 KB. Wall time is about 24 h, of which about 13 h are waits.
- Each of the rounds 1 to 4 found a MEDIUM or HIGH fault, mostly in the repairs of the round before. The reviewers
  named the Spec as the place where many of them could be caught.
- Clearing the session after step 6: the orchestrator read 5.6 million cached tokens for steps 1 to 6 (0.9 million a
  step) and 32.2 million after it (1.9 million a step, five review rounds included); STP-74 took 3.8 million a step.
  The parts differ in their work, so this does not prove a gain from clearing.
- Several builders appended to files through the shell against their instructions; the results were read and kept.

