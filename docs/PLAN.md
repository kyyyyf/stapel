# stapel — the plan

One document, current as of 2026-12-22. It holds the open items only: the closed ones, with the order they were
taken in, are in `docs/HISTORY.md` part 3; what was planned before 2026-11-20, with the phases 0 to 2, the pilot
and the gate, is in its parts 1 and 2; the product direction is `docs/decisions/0004`. An item below is added,
moved, split, widened or removed only by a dated `decision` record in `.stapel/process-ledger.jsonl`, made with
the human in the chat and named here; an agent never does it on its own.
A change and its ledger decision are one commit made directly on `main`, never on a ticket branch, so that
there is one plan (ledger 2026-12-22).

## 1. What stapel is

`stapel` takes a development ticket from description to merge so that the result is repeatable, the
process is understandable without reading the internals, and token spending is measured from day one. It is
for companies and departments that build software they could not afford before and want it to stay
changeable at a known cost: first a department with one technical person, then a founder who builds alone.
It is not for fast hypothesis checks; an agent alone serves those. It works on new and existing
repositories alike, for features, bug fixes and refactoring.

The person works in the Claude Code chat and types no stapel command. The orchestrator (the Claude Code
main agent with the stapel skill) asks the questions, writes the ticket, runs builders and reviewers as
subagents, and confirms with the person through the permission dialog; `stapel` is the backbone it calls.
The merge request in GitLab or GitHub is the second interface. The name means a slipway: the place where a
ship is built step by step before it is launched.

## 2. Principles

1. Agreements become verifiable artifacts: an acceptance criterion is a test, and a claim is marked
   verified, read or assumption.
2. Determinism comes from code: whatever a program can check, the program checks; the model is responsible
   only for judgment.
3. State is facts, the phase is computed from them.
4. Semantic checks stop the process, format errors the tool fixes, advice is visible and does not block.
5. People make only decisions, and every decision is recorded with who, when and why.
6. One live author session per ticket; independent agents only for review.
7. The index answers questions instead of guessing files; its product is the blast radius of a change.
8. Tokens are counted from day one, by role, marked measured or estimate.
9. One binary, no environment on the developer's machine.
10. The process is data: sections, checks, roles and models live in TOML and Markdown.

## 3. What exists (2026-12-22)

The process is the skill `stapel init` installs: a ticket with a Frame, a promise, criteria written as
tests, a plan of RED and GREEN steps, a spec review, builders per step, a drift review, code review rounds
with findings and fates, and a close that needs a passing `stapel check`. Tickets build in parallel in worktrees.
On top of it the closed tickets up to STP-74 built:

- the check with levels, a step cache and the time of each stage, for the cargo and junit runners, and the
  workflows that run it in CI and run every test after a push to `main` (3.2, 3.2c, 3b-1, 5.2c);
- the guards folder with ratchet baselines (5.1) and the test pyramid with named suites (5.2d);
- the code index of Rust and TypeScript with `stapel q`, precise references through a SCIP indexer, and the
  blast radius in the Frame, the brief and the packs (5.2, 5.3, 5.5);
- the page of a ticket, the inbox, and `stapel-lsp` with its buttons and highlights (3.1, 3c.1 to 3c.3);
- the elaboration skill for work larger than one ticket (4.1);
- the format and the lint of the spec tree, the links from criteria and tests to it, and the spec delta on the
  page and at the close (6.1, the first parts of 6.3 and 6.4). This repository has no tree yet (6.2).

The pilot on a foreign TypeScript repository (three tickets, `docs/HISTORY.md` part 2, stage B) is over; its
reports are in `.stapel/scratch/pilot/`.

## 4. How success is measured

Per ticket: the returns to the person (permission dialogs, question dialogs, typed messages) and the
minutes of interaction; escaped defects, counted by the project's CI after the merge and by a mutation run
on the diff; HIGH and MEDIUM inside-promise findings of code review; the size of `ticket.md`; tokens by
role. The product claim is judged against a plain agent on the same ticket of a foreign repository with
CI; the pilot's gate in its first form is in `docs/HISTORY.md` with its verdict (2026-11-19).

## 5. The order of work

