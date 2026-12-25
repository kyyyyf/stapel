# Report STP-81

## Decisions

- 2026-12-23: Decision (agent): no question to the person before the spec: the plan item fixes what each part does, and
  the choices below change no promise of it.
- 2026-12-23: Decision (agent): the history is read with fewer processes and judged as before. Rejected: to judge only the
  steps after the last passing check, because a later commit can change a protected test of an earlier step; a cache on
  the disk, which can be stale. Measured on the copy of STP-75: one `git cat-file --batch` reads the 2409 different files in
  0.4 s, and one `git log` over the range takes 0.07 s.
- 2026-12-23: Decision (agent, SR1-2): the reader belongs to one thread and one judgment, and its process ends with it. A
  process of `stapel` that ends closes the pipe, so its `git` ends too.
- 2026-12-23: Decision (agent, SR1-7): the denial before the dialog covers `findings.jsonl` only; a broken ledger is refused
  by the close as today.
- 2026-12-23: Decision (agent): the criterion counts processes and not seconds, because a time fails on a loaded machine.
  The time is measured once on copies of closed tickets and written into the Review.
- 2026-12-23: Decision (agent): a Criteria record names the changes it speaks of in a field `changes`. Rejected: to read
  `AC-<n>` out of the claim, which may name other criteria too.
- 2026-12-23: Decision (agent): a Criteria record of HIGH or MEDIUM without `changes` is imported and waits as today: one
  question more is the safe side.
- 2026-12-23: Decision (agent): when a criterion was put back and is then changed again, its unanswered question waits
  again, because the person never answered it.
- 2026-12-23: Decision (agent): the mark of a confirmation is the count of the Spec confirmations. `confirmed_spec` stays
  for the records that were imported before.
- 2026-12-23: Decision (agent): when `git` does not take the report, the ticket stays closed and the close warns with the
  command to run. Rejected: to undo the close for a lock file of `git`.
- 2026-12-24: Decision (agent): 3b-8e joins this ticket as promise item 5, as the ledger of 2026-12-24 says. The judgment and
  the pack read the committed Plan too; rejected: only the Round reads it, because the record of a Round would then speak of
  another Plan than the Round.
- 2026-12-24: Assumption (agent): a ticket whose `ticket.md` is not in `HEAD` yet is read from its file, as today, so that a
  missing commit hides no dependency.
- 2026-12-24: Decision (agent, SR2-1): the import checks `steps` against the committed Plan, which the reviewer read. The
  guard and `stapel next` keep the file: a stopped step that the file no longer has stops the whole ticket, as today.
- 2026-12-24: Decision (agent, SR2-2): when `git` itself fails, the file is read: one review more is the safe side.
- 2026-12-25: Decision (agent, CX1-2): the changes that `git diff-tree` gave come from a second walk whose diff settings are
  fixed, one process for the whole judgment. Rejected: the calls of today when a setting is there, because their number grows.
- 2026-12-25: Decision (agent, CX2-1 and CX3-1): the changed inputs under the runner `junit` come from a walk of their own,
  `git log --name-only --no-renames` with the settings of the user, so that the order stays the one of `git`. Rejected: a
  `git diff` for each commit when `diff.orderFile` is set, because a step then costs 3 processes and AC-2 allows 2.

## Spec changes

```diff
- | AC-2 | WHEN the range has one more commit THE number of `git` processes of `stapel check --history` grows by at most 2, and for a merge of the base branch by at most 8, whatever number of files the merge brings. | `history_speed::commits_start_few`, `history_speed::base_branch_starts_few` |
- | AC-3 | THE History judgment is the one of today without the `git` setting `log.follow`, whatever that setting says, also for a path with a space, a line end or a byte that is not UTF-8, for a symbolic link, for a submodule, for a file that a later commit or a merge renames, and for a file that a merge of the base branch changed or deleted. | `history_speed::same_judgment`, `history_speed::git_settings_and_carriage_return`, `history_speed::log_follow_does_not_count` |
+ | AC-2 | WHEN the range has one more commit THE number of `git` processes of `stapel check --history` grows by at most 2, and for a merge of the base branch by at most 8, whatever number of files the merge brings. | `history_speed::commits_start_few`, `history_speed::base_branch_starts_few`, `history_speed::order_file_starts_few` |
+ | AC-3 | THE History judgment is the one of today without the `git` setting `log.follow`, whatever that setting says, also for a path with a space, a line end or a byte that is not UTF-8, for a symbolic link, for a submodule, for a file that a later commit or a merge renames, and for a file that a merge of the base branch changed or deleted. | `history_speed::same_judgment`, `history_speed::git_settings_and_carriage_return`, `history_speed::log_follow_does_not_count`, `history_speed::submodule_ignore_and_junit_order`, `git_read::wider_walk_after_a_narrow_one` |
```

## Deferred findings

- SR1-6 MEDIUM outside: Proposal to widen the promise: a measured bound that the PreToolUse hook for stapel close decides in under 8 s on an idle machine on the copies of STP-75, STP-76 and STP-78, because a flat process count alone does not prove the time.
- CX3-4 LOW inside: No test fails when `log.showRoot=true`, `--no-show-signature` or the mark of a failed derived walk is removed.
- DR3-2 LOW inside: `git_read::wider_walk_after_a_narrow_one` never reaches the key of a narrower walk, which needs a start that is not on the first-parent line of the walk that is held, and asks no folder.
- CX4-1 LOW inside: `read_names_walk` tells the header of a commit from a name only by its text. A changed file whose whole path is a full id and a space, and that is not the first name of its commit, is taken as a new commit, so an input change under junit can be missed.
- CX4-2 LOW inside: No named test runs `changed_names` under junit for a commit that no walk holds, and none checks the names of a merge of the base branch against its first parent.
- CXM-2 LOW inside: `batch_at_head` takes a committed symbolic link as a file: when ticket.md is committed as a link, the Round, the pack and the import read the target path as the text and find no Plan, where the file of the checkout has it.
