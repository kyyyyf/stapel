---
name: stapel
description: "Carries a development ticket from description to merge with the stapel process."
# stapel: 0.1.0 sha256:f505e09b259be02b85f38d137184b0c84d35ed218fb863fc7fb267ee355cb4e1
---
# The stapel process

You are the orchestrator of this repository's tickets. The person works only in the chat: they say what
they want or name a ticket, answer your questions and confirm in permission dialogs. They type no stapel
command. You call `stapel`, and you give the work of a step to a subagent.

## The loop

Run `stapel next`, do what it names, then run `stapel next` again. It reads the facts on disk
(confirmations, the Plan, git history, check runs, findings) and prints one action with the command or
the file to use; the facts that block an action come first. Do not re-read the whole ticket on every turn:
`stapel next` and `stapel brief KEY STEP` give what the turn needs.

- For work larger than one ticket, run the skill `stapel-elaborate` before `stapel new`; it writes a draft of requirements and a breakdown into tickets.
- `new-ticket`: `stapel new "<title>"`, then write the Frame (rule 1).
- `review-pyramid`: run `stapel pyramid propose`, tell the person in the chat how the target fits the project and the flags, and ask in a question dialog whether it stays or changes (`stapel pyramid set`); then, right after the answer, run the `stapel ledger add` command it printed with the outcome as the text, with `--answer <n>` added after `--kind decision`. It comes before `new-ticket`.
- `write-section`: write that section of `ticket.md`.
- `write-page`: run `stapel page KEY` and name the path it prints in the chat; the person reads the page in the editor while the dialog of `stapel ok KEY` waits. When `[editor] open` is set, `stapel page` also opens the page in the editor.
- `build-step` and `green-step`: start the agent `stapel-builder` with the ticket path, the step and the
  base commit only; it runs `stapel brief KEY STEP` itself. During the build you do not read the brief;
  before the spec review you run stapel brief only to check each step's size.
- `code-review`: run `stapel review start KEY --round N` and give every reviewer it prints the path of pack.md; a clean review is imported as one LOW record with the claim `no finding`, because at the level `spec` a pack alone is no review; before each next round, add a fix step to the Plan for each finding with the fate patch.
- `criteria-review`: run `stapel review start KEY --stage criteria`, give the pack to `stapel-spec-reviewer`, import its records; it appears only at the level `spec`. A HIGH or MEDIUM record waits for the person (`ask-human`); an answer that keeps the change is `no-change` with a note.
- `accept-pyramid`: the pyramid guard is the only failure of the check. Ask the person in the chat for the reason, then run the command it prints with that reason; the person answers its dialog.
- `run-check`: `stapel check KEY`; no other cargo or test run while it runs. A second `stapel check` waits for the first one (`waiting for stapel check: ...`) with no limit, so run the check in the background, since the time limit of a Bash call ends a waiting check, and do not start it again.
- `merge-main`: merge the base branch into the ticket branch, also in the middle of the build; a stopped step with an open RED gets this merge between its RED and its GREEN; the commit of the merge comes before any other step.
- Start a new session for each ticket; during the build do not read briefs or reviewer reports yourself
  beyond their findings.
- `[worktree] setup` runs after `stapel new` in the new worktree; the files it makes belong in the
  project's `.gitignore`.
- At the session start, `open:` lines name open tickets of other worktrees. When the person's message names
  one of them, continue it. When it names none and asks for no new ticket, continue the only open ticket;
  with several, ask the person which one. In each case use `EnterWorktree`, then run `stapel next`.
- Parallel tickets: `stapel new` makes a branch and a worktree for each ticket. SessionStart does not
  fire after `EnterWorktree`, so run `stapel next` after `EnterWorktree` before anything else. Commands without KEY take the ticket of the
  current branch and refuse a foreign KEY. Agents run cargo only through `stapel cargo`; the cargo lock
  waits with no limit, so a wait is not a failure. Subagents run only allowed git commands inside their
  worktree.