Each item is one ticket of at most 12 Plan steps, taken in a new session in this order (ledger 2026-12-22).
stapel is for Rust and TypeScript repositories and probably Python ones, so the languages come before the
comfort of this repository, and the first tree comes before the tools that read it:

1. 3.2d, the tests under the new cargo and the Rust update; 3.2e, the CI after its first runs; 3b-6, one
   approval per ticket, in two tickets; 3b-7, fewer stops of parallel tickets; then 5.8, the security review.
2. 5.11a, the early comparison on one bug.
3. 5.15, the refactoring before the languages; 5.4, the dialog for a new dependency; 5.9, any Rust project;
   5.14, the ready binaries; 5.10, TypeScript to the end.
4. 6.4a, one heading and fence rule; 6.2, the first tree; 6.2a, the scenario of work with it in an editor; 6.8, the kind `bug`.
5. 5.11, the rest of the comparison on a foreign repository.
6. 5.12, Python.
7. The trace of 6.3; the second part of 6.4; 6.5, narrowed.
8. Phase 4, the feature level.
9. 6.6, the NFR; then phase 7 with 6.7 first and with 5.4a.

**Three sessions in parallel** (ledger 2026-12-22). Lane A builds the next item of the order. Lane B builds an
item that shares no code file with the open tickets and depends on none of them; it may take such an item before
its turn. Lane C writes the spec of the next ticket of A or B and no code, with at most two specs ahead. The
first pairs: 3b-6 with 3.2d or 5.14, then 3b-7 and 5.8 with the rest of 5.14, then 5.15 with 5.11a
(which changes no file of stapel), then 5.9 with 5.4 and 5.10, then 6.2 with 5.12. No second code build runs
beside 5.15, because it changes most shared files. One ticket at a time is merged into main; the other build
merges main between two steps, not between a RED and its GREEN. One `stapel check` runs at a time on the
machine; when it swaps, `[cargo] slots` goes from 3 to 2.

In question (ledger 2026-12-22): 5.8a, the second security review, and phase 4b, stapel in Zed, with 3c.2 and the
navigation of 6.3. They get a place by a ledger decision when the spec for the person exists (6.2) and the
scenario of work with it in an editor is described (6.2a). Phases 4 and 7 stay whatever 5.11 shows.

Without a place: 5.6 (`stapel q explore`; taken only when a measure shows that reading files costs many
tokens) and 5.13. Removed: 5.5a (STP-68 measured that the precise index removes 0 % of the radius, so the
share changes no decision), 5.7 (an agent finds names with `grep`), 6.9 and 6.10 (a check of the words of a
sentence is fragile, and the agent writes most of the tree; they come back by a ledger decision when 6.2
shows mixed terms).

### Phase 3b — the mechanics after the pilot

**Ticket 3.2d, a newer Rust** (ledger 2026-12-22; on its own).

- 3.2d the tests under the new cargo, then the Rust update (ledger 2026-12-22; found by the CI trial of STP-74,
  taken after 3.2c; it may be built beside 3b-6): cargo 1.100 puts the library of each package into a folder of
  its own, and 27 test files look for the grammar libraries next to the test executable, so 260 tests fail. One
  shared function of the tests finds the library in the old and in the new folder and never takes one of an
  older build. The last step changes the version in `rust-toolchain.toml`, which STP-74 pinned to 1.93.1; the
  full `stapel check` and the push workflow pass with the new version. Rust is not updated before this ticket.

**Ticket 3.2e, the CI after its first runs** (ledger 2026-12-22; on its own).

- 3.2e the follow-ups of STP-74 (ledger 2026-12-22; taken after 3.2d, whose trial still needs the push workflow on
  another branch): the check workflow of a ticket branch installs `stapel` from `main` and not from that branch,
  so a ticket that weakens `stapel check` does not pass its own CI; the check workflow builds the grammars, without
  which a project with `[pyramid.target]` never passes it (ledger 2026-12-22, STP-78); the push workflow runs only on `main`;
  `stapel suite` runs every test file and prints each failing test with its message, on GitHub also as an
  annotation, which a reader without a login can see (ledger 2026-12-22, STP-78); and the first
  `stapel init` in a repository with `[suites]` writes the suite workflows, with no second run.

