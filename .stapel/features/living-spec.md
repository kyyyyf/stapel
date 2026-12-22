# The living spec

## Description

Plan phase 6 (`docs/PLAN.md`, ledger 2026-12-16); the work of the person and of the agents, with the
scenarios, is `docs/decisions/0005`. When the work is done, a project that stapel runs in has one place
that says what the system does now: a tree of capabilities and their requirements for the person under
`docs/spec/`, the non-functional requirements (NFR) under `docs/spec/nfr/`, and a living architecture
document for the agents under `docs/architecture/`. Tickets stay the records of changes: a ticket carries a
spec delta that its close merges into the tree, its criteria name the requirements they cover, and a hand
edit of the tree becomes the intent of a new ticket. It matters because today the current behaviour of a
system built with stapel is readable only from closed tickets (60 in this repository, about 32 kB each),
and the person wants to follow the system in one place and go into the agent specs only when needed.

## Outcome

The person of a project reads what the system does now in one tree, and every change of it reaches the code
and the tests through a ticket, and back.

## Done when

- The ticket lint on this repository checks the tree under `docs/spec/`: the form of each capability, unique and stable ids, and links to known ids.
- This repository has a tree confirmed by the person area by area, and each requirement in it is marked `verified`, `read` or `assumption`, where `verified` means a linked test exists.
- A ticket whose page shows its spec delta first merges that delta into the tree at its close, and the close refuses when the tree changed after the confirmation.
- A requirement edited by hand is shown as changed without a ticket, and a ticket made from it carries the edit as its delta.
- Every NFR names its check, and a bug ticket offers the person one to three fixes in one question.

## Boundaries

- Out: a living agent spec per capability; the agents read the architecture, the NFR and the tests.
- Out: a planned capability in the tree before it is built; unbuilt work lives in feature drafts and open tickets.
- Out: an MCP server for the tree; the agents read files and `stapel trace` through Bash (ledger 2026-12-04, item 5.3).
- Out: the kind `refactor`; it stays a candidate of phase 4.
- Out: the feature kind of 4.2 to 4.4; phase 4 is re-read on the tree after this feature.
- Must not change: a ticket whose project has no tree works as before, with no `Req:` demand and no delta section.

## Requirements

