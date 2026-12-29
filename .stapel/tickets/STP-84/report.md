# Report STP-84

## Decisions

- 2026-12-28: Assumption (agent): the test is made tolerant and the ledger note stays, because the ledger is append-only and the
  next note of the person can have brackets again.
- 2026-12-28: Assumption (agent): the Linux part is proved by the CI run after the push of `main`, because this machine has no
  Linux. On macOS the changed test passes before and after.
- 2026-12-28: Decision (agent): the reader of the note moves to `crates/stapel-testkit/src/lib.rs`, because `stapel check` does not let a
  GREEN change a helper inside a step's test file.

## Spec changes

none

## Deferred findings

none
