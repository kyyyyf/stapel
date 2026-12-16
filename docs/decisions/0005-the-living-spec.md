# 0005 — The living spec: the work of the person and of the agents

Date: 2026-12-16. Proposed by the orchestrator after the person asked for a spec for the person, kept in
step with the agent specs, the test plans, the technical decisions and the code; studied: CodeSpeak (specs
as the source, a spec diff drives the agent), OpenSpec (current specs per capability plus change deltas
merged at archive), Spec Kit, Kiro and Tessl. Status: **confirmed by the person in the chat on
2026-12-16**; the plan is `docs/PLAN.md` phase 6, the requirements and tickets are
`.stapel/features/living-spec.md`.

## 1. Decisions

1. **Three living layers and one history.** The spec for the person (`docs/spec/`), the NFR
   (`docs/spec/nfr/`) and the architecture (`docs/architecture/`) describe the system now; a ticket is the
   record of one change.
2. **No living agent spec per capability.** A criterion becomes a test, and the test is its living form;
   for the agents the current state is the architecture, the NFR and the tests. The person chose this of
   two options: a third living layer would be one more thing to keep in step.
3. **Every change of the tree goes through a ticket, in either direction**: a ticket's spec delta is merged
   at its close; a hand edit of the tree becomes the intent of a new ticket.
4. **Requirement ids carry the prefix of their capability** (`EXPORT-3`); an id never changes, also when
   the requirement moves to another capability.
5. **A requirement links to its tests** through the criteria of tickets (`Req: EXPORT-3`) and, for tests
   no criterion names, through a mark in the test code (`req: EXPORT-3`).
6. **The first tree is built on this repository**, then on the pilot repository.
7. **The tree of this repository is in English**, as every artifact (`CLAUDE.md`); the format does not
   depend on the language, so another project writes its tree in its own.

## 2. The work of the person and of the agents

Three actors:

- **the person**: works in the chat and in the editor; reads the tree and the human page; answers
  questions and permission dialogs; may edit the tree by hand;
- **the agents**: the orchestrator (the main agent with the stapel skill) and its subagents
  (`stapel-spec-reviewer`, `stapel-builder`, `stapel-drift`, `stapel-reviewer`,
  `stapel-external-reviewer`);
- **the program**: `stapel`, its hooks and its LSP server; it checks, computes and merges, and makes no
  judgment.

The person never writes criteria, a Test plan, Design or a Plan, never edits `ticket.md`, and types no
stapel command. The person may read every layer, but needs only the tree and the page to make every
decision.

### What the person reads, by depth

| Depth | What | When |
|---|---|---|
| 1 | `docs/spec/README.md`: the areas and one line per capability | to find a place in the system |
| 2 | a capability file: its requirements, their marks (`verified`, `read`, `assumption`) and Out of scope | to know what the system does |
| 2 | `docs/spec/nfr/`: budgets and limits with their check | to know the limits the system keeps |
| 3 | `page.md` of a ticket: the spec delta first, then the Frame, the criteria and the Decisions | at a confirmation |
| 4 | hover over an id in the editor (`stapel trace`): the tickets, criteria and tests of a requirement | to see how a requirement is proved |
| 5 | `ticket.md` (Design, Test plan, Review), `docs/architecture/`, `docs/decisions/` | only to learn why or how |

The lint shows in the editor, at depth 1 and 2: a requirement without a test, an NFR without a check, a
requirement changed without a ticket, a link to an unknown id.

### Scenario A — the first tree of an existing repository (item 6.2)

1. The person asks for the tree in the chat.
2. The orchestrator reads the code, the tests, the closed tickets and the existing guards, and proposes a
   map: the areas and their capabilities.
3. The person answers one question: the map as proposed, or with named changes.
4. For each area, the orchestrator writes the capability files and marks every requirement: `verified`
   (a test names it), `read` (read from the code), `assumption`.
5. The orchestrator proposes the NFR from what the project already checks (a coverage floor, a bundle
   ceiling, the pyramid target) and lists the budgets it could not find.
6. The person reads one area at a time, the `assumption` lines first, and confirms the area in one
   dialog; a wrong line is a short answer in the chat, and the orchestrator corrects it before the dialog.
7. The program records the hash of each confirmed requirement.

The person's work: one question for the map, one read and one dialog per area, the NFR budgets.

### Scenario B — a new feature or a change of behaviour