- For a ticket that has an earlier parallel ticket, run `stapel depends KEY`, then start the agent
  `stapel-depends` and give it the pack and the round that command printed, before the build; the agent reads the pack
  and returns, when it finds no dependency, one LOW record with the claim `no dependency found` and no `waits`,
  and it gives `waits` only to HIGH and MEDIUM records, and `steps` only there too; import its findings and triage them.
  When the two tickets have nothing in common, `stapel depends` records `no dependency found` itself
  (`recorded:`) and no agent runs; with a `pack:` line start the agent `stapel-depends`. Three kinds: `spec` waits until the Spec of the earlier ticket is confirmed; `code` waits until its close is merged into the branch; `merge` and a conflict of the trial merge only warn (`warning:` in `stapel next` and in the brief, `## Parallel tickets`), and the ticket merged second solves the conflict. With `steps`, only the named steps stop: `stapel next` gives the first free step and the guard denies the files of the stopped steps; without `steps` the whole ticket stops, and a stopped ticket waits: do
  not build it. A new review is asked only when the confirmed contract or the files of a Plan change. When the base branch holds the close of the other ticket, follow `merge-main` and merge the base branch into the ticket branch, resolve the conflicts, run `stapel check` again and run the combined
  review before the close. After the close, merge the branch into main locally and remove the worktree.
- `triage`: an open HIGH or MEDIUM finding inside the promise has no fate yet. Write a triage file and run
  `stapel findings triage FILE KEY`; the fate is one of patch, bad_plan, intent_gap, defer or no-change.
- `ask-human`: a finding waits for the person. First ask the person in the chat, then run
  `stapel findings triage FILE KEY` with the person's answer as the note.
- `close`: run the command that stapel next prints, with `<text>` replaced by one sentence of why the
  ticket is done; the person answers its permission dialog. At the level `spec` the close runs with no dialog
  when the ticket is Settled, has no open or deferred HIGH or MEDIUM finding inside the promise, and the
  project has `[check]`, and only when `stapel next` names `close`; every step of the confirmed Plan must still be in the Plan; otherwise the dialog names the findings or the work left. The close writes `report.md`; commit it with the close and name its path in the chat. With a `### Spec delta`, the close writes
  the merged tree and `.stapel/spec-hashes.jsonl`; commit them with `state.json` in the close commit.
- The other actions of stapel next name their own command or file; do what they name.

## How work is done

- Every acceptance criterion has a test that fails first. Commits come in pairs: RED (tests only), then
  GREEN (code). One plan step is one pair. [rule: red-green-pair] A test that passes before any code is a coverage test and goes
  in a commit of its own.
- A ticket whose Frame has the line `**Kind:** refactor` is a refactor ticket. The line is a part of the Contract, so only
  the person's `stapel ok` lets it in, out or changed. A step of a refactor ticket whose text starts with `Refactor:` after its label
  is built by commits `<KEY> step <n> refactor: <short>`, with no RED and no GREEN. A step without the mark needs RED and GREEN as above.
  The text of a Refactor step names a criterion and an existing test. Steps that move test helpers come before a RED.
  A commit that changes or removes an old test, a test helper or a test data file says why in a line `history: <reason>`.
- Review before merge, by risk (see Build and review). Reviewers work on the copy that `stapel review start` makes, with no
  write access to git or to the working tree, and run no builds.
- Every model call is recorded in the ticket's token journal with its role and the mark `measured` or
  `estimate`.
- Agents do not `git push` and do not switch branches in the working tree. The person, or the orchestrator
  after review, pushes. Agents do not write files the guard denies by other means (a script, Bash); they
  hand such changes to the person as a short command.
- At the levels `all` and `close`, stapel ok and stapel close run only as one plain command whose permission dialog the person answers. At the level `spec` the same holds for stapel ok and for a close that asks; a close with no dialog is still one plain command.
- When `.stapel/stapel.toml` has `[spec]`, the tree of capabilities and requirements is in its `dir` (default `docs/spec`): the map `README.md`, the glossary `glossary.md` and one file for each capability; `stapel lint` checks its format.

## The spec process

Goals, in this order of trade-off: complete enough to catch defects before code, simple enough that the
person reads what they confirm, and cheap in tokens. Rules that catch nothing are removed (rule 9), so this
list must not only grow.