**Ticket 3b-6, one approval per ticket** (ledger 2026-12-22; taken after STP-72, STP-73 and 3.2c, before 5.8,
so that the security review reads the new rules). Measured in the transcripts of 30 days: 399 answers of the
person in dialogs, of them 204 `stapel ok`, 105 question dialogs, 39 ledger decisions and 38 `stapel close`;
the nine closed tickets STP-62 to STP-71 took 5.8 `stapel ok` each, because a confirmation covers the text of
every section. Target: at most two dialogs on an ordinary ticket, the questions and the approval of the spec.
Split into two tickets (ledger 2026-12-22): STP-75 takes 3b-6a, b, c, e and f; the second one, before 3b-7, takes
3b-6d and 3b-6g, which do not depend on the contract.

- 3b-6a the contract: the person confirms the promise, the non-goals and the risk tags of the Frame and the spec
  delta (6.4); without `[spec]`, the first three. The tags set the number of reviewers (ledger 2026-12-22).
  `[process] dialogs` gets the level `spec`, for every route: after the confirmation, changes of the criteria,
  the Test plan, Design, Proof and Plan need no dialog while the hash of the contract is the confirmed one.
- 3b-6b the changed criteria: an independent reviewer compares each criterion changed after the confirmation
  with the contract. A change that leaves the contract, and a criterion removed or weakened, goes to the
  person; every other change is recorded with its diff.
- 3b-6c the close without a dialog: `stapel close` runs without one when the contract is the confirmed one,
  the check the close needs passed, and no HIGH or MEDIUM finding inside the promise is open; else it asks.
- 3b-6d one answer, one time: the answer to a question dialog permits the ledger decision it gives, with no
  second dialog. The ticket first verifies that a Claude Code hook receives that answer.
- 3b-6e the questions: one dialog before the spec, at most four questions; every other choice is taken by the
  agent and stands on the page as an assumption.
- 3b-6f the report: after the close the person gets the agent decisions, the changed criteria and the deferred
  findings; no answer is needed, and a disagreement becomes a new ticket.
- 3b-6g the ids of the process rules (ledger 2026-12-22): each rule of the skill has a fixed id, and the field
  `rule` of a finding takes a known id or `none`; the free words go to another field. Today `stapel ledger
  rules` prints almost 300 rows of free text, most of them with one finding or none, so rule 9 (a rule that
  caught nothing is removed) cannot be applied.
- What still asks: a change of the contract, an `intent_gap`, a HIGH finding after round 2, and a write into
  `.stapel/stapel.toml` or the guards folder.
- A MEDIUM finding does not ask (measured: from round 2 on, 25 of 29 closed tickets had one and 1 had a HIGH):
  the agent fixes it and the next round checks the fix; one inside the promise that is still open at the close
  asks there (3b-6c), and a deferred one outside it stands in the report.

**Ticket 3b-7, fewer stops of parallel tickets** (ledger 2026-12-22; taken after 3b-6, whose contract it uses,
and before 5.8, which reviews the changed guard). Measured in the findings of 16 tickets: about 70 % of 53
dependency rounds found nothing, because every change of a Spec text starts a new round; 23 of 27 dependencies
were of kind `merge`; and a stop blocks the whole later ticket (STP-73: the dependency is in step 5, steps 1
to 3 share no file with STP-72 and wait too).

- 3b-7a only a dependency of kind `spec` stops the later ticket. One of kind `merge`, and a conflict of the
  trial merge, is a warning in `stapel next` and in the brief of the step: the later ticket goes on and solves
  the conflict when it merges main; the check and the merge review after that merge stay required.
- 3b-7b the stop is of a step, not of the ticket: a dependency names the Plan steps it concerns, `stapel next`
  gives the next step that is free, and the guard denies only the files of the stopped steps. A dependency that
  names no step stops the ticket.
- 3b-7c fewer rounds: a new round only when the contract (3b-6a) or the named files of one of the two tickets
  changed. With no common file and no common blast radius the program records `no dependency found` itself,
  with no agent.
- 3b-7d a second `stapel check` waits in a queue, with a line that names the running one, instead of a refusal.

