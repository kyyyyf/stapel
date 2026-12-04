# The blast radius in the process

## Description

Plan item 5.3 (`docs/PLAN.md`), on the index of plan item 5.2 (`.stapel/features/structural-index.md`).
When the work is done, the process uses the blast radius of a change at four points. The review pack
(`pack.md`, which the code reviewers and the drift agent read) carries the blast radius of the diff. The
pack and the ticket lint name the tests of the radius that no Plan step names. Before the Frame, a stapel
command writes the places the ticket changes and their radius into the Frame as a generated block. The
brief of a step carries the places of that step. The agents get the radius from these texts and from
`stapel q` through Bash; no MCP server is built. Each ticket measures what the radius changed.

## Outcome

A reviewer, the drift agent and a builder see which files and tests a change reaches without reading the
code by hand, so a missed place or a missed test is found before the merge.

## Done when

- `stapel review start` on a ticket of this repository writes a `pack.md` that lists the files that depend on the changed files and the tests that reach them.
- The pack lists each test of the radius that no Plan step names.
- A stapel command writes the places block into the Frame of a ticket, and the ticket lint reports the block when it no longer matches the index.
- `stapel brief KEY STEP` prints the places of that step.
- In a repository with no adapter for its language, every command of this feature still works and says that the radius is unknown.
- The Summary of each ticket of this feature records its measure of tokens and turns to the first correct change.

## Boundaries

- Out: an MCP server for the agents; `crates/stapel-mcp` stays empty (the person, 2026-12-04).
- Out: new index queries, a narrower reach and new languages (plan items 5.2, 5.2f).
- Out: the public API snapshot and the dependency dialog (plan item 5.4).
- Out: precise references through SCIP (plan item 5.5); the radius is as precise as `stapel q impact`.
- Out: the test kinds of the pyramid (plan item 5.2d), built in parallel by another agent.
- Must not change: `stapel next` does not read the index.
- Must not change: a review pack, a brief and a ticket lint run of a ticket with no places block give the same result as before, apart from the new radius lines.

## Requirements

R1: A code reviewer and the drift agent can see the blast radius of the diff of a ticket; shown by a test where `stapel review start` on a fixture repository writes into `pack.md` the changed files, the files that depend on them and the tests that reach them, as `stapel q impact` gives them.
R2: A reviewer can see the tests of the radius that no Plan step names; shown by a test where `pack.md` lists such a test and does not list a test that a Plan step names.
R3: The person who confirms the Frame can see the places the ticket changes and their radius; shown by a test where a stapel command, given paths, writes a generated block of the places and their radius into the Frame of the ticket.
R4: A places block that no longer matches the index is seen before the build; shown by a test where a ticket lint run reports the block after a fixture file that the block names gets a new dependent.
R5: A builder can see the places of its step; shown by a test where `stapel brief KEY STEP` prints the places of that step from the places block, and only those.
R6: The orchestrator knows to write the places block before the Frame and to read the radius in the packs; shown by the skill text that `stapel init` installs and by `init_process::this_repository_has_the_current_files`.
R7: Every command of this feature works in a repository whose language has no adapter, or whose grammar library is missing; shown by a test where the pack, the places block and the brief say that the radius is unknown and the command exits 0.
R8: The person can see whether the radius paid for itself; shown by the Summary of each ticket of this feature, which records the tokens by role and the turns to the first correct change, against the last closed ticket without the feature.

## Constraints

- No MCP server: the agents get the radius from the pack, the brief, the Frame and `stapel q` through Bash. The person said "давай без mcp" (chat, 2026-12-04), after the explanation that the reviewers have no Bash.
- Every action works for any project that stapel runs in, not only this Rust repository: the radius comes only from `stapel q`, so a new language needs no code of this feature (the person, 2026-11-26).
- The tickets of this feature build in parallel with plan item 5.2d (STP-54 and later); both may change the ticket lint and the brief, so each ticket runs `stapel depends` against the open 5.2d ticket.
- Heavy test runs use at most `-j 4` and 4 test threads, and cargo runs only through `stapel cargo` (CLAUDE.md, STP-4).

## Decisions

- 2026-12-04: Decision: the person chose that 5.3 is taken now, in parallel with 5.2d, which another agent builds.
- 2026-12-04: Decision: the person chose the radius in the review pack as the first ticket.
- 2026-12-04: Decision: the person chose no MCP server in 5.3; the plan text "the agent queries the index as a tool through `stapel-mcp`" is removed by a ledger decision.
- 2026-12-04: Decision: the person chose that a stapel command writes the places into the Frame as a generated block, the brief takes the places of its step from it, and the ticket lint reports a stale block.
- 2026-12-04: Decision: the person chose that each ticket of this feature records its own measure; there is no separate measure ticket.
- 2026-12-04: Assumption: the measure of a ticket compares its tokens by role (`stapel tokens KEY`) and its builder turns to the first GREEN that passes `stapel check` with the last closed ticket without the feature; it is not a controlled run of the same ticket twice.
- 2026-12-04: Assumption: the radius of the pack is the radius of the diff `base..HEAD` of the ticket, the same diff as `diff.patch`.
- 2026-12-04: Open question: how a Plan step names its places, so that the brief can pick them (paths named in the step, or the reach of the step's tests).
- 2026-12-04: Open question: whether a test of the radius that no Plan step names fails the ticket lint, or is only listed, since the Review Focus line holds at most five items.
- 2026-12-04: Open question: whether the ticket lint may read the index, since the boundaries of 5.2 said that `stapel check` does not read it.

## Breakdown

- 1. The radius in the review pack: covers R1, R7 (the pack part), R8 (its own measure); after none; tickets 2 and 3 use the radius text it puts into the pack; done when `stapel review start` on a fixture repository writes the dependents and the tests of the changed files into `pack.md`, and says that the radius is unknown in a repository with no adapter.
- 2. The tests of the radius that no Plan step names: covers R2, R8 (its own measure); after 1, because it filters the radius that ticket 1 puts into the pack; done when `pack.md` of a fixture ticket lists a test of the radius that no Plan step names and leaves out one that a step names.
- 3. The places block in the Frame: covers R3, R4, R6 (the Frame and pack part of the skill), R7 (the block part), R8 (its own measure); after 1, because it uses the radius text of ticket 1; done when the command writes the block into a fixture ticket and the ticket lint reports it after a fixture file gets a new dependent.
- 4. The places of a step in the brief: covers R5, R6 (the brief part of the skill), R7 (the brief part), R8 (its own measure); after 3, because it reads the places block; done when `stapel brief KEY STEP` on a fixture ticket prints the places of that step and only those.