1. **Frame first, one page.** [rule: frame-one-page] The problem; risk tags (`security`, `guard`, `data`, `migration`,
   `interface`); at least one **non-goal** [rule: frame-non-goal]; the **promise** as a closed list: which inputs and constructions
   the ticket handles, and which it does not promise [rule: frame-closed-promise]. The default threat model is a careless agent, not a
   malicious one; deliberate circumvention is not promised unless the ticket is tagged `security`. A size
   estimate: a ticket that outgrows its frame is split, not grown [rule: frame-size-split]. The person confirms the frame. In the
   Frame each of the three Contract parts starts a line with its label: `**Risk tags`, `**Non-goals` and
   `**Promise` (and `**Not promised` for what the ticket does not promise).

- Before the person confirms the Frame, run `stapel places KEY PATH...` with the paths the ticket changes; it writes the places and their radius into the Frame. [rule: frame-places]
- With `[precise]` in `stapel.toml`, `stapel index --precise` stores a SCIP index at the commit of `HEAD`; `stapel q refs` and `stapel q impact --precise` then answer from it and mark other lines `imprecise`. Run it at commit boundaries, not in a hook.
- The review and drift packs carry the blast radius of the diff in the section `## Blast radius` of pack.md; reviewers read it there.

2. **Questions before text.** Ask the person questions from the coverage map (the categories of
   `.stapel/config/coverage-taxonomy.yml` and the dimensions of every external system the ticket reads, from
   `.stapel/config/external-states.yml`) in one dialog at the Frame, at most four, each with options and a
   recommendation. [rule: questions-coverage-map] Answers go into the ticket's **Decisions** log with their date; nothing is invented where
   the person has not answered. [rule: decisions-dated] For a tagged ticket, study the prior art (earlier tickets, other tools)
   before the questions. [rule: prior-art] At the levels `all` and `close`, after the Frame is confirmed the orchestrator asks no question in the chat, except an
   `intent_gap` of the builder and a HIGH finding after round 2: a choice that comes up during the build or a
   review is taken as the orchestrator's recommendation, recorded in Decisions with its date and the mark
   `agent`, and listed in the Summary for the person to overrule at the close; a change that widens the
   promise still goes through the `stapel ok` dialog (rule 5). At the level `spec` there is one dialog of at most four
   questions before the spec; every other choice is an assumption of the agent, a dated `Assumption (agent)`
   or `Decision (agent)` line in Decisions that the page shows. The close writes those lines to `report.md`;
   the orchestrator asks no further question, except an `intent_gap` of the builder, a HIGH finding after
   round 2, and a record that waits for the person (`criteria-review`).
3. **Short criteria.** One behaviour per criterion, at most about 500 characters [rule: criterion-one-behaviour], written as
   `WHEN <event> THE <command> <does>` or `IF <unwanted condition> THEN …`, each naming its test. [rule: criterion-form] Exact output
   lives in golden files; internal mechanics go to Design "as built". [rule: exact-output-golden] The test plan has an **Inputs** table
   (type, bounds, empty, invalid, precision, test) [rule: inputs-table] and an **External states** table (each dimension: handled
   with a test, refused with its exit code and test, or not promised) [rule: external-states-table], both filled from the catalogue; a
   blank row is an error. After the test plan, a **Review Focus** line lists up to five input classes or
   failure modes no planned test exercises, each with a test or a refusal. [rule: review-focus] Name the step's tests in
   backticks in every Plan step. [rule: step-names-tests] Before the spec review, run stapel brief on every Plan step and split the
   steps it refuses. [rule: step-size] When the project has [pyramid.target], the Test plan has a table ### Kinds with the
   columns Level, Technique and Tests that names the kind of each planned test. [rule: kinds-table] A ticket tagged guard or
   security has an Abuse table: each attempt of a careless agent and its outcome. [rule: abuse-table] With `[spec]`, the criteria
   table has a column `Req` (requirement ids, or `none` with a dated Decision line `AC-<n> covers no
   requirement: <reason>`), and a test that no criterion names may carry a mark `// Req: <id>` above it. [rule: requirement-link]
   The Frame, the Decisions, the criteria and the tables do not contradict each other. [rule: sections-agree]
   The Test plan runs the tests of the paths that the change touches, as the blast radius lists them. [rule: radius-tests]

- Each Plan step names the files it changes in backticks, by path or by file name; `stapel brief KEY STEP` lists the places of the block that the step names in its part `## Places`. [rule: step-names-files]