Measured: the hours a confirmed ticket waits for another one, the rounds per pair, and the steps built again
after a merge. At most two tickets build at once on this machine (16 GB); a third may be in its spec.

### Phase 3c — the editor (ledger 2026-11-20)

The person of the pilot asked for it, which is what `docs/decisions/0004` waited for. The measure it works
on is the person's attention: the ticket text is not read at 45 to 53 kB, and the page of 3.1 is a half
step towards a place where the person reads and answers. An LSP server, not an extension of one editor, so
that Zed, VS Code and every editor that speaks the protocol get the same.

- 3c.2 the inbox (`stapel inbox` and `stapel answer` are built, STP-40; the view as diagnostics is open): the decisions the person owes (questions, findings with the fate `ask-human`, waiting
  confirmations) listed in one view with a button per answer, written back as the same records the chat
  would write; measured by the returns and the interaction minutes of a ticket run from the editor against
  the chat. The view is the project diagnostics of the editor (ledger 2026-12-16): each owed decision is a
  diagnostic of the file it concerns, with its button as a code action; no view of its own. Taken with
  phase 4b (ledger 2026-12-22).

### Phase 5 — the sum of changes, and the index

- 5.4 a new dependency only through a dialog, in `Cargo.toml`, `package.json` and `pyproject.toml` (ledger
  2026-12-22: narrowed to the dialog, taken after 5.15); a dependency named on the confirmed page asks no
  second time (3b-6).
- 5.4a the public API snapshot (ledger 2026-12-22: split from 5.4, taken in phase 7): computed from the index
  and kept in the guards folder; a change of it is a ratchet failure until the person confirms it.
- 5.8 the security review (ledger 2026-12-22; taken after 3b-7, before 5.11a): a review of the guard
  (forms of a command or a write it does not know), of the hooks (a failure denies the call, it does not
  let it pass), of the commands stapel starts (`git`, `cargo`, the commands of `.stapel/stapel.toml`; names
  of files and branches and ticket text as arguments) and of a foreign repository with a prepared
  `stapel.toml`. The threat model (the person, ledger 2026-12-22): a careless agent and also a foreign
  repository whose files and settings are hostile. The result is a list of findings with a severity; HIGH and MEDIUM ones are fixed with a
  test that fails first, and when they outgrow the ticket the fixes become tickets of their own by a ledger
  decision.
- 5.8a the second security review (ledger 2026-12-22; in question, without a place): the same review
  of what changed since 5.8, such as the dialog of 5.4 and the buttons of 3c.2.
- 5.6 one query for the agent (ledger 2026-12-22; without a place, see section 5): `stapel q explore
  NAME` prints the definitions of NAME, its reference lines and a short window of source around each,
  grouped by file, within a line limit, in place of `q symbol`, `q refs` and reads of whole files.
  Measured as 5.3: the tokens and the turns to the first correct change against the last closed ticket
  without it; the command is removed when it saves nothing.
- 5.9 any Rust project (ledger 2026-12-22; taken after 5.15): the step tests of `stapel check` and the test
  names of the lint are read today only from `#[test]` functions in `crates/<dir>/tests/*.rs`. The item adds
  a package in the root folder, workspace members in any folder, `#[tokio::test]` and the other test
  attributes of 6.3a, and unit tests in `src/`. Proved on local copies of `tokio-rs/mini-redis` and
  `sharkdp/fd`. The Frame splits it when it outgrows one ticket.
- 5.10 TypeScript to the end (ledger 2026-12-22; taken after 5.14): the runner data of the test marks for
  jest and vitest. A mark needs an attribute line today, and `it("…")` and `test("…")` have none; the name of
  such a test is a string. Proved on local copies of `typestack/class-validator` (jest) and `honojs/hono`
  (vitest).
- 5.11 the comparison on a foreign repository (ledger 2026-12-22; taken after 6.8): two or three open bugs of
  `typestack/class-validator`, each solved by stapel and by a plain agent in copies of their own; the
  measures are those of section 4. The pilot of 2026-11 gave 51 to 88 minutes of the person against 14.
  Nothing is sent to the authors of the project. The reserve is `sharkdp/fd`.
