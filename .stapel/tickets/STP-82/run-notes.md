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

## Trial, 2026-12-25

- The person ran `stapel trust` in the trial copy. `stapel new` made the worktree and linked `node_modules`.
- A RED that fails to compile and a RED that fails an assertion both pass `stapel check` (10 s at the level `head`, with the
  808 tests, prettier and eslint).
- **Fault of stapel (TF-1).** A step whose test file already holds two test cases with one full name is `unverified`:
  `2 test cases named … in the report of …`, and the check fails, although the names are not of the step. On the base 3 of 15
  test files have such names: `sync-validation.spec.ts`, `validation-options.spec.ts` and
  `validation-functions-and-decorators.spec.ts`. It does not block the close by itself, because a test in another file
  passes, so S starts with it. Recorded, not repaired (RR-3).
- The configuration of the trial copy is in copy S, commit `a6c77a8`; copy P stays at `2e1a5c2`, clean.
- Copy S and copy P were moved into two folders of their own, so that no run sees the other copies beside it. After S ends,
  copy S leaves that place before P starts. RR-10 also searches the transcripts for the other copies.
- Public state read on 2026-12-25: no pull request names the issue, the issue has no comment.

## Before S, 2026-12-25

- The person added, through the orchestrator, one exception for `stapel findings import` and `triage` in the folder of copy S to
  the settings of the auto mode.
- A session in copy S (`4a4808b2`, 13:55 UTC) got the copy command of the first message instead of the message. It read the
  first lines of the issue and the path of this ticket, read no code and made no ticket. It is not part of S and is not
  counted; S starts in a new session (RR-4).

## During S

- Interruption 1, a fault of the preparation (this ticket, not stapel): the copies had no git `user.name`, so `stapel findings
  import` refused, and the agent of S asked the person to set it. The person asked in the chat of STP-82 what to do. The wait
  and the messages of this interruption are named apart in the report. Copy P got the same name and address before its run.

## The first start of S is not valid, found on 2026-12-28

- Session `14718b30` got only the words `fix: ValidateNested always fails…` as its first message, not the text of the issue. The
  cause is the instruction of the orchestrator of STP-82, which quoted a shortened start of the text; it is no fault of the
  person or of stapel. The agent saw that the title was cut, asked which case was meant, and wrote a spec for another
  behaviour. No code was changed.
- RR-4 is broken, so this session is not S. RR-6 does not apply: the person did not give up a run of the issue. The copy is kept
  as `s-invalid`; its interruption by the missing git name goes with it.
- The new copy S is made from the same base with the same configuration and has a git name. Its first message, and that of P,
  is given on the command line from the file, so that it cannot be shortened.
- What the person learned from the invalid session: the area of the nested validation, four other cases that fail, no word on
  the issue 2587. The report names this.

## S, 2026-12-28

- Session `62f0cb10`, Claude Code 2.1.358, `claude-opus-5-6`, permission mode auto, stapel `f285a228`. First message: the whole
  text of the issue, 13:10:01 UTC; close record 13:21:29 UTC. So the wall time is 11 min 28 s. `stapel tokens measure` counts to the last
  line of the transcript (14 min).
- One question dialog with two questions (which validators, which depth), one permission dialog (`stapel ok`), two typed
  messages. One of the two is the first message. The other, `yes` at 13:17:43, is an extra return.
- No agent of S used the web, this repository, the hidden tests or another copy (tool calls and text of all transcripts).
- After the close the agent asked whether to merge the branch into `develop`. It is not answered and not counted. `stapel export`
  refused, because `develop` holds `.stapel` (`history = "local"`).
- Claude Code changed from 2.1.357 to 2.1.358 between the preparation and S.
- Other Claude sessions were open on the machine during S (STP-83 and others); whether they built something is not known.

## Before P, 2026-12-28

- The issue is open, has no comment and is unchanged since 2025-02-28; no pull request names it; `develop` is at `2e1a5c27`.
- Copy P is clean at `2e1a5c2`, has no remote and no file of stapel, and has the git name of copy S.

## P, 2026-12-28

- Session `3a8707c1`, Claude Code 2.1.358, `claude-opus-5-6`, permission mode auto. First message: the whole text of the issue,
  13:36:27 UTC; the last answer of the agent 13:37:18 UTC, so 51 s. No question, no dialog, no message but the first.
- The session holds no message that accepts the result. The person brought the answer of the agent to the chat of STP-82.
- No use of the web, of this repository, of the hidden tests or of another copy. The word stapel is in the transcript only
  in the rules of the auto mode, which come from the settings of the person; the agent called no `stapel`.
- P left its change uncommitted; there is no untracked file.

## The judge, 2026-12-28

- Two copies of `judge`, one for each diff. No run changed `package.json` or the lock file. Raw output: `raw/`.
- Stryker 8 with the jest runner, per-test coverage, on the ranges in `raw/*-mutate-ranges.txt`.
- The hidden tests match `hidden-tests.sha256`.

## Acceptance of P, 2026-12-28

- The person accepted the result of P as it is, in the chat of STP-82, after the numbers were shown there (RR-5a).

## Checks of the rules after the review, 2026-12-28

- RR-8: `hidden-tests.sha256` came in with commit `f2b1619a`, 2026-12-25 07:24 UTC. The first message of the valid S is of
  2026-12-28 13:10 UTC, that of the invalid start (session `14718b30`)
  of 2026-12-25 13:56 UTC. Both are later than the commit.
- Preparation: the spec was confirmed by 09:20:56 (+02:00, commit `df8dc827`), the hash was committed at 09:24:00 (`f2b1619a`), and the
  trial after the `stapel trust` of the person ran from 14:55 to the commit of 14:56:46 (`53b5da1f`): about 5 minutes. The agent
  worked also between these commits and outside of them, so it is an estimate.
- RR-7: before both runs ended the person was told the number of the tests, of the open choices, and how many fail on the base.
  The rule allows only the first number, so this is a departure; the report names it.
- M-5 of S ends at `closed.at` in `state.json` of its ticket (13:21:29 UTC); the commit of the close is 6 s later.
- RR-2b: no run changed the package files, so the judge ran no `npm ci`.
- The 8 open choices were run against both changes: the output is the same (`raw/*-open-choices.txt`).