1. The person writes in the chat what they want: "I want a CSV export".
2. The orchestrator creates the ticket and reads the tree: the map, the capabilities near the request, the
   NFR, the architecture. It runs `stapel q impact` and `stapel places` on the code.
3. The orchestrator writes the Frame and a draft spec delta: which capability, which requirements are
   ADDED, MODIFIED or REMOVED, which NFR the ticket touches.
4. The orchestrator asks the person at most four questions in one dialog, each with options and a
   recommendation. The questions of phase 6: where the new capability goes in the tree, a conflict with an
   existing requirement, a budget of a touched NFR, a case the request left out.
5. The orchestrator writes the criteria (each with `Req: <ID>`), the Test plan, Design and the Plan.
6. `stapel-spec-reviewer` checks the ticket and also that the delta fits the tree: no contradiction, no
   duplicate, the right capability, every delta requirement covered by a criterion, every touched NFR
   covered by a test or a review.
7. The orchestrator runs `stapel page`. The page shows:
   1. the spec delta, as the tree will read after the close, with the changed lines marked;
   2. the Frame: the problem, the promise, the non-goals;
   3. the criteria, each with its requirement id;
   4. the Decisions;
   5. one line for each other section.
8. The person reads part 1, and parts 2 to 4 when part 1 is not enough, and answers the `stapel ok`
   dialog. This is the main decision of the ticket.
9. The agents build without the person: builders per step, `stapel check`, the drift review, the code
   review rounds. The person is asked only for an `intent_gap` or a HIGH finding after round 2.
10. Before code review, the person answers one more `stapel ok` dialog when the spec changed during the
    build; the orchestrator lists each change in one sentence before it.
11. At the close the page also shows the change of `docs/architecture/` from Design "as built" and the
    agent decisions the person may overrule. The person answers the `stapel close` dialog.
12. The program merges the delta into the tree and the architecture change in the close commit, and
    records the new hashes. The orchestrator merges the branch into main.

The person's work: up to four answers, two or three dialogs; the reading is the delta first.

### Scenario C — a bug (item 6.8)

1. The person writes what is wrong, with a reproduction when they have one.
2. The orchestrator reproduces the bug as a failing test, finds the cause with the index, and finds the
   requirement the bug breaks in the tree.
3. The orchestrator classifies the bug:
   - the code breaks an existing requirement: no spec delta, the criteria name that requirement;
   - the tree has no requirement for the case: a spec gap, the fix adds one (ADDED);
   - the requirement itself is wrong: the fix changes it (MODIFIED).
4. The orchestrator proposes one to three fixes in one question. Each fix has its change in one sentence,
   its cost, its risk, whether it changes the tree, and the recommendation.
5. The person chooses a fix.
6. The page shows the short form: the reproduction, the cause, the chosen fix, the delta when there is one.
   The person answers one `stapel ok` dialog.
7. The agents build one RED (the reproduction) and one GREEN, run the check and the review by risk.
8. The person answers the `stapel close` dialog; the program merges the delta when there is one.

The person's work: one choice and two dialogs.

### Scenario D — the person edits the tree by hand (item 6.5)

1. The person edits a capability file in the editor: a requirement or an NFR budget.
2. The program sees the requirement's hash differ from its last merged delta; the lint in the editor and
   the SessionStart hook show "changed without a ticket".
3. The person says in the chat: "build it", or the orchestrator names the change at the session start.
4. The orchestrator runs `stapel new --from-spec <ID>...`; the edit is the ticket's intent and its spec
   delta. Questions only where the edit is ambiguous.
5. Then as scenario B from step 5. At the close the program records the new hashes.

When the edit changes only the wording, the lint shows that no id, no `Req:` link and no test name
changed, and the orchestrator offers the kind `spec-edit`: no build, one dialog.

The person's work: the edit, then as scenario B with fewer questions.

### What the agents keep in step, and the program checks

| Link | Kept by | Checked by |
|---|---|---|
| requirement → criterion | the orchestrator writes `Req: <ID>` | the lint, both ways |
| criterion → test | the orchestrator names the test | the lint and `stapel check` (RED, GREEN) |
| delta → tree | the program merges at the close | the close refuses a tree changed since the confirmation |
| tree → ticket | the person's edit becomes a ticket | the hash per requirement, the lint, SessionStart |
| NFR → check | the orchestrator names the check | the lint warns on an NFR without one |
| Design "as built" → architecture | the orchestrator proposes, the close merges | the close page shows it to the person |