- 5.11a the early comparison (ledger 2026-12-22; taken after 5.8, beside 5.15): one open bug of
  `typestack/class-validator`, solved by stapel and by a plain agent in copies of their own, with the measures
  of section 4 and a mutation run on the diff. The junit runner is enough for it, as in the pilot. It shows
  whether 3b-6 reduced the minutes and the dialogs of the person, and is the base line for 6.2 and 6.8.
- 5.12 Python (ledger 2026-12-22; taken after 5.11): pytest in `stapel check` through junit, in the test
  names of the lint, in the test marks and in the kinds of tests, and the Python adapter of the index; the
  Frame splits it, probably into two tickets. Proved on a local copy of `simonw/sqlite-utils`. It moves up,
  after 5.10, when a Python repository is waiting.
- 5.13 several languages in one repository (ledger 2026-12-22; without a place): more than one runner in
  `[check]`; taken when such a repository appears.
- 5.14 the ready binaries (ledger 2026-12-22; taken after 5.9, before 5.10): a project that is not a Rust one
  needs no cargo and no Rust toolchain, on the developer's machine and in its CI. A release carries, for macOS
  and Linux, the `stapel` binary and the grammar libraries of the same version with their SHA-256; `stapel`
  gets the grammars from the release and refuses one whose hash differs; `stapel grammar build` stays for the
  development of stapel. The CI workflows of `stapel init` download the release in place of `cargo install`.
  Proved on a machine or container with no cargo on PATH: install, `init`, `index` and `check` on a TypeScript
  project here, and on the Python project in 5.12. The person publishes the release.
- 5.15 the refactoring before the languages (ledger 2026-12-22; taken after 5.8, before 5.4 and 5.9), behaviour unchanged:
  - 5.15a the kind `refactor` in its simple form: no RED and GREEN; the proof is that the suite passes before
    and after with no old test changed in meaning; the code review does the deletion check;
  - 5.15b one interface of a runner and a language (where the tests are, how they are found, how they are run)
    in place of the path `crates/<dir>/tests/<file>.rs` in `steps.rs` and `outcomes.rs` and of the branches on
    the runner in ten files; its first two implementations are cargo and junit;
  - 5.15c `check.rs` split into the preparation, the steps, the suite, the guards and the record, and the
    check record as one type that its writer and its readers share; `config.rs` split by the sections of
    `stapel.toml`, and each command registered in its own module and not in `main.rs`, because parallel
    tickets meet in these files (of 31 tickets 14 changed `main.rs`, 13 `config.rs`, 11 `check.rs`);
  - 5.15d one reader of Markdown tables, headings and fences (XR5-4 and XR5-5 of STP-71), one wrapper for git
    and one for child processes, one list of the machine files, the repeated test helpers in `tests/common`,
    and the empty crate `stapel-mcp` removed (no MCP server, 5.3).

  The Frame splits it into tickets; 5.15a and 5.15b come first.

Before the first run of stapel on a foreign repository of 5.9 to 5.12 its own tests run on this machine; when
they fail here, the reserve is taken. Such runs wait while a ticket builds (16 GB of memory).

### Phase 4 — the feature level

Optional: a ticket without a feature works as before. Two levels only, feature and ticket. Taken after
phase 6 (ledger 2026-12-16): items 4.2 and 4.3 are re-read on the spec tree before they are taken; the
requirements with ids of a feature are requirements of the tree, and a feature is a set of tickets with
spec deltas.

- Items 4.2 to 4.4 are taken without a condition (ledger 2026-12-22; before, they waited for a real feature
  that shows the need). The need is shown: when 6.9 and 6.10 were removed from this plan, the plain file
  `.stapel/features/living-spec.md` kept their tickets and nothing reported it.
- 4.2 the kind `feature`: a ticket with requirements with ids, a Decisions log and a breakdown into tickets
  with dependencies, confirmed by the same dialog and page; child tickets name the requirements they cover.
- 4.3 staleness from requirements to tickets: a changed requirement makes an unbuilt ticket wait for a new
  confirmation, stops a ticket in build, and marks a closed ticket built against the old text until the
  human decides.
- 4.4 computed readiness: a feature is done when its tickets are closed and each requirement is proved by
  a named test; `stapel next` on a feature names the next ticket and what blocks it.
