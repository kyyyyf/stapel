# STP-75 — One approval per ticket

## Description

Source: `docs/PLAN.md`, phase 3b, item 3b-6, parts 3b-6a, 3b-6b, 3b-6c, 3b-6e and 3b-6f (ledger 2026-12-22).
Lane C: the spec is written while STP-73 and STP-74 build.

### Frame

**Problem.** A confirmation covers the text of every section, so each change of a criterion, of Design or of
the Plan asks the person again. In 30 days the person answered 399 dialogs, 204 of them `stapel ok`; STP-66 to
STP-72 took 3 to 10 `stapel ok` each. The person wants to approve what the ticket promises, once.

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
   a contract part that is missing or doubled, or a requirement of the delta that changed in the tree stops the
   build until `stapel ok KEY`.
3. Changed criteria. A criterion added or changed since the person's last confirmation needs a review:
   `stapel review start KEY --stage criteria` writes a pack with the contract and the old and new text of each
   such criterion, and an independent reviewer compares them. `stapel next` asks for it before code review and
   before the close. A review counts only for the criteria text it read.
4. Criteria for the person. A removed criterion, and a changed one that the reviewer reports as weaker or
   outside the contract, waits for the person; the build stops until the person answers.
5. Close. `stapel close` by the main agent runs with no dialog when the contract is the confirmed one, no
   changed criterion waits for a review or for the person, and no HIGH or MEDIUM finding inside the promise is
   open or deferred. With such a finding it asks, and the dialog names the findings. Every refusal of today
   stays, the current passing check included; `state.json` and `decisions.jsonl` record a close with no dialog
   as the agent's.
6. Report. The close writes `.stapel/tickets/<KEY>/report.md`: the Decisions lines marked `agent`, the criteria
   changed since the confirmation with their diff, and the deferred findings. No answer is needed.
7. Skill. The skill of `stapel init` describes the level: one dialog of at most four questions before the
   spec, every other choice an assumption of the agent on the page, one `stapel ok`, the criteria review and
   the report.

**Not promised.** Protection from an agent that forges a review record or the confirmations on purpose (5.8
reviews the guard); that the reviewer finds every weaker criterion; a notice of a changed Test plan, Design or
Plan outside the ticket's git history; tickets confirmed before the level was set to `spec` keep their
confirmations and follow the new level from then on.

**Prior art.** STP-2 (grants, the close), STP-36 (`dialogs = "close"`, the provisional permit, the close
refusal), STP-32 (the page), STP-72 (the delta and its Base record), `stapel depends` (a review round bound
to a text).

**Size.** About 550 source and 1000 test lines; 10 to 12 Plan steps. Route: full, auto (risk tags). When the
Plan needs more than 12 steps, the report (item 6) moves to the next ticket.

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
- 2026-12-22: Assumption (agent): the stored transcript of a question dialog holds the person's answers, but the
  hook documentation does not say that a PostToolUse hook gets them. 3b-6d verifies it first, in its ticket.

## Spec

TODO

## Design

TODO

## Proof

TODO

## Plan

TODO

## Review

TODO

## Summary

TODO