R1: A project keeps its spec for the person as a tree of Markdown files: one file per capability, a folder per area, a map file and a glossary; a capability file has an id and a status, requirements as headings with an id and one to three sentences, and a section Out of scope; shown by the ticket lint passing on a valid fixture tree and failing, each with its own line, on a missing section, a requirement heading without an id, and a capability without an id.
R2: A requirement id carries the prefix of its capability and never changes or is reused; a moved requirement keeps its id, and a removed one keeps a line that names the ticket that removed it; shown by the ticket lint failing on a duplicate id, on the reuse of a removed id, and on a merged requirement whose id changed.
R3: The place and the format of the tree are project settings, and `stapel init` writes a starter tree; shown by a fixture with the tree in another folder that the lint reads, and by the golden files of an init on a fixture.
R4: Each requirement is marked `verified`, `read` or `assumption`; `verified` holds only when a linked test exists; shown by the ticket lint failing on a `verified` requirement with no linked test and on an unknown mark.
R5: The orchestrator proposes the first tree of an existing repository from its code, tests and closed tickets, one area at a time, and the person confirms each area in one dialog; shown by this repository having a tree whose every area has a confirmation record, and by the measure of the person's minutes per area and the share of requirements with a test.
R6: A criterion of a new ticket names the requirement it covers, or a dated Decision says why it covers none; shown by the ticket lint failing on a fixture ticket with a criterion that names neither, and on a criterion that names an unknown id.
R7: A test that no criterion names links to a requirement by a mark in its code; shown by the ticket lint counting a marked test as the link of its requirement and failing on a mark with an unknown id.
R8: The tickets, criteria and tests of a requirement are computed, never kept by hand; shown by `stapel trace` on a fixture printing them for a requirement linked through a criterion and through a test mark.
R9: The person sees the trace of a requirement in the editor; shown by the LSP server answering a hover over an id in a tree file and in `ticket.md` with the trace of R8.
R10: A ticket carries a spec delta with added, modified and removed requirements, and the page shows it first, as the tree will read after the close, with the changed lines marked; shown by `stapel page` on a fixture ticket with each kind of change.
R11: The close merges the delta into the tree in the close commit, and refuses when the tree changed after the delta was confirmed; shown by a fixture close that writes the merged tree, and by a fixture where a requirement changed after the ok, whose close exits with an error that names it.
R12: The spec review checks that the delta fits the tree: no contradiction with a requirement, no duplicate, the right capability, every added or modified requirement covered by a criterion; shown by the spec review pack carrying the parts of the tree the delta touches, by the spec reviewer's instructions naming the four checks, and by the ticket lint failing on a delta requirement that no criterion names.
R13: A requirement edited outside a ticket is shown as changed without a ticket; shown by the ticket lint and the SessionStart hook naming a fixture requirement whose text differs from its last merged delta.
R14 (waits for a later decision, 2026-12-22): A ticket can start from hand edits of the tree, which become its intent and its delta; shown by `stapel new --from-spec` on a fixture with an edited requirement making a ticket whose delta holds that edit.
R15 (waits for a later decision, 2026-12-22): An edit that changes only wording goes through a ticket with no build and one dialog; shown by a fixture `spec-edit` ticket that closes with no RED or GREEN commit, and by the ticket lint refusing that kind when an id, a `Req:` link or a test name changed.
R16: A project keeps its NFR with ids, each naming its check (a guard, a test, or a review), and a requirement may name an NFR; shown by the ticket lint warning on an NFR with no check and failing on a link to an unknown NFR.
R17: A ticket names the NFR it touches, and the spec review compares its Test plan with them; shown by the ticket lint failing on a fixture ticket that names an NFR whose check is a test and plans no test for it, and by the spec review pack carrying the named NFR.
R18: The architecture document changes with each ticket that changes the architecture: the close merges the change proposed from Design "as built", and the report after the close shows it (plan item 3b-6f); shown by a fixture close that writes the change into `docs/architecture/` and a report that shows it.
R19: The brief of a step carries the parts of the architecture document for the places of the step; shown by `stapel brief` on a fixture step whose places fall under a part of the document.
R20: A bug ticket has a short form: the reproduction, the cause, the requirement it breaks or a note that none exists, and one to three fixes with their cost, risk, tree change and a recommendation, of which the person chooses one in one question; shown by the ticket lint failing on a bug ticket that lacks a part of the form, and by `stapel next` naming the choice before the Frame is confirmed.
R21: The spec review of a ticket with a spec delta sees the cascade: the requirements whose linked tests fall in the blast radius of the ticket's places; shown by the spec review pack of a fixture ticket listing a requirement of another capability whose marked test is in the radius, and by the spec reviewer's instructions naming the check of the delta against them.
R22 (removed 2026-12-22): The subject of a requirement sentence is a term of the glossary, and terms have ids; shown by the ticket lint failing on a fixture requirement whose subject is not a glossary term and on a link to an unknown term.
R23: The person moves through the tree in the editor: the requirements of a capability in the outline, an id found by name, a jump from an id in a ticket or a `Req:` link to its requirement, and the tickets, criteria and tests of a requirement as its references; shown by the LSP server answering document symbols, workspace symbols, definition and references on a fixture tree and ticket.
R24 (removed 2026-12-22): The person gets help when editing the tree: the next free id of a capability, the sentence template of a requirement and the glossary terms; shown by the LSP server answering completion at a new requirement heading, at the start of its first sentence and after `the ` on a fixture tree.

## Constraints

- Every rule of the tree is data and serves any project stapel runs in, not only this repository; the person said so when 5.2d was added (ledger 2026-11-26) and again for phase 6 (ledger 2026-12-16). This bends R1 and R3: the tree format and folders are settings.
- The person types no stapel command, and confirms only in permission dialogs (`docs/decisions/0004` §3). This bends R5 (one dialog per area), R11 and R14 (the orchestrator runs the commands).
- Every artifact of this repository is in English (`CLAUDE.md`); the person confirmed it for the tree on 2026-12-16. This bends R1: the lint reads ids and headings, not words.
- No MCP server: the agents get the radius and the trace through files and Bash (ledger 2026-12-04). This bends R8 and R9.

## Decisions