- Candidates on the ticket-kind mechanism of 4.2: the full form of the kind `refactor` (its simple form is 5.15a; the promise "behaviour unchanged"; the proof: characterisation tests on the blast radius, the
  API snapshot of 5.4 and the full list of call sites from the index).

### Phase 4b — stapel in Zed through ACP (ledger 2026-11-26)

In question, without a place (ledger 2026-12-22): see section 5. The draft is `.stapel/features/acp-proxy.md`; its
requirements and tickets are elaborated with `stapel-elaborate` before the first ticket.

- 4b.1 `stapel acp`: the agent that Zed starts, between Zed and Claude Code (`claude-code-acp`) on the
  Agent Client Protocol, on the person's Claude Code login and with no model call of its own; it adds the
  next action at the session start, the process commands as slash commands, confirmations and process
  questions as buttons that write the same records as `stapel ok` and triage, the Plan as a live plan,
  the guard on every tool call, and the builder and reviewer sessions shown live; a feature gets one
  overview session over its tickets. The terminal path stays as it is.

### Phase 6 — the living spec (ledger 2026-12-16)

Today a ticket is both the record of a change and the only description of the behaviour it built; after the
close the description is frozen in the ticket, so the current behaviour of the system is read from many
closed tickets. Phase 6 gives the person one place that says what the system does now, and keeps it in step
with the code through the tickets. The work of the person and of the agents is
`docs/decisions/0005`; the requirements and tickets are `.stapel/features/living-spec.md`, elaborated with
`stapel-elaborate` before the first ticket. Three living layers and one history:

| Layer | Place | Reader |
|---|---|---|
| The spec for the person: capabilities and their requirements | `docs/spec/` | the person |
| The non-functional requirements (NFR) | `docs/spec/nfr/` and inside capabilities | the person and the agents |
| The architecture and the conventions | `docs/architecture/` | the agents, the person when needed |
| The change: criteria, Test plan, Design, Plan, Review | `.stapel/tickets/<KEY>/ticket.md` | the agents (history) |

There is no living agent spec per capability: a criterion becomes a test, and from then on the test is the
living form of it. The decisions (`docs/decisions/`) stay append-only. Every change of the tree goes
through a ticket, in either direction. All rules are data (principle 10), so the tree serves any project
stapel runs in, not only this one.

- 6.2 the first tree of an existing repository: the orchestrator proposes a tree from the code, the tests and
  the closed tickets, one area at a time; each requirement is marked `verified` (a test names it), `read`
  (read from code) or `assumption` (principle 1); the person confirms each area in a dialog. Measured on
  this repository and on a foreign TypeScript repository of 5.10 (ledger 2026-12-22): the person's minutes per area and the share of requirements
  with a test. Taken after 6.4 (ledger 2026-12-21): the first tree needs the test links of 6.3 and the
  confirmation hashes of 6.4.
