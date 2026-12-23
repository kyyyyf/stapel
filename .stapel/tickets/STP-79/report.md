# Report STP-79

## Decisions

- 2026-12-23: Decision (agent): a file that a stopped step and a free step both name stays writable; else the free
  step could not be built. Rejected: the guard finds the current step from the git history (slow in a hook).
- 2026-12-23: Decision (agent): a free step behind a stopped one is built first, as plan item 3b-7b says. The agent
  `stapel-depends` must therefore also name the later steps that need a stopped step.
- 2026-12-23: Decision (agent): the common blast radius leaves out `system` tests, because each code file here has
  about 93 of them, so every pair would have a common radius. Measured on the seven newest pairs, with the files their
  final Plans name: the two pairs of STP-77 have nothing in common, five need the agent.
- 2026-12-23: Decision (agent): the files that a branch changed count beside the files its Plan names. Older Plans did
  not name every file: STP-59 and STP-60 had a dependency in `lint.rs` and no common named file.
- 2026-12-23: Decision (agent): the contract in a round is the confirmed one, so an edit that waits for `stapel ok`
  starts no round.
- 2026-12-23: Decision (agent): the queue has no time limit, as the cargo lock has none; the check judges the commit
  that is `HEAD` when its turn comes.
- 2026-12-23: Assumption (agent): with a warning only, the ticket that merges second solves the conflict; the check and
  the merge review after that merge (STP-27) stay required.
- 2026-12-23: Decision (agent, SR1-5): a stopped step that names no file stops the whole ticket, because the guard
  cannot know its files. Rejected: a stop that the guard does not see.
- 2026-12-23: Decision (agent, SR1-17): when a stopped step already has an open RED, main is merged between this RED and
  its GREEN. It is the only exception from the rule of the plan: the GREEN needs the code that the merge brings.
- 2026-12-23: Decision (agent, SR1-6): a folder or an unknown bare name in a Plan step sends the pair to the agent.
- 2026-12-23: Decision (agent): while a merge that lifts a Stop is in progress, `stapel next` names `commit` in place of
  every build action, of `merge-main` and of `wait`, also when a free step is open: a step built on an unfinished merge would get into the merge
  commit.

## Spec changes

```diff
-   without `/` stands for each file with that name.
+   without `/` stands for each file with that name. A leading `./` is dropped first.
+ - **Folder**: a word of a Plan with a final `/`, or a word with a `/` that is a directory in the checkout of the later
+   ticket or holds a file that one of the two branches changed. A Folder is no file; the Half takes the word as it stands. A step
+   names each file in its Folder.
- | AC-3 | IF one of these holds THEN the command writes the pack as today, records nothing, and prints after `round:` the first that holds: `agent: <KEY> has no Plan step`, `agent: <KEY> step <n> names no file`, `agent: <KEY> step <n> names <word>, which is no file` (a word with a final `/`, or a name without `/` that no file has), `agent: the index cannot answer: <reason>`, `agent: in common: <files>`, at most five joined by `, `, then ` and <n> more`. | `depends::agent_for_a_common_area` |
+ | AC-3 | IF one of these holds THEN the command writes the pack as today, records nothing, and prints after `round:` the first that holds: `agent: <KEY> has no Plan step`, `agent: <KEY> step <n> names no file`, `agent: <KEY> step <n> names <word>, which is no file` (a Folder, or a name without `/` that no file has), `agent: the index cannot answer: <reason>`, `agent: in common: <files>`, at most five joined by `, `, then ` and <n> more`. | `depends::agent_for_a_common_area` |
```

## Deferred findings

- SR1-23 LOW outside: Proposal: a stop could keep the text or a hash of the step beside its label. A step inserted before the stopped one then does not silently move the stop to another step. Today this is in Not promised (`a Plan whose steps get other numbers after the review`), and a renumbered Plan with the same files starts no new round.
- CR1-4 LOW inside: After a wait for the check lock, notices that the first judgement printed before the lock can appear twice; only the lines of the spec tree are held back.
- CX1-2 MEDIUM outside: The Half reads the Named files of the current Plan of each worktree, also when it is not confirmed or committed. A draft of a fix step in the earlier ticket that names a new file starts a round for the later ticket at once. Proposal: read the Plan at the HEAD of the branch.
- CX1-4 LOW inside: Smaller points: a `code` stop of a ticket without a base branch is removed when the earlier worktree and branch are gone; `merge-main` wins when one Stop has its close on the base branch and the rest wait for another ticket; `merge_lifts_stop` also counts a conflict file; `gather` and `lines_inner` each read the waits; the comment on `set_var` was not verified for the first judgement.
- CR2-3 LOW outside: `check::plan_hash`, `checkstate` and `review.rs` still read the literal title Plan; a config that cannot be read changes the Half once.
- CX2-3 LOW inside: A Folder or a new bare name in the text of a Plan before its first step reaches the Area as a literal path and asks for no agent.
- CX3-1 LOW inside: The dropped `.` part in the middle of a word is tested only through the Half; no test runs `stapel depends` or the guard with `src/./a.rs`.
