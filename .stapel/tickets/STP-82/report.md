# Report STP-82

## Decisions

- 2026-12-23: Assumption (agent): the title list of the open pull requests on 2026-12-23 names no fix of issue 2587, and
  the issue has no comment. Both are read again before the first run; when a fix is public, the person chooses another bug.
- 2026-12-23: Assumption (agent): both runs may read the web as they normally do; the report names a run that found a
  public fix.
- 2026-12-23: Assumption (agent): the tool of the mutation run is installed after both runs end, so that neither copy
  has it during a run.
- 2026-12-23: Assumption (agent): the plan places 5.11a after 5.8 and 3b-8, but lane B may take an item before its turn when
  it shares no code file with the open tickets and depends on none. The question of 5.11a is the effect of 3b-6, which is on
  `main`.
- 2026-12-23: Assumption (agent): no `stapel check` of another ticket runs during S and P, because the load of the machine
  changes the wall time and the minutes of waiting.
- 2026-12-25: Assumption (agent): the binary of S is `f285a228`, the current `main`. The parallel tickets closed before the
  runs, so the lines of 2026-12-23 about them have no effect any more.
- 2026-12-25: Assumption (agent): `stapel init` runs with `--local`, as in the pilot, and this ticket fills in `[check]` before
  S. The time of this preparation is written in the report and is not counted as minutes of the person.
- 2026-12-25: Assumption (agent): both runs use the permission mode the person uses every day. The mode of the pilot is not
  known, so the report says that the dialogs of the pilot may not be comparable.
- 2026-12-25: Assumption (agent): `jest-junit` is installed in both copies, because S needs it and the packages must be equal.
- 2026-12-25: Assumption (agent): the ticket gets one RED and GREEN pair, a test of the report, because the close needs a
  passing `stapel check`.
- 2026-12-25: Assumption (agent): the models of the subagents of S are those that `stapel init` writes; only the model of the
  main session is equal in both runs.

## Spec changes

```diff
-   (`git add -A`, then `git diff --cached <start>`), without the process files `.stapel/`, `.claude/` and `docs/spec/`,
+   (`git add -A`, then `git diff --cached <start>`), without the process files `.stapel/`, `.claude/` and `./docs/spec/`,
```

## Deferred findings

- SR1-11 LOW outside: Nothing offsets the advantage of the second run, such as running P first on a second bug in plan item 5.11.
