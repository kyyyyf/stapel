# stapel — rules for Claude Code in this repository

## What this is

`stapel` carries a development ticket from description to merge with a repeatable result. Plan: `docs/PLAN.md`
(history: `docs/HISTORY.md`). Rust, one cargo workspace.

## The process

The process (RED/GREEN, the spec process, build and review) is the skill `.claude/skills/stapel/SKILL.md`,
installed by `stapel init` with the agents under `.claude/agents/`. Change it in
`crates/stapel-cli/assets/` and run `stapel init`; `init_process::this_repository_has_the_current_files`
fails until the installed files match.

## Rules of this repository

- Tracked files and commit messages contain no private terms (organisation name, surnames). Commit author
  is `kyyyyf`.
- The ticket lint of this repository is `crates/stapel-cli/tests/ticket_drift.rs`; run it before each
  GREEN.
- Heavy test runs use `cargo test -j 4 … -- --test-threads=4` at most for each run; `stapel cargo` lets
  at most `[cargo] slots` cargo runs (3 here) at once on the machine, one per worktree; parallel nested
  builds crashed the machine (STP-4).

## The plan

The plan is `docs/PLAN.md` (`docs/decisions/0004`; the earlier phase plan is `docs/HISTORY.md`). Tickets are taken in the order of its items; a second parallel build may take a later item that shares no code file with the open tickets and depends on none of them; a ticket's
Frame names its plan item (`1.3`) and its promise stays inside that item. An item is added, moved, split or widened only by a
dated `decision` record in `.stapel/process-ledger.jsonl` that names the reason, made with the human in the
chat; an agent never does it on its own. A ticket gets its `STP-<n>` key from `stapel new` when it is taken;
the keys in the phase-0 list of `docs/HISTORY.md` that have no folder are labels. Since plan item 1.13 tickets may build in
parallel, each in its own branch and worktree made by `stapel new`; agents run cargo only through
`stapel cargo`, which waits for the machine-wide lock; after a close the orchestrator merges the branch
into main locally and removes the worktree.

A change of `docs/PLAN.md` and its ledger decision are one commit made directly on `main`, never on a ticket
branch, so that there is one plan; an open ticket gets it when it merges main. The decision names the ticket it
came from, or the last closed ticket when that one is not on `main` yet.

## Language

Every artifact is in English: documents, tickets and their sections, journal labels, `stapel.toml`, and every
message the `stapel` binary prints. Only conversation with the human in the chat is in Russian, in full
sentences. Code identifiers and commit messages are in English.

Chat replies follow ASD-STE100 (Simplified Technical English) about 80 % of the way, in Russian: one idea per
sentence, sentences of about 20 words at most, active voice, one term for one meaning every time, no idioms or
filler, steps as numbered lists with one action each, facts first and the request last. Code names, quotes and
needed technical terms stay as they are; a longer sentence is allowed when splitting it would hide a condition.

## Layout

```text
crates/stapel-core    tickets, state facts, section hashes, checks, decision log, the PreToolUse guard
crates/stapel-index   index: language adapters, blast radius
crates/stapel-mcp     MCP server for the agent
crates/stapel-lsp     LSP server for Zed
crates/stapel-cli     the `stapel` binary
docs/                 plan, phases, decisions
.stapel/              process and tickets of this repository
```
