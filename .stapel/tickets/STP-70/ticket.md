# STP-70 — The agent panel stand in Zed

## Description

Source: `docs/PLAN.md`, phase 3c, item 3c.4 (ledger 2026-12-16): one ticket of this repository is run
from the agent panel of Zed with Claude Code as an external agent over ACP; Review records whether the
stapel hooks and the permission dialog of `stapel ok` work there as in the terminal; the result sets the
scope of 4b (`.stapel/features/acp-proxy.md`).

### Frame

**Problem.** The process runs only in a Claude Code terminal session. Phase 4b plans `stapel acp`, a proxy
between Zed and Claude Code, but nobody has checked what already works when the person starts Claude Code
from the agent panel of Zed. The adapter that Zed starts (`claude-agent-acp` 0.117.1 from the ACP
registry, on Zed 1.33.0) runs Claude Code with the settings sources user, project and local, sends a
PreToolUse `ask` to the panel as a permission request, and shows the hook's reason as the description of
that request (read in its source on 2026-12-18). Whether the stapel hooks fire, whether their records land
in the ticket, and whether the person can read the facts of `stapel ok` in the panel is not known. This
ticket is itself the stand: after its Frame is confirmed in the terminal, the person runs the rest of it,
from the Spec to the close, in the agent panel of Zed. Its code change is small and real, so that the
stand sees a builder, RED and GREEN commits, a check and a reviewer.

**Plan item:** 3c.4.

**Risk tags:** none.

**Non-goals.** `stapel acp` and every item of 4b; a fix of any stand failure in this ticket (a failure is
recorded and goes into the draft of 4b); editors other than Zed; ACP agents other than Claude Agent; the
other deferred findings of STP-69 (SR1-16, the `[spec]` reading edges, the unread file, XRM-2, XRM-3);
a Markdown parser for the tree.

**Promise (closed list).**

1. Stand. From the Spec to the close, STP-70 runs in one or more sessions of the agent panel of Zed with
   Claude Agent on the person's Claude Code login, with a stapel-builder for each step and a
   stapel-reviewer for the code review. Review records, for each item below, `works`, `differs` (how) or
   `fails` (how), with the file, the log line or the person's screen report that shows it:
   1. SessionStart: the first turn of a new session knows the skill line and `stapel next`.
   2. PreToolUse deny: a call the guard denies (a cargo run outside `stapel cargo`) is refused, and the
      panel shows the reason.
   3. PreToolUse ask: the `stapel ok` dialog appears in the panel, the person can read the facts of the
      waiting sections there, allow writes the confirmation and reject writes none.
   4. The refusal of `stapel ok` without its dialog: the shell of the agent in the panel has `CLAUDECODE`
      or `CLAUDE_CODE_ENTRYPOINT`, so `stapel ok` run there without the grant refuses.
   5. PostToolUse after a commit: the hook faults reach the agent.
   6. Token journal: SubagentStop writes `measured` records with the roles `builder` and `reviewer`, and
      Stop or SessionEnd writes the role `orchestrator`, into `tokens.jsonl` of STP-70.
   7. Subagents in the panel: whether the reads, edits, test runs and commits of a builder show live.
   8. The close: the `stapel close` dialog appears in the panel and the close record is written.
2. Result. The draft `.stapel/features/acp-proxy.md` gets one dated Decisions line for each item of 1
   that differs or fails, and the answer to its open question on the inner steps of a `Task` call; its
   requirements change only where the stand shows that a requirement is already met or needs more.
3. Code. In a capability file of the spec tree (STP-69 AC-11), a fence marker indented by one to three
   spaces opens and closes a fence as one at column 0 does, and a closing marker followed only by spaces
   or tabs closes the fence (deferred STP-69 cr2-2, cr2-3).

Not promised: a marker indented by four or more spaces or by a tab (indented code, as in CommonMark);
a backtick opener whose info string holds a backtick (cr2-2, second part); the requirement text of
fenced lines (XR2-L); a screenshot (the person reports the screen; computer use was declined in STP-66).