- 2026-12-16: Decision: the person added phase 6 to `docs/PLAN.md` with items 6.1 to 6.8 and the order: 6.1 to 6.4 now beside 5.5 and before 5.4, 6.5 to 6.8 after 5.4 and before phase 4 (ledger).
- 2026-12-16: Decision: the person chose no living agent spec per capability; the architecture, the NFR and the tests are the current state for the agents.
- 2026-12-16: Decision: the person chose ids with the prefix of the capability, kept when the requirement moves (R2).
- 2026-12-16: Decision: the person chose links from criteria for new tests and marks in the test code for tests no criterion names (R6, R7).
- 2026-12-16: Decision: the person chose this repository for the first tree, then the pilot repository (R5).
- 2026-12-16: Decision: the person chose English for the tree of this repository (Constraints).
- 2026-12-16: Decision: ticket 1 is not a thin end-to-end path: it is plan item 6.1, which the person placed first, and every later ticket reads the tree format it fixes.
- 2026-12-16: Assumption: the tree holds only built behaviour; a requirement enters it at the close of the ticket that built it.
- 2026-12-16: Assumption: in a feature of several tickets, each ticket merges its own delta at its own close.
- 2026-12-16: Assumption: a test with a mark that names a removed requirement fails the lint, so the removing ticket also changes or removes that test.
- 2026-12-16: Assumption: the hash of R13 is taken per requirement, over its heading and text, at each merge of a delta and each area confirmation.
- 2026-12-16: Assumption: R6 applies to tickets created after ticket 2 closes; closed tickets stay as they are.
- 2026-12-16: Decision: the person added the cascade to plan item 6.4 (R21) and the glossary terms as item 6.9 (R22), after 6.8 (ledger); goals for requirements stay a candidate without a place.
- 2026-12-16: Decision: the person added the navigation of the tree to item 6.3 (R23) and the completion as item 6.10 (R24), with the inbox as project diagnostics (3c.2) and the agent panel stand (3c.4) outside this feature (ledger).
- 2026-12-22: Decision: the person removed plan items 6.9 and 6.10 (R22, R24, tickets 12 and 14), narrowed 6.5 to R13, took the kind bug (ticket 10) before the NFR (ticket 8), and moved the navigation (ticket 13) to phase 4b (ledger).
- 2026-12-22: Decision: the second tree of R5 (ticket 11) is made on a foreign TypeScript repository of plan item 5.10; it takes the place of the pilot repository (ledger).
- 2026-12-16: Open question: where the hashes of R11 and R13 and the records of an area confirmation of R5 are kept (a file in git or under `.stapel/`); ticket 4 decides with the person.

## Breakdown

- 1. The tree and its lint: covers R1, R2, R3, R4 (the marks and their form; the `verified` rule waits for the links of ticket 2); after none; its parser of the tree is used by every later ticket; done when the ticket lint fails on a fixture tree with a duplicate id.
- 2. Links from criteria and tests: covers R4 (the `verified` rule), R6, R7; after 1 (it reads the ids of the parser of ticket 1); its links are used by tickets 3, 5 and 10; done when the ticket lint fails on a fixture ticket whose criterion names no requirement.
- 3. The trace and the hover: covers R8, R9; after 2 (it computes the links of ticket 2); done when `stapel trace` on a fixture prints the ticket, the criterion and the marked test of a requirement.
- 4. The spec delta on the page and at the close: covers R10, R11; after 1 (it merges into the tree of ticket 1); it stores the hashes of the merged requirements, used by tickets 6 and 7, and its close page is used by tickets 8 and 9; done when a fixture close refuses a delta whose requirement changed after the ok.
- 5. The delta against the tree in the spec review: covers R12, R21; after 2 (delta requirements are named by the links of ticket 2), 3 (the cascade uses the trace of ticket 3) and 4 (it reads the delta of ticket 4); done when the ticket lint fails on a delta requirement that no criterion names.
- 6. The first tree of this repository: covers R5 (this repository; the pilot repository is ticket 11); after 2 (the test marks of ticket 2) and 4 (an area confirmation stores the hashes of ticket 4); its tree is used by ticket 11 as the example; done when the lint passes on `docs/spec/` of this repository and every area has a confirmation record.
- 7. Hand edits of the tree: covers R13 (R14 and R15 wait for a later decision); after 6 (it compares with the hashes stored by tickets 4 and 6); done when the SessionStart hook names a fixture requirement edited by hand.
- 8. The NFR: covers R16, R17; after 5 (the NFR checks extend the lint and the spec review pack of ticket 5), 10 (both add forms to the ticket lint) and 4 (the Frame and the page carry the named NFR); done when the ticket lint warns on a fixture NFR with no check.
- 9. The architecture document: covers R18, R19; after 8 (both change the close of ticket 4) and plan item 3b-6 (its report shows the change); done when a fixture close writes the proposed change into `docs/architecture/`.
- 10. The kind bug: covers R20; after 2 (its criteria name the broken requirement), 4 (a fix that changes behaviour carries a delta) and 6 (the first tree holds the requirements it names); done when the ticket lint fails on a fixture bug ticket with no fixes to choose from.
- 11. The first tree of the pilot repository: covers R5 (the pilot repository); after 6 (the same process, first run here); done when the lint passes on `docs/spec/` of the pilot repository and every area has a confirmation record.
- 12. (removed 2026-12-22) The glossary terms: covers R22; after 8 and 10 (all three add checks to the ticket lint) and 6 (the first tree gives the terms of this repository); done when the ticket lint fails on a fixture requirement whose subject is not a glossary term.
- 13. The navigation of the tree: covers R23; after 3 (the references are the trace of ticket 3); done when the LSP server answers a definition request on a `Req:` link of a fixture ticket with the line of its requirement.
- 14. (removed 2026-12-22) The completion in the tree: covers R24; after 12 (the terms of ticket 12) and 13 (both extend the LSP server for tree files); done when the LSP server completes the next free id at a new requirement heading of a fixture tree.
