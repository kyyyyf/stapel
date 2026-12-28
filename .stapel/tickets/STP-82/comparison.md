# The early comparison: issue 2587 of class-validator by stapel and by a plain agent

2026-12-28. S is the run with stapel (`f285a228`), P the run with the plain agent. Both started at commit `2e1a5c27` with the
same packages, `claude-opus-5-6` in the main session, the permission mode auto and the whole text of the issue as the first
message. The rules, the sources and the events are in `ticket.md` and `run-notes.md`; the raw output is in `raw/`.

## Answer

- **Against the pilot:** yes, lower. S took 5 minutes of the person against 51 to 88, and 1 permission dialog against 11 in the
  first pilot ticket. One bug of about 30 source lines is smaller than a pilot ticket, so this does not say how much of
  the difference comes from 3b-6.
- **Against P:** S is still far from it. P took no minute, no dialog and no question, 51 seconds against 11 min 28 s, and a tenth
  of the output tokens (3,779 against 37,147 of the main session and the reviewer together). The two source changes do the same thing in the same places, and both pass every hidden test and
  every CI command. On this bug stapel found no defect that the plain agent left in.

## The measures

Contamination: none

| Id | Measure | S | P |
|---|---|---|---|
| M-1 | permission dialogs | 1 | 0 |
| M-2 | question dialogs | 1 (with 2 questions) | 0 |
| M-3 | typed messages, the first one included | 2 | 1 |
| M-4 | minutes of the person | 5 | 0 |
| M-5 | wall time | 11 min 28 s | 51 s, to the last answer of the agent |
| M-6 | tokens of the main session: input, output, cache read, cache write | 104, 26,575, 4,353,342, 103,586 | 8, 3,779, 155,316, 39,524 |
| M-7 | tokens of the subagents: input, output, cache read, cache write | reviewer 34, 10,572, 255,701, 75,793 | 0 |
| M-8 | changed source lines | +28 -4 | +26 -4 |
| M-9 | changed test lines | +183 -2 | +70 -1 |
| M-10 | hidden tests | 15 of 15 | 15 of 15 |
| M-11 | prettier | pass | pass |
| M-12 | eslint | pass | pass |
| M-13 | the tests of the project and of the run | pass, 814 tests | pass, 814 tests |
| M-14 | the five builds | pass | pass |
| M-15 | survivors of all counted mutants | 3 of 21, 14 % | 4 of 21, 19 % |
| M-16 | size of `ticket.md` in bytes | 11,946 | not measured: P has no ticket |
| M-17 | HIGH and MEDIUM code review findings inside the promise | 0 | not measured: P has no review |
| M-18 | changed lines outside `src/` and `test/` | +14 -0 (`README.md`) | 0 |

M-6 of S goes to the end of the session, a few minutes after the close. The spec review of S found 3 MEDIUM findings and no HIGH;
they are not in M-17.

## The two changes

`s.diff` and `p.diff` hold them. In both, `ValidationExecutor` learns from the metadata of `IsOptional` that the elements are
optional, skips `null` and `undefined` elements before their validation, and passes this on to inner collections. The names
and the line breaks differ. S also adds an example to the README.

**The mutants.** 3 survivors are the same in both. The fourth of P replaces `some` by `every` in the search for `IsOptional`,
which would also skip `null` elements with no `IsOptional` at all. P has no test for that case; S has one.

**The open choices.** The hidden tests list 8 choices that neither the issue nor the README decides. After the runs
each was run once against both changes, and both gave the same output in all 8 (`raw/open-choices.spec.ts`,
`raw/s-open-choices.txt`, `raw/p-open-choices.txt`). S asked the person about two (other validators; the depth) before the spec. P decided
both alone, in the same way, and named the first one in its last answer (`raw/p-last-answer.txt`).

## Beside the pilot

| Number | Pilot, stapel | Pilot, plain agent | S | P |
|---|---|---|---|---|
| minutes of the person | 51 to 88 | 14 | 5 | 0 |
| permission dialogs | 11 (first ticket) | unknown | 1 | 0 |
| questions | 12 (first ticket) | 1 | 2 | 0 |

The same reader with the same cap of 10 minutes for one wait counted both. The permission mode of the pilot is not known, so
its dialogs may not be comparable. The pilot tickets were features, this is a bug.

## What cost the person time in S

1. One dialog with two questions about the behaviour.
2. One permission dialog, `stapel ok`, with the page of the spec to read before it.
3. One typed `yes`.

Outside of the measure, and with no counterpart in P: `stapel trust` for the clone; an exception in the person's rules of the auto
mode; the configuration of `[check]` and of the worktree setup, which the agent of STP-82 wrote. The preparation was not timed; the times of the commits in
`run-notes.md` give an estimate of about 5 minutes for the agent, without the waits for the person and the second copy S.

## What went wrong

- The first start of S was not valid. The agent of STP-82 had written a shortened start of the issue into its instruction, and
  this shortened text went into the session. The start was repeated in a new copy with the whole text. The person had seen
  a session on a near-by behaviour before S; it said nothing on this issue.
- A departure from RR-7: before the runs the person was told not only the number of the hidden tests, but also how many fail on
  the base and how many open choices there are. The content of the tests and of the choices was not told.
- The first copies had no git name. S and P both got one before their valid runs.
- TF-1, a fault of stapel found in the trial: a step is `unverified` when its test file already holds two tests with one full
  name; 3 of 15 test files of the project do. S put its tests into other files.
- After the close `stapel export` refused in copy S, because the base branch holds `.stapel`.

- The read of the issue and the pull requests before S (RR-9) is of 2026-12-25, three days before the valid S. The read of
  2026-12-28, between S and P, found no fix and no comment, so nothing public had changed before S either.
- Claude Code went from 2.1.357 to 2.1.358 after the preparation; S and P both ran on 2.1.358.

## What one bug cannot show

- The issue is small, has an exact example, and has one natural place for the fix. A task with a wrong or missing
  description, or with several places, may give another result.
- One run of each kind says nothing about the spread.
- S passed its gates before its end; P ran only what its agent chose. Here the CI commands pass for both.
- The person knew the result of S when P ran, which can only help P. P asked nothing, so it had no effect on the agent.
- The same model wrote both changes, the hidden tests and their trial fixes, so they can share a blind spot.
- Nothing was merged at the project, so no defect after a merge can be counted.
- The person accepted P in the chat of STP-82 and not in the session of P, after the numbers of both runs were shown. So the
  wall time of P ends at the last answer of its agent, and the acceptance is not independent of the numbers.
- Other Claude sessions were open during S; whether they loaded the machine is not known.