**Prior art.** STP-66 (the Zed stand of 3c.3, done by the person on screen), STP-26 (the token hooks),
STP-22 (SessionStart), STP-14 (PostToolUse), STP-69 (the fence rule, AC-11); the source of
`claude-agent-acp` 0.117.1 (`settingSources: ["user", "project", "local"]`; `canUseTool` sends the PreToolUse
`ask` as an ACP permission request with the options Yes and No and the description `Reason: <reason>`).

**Size.** About 20 source and 60 test lines in 2 Plan steps and a coverage commit, the Review record and about 15 lines of the
draft of 4b. Route: full, pinned by the person (a builder and a reviewer, so that the stand sees them),
although the size allows light.

<!-- stapel:places:begin -->
- places: 1 indexed, 0 unknown, 0 new, 1 not indexed
- place: crates/stapel-core/src/spec_tree.rs
- place: .stapel/features/acp-proxy.md
- radius: 12 dependent, 1 unit, 1 test, 93 system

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
system crates/stapel-cli/tests/index_query.rs
```
- left out: 67 of 107 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-18: Decision (the person): the ticket run from the agent panel is STP-70 itself, with the fence
  edges of STP-69 as its code; the person gets step-by-step instructions for Zed.
- 2026-12-18: Decision (the person): the panel runs a stapel-builder for each step and a stapel-reviewer,
  although the light route has neither.
- 2026-12-18: Decision (the person): a stand failure is recorded in Review and in the draft of 4b, not
  fixed in this ticket.
- 2026-12-21: Decision (agent, SR1-4): a step that a stand failure blocks in the panel (no dialog of
  `stapel ok` or `stapel close`, a stalled builder) is finished in a terminal session; its item is
  recorded as `fails` with how, and the ticket goes on.

## Spec

Terms:

- **Marker line**: a line of a capability file, after its front matter, that starts with zero to three
  spaces followed by three or more backticks or three or more tildes. The **run** is that sequence of one
  character; the **rest** is the text after the run.
- **Stand item**: one of the items 1.1 to 1.8 of the promise. A stand item is checked by the person and
  the orchestrator in the agent panel and recorded in Review; it has no criterion and no test.

The criteria below cover promise item 3. Promise items 1 and 2 are the Review record and the draft of
4b; their result is a document, not a behaviour of `stapel`. The stand table of Review records the Zed
and adapter versions; the adapter facts of the Frame were read in 0.117.1 and are unverified for a later
version. The first stage run in the panel is the Spec (this session: `CLAUDE_CODE_ENTRYPOINT=sdk-ts`).
Each stand item has one check:

- 1.1: the agent's first turn, with no prompt from the person, names the next action of `stapel next`.
- 1.2: the denied call does not run, and the agent and the person both see the reason.
- 1.3: the person reads the section facts in the dialog; allow adds a confirmation, reject adds none.
- 1.4: both variables are set in the agent's shell, and `stapel ok` without the grant refuses.
- 1.5: a commit that leaves a hook fault (a finding of the ticket lint) shows the fault to the agent.
- 1.6: `tokens.jsonl` holds `measured` records with the roles `builder`, `reviewer` and `orchestrator`.
- 1.7: the person reports which builder calls appear in the panel while it runs: `works` when each
  call shows, `differs` when only the result shows.
- 1.8: the dialog appears, and the close record is in `.stapel/process-ledger.jsonl`.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a requirement holds a marker line indented by one to three spaces THE `stapel lint` opens a fence at it, and closes an open fence at it under the rules of STP-69 AC-11, as for the same marker at column 0; the lines between give no finding. | `spec_tree::indented_fence` |
| AC-2 | WHEN the rest of a marker line is only spaces or tabs, and its run is of the opening character and at least as long as the opening run THE line closes the fence; a rest with any other character still closes nothing. | `spec_tree::closing_fence_with_trailing_blanks` |
| AC-3 | IF a line holds a run of three or more backticks or tildes after four or more spaces, or after a tab THEN `stapel lint` neither opens nor closes a fence at it: outside a fence the line is text, and inside a fence it does not close it. | `spec_tree::deep_indent_is_no_fence` |

## Test plan

Test file: `crates/stapel-cli/tests/spec_tree.rs`, with the fixture helper `spec_lines_of` of STP-69.
Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: in `stapel-cli` the target
`spec_tree`, in `stapel-core` the target `spec_tree_read`; before each GREEN also `ticket_drift` (the
ticket lint) and `fixtures` (the private-data test). `spec_tree::deep_indent_is_no_fence` passes before
any code: it is the coverage commit after the GREEN of step 1. The old tests `spec_tree::fenced_code` and
`spec_tree::longer_fence` stay unchanged and pass.

| Category | Cases | Tests |
|---|---|---|
| Indented opener | one, two and three spaces before three backticks and before three tildes; a heading `## X-2 — y` inside: no finding | `spec_tree::indented_fence` |
| Indented closer | a column-0 fence closed by three spaces and three backticks; a fence opened with two spaces closed at column 0; four backticks closed by three indented ones: `fence not closed` at the opener | `spec_tree::indented_fence` |
| Trailing blanks | a closer followed by one space; by spaces and a tab; an indented closer with a trailing space; a tilde closer with a trailing tab; a closer ```` ```x ```` and ```` ``` x ````: still open, `fence not closed` | `spec_tree::closing_fence_with_trailing_blanks` |
| Deep indent | four spaces before three backticks outside a fence, followed by `## Bad`: `unknown section Bad`; a tab, and a space then a tab, before the run: the same; inside an open fence, four spaces before the closer: `fence not closed` | `spec_tree::deep_indent_is_no_fence` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `spec_tree::indented_fence`, `spec_tree::closing_fence_with_trailing_blanks`, `spec_tree::deep_indent_is_no_fence` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| indent of a marker line | spaces before the run | 0 / 3 spaces | 0: as STP-69 | 4 or more spaces, or a tab: no marker | counted in bytes, U+0020 only | `spec_tree::indented_fence`, `spec_tree::deep_indent_is_no_fence` |
| rest of a closing line | text after the run | empty / any length | empty: closes, as STP-69 | any character other than space or tab: does not close | U+0020 and U+0009 only | `spec_tree::closing_fence_with_trailing_blanks` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| os | file bytes: not UTF-8, byte order mark, carriage return | as STP-69 AC-14: the file is not read further | not promised |
| git | dirty tree, untracked files, the checked commit | as STP-69: `stapel lint` reads the working tree, `stapel check` the checked commit | not promised |
| claude-code | permission mode of the panel session (default, auto, bypass) | Review records the mode of each stand item | not promised |
| claude-code | allow rules that skip a dialog | Review records the rule when a dialog does not appear | not promised |
| claude-code | environment of the hook process versus the agent's Bash shell | 1.4 records the shell; the hook reads its own | not promised |
| claude-code | resumed session, transcripts, settings sources | Review records a resume and the journal records of 1.6 | not promised |
| zed | Zed and adapter versions, updated by Zed itself | Review records the versions of the stand | not promised |