- 6.2a the scenario of work with the spec in an editor (ledger 2026-12-22; taken after 6.2, no code): a scenario
  of `docs/decisions/0005`, written with the person on the first tree: how the person reads the tree, finds a
  requirement, sees its tests, starts a change and approves a spec, and what is missing for it today. Two editors
  are compared, Zed and Winc (https://winc.si), on a copy of the tree: a save with no edit leaves an empty
  `git diff`; an edit of one requirement in the rendered view changes only its lines, because `stapel` hashes the
  text of a requirement; `stapel-lsp` shows its findings and buttons. The spec stays plain Markdown and the link to
  an editor is LSP, so stapel depends on no editor. By the scenario the person decides on phase 4b, 3c.2, the
  navigation of 6.3 and 5.8a; phase 4b may fall away when the person chooses another editor.
- 6.3 the links from tickets to the tree (the links and their lint are built, STP-71; the trace, the hover and the
  navigation are open): a criterion names the requirement it covers (`Req: EXPORT-3`) or a
  dated Decision that says why none; the lint checks both ways (each requirement has a test through a
  closed ticket's criterion or a mark in the test; each criterion of a new ticket names a requirement);
  `stapel trace <ID>` computes the tickets, criteria and tests of a requirement, and nothing keeps that list
  by hand; the LSP server shows it on hover over an id. Widened (ledger 2026-12-16), as a ticket of its own
  after the trace: the LSP server gives the navigation of the tree: document symbols (the requirements in
  the outline), workspace symbols (an id found by name), go to definition from an id in a ticket or a
  `Req:` link, and find references (the tickets, criteria and tests of a requirement).
- 6.4 the spec delta (the page and the close are built, STP-72; the spec review and the cascade are open): a ticket has the section `## Spec delta` with `ADDED`, `MODIFIED` and `REMOVED`
  requirements; the Frame places a new capability in the tree; `page.md` shows the delta as the first part
  of the human page, so the person confirms the change of the system, not only the ticket; `stapel close`
  merges the delta into the tree in the close commit and refuses when the tree changed under it since the
  confirmation; the spec review checks that the delta fits the tree (no contradiction with an existing
  requirement, no duplicate, the right capability). The spec review pack also lists the cascade: the
  requirements whose linked tests fall in the blast radius of the ticket's places; the spec reviewer checks
  the delta against them (ledger 2026-12-16).
- 6.4a one heading and fence rule (ledger 2026-12-22; taken right before 6.2): the sections of `ticket.md`, the
  spec delta and the tree files find headings and fenced blocks with one function, so that the tree check, the
  merge of the delta and the hash of a requirement agree on each line. A line of the delta that no block takes,
  such as the text under a `##### ` heading, gives a finding; today the close drops it with no message. Takes
  the deferred findings XRP-1 to XRP-3, CRP-1 to CRP-3, CRN-1, CRN-4 and XRN-5 of STP-73.
- 6.5 the direct edit of the tree (ledger 2026-12-22: narrowed to the hash and the notice): stapel keeps the
  hash of each requirement as of its last merged delta; a requirement edited by hand is shown by the lint and
  the SessionStart hook as changed without a ticket. `stapel new --from-spec` and the kind `spec-edit` wait for
  a later decision; their text is R14 and R15 of `.stapel/features/living-spec.md`.
- 6.6 the NFR (ledger 2026-12-22; taken after phase 4): `docs/spec/nfr/` holds the project-wide NFR with ids (`PERF-1`, `SEC-4`); a capability
  requirement may name one (`NFR: PERF-2`); each NFR names its check: a guard with a ratchet (5.1, 5.4), a
  test or a benchmark, or `review` (read by the spec reviewer and the code reviewers); an NFR with no check
  is a lint warning; the Frame names the NFR the ticket touches, and the spec review compares the Test plan
  with them.
- 6.7 the architecture document (ledger 2026-12-22; taken first in phase 7): `docs/architecture/` holds the modules, their boundaries, the conventions
  and the terms of the code; the close of a ticket proposes the change of it from Design "as built", shown
  in the report after the close (3b-6f) and merged with the close; the brief of a step carries the parts of it for the step's
  places. This is the project context of `docs/decisions/0004` §2.4.
- 6.8 the kind `bug` (moved from the candidates of phase 4; ledger 2026-12-22: taken right after 6.2): a short form with the reproduction, the cause
  found with the index (`stapel q impact`) and the requirement the bug breaks, or the note that the tree has
  none; the orchestrator proposes one to three fixes with their cost and risk and a recommendation, and the
  person chooses in one question; a fix that changes behaviour carries a spec delta (6.4); then one RED (the
  reproduction as a test), one GREEN, one dialog.
- 6.9 and 6.10 are removed (ledger 2026-12-22). Candidate without a place: goals with ids in the area
  notes, named by capabilities.

Measured per item, against the last closed ticket without it: the person's minutes to answer "what does the
system do when …" for five questions on this repository, the share of requirements with a test, the size of
`page.md`, the returns to the person per ticket, and the tokens of the close.

### Phase 7 — architecture checks and agent decisions (ledger 2026-12-21)

The architecture of a project is today checked only by the judgment of the code reviewers, and a decision
that the orchestrator takes after the Frame reaches the person as one line of Decisions at the close. The
study of 2026-12-21 (tools of other vendors; notes kept outside the repository) found that the field checks
layers and allowed dependencies with deterministic tools of one shape (elements by path, glob or tag;
allowed and forbidden edges; cycles; a baseline of known violations), that each language has its own
native tool, that Rust has no mature checker of the layers between crates, and that no product keeps a log
of the agent's own decisions for the person to overrule later. Phase 7 makes the architecture rules data
checked by `stapel check` (principle 2) and makes an agent decision cheap to overrule. Taken after phase 4
(ledger 2026-12-22); 7.1 to 7.4 build on the guards folder (5.1) and the architecture document (6.7).

- 7.1 the architecture rules as data: a file `architecture.toml` in the guards folder (out of the agent's
  reach, 5.1) with rules that have ids (`ARCH-1`): `elements` (by path glob, crate or package name, or tag),
  `allow` and `forbid` edges between them, `acyclic`, and forbidden symbols with `reason` and
  `replacement`; the architecture document of 6.7 and an NFR of 6.6 name the rules by id. One schema for
  every language; the rule text is never code of the target language.
- 7.2 the runner data of the architecture check: `.stapel/config/architecture/<runner>.toml` maps the
  schema to the project's native tool (dependency-cruiser for JS/TS, import-linter or tach for Python,
  go-arch-lint for Go, Deptrac for PHP, ArchUnit reports for the JVM): the command, the tool version it
  was written for, and the reader of the exit code and of the JSON or SARIF output. `stapel check` gives
  each rule `pass`, `fail` or `incomplete`; a missing tool, a version that does not match or output it
  cannot read is `incomplete`, never `pass`. stapel does not resolve imports itself where a native tool
  exists; the index (phase 5) only shows the radius of a finding.
- 7.3 the cargo runner, built in, and the pilot on this repository: the layer check of the workspace from
  `cargo metadata` against the crate-to-layer table of 7.1 (an edge to the same or a higher layer, a crate
  missing from the table and a stale exception are failures; whether dev-dependencies count is a field of
  the table); the forbidden symbols are written to `clippy.toml` (`disallowed-methods`, `-types`,
  `-macros`) and "only crate X may use crate Y" to the `bans` of `cargo-deny`, each when the project uses
  that tool; the cycles inside a crate through `cargo modules dependencies --acyclic` when it is installed,
  else `incomplete`. The pilot table: `stapel-core` and the grammars at the bottom, `stapel-index`,
  `stapel-lsp` and `stapel-mcp` above them, `stapel-cli` at the top.
- 7.4 the baseline: the violations of the first run are frozen in the guards folder as a ratchet (5.1);
  only a new violation fails the check, and a frozen violation that is gone is removed from the baseline
  with a `history:` line. `stapel architecture propose` reads the current graph and proposes the table of
  7.1 and the baseline; the person confirms it in one dialog, as `stapel pyramid set` does. A change of the
  runner's tool version shows the diff of the baseline and waits for the person.
- 7.5 the review input: the review pack carries the accepted rules and the decisions that touch the places
  of the ticket; the code reviewers judge only what a machine cannot (where a responsibility lives, naming
  intent), and report a choice of the code that no criterion, rule or Decisions line covers as a finding of
  the kind `undocumented-decision`.
- 7.6 the agent decisions: a Decisions line marked `agent` names the option taken, the options rejected
  with a reason each, and the requirement or rule it touches; the report after the close (3b-6) lists them, no
  answer is needed, and the person may overrule each with a new ticket; `stapel ledger
  rules` counts the overrules per kind of decision. A decision that is costly to reverse after more steps
  (a public interface, stored data, a new dependency) is asked at once even after the Frame; this changes
  rule 2 and goes through a ledger decision with the person when the item is taken.

Measured per item, against the last closed ticket without it: the architecture findings of code review that
a rule of 7.1 would have caught, the false failures of the check, the overrules at the close per decision
kind, and the returns to the person per ticket.

## 8. Out of scope

Jira sync (a one-way import of a ticket's text was declined on 2026-11-20), semantic search on embeddings,
multi-user locks, a hosted service, a web UI, agents other than Claude Code, deploy and operations after the
merge, a planning method of stapel's own beyond the feature level, more than two levels of work items, an
extension of one editor (the editor is served through LSP, phase 3c), `stapel ship` (the person pushes and opens the merge request).
