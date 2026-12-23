# Report ABC-1

## Decisions

- 2026-12-22: Decision (agent): the report is written
  at the close, over
  three lines.
- 2026-12-22: Decision (agent, SR1-5): marked with a review id.
- 2026-12-22: Assumption (agent): the reader is the person.
  Second line of the assumption.

## Spec changes

```diff
- | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |
+ | AC-1 | WHEN a thing happens THE command does it, always. | `next::t_one` |
```

## Deferred findings

- F1 MEDIUM inside: claim of F1
- F2 HIGH outside: line one line two tabbed
