# Run notes of STP-82

## Preparation, 2026-12-25

- Base `2e1a5c27`; packages by `npm ci --ignore-scripts`, then `npm i --no-save --ignore-scripts jest-junit`. SHA-256 of
  `node_modules/.package-lock.json`: `9d4ffd09f140e50d891999e85a7e540f4a07391a1010febcd42bedbda03a5695`.
- Node 24.21.0, npm 11.19.0, Claude Code 2.1.357, stapel `f285a228`. The copies `s`, `p`, `judge` and `trial` are clones of one
  folder and have no remote. `/junit.xml` is in `.git/info/exclude` of `s`, `p` and `trial`.
- User level: no `CLAUDE.md`, no user MCP server listed, hooks that only show the terminal state, the plugin
  `rust-analyzer-lsp`, synced general skills. None of them belongs to stapel. The rules of the auto mode name stapel (F-7).
- `stapel new` in the trial copy refused until the person runs `stapel trust` there. Copy S needs the same.

## Hidden tests, 2026-12-25

- Written by one agent from the issue, the README and the code: 15 tests, 8 open choices. On the base 9 fail and 6 pass,
  repeated by the orchestrator. The agent reports that all 15 and the whole suite pass with two different trial fixes.
- The agent wrote the tests and both trial fixes, so this is no independent proof of fairness. A failing test is compared
  with its source comment before it counts against a run.