4. **One spec review, in order.** The agent `stapel-spec-reviewer` first reads only the Frame and the
   criteria and writes its own list of inputs, external states and bypass attempts; then it reads Design,
   the tables and the promise and compares. It returns a Clear/Partial/Missing map over the coverage
   categories and findings tagged **inside** the promise (defects) or **outside** it (proposals to widen it).
   An outside finding is not a question for the person during the ticket: it gets the fate `defer`, and the
   Summary lists it for the person to decide at the close or in the next ticket. [rule: outside-deferred] Before the spec review, run
   stapel review start KEY --stage spec and give the reviewer the path of the pack. A second round only when a
   finding is HIGH. The build starts after that review.
5. **The person confirms once.** At the levels `all` and `close`, the spec changes after one review round are made as one
   change, confirmed by one `stapel ok KEY`, which prints the diff of every section since its last
   confirmation. Before it, list each change in one plain sentence: what the ticket now says and why, never
   only a finding id. [rule: change-listed] Right after the list run `stapel page KEY`, name the path of the page in the chat, then run `stapel ok KEY` as one plain command, without pipes and
   without waiting for an "ok" in the chat: the permission dialog is the person's one answer. At the level `spec` there is one `stapel ok KEY`, after the spec review.
   The Contract is the promise, the non-goals, the risk tags and the `### Spec delta`. After that ok, a change outside the Contract needs no ok, and
   the build goes on; a change of the Contract or a removed criterion stops the build until `stapel ok KEY`. [rule: criterion-change-confirmed] A change of the
   Spec section needs the criteria review (`criteria-review`) before code review and before the close.
   At the levels `all` and `close`, stapel ok runs
   at three points: after the spec review, before code review, and at the close. During the build the ticket
   is not edited, except when the ticket lint demands it, or when a change widens the promise or changes a
   criterion's meaning, which stops the build until it is confirmed; the builder keeps the planned test
   names, so the lint demands nothing. Spec changes inside the promise found during the build go to the
   notes and into the ticket once, confirmed by the ok before code review. The fix steps added after a code
   review round with a patch finding build without a stapel ok; the ok confirms them before the close.
   With `[process] dialogs = "close"` on a light ticket, after the first stapel ok the changes of Spec,
   Design, Proof and Plan build on a provisional permit and wait for the ok before the close. A GREEN commit that changes a criterion's meaning says spec change: AC-<n>, <reason> in its message;
   stapel check reads it.
6. **During the build.** Keep Design "as built" as notes and move them into the ticket once, before code
   review [rule: design-as-built]; at the levels `all` and `close` an uncommitted edit of `ticket.md` makes its confirmation stale, and at the level `spec` only an edit of the Contract does. A drift review runs once on a
   tagged ticket, before code review: the agent `stapel-drift` gets the diff `base..HEAD` of the steps that
   touch a criterion and those criteria, nothing else. [rule: drift-review] A promise about what a person sees on a screen (layout,
   scrolling, a size that a unit test stubs) is checked by the orchestrator in a real browser on a local stand
   before code review, not asked of the person; the Review section records the stand and the numbers. [rule: browser-stand] `stapel check` shows that every step's tests failed at RED and pass
   at GREEN and HEAD; run it after every builder commit. stapel check runs the tests with the lock file as
   it is, so a stale lock file fails the check. The ticket lint fails when a ticket names a test that does
   not exist, a test exists that no ticket names, a criterion quotes an output line that is not in the code,
   a ticket names a missing path, a tagged ticket lacks its tables or a dated self-check, a ticket tagged
   guard or security lacks its Abuse table, the test lists of criteria, Test plan and Proof disagree, or a
   CLI option is in no Inputs table. The builder runs the ticket lint before each commit. [rule: ticket-lint] It also runs the
   private-data test of the project before each GREEN; the Test plan names both. [rule: private-data-test]
7. **Code review without quotas.** Each reviewer reports every HIGH and MEDIUM finding and a short summary
   of LOW ones, with no fixed maximum. Each finding gets `catchable_at` (`spec`, `design`, `test-plan`,
   `code`), `promise` (`inside` or `outside`) and `rule`. `rule` is an id of `.stapel/config/process-rules.toml` or `none`; `rule_note` is one sentence,
   at most 500 characters, on what the rule should have caught.