**Review Focus:** a non-breaking space (U+00A0) before a run (not an indent: the line is text; not
promised); an indented opener followed by an info string with a backtick (not promised, cr2-2 second
part); a fence that opens in one requirement and closes after the next heading (the heading stays fenced
text, as STP-69; `spec_tree::indented_fence` keeps a heading inside).

**Author self-check.** Done on 2026-12-21: promise item 3 maps to AC-1 (indented markers), AC-2
(trailing blanks) and AC-3 (the bound of "not promised": four spaces or a tab); promise items 1 and 2
map to the Review record and the draft of 4b, with the stand items 1.1 to 1.8 as its rows.

## Design

### Facts

- F-1: `stapel_core::spec_tree::read` scans each capability file line by line after its front matter
  (`crates/stapel-core/src/spec_tree.rs`); a line that starts at column 0 with three or more backticks
  or tildes is a marker; it opens a fence when none is open, and closes the open fence only when its
  character is the opening one, its run is at least as long, and the line is the run alone
  (`line.len() == n`). Every other marker inside a fence is fenced text (STP-69 AC-11, Design "as
  built").
- F-2: an open fence at the end of the file gives `fence not closed` at its first line; fenced lines are
  neither headings nor requirement text.
- F-3: STP-69 cr2-2 and cr2-3 (deferred, `.stapel/process-ledger.jsonl`) name the two gaps: an indented
  marker is text, so the lines after it are read as headings; a closer with a trailing space does not
  close, so the rest of the file is fenced.
- F-4: the adapter `claude-agent-acp` reads the settings sources user, project and local, so the hooks of
  `.claude/settings.json` run in a session of the agent panel; a PreToolUse `ask` reaches the panel as a
  permission request with the options Yes and No and the description `Reason: <reason>` (source of
  0.117.1, read 2026-12-18; Zed updated the adapter to 0.118.1 on 2026-12-21).

### Shape

- `crates/stapel-core/src/spec_tree.rs`: a private function `fence_marker(line: &str) -> Option<(char,
  usize, &str)>` strips zero to three leading U+0020 spaces, finds a run of three or more backticks or
  tildes, and returns its character, its length and the rest; four spaces or a tab give `None`. The scan
  loop calls it in place of the inline marker test; step 1 keeps the closing test `open == m && n >= len
  && rest.is_empty()`; step 2 changes it to `rest.trim_matches([' ', '\t']).is_empty()`. Nothing else of
  the scanner changes.
- `.stapel/features/acp-proxy.md`: one dated Decisions line for each stand item that differs or fails,
  and a dated answer to the open question on the inner steps of a `Task` call.
- The Review section of this ticket: a table of the stand items 1.1 to 1.8 with the columns Item,
  Result (`works`, `differs`, `fails`) and Evidence (a file, a log line or the person's screen report).

### As built

- No separate `fence_marker` function: the scan loop computes `indent` (zero to three leading U+0020
  bytes) and `marked = &line[indent..]` inline, and finds the run in `marked`. A tab or a fourth space
  leaves the line unmarked.
- The closing test is `open == m && n >= len && marked[n..]` holding only bytes `b' '` or `b'\t'`; an
  opener may still carry any rest (an info string), as in STP-69.
- The step 1 builder first put the trim of step 2 into the step 1 GREEN and a trailing-blank case into
  the step 1 RED; the orchestrator moved both out with fixup commits before step 2, so each step's test
  failed at its RED (check `d4259be`: step 1 and step 2 pass).

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `spec_tree::indented_fence` |
| AC-2 | `spec_tree::closing_fence_with_trailing_blanks` |
| AC-3 | `spec_tree::deep_indent_is_no_fence` |

Promise items 1 and 2 are proved by the stand table of Review and the dated lines of
`.stapel/features/acp-proxy.md`.

## Plan

Route: full, pinned by the person (Decisions 2026-12-18): a stapel-builder for each step and a
stapel-reviewer for the code review; no tag, so no external reviewer and no drift review. The stand
notes are kept in `.stapel/tickets/STP-70/stand-notes.md` and move into Review before code review.

1. Indented markers (AC-1; test `spec_tree::indented_fence`): RED in
   `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`, no trim
   of the rest. After the
   GREEN, a coverage commit `step 1 coverage:` adds only the test function
   `spec_tree::deep_indent_is_no_fence` (AC-3).
2. Trailing blanks (AC-2; test `spec_tree::closing_fence_with_trailing_blanks`): RED in
   `crates/stapel-cli/tests/spec_tree.rs`, which also updates the comment of `spec_tree::longer_fence`
   to the AC-2 rule; GREEN in `crates/stapel-core/src/spec_tree.rs`.

## Review

### Stand

Zed 1.33.0, adapter `claude-agent-acp` 0.118.1 (Zed updated it from 0.117.1 on 2026-12-21), Claude
Agent on the person's Claude Code login, permission mode auto. The person read and wrote the whole
session in the agent panel ("я читаю этот чат в этой agent panel и пишу тоже"). First stage run in the
panel: the Spec. Evidence in detail: `.stapel/tickets/STP-70/stand-notes.md`.

| Item | Result | Evidence |
|---|---|---|
| 1.1 SessionStart | differs | The agent got the hook text (skill line and `stapel next`) and acted on it with no prompt; the panel did not show the hook text to the person until the agent quoted it. |
| 1.2 PreToolUse deny | works | `cargo --version` refused with `stapel: cargo runs only through \`stapel cargo\` …`; the person: "видел". |
| 1.3 PreToolUse ask | works | Reject ("Я нажал No") wrote no confirmation (`stapel next`: five sections not confirmed); allow wrote five `confirmed:` lines; the person: the dialog showed the section facts. |
| 1.4 Refusal without dialog | works | Agent shell: `CLAUDE_CODE_ENTRYPOINT=sdk-ts`, `CLAUDECODE=1`. |
| 1.5 PostToolUse after a commit | works | The person: the panel showed the hook messages after the commits ("да"). |
| 1.6 Token journal | works | `tokens.jsonl`: `measured` records of `builder` and `reviewer` (hook `subagent-stop`), `orchestrator` (hooks `stop` and `session-end`). |
| 1.7 Subagents in the panel | works | The person: "панель все показывала" for both builders. |
| 1.8 Close | pending | Recorded at the close. |

Other observations: auto mode blocked `stapel findings import` until the person asked for it by name (a
user rule of auto mode, not the adapter); a thread with no sent message, reopened by Zed, failed with
`Resource not found: {sessionId}` and hung the panel until Zed was restarted (2026-12-21, before this
session).

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 5 | 6 | 0 | defer 1, no-change 2, patch 8 |
| code-review | 1 | reviewer | 0 | 0 | 3 | 0 | defer 3 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 66b6225 | 2026-12-21T11:04:24Z | cached 2 |
<!-- stapel:review:end -->

## Summary

STP-70 ran from the Spec to the close in the Zed agent panel (Zed 1.33.0, `claude-agent-acp` 0.118.1),
with a stapel-builder for each of 2 steps, a spec reviewer and a stapel-reviewer. Of the stand items,
1.2 to 1.7 work as in the terminal; 1.1 differs: the SessionStart text reaches the agent, but the panel
does not show it to the person; 1.8 is recorded at the close. The draft of 4b has four dated lines: the
inner steps of a `Task` call show live in the panel, so R8 does not need a proxy for visibility. Code: in
a capability file, a fence marker indented by one to three spaces opens and closes a fence, and a
closing marker followed only by spaces or tabs closes it; four spaces or a tab still make no marker.

For the person to decide at the close or in a later ticket:

- SR1-11 (deferred, outside): `crates/stapel-cli/src/plan_kinds.rs` keeps its own column-0 fence rule
  for ticket Markdown, so the ticket lint and the spec tree now differ on an indented fence.
- CR1-1 (LOW): a closing run followed by a non-breaking space or a form feed does not close the fence.
- CR1-2 (LOW): no test pins three spaces then a tab, an indented opener with an info string, or a longer
  indented closer with trailing blanks.
- CR1-3 (LOW): the stand results rest on the person's screen reports and `stand-notes.md`; a reviewer
  cannot check them from the copy.
- Agent decision of 2026-12-21 in Decisions (SR1-4: a step that a stand failure blocks is finished in
  the terminal), open to overrule; it was not needed.
- Process: auto mode blocked `stapel findings import` and `triage` until the person asked by name, twice;
  the step 1 builder put step 2 code into step 1 and the orchestrator moved it out with fixups.