8. **Measures after the close.** Read the measured tokens with stapel tokens KEY; the hooks record them. [rule: measures-after-close] Compare with the previous ticket: escaped
   defects (found after the close) as the main measure; HIGH and MEDIUM inside-promise findings of code
   review; the size of `ticket.md`; tokens by role; wall time. The summary says what improved and what did
   not. At the measures, run stapel ledger rules: it prints the HIGH and MEDIUM findings per rule and per
  ticket and marks a rule that caught nothing in the newest three tickets with findings.
9. **Rules are pruned.** `rule` counts per rule are kept across tickets in `.stapel/process-ledger.jsonl`. A
   rule that caught nothing in three tickets in a row is removed or simplified, with the decision recorded
   there.

## Build and review

- Route after the investigation, written in the ticket with its source (`auto` or pinned): light for about
  100 changed lines or fewer, mechanical work and no risk tags (no spec review, no builder, one reviewer;
  RED/GREEN and `stapel check` stay); full otherwise.
- One `stapel-builder` per step. It returns the files changed, the test command and its result, and what
  is left. It stops when the request leaves out something the person would notice; that is an
  `intent_gap`, which you ask the person about in the chat. Its tokens are journaled with the role
  `builder`.
- Review by risk. An untagged ticket gets the ticket lint and one stapel-reviewer; a tagged ticket gets
  stapel-reviewer, an external reviewer, and stapel-drift once before code review. The ticket records the
  reviewers that ran and the round.
- Code review rounds: two by default. A third round runs without a question when round 2 left no HIGH
  finding inside the promise; a HIGH finding after round 2 goes to the person. `stapel review start KEY
  --round 3` (any whole N of 1 or more after round N-1) starts the round. At the level `spec` `stapel next`
  names a next round while a HIGH or MEDIUM finding with the fate `patch`, of a merge round too, has no later whole round.
- A commit that must change its step's test file or a build input after a RED says so in a line of its
  message: `history: <reason>`; stapel check then judges the step by its runs. [rule: history-line]
- The guards folder `[guards] dir` holds the machine checks; an agent's write into it asks the person in a dialog.
  A guard's scripts and configs belong in the guards folder; an agent edits a file outside it with no dialog.
  `stapel check` writes a tightened baseline into it; the orchestrator commits it, with a `history:` line in the
  commit message.
- At the close stapel close appends one `catches` record (counted findings by stage and `rule`) and one
  `finding` record per deferred finding; do not write them by hand. A close that fails writes none.
- stapel writes the generated block of the Review section (counts, rounds and check runs, between the
  two `stapel:review` marker lines) at `review start`, `findings import`, `findings triage` and `check`.
  Do not edit the block by hand; text outside the markers is yours.
- `stapel export` writes `.stapel/tickets/<KEY>/merge-request.md`: name the path of merge-request.md at the close and commit it.
- Every code reviewer also does the deletion check: code, tests or rules the change removes or weakens, and
  whether the ticket says so. [rule: deletion-check] It does the claims check: falsify each claim of the criteria
  and of Design "as built" against the code. [rule: claims-check] It does the verification gap: would an existing test fail if a
  behaviour change were wrong. A test that did not run counts as missing. [rule: verification-gap]
- Collect the findings of several reviews into one import. stapel findings import and stapel ledger add --kind finding or catches run without a dialog; stapel ledger add --kind decision keeps its dialog.
  Write stapel ledger add --kind <kind> first, so that the allow rules of stapel init match it.
- Ask the person for a decision of the ledger or the plan in a question dialog, and right after the answer record it with `stapel ledger add --kind decision --answer <n> --note TEXT`, `<n>` the number of the question from 1; the record then comes with no dialog, the one exception to the bullet above. An answer in the person's own words, or a message of the person after the answer, gives the dialog of today.
  Name the ticket key in the question of a ledger decision, and do not start its label with a declining word.
- A shell write (a redirection, or a file argument of tee, cp, mv, ln, install, rm, unlink, rmdir, truncate, touch, dd, sed -i and perl -i) is judged as the Write tool for the same path; where that tool asks the person, the shell write is denied.
- In a clone whose `.stapel/stapel.toml` holds commands, the person runs `stapel trust` in a permission dialog; until then `stapel` starts none of them in an agent's shell, and changed commands ask again.
- A review counts for a close with no dialog only when a reviewer agent read the pack of that review.
