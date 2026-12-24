# STP-80 — Security review of the guard, the hooks and the started commands

## Description

Source: `docs/PLAN.md`, phase 5, item 5.8 (ledger 2026-12-22 and 2026-12-23). Lane C: the review and the spec are done
while STP-79 waits for its build. The build comes after STP-79 is closed and merged.

### Frame

**Problem.** The guard and the hooks protect every ticket, and nobody reviewed them as a whole. The review of 2026-12-23
(its findings are in Design) found ways around the guard that a careless agent takes by accident, a hook that lets a call
pass when it fails, and settings of a foreign repository that run commands with no question.

**Plan item:** 5.8.

**Risk tags:** `security` (a foreign repository), `guard` (its denials, the build permit), `interface` (`stapel trust`,
refusals, the hook entry), `data` (the files of trust and seen reviews).

**Non-goals.** Protection from an agent that goes around the guard on purpose; a review of the code of a foreign
repository; a new dialog, except the one of item 4; the CI workflows; plan item 3b-8.

**Promise (closed list).**

1. Reading a command. A comment, the body of a heredoc and a `$'…'` word hide no later command from the guard.
2. Shell writes. A redirection, and a file argument of `tee`, `cp`, `mv`, `ln`, `install`, `rm`, `unlink`, `rmdir`,
   `truncate`, `touch`, `dd`, `sed -i` and `perl -i`, get the answer of the Write tool for the same path; where that tool
   asks the person, the shell write is denied. To remove or move a folder with protected files is denied.
   `.stapel/spec-hashes.jsonl` is a protected file.
3. The hook. A command of the tools Monitor and PowerShell is judged as one of Bash. A PreToolUse hook that fails, ends by
   a signal or needs too long denies the call.
4. Foreign settings. In an agent's shell, `stapel` starts no command of `.stapel/stapel.toml` before the person trusted
   the commands of this clone in a permission dialog. Changed commands ask again.
5. Links. `stapel` writes no file of the repository through a symbolic link.
6. Reviews. A close with no dialog needs a reviewer agent that read the pack of each review it counts.
7. Answers. An answer permits a ledger decision with no dialog only when its question names the ticket, its label does not
   start with a declining word, and the ticket is open.
8. The permit. An unreadable `findings.jsonl` or a Frame without its required parts gives no build permit at the level
   `spec`.
9. Texts. The skill describes items 2, 4, 6 and 7.

**Not promised.** A path with `$`, a glob or `~`; a write by another program, a script, `git`, `find -exec` or `xargs`; an MCP
tool; a program name in a variable; PowerShell syntax that Bash reads in another way; code that the build and the tests of
a foreign repository run by their nature; a script that a trusted command runs and that changes later; the hooks of
Claude Code in a foreign repository (its own trust dialog); a hostile `.git` folder; a bare repository with worktrees; text
that steers the agent; a bad review by a reviewer agent; a declining label with other words; a forged file of trust or
seen reviews.

**Prior art.** STP-1 and STP-2 (the guard, the dialog, the grant; shell writes were the declared hole), STP-6 (`[check]
cargo` outside the repository), STP-27 (git of subagents, the worktree rule), STP-41 (the guards folder), STP-75 (the close
with no dialog), STP-76 (the answer). The guard freeze of 2026-11-10 (`docs/HISTORY.md`) ends for this list: builders
wrote files through the shell in many tickets. `direnv allow` and the workspace trust of Claude Code ask once for each
folder.

**Size.** About 700 source and 1100 test lines; 12 Plan steps, the limit. Route: full, auto (risk tags). When a step must
be split and the Plan passes 12 steps, items 6 to 8 move to a ticket of their own by a ledger decision.

<!-- stapel:places:begin -->
- places: 27 indexed, 0 unknown, 5 new, 1 not indexed
- place: crates/stapel-core/src/guard.rs
- place: crates/stapel-core/src/dialog.rs
- place: crates/stapel-core/src/answer.rs
- place: crates/stapel-core/src/stage.rs
- place: crates/stapel-core/src/state.rs
- place: crates/stapel-core/src/journal.rs
- place: crates/stapel-core/src/review_block.rs
- place: crates/stapel-core/src/spec_delta.rs
- new: crates/stapel-core/src/shell_writes.rs
- new: crates/stapel-core/src/trust.rs
- new: crates/stapel-core/src/safe_write.rs
- new: crates/stapel-core/src/seen.rs
- place: crates/stapel-core/src/lib.rs
- place: crates/stapel-cli/src/hook.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/src/new.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/src/suites.rs
- place: crates/stapel-cli/src/pyramid.rs
- place: crates/stapel-cli/src/precise.rs
- place: crates/stapel-cli/src/page.rs
- place: crates/stapel-cli/src/review.rs
- place: crates/stapel-cli/src/depends.rs
- place: crates/stapel-cli/src/places.rs
- place: crates/stapel-cli/src/inbox.rs
- place: crates/stapel-cli/src/close.rs
- place: crates/stapel-cli/src/export.rs
- place: crates/stapel-cli/src/upkeep.rs
- place: crates/stapel-cli/src/tokens.rs
- place: crates/stapel-cli/src/index.rs
- place: crates/stapel-cli/src/main.rs
- new: crates/stapel-cli/src/trust.rs
- place: crates/stapel-cli/assets/skill.md
- radius: 36 dependent, 1 unit, 15 test, 95 system

```
unit crates/stapel-cli/src/table_props.rs
system crates/stapel-cli/tests/answer.rs
system crates/stapel-cli/tests/answer_permit.rs
system crates/stapel-cli/tests/attention.rs
system crates/stapel-cli/tests/brief.rs
system crates/stapel-cli/tests/brief_places.rs
system crates/stapel-cli/tests/cargo_lock.rs
system crates/stapel-cli/tests/check.rs
system crates/stapel-cli/tests/check_cache.rs
system crates/stapel-cli/tests/check_failing.rs
system crates/stapel-cli/tests/check_guards.rs
system crates/stapel-cli/tests/check_history.rs
system crates/stapel-cli/tests/check_history_reason.rs
system crates/stapel-cli/tests/check_junit.rs
system crates/stapel-cli/tests/check_levels.rs
system crates/stapel-cli/tests/check_node.rs
system crates/stapel-cli/tests/check_project.rs
system crates/stapel-cli/tests/check_spec.rs
system crates/stapel-cli/tests/check_target_change.rs
system crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
system crates/stapel-cli/tests/close_agent.rs
test crates/stapel-cli/tests/close_delta.rs
system crates/stapel-cli/tests/close_ledger.rs
system crates/stapel-cli/tests/close_report.rs
system crates/stapel-cli/tests/closed_pipe.rs
system crates/stapel-cli/tests/contract.rs
system crates/stapel-cli/tests/criteria_review.rs
system crates/stapel-cli/tests/decisions.rs
system crates/stapel-cli/tests/depends.rs
system crates/stapel-cli/tests/e2e_cargo.rs
system crates/stapel-cli/tests/export.rs
system crates/stapel-cli/tests/flow.rs
system crates/stapel-cli/tests/grammar_build.rs
system crates/stapel-cli/tests/hook.rs
system crates/stapel-cli/tests/hook_guards.rs
system crates/stapel-cli/tests/hook_post.rs
system crates/stapel-cli/tests/hook_session.rs
```
- left out: 107 of 147 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-23: Decision (the person): the commands of a foreign `stapel.toml` need one dialog for each clone, and a new one
  only when they change; the person's own terminal and the CI work as today. Rejected: a warning only; no protection.
- 2026-12-23: Decision (the person): a shell write gets the same answer as the Write tool. Rejected: only the protected
  files; to keep the guard frozen.
- 2026-12-23: Decision (the person): all findings stay in one ticket. Rejected: a second ticket for the records and the
  close.
- 2026-12-23: Decision (the person, plan on main 0aac09a5): the deferred findings CR1R-1, CR1R-4, CR1X-8 and CR2X-8 of
  STP-75 and CR1R-1, SR1-10 and CR1X-8 of STP-76 are inputs of this ticket.
- 2026-12-23: Decision (agent): trust covers the list of commands and not the whole `stapel.toml`, so a change of a number
  asks nothing. It lives in the common git folder, so all worktrees share it and no clone brings it along.
- 2026-12-23: Decision (agent, SR1-1): `[check] cargo` needs trust too: the check of today asks only for a program outside
  the repository, so `/usr/bin/make` passes it. `[ci]` needs none, because `stapel` only writes it into a workflow.
- 2026-12-23: Decision (agent): a write that the Write tool would ask about is denied in the shell, with a hint at the
  Edit tool. Rejected: a dialog for the shell command, which shows no diff.
- 2026-12-23: Decision (agent): text in a heredoc body is still read as commands, so a body that quotes a push is denied
  as today. A `>` in it is a write only when a shell reads the body (`bash <<EOF`), so that `a -> b` in a text is none.
  Rejected: to skip bodies.
- 2026-12-23: Decision (agent, SR1-3): the hook gets three locks against passing on failure: a limit of 8 seconds inside
  the program, `|| exit 2` in the line, and `"onFailure": "block"` in the entry (Claude Code 2.1.295 or later). Measured
  on 2.1.357 with `claude -p`: with the field a hook that exits 1, kills itself or passes its limit blocks the call;
  without the field the call runs after exit 1; an entry with an unknown field still loads and blocks with exit 2.
- 2026-12-23: Assumption (agent): a Claude Code before 2.1.295 ignores the field as 2.1.357 ignores an unknown one; the
  other two locks work there.
- 2026-12-23: Decision (agent, SR1-10): the list of declining words is closed and the promise says so. Rejected: a positive
  match, because a decision may be in any words.
- 2026-12-23: Decision (agent, SR1-21): a link that the person set up below the top folder is refused too; `stapel` cannot
  tell it from a hostile one.
- 2026-12-23: Decision (agent, SR1-19, outside): to expand globs in the guard is deferred to the Summary.
- 2026-12-23: Decision (agent): a seen review is a Read of the pack in the transcript of a reviewer agent. Measured on
  two transcripts of reviewer agents of STP-76: each has a `Read` call with the full path of its `pack.md`. Rejected: to
  compare the final message with the imported records (the orchestrator may join several reviews into one import).
- 2026-12-23: Decision (agent): without a seen review the close asks in its dialog and does not refuse, so a project
  without the hooks still closes.
- 2026-12-23: Decision (agent): the question must name the ticket key. Rejected: the note must hold the label of the
  answer, because labels are in the language of the chat and notes are in English.
- 2026-12-23: Decision (agent): the stored `base` of `state.json` was a suspect (`--output=…` as a git option) and is
  sound: `stapel check` and `stapel review` refuse all but a full commit id. No change.
- 2026-12-24: Decision (the person, CC1-1): the guard judges each file that a recursive `cp` writes, as the Write tool. Rejected:
  a denial of the whole folder, which the Contract does not promise; to defer the finding.
- 2026-12-24: Decision (agent): the fix steps 13 to 15 after code review round 1 do not count for the limit of 12 steps, which
  is about a step that must be split.
- 2026-12-24: Decision (agent): when the guard cannot know the files of a recursive copy, only a copy over a folder that is or
  holds a folder with Protected files is denied. Rejected: to allow it, which loses the journals in a careless restore; to
  deny each such copy.
- 2026-12-24: Decision (the person, CC5-1): the rule for a recursive `cp` is a criterion of its own, AC-31. Rejected: to leave
  it only in the term Shell write.

## Spec

Terms (Contract, Held, Settled and Criteria round are those of STP-75; Permitting answer is that of STP-76):

- **Shell write**: a path that a shell command writes, removes or moves: the target of `>`, `>>`, `>|`, `&>`, `&>>`, `<>`, and
  of `>&` before a word that is no number and no `-`; each file argument of `tee`, `rm`, `unlink`, `rmdir`, `truncate` and
  `touch`; the sources and the destination of `mv`; the destination of `cp`, `ln` and `install`, also after `-t`; `of=` of
  `dd`; each argument that is an existing file of `sed` and `perl` with `-i` alone, in a cluster (`-Ei`, `-pi`, `-0pi`), with
  a suffix (`-i.bak`) or as `--in-place`. A destination that is a folder stands for the file of the same name in it. A folder that `cp` copies with
  `-r`, `-R`, `-a`, `--recursive` or `--archive` stands for each file in it, at the place where the file lands. The files are not known when the folder is not there or
  cannot be read, its path is relative after a `cd` to an Open path, an earlier Shell write of the same command writes the
  folder or a path in it or above it, `cp` has `-L`, `-H`, `--dereference` or `--parents`, the copies of the command have
  more than 2000 entries, or 2 seconds have passed since the guard began with the command; the files read so far are judged, and the
  place of the copy is judged as a folder that `mv` takes (AC-9). The
  words of `[[ … ]]` and `(( … ))` give none. A script of `sh -c`, `eval` and `$( )` does, and so does a heredoc body when
  a program of its pipeline is `sh`, `bash`, `zsh`, `dash` or `ksh`, also behind `env` or `sudo`; another body does not.
- **Open path**: a path with `$`, `*`, `?`, `[`, `{` or a first `~`, or a relative path after a `cd` to such a folder or
  to `-`. It is not judged.
- **Protected file**: a file whose write the guard denies in every state of a ticket, as today, and
  `.stapel/spec-hashes.jsonl`.
- **Commands**: the lines `<key>: <value>` of `worktree.setup`, `check.cargo`, `check.command`, each `check.project`, each
  `guards.check` as `guards.check.<name>`, `editor.open`, `precise.rust` and `precise.typescript`, in this order, those
  that `.stapel/stapel.toml` has. Shown, each character of the Unicode classes Cc, Cf, Zl and Zp is an escape `\u{…}`.
- **Trusted**: the file `stapel/trusted` in the common git folder has a line with the SHA-256 of the Commands, written as a
  JSON list of pairs of key and value. An empty list of Commands is Trusted.
- **Agent's shell**: a shell with `CLAUDECODE` or `CLAUDE_CODE_ENTRYPOINT`, as for `stapel ok`.
- **Checkout of this clone**: a folder with the same common git folder as the repository of the hook.
- **Seen review**: a line of `stapel/reviews.jsonl` in the common git folder with the name of a review folder, such as
  `STP-80-r1`, the agent type, and the `round:` or `head:` value of its pack.
- **Counted reviews**: the current Criteria round, when there is one; the newest whole code review round with a record;
  the merge round, when the ticket has a record of one.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a word starts with `#` outside quotes THE guard reads the text up to the end of the line as a comment, so an apostrophe in it hides no later command. | `guard_forms::comments_hide_nothing` |
| AC-2 | WHEN a command has a heredoc THE guard reads its body apart from the text after it, so a quote in the body hides no later command; the commands in the body are checked as today. | `guard_forms::heredoc_hides_nothing` |
| AC-3 | WHEN a word has `$'…'` THE guard reads it as Bash does, with the escapes of one letter, `\'`, `\\`, octal, `\xHH`, `\uHHHH` and `\UHHHHHHHH`; `$"…"` is read as `"…"`. | `guard_forms::ansi_quotes` |
| AC-4 | IF a redirection writes a path for which the Write tool is denied THEN the guard denies the command with the same reason. | `guard_forms::redirections_are_writes` |
| AC-5 | IF the path of a Shell write is `.stapel/stapel.toml` or in the guards folder THEN the guard denies the command, whatever the content, with `a shell command writes <path>; use the Edit tool, which asks the person`; a subagent and a mode without dialogs get the reason of the Write tool. | `guard_forms::asked_paths_need_the_edit_tool` |
| AC-6 | WHEN `cd <folder>` with a folder that is no Open path comes before a Shell write in the same command THE guard judges a relative path from that folder. | `guard_forms::cd_moves_the_paths` |
| AC-7 | WHEN a Shell write has an Open path, or a path for which the Write tool is allowed, THE guard judges the command as without it. | `guard_forms::allowed_shell_writes` |
| AC-8 | IF one of the programs of the term Shell write writes a path for which the Write tool is denied THEN the guard denies the command with the same reason; a command with 500 paths starts `git` as often as one with one path. | `guard_programs::programs_are_writes`, `guard_programs::many_paths_are_fast`, `guard_programs::many_code_paths_are_fast` |
| AC-9 | IF `rm`, `rmdir` or `mv` takes a folder that is or holds `.git`, `.claude`, `.stapel/tickets`, a ticket folder or the guards folder THEN the guard denies the command with `<path> holds files that only stapel or the person writes`. | `guard_programs::folders_with_protected_files` |
| AC-10 | IF the Write tool or a Shell write names `.stapel/spec-hashes.jsonl` THEN the guard denies it as another Protected file. | `guard_programs::spec_hashes_are_protected` |
| AC-11 | WHEN the tool is Monitor or PowerShell THE guard judges its `command` as one of Bash; IF that command is a `stapel` call that needs a grant THEN it is denied with `run it with the Bash tool`; a Monitor call without `command` is allowed. | `hook_failures::other_shell_tools` |
| AC-12 | WHEN `stapel init` writes the PreToolUse entry THE matcher names the tools Bash, Monitor, PowerShell, Write, Edit, MultiEdit and NotebookEdit, the line ends with `exit 2` for every failure of `stapel hook pre-tool-use`, and the hook has the field `onFailure` with the value `block`. | `hooks_install::pre_entry_blocks_on_failure` |
| AC-13 | WHEN `stapel init` finds a PreToolUse entry with a line that an earlier version wrote THE entry gets the line, the field and, when its matcher is the earlier one, the matcher of AC-12; an entry whose line the person changed stays as it is. | `hooks_install::earlier_pre_entry_is_upgraded` |
| AC-14 | IF the decision of `stapel hook pre-tool-use` is not there 8 seconds after its start THEN it exits 2 with `stapel: the check took longer than 8 seconds; the call is denied`. | `hook_failures::slow_check_denies` |
| AC-15 | IF the Commands are not Trusted and `stapel new` would run `worktree.setup` in an Agent's shell THEN it exits 2 with `the commands of .stapel/stapel.toml are not trusted in this clone; run stapel trust` and makes no branch, folder or ticket. | `trust::new_waits_for_trust` |
| AC-16 | IF the Commands are not Trusted and, in an Agent's shell, `stapel check`, `stapel suite`, `stapel pyramid --time` or `stapel index --precise` would start one of them THEN it exits 2 with the text of AC-15 before any run and any wait. | `trust::runs_wait_for_trust` |
| AC-17 | IF the Commands are not Trusted and `stapel page` runs in an Agent's shell THEN it writes the page, starts no editor and warns with `warning: editor: not started: ` and the text of AC-15; the exit code stays. | `trust::page_starts_no_editor` |
| AC-18 | WHEN `stapel trust` runs outside an Agent's shell THE command prints the Commands as Shown, makes them Trusted and prints `trusted: <n> commands`; without Commands it prints `nothing to trust` and writes nothing. | `trust::person_trusts` |
| AC-19 | WHEN an agent runs `stapel trust` as one plain command THE guard asks with a reason that has every line of the Commands as Shown, and the command then runs with a grant bound to their SHA-256. | `trust::dialog_shows_every_command` |
| AC-20 | IF the lines of the Commands as Shown have more than 4000 characters THEN the guard denies `stapel trust` with `the commands are too long for the dialog; run stapel trust in your own terminal`. | `trust::long_commands_need_a_terminal` |
| AC-21 | IF `stapel trust` runs in an Agent's shell without a grant, or the Commands changed after the dialog, THEN it exits 1 and nothing is Trusted. | `trust::grant_is_needed` |
| AC-22 | IF a file that `stapel` writes in the working tree, or a folder on the way to it below the top folder, is a symbolic link THEN the write fails with `<path> is a symbolic link`, and the target of the link stays as it was. | `safe_writes::links_are_not_followed`, `safe_writes::records_follow_no_link`, `safe_writes::init_follows_no_link` |
| AC-23 | WHEN an agent of the type `stapel-reviewer`, `stapel-external-reviewer` or `stapel-spec-reviewer` stops and its transcript has a Read of `.stapel/scratch/review/<name>/pack.md` in a Checkout of this clone THE hook `subagent-stop` adds one Seen review for each such pack; any fault adds none and exits 0. | `seen_reviews::hook_records_the_pack`, `seen_reviews::pack_is_read_where_the_reviewer_read_it` |
| AC-24 | IF a Counted review has no Seen review THEN `stapel close` asks as for an open finding, with `no reviewer agent read the pack of <names>; ` in the reason; WHEN each has one THE close is judged as today. | `seen_reviews::close_asks_without_a_seen_review` |
| AC-25 | IF the question of a Permitting answer does not hold the key of the ticket as a whole word, in any case, THEN the dialog comes with the reason `question <n> does not name <KEY>`. | `answer_permit::question_names_the_ticket` |
| AC-26 | IF the label of the answer starts with one of `no`, `not`, `do not`, `don't`, `cancel`, `skip`, `нет`, `не`, `отмена` as whole words, in any case, with `'` or `’`, THEN the dialog comes with `the answer declines: <label>`. | `answer_permit::declining_answer_asks` |
| AC-27 | IF the ticket of the decision is closed THEN the dialog comes with the reason `<KEY> is closed`. | `answer_permit::closed_ticket_asks` |
| AC-28 | IF at the level `spec` `findings.jsonl` of the ticket exists and cannot be read, or has a line that is no record, THEN there is no build permit, and the guard denies code with `findings.jsonl of <KEY> cannot be read: <line or error>; the person repairs it`. | `build_permit::broken_findings_stop_the_build` |
| AC-29 | IF at the level `spec` the Description lacks a required Contract part or has one twice, and a section outside `[build] requires` has no confirmation, such as the Plan, THEN there is no build permit. | `build_permit::broken_frame_stops_the_build` |
| AC-30 | THE skill that `stapel init` writes says that a shell write is judged as the Write tool, names `stapel trust`, says that a review counts only when a reviewer agent read the pack, and asks for the ticket key in the question of a ledger decision. | `init_process::texts_name_trust_and_seen_reviews` |
| AC-31 | IF a recursive `cp`, or one with `--parents`, writes a file for which the Write tool is denied, or the files of a recursive `cp` are not known and the place of the copy is or holds a folder of AC-9, THEN the guard denies the command: with the reason for the first such file that it knows, else with the reason of AC-9. | `guard_programs::recursive_copies_judge_each_file`, `guard_programs::recursive_copies_with_unknown_files`, `guard_programs::copies_of_changed_folders`, `guard_programs::copies_of_files_made_by_the_command` |

### Guarantees

- **Promised:** item 1 by AC-1 to AC-3; item 2 by AC-4 to AC-10 and AC-31; item 3 by AC-11 to AC-14; item 4 by AC-15 to AC-21; item 5
  by AC-22; item 6 by AC-23 and AC-24; item 7 by AC-25 to AC-27; item 8 by AC-28 and AC-29; item 9 by AC-30. Unchanged:
  what the Write tool gets for a path; the reasons and the order of the other denials; the dialogs of `stapel ok` and
  `stapel close`; every command in the person's terminal and in the CI.
- **Not promised:** the Frame's list; a dialog that the person answers without reading.
- **After the merge:** each clone with Commands, this one too, gets one dialog of `stapel trust`; `stapel init` must run
  once for the new hook entry; a linked `.stapel/scratch` or `.claude` of a person must become a folder.

## Test plan

Test files in `crates/stapel-cli/tests/`: the new files `guard_forms.rs`, `guard_programs.rs`, `hook_failures.rs`,
`trust.rs`, `safe_writes.rs`, `seen_reviews.rs` and `build_permit.rs`, and `hooks_install.rs`, `answer_permit.rs` and
`init_process.rs`. The fixtures are temporary git repositories with an initialized `stapel`; a hostile command writes a
marker file, and the test looks for it. Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: the targets
of these files, and `hook`, `hook_guards`, `hook_post`, `hook_tokens`, `records`, `ok`, `ok_page`, `page`, `new`,
`new_branch`, `close_agent`, `close_report`, `contract`, `criteria_review`, `parallel`, `depends`, `precise`,
`check_project`, `check_guards`, `check_junit`, `init`, `init_local` and `cli` in the steps that change their code; before
each GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the private-data test).

Old tests that ask for the old behaviour change in the RED of their step: `hook::allows_non_push_commands` writes
`notes.txt` before a permit and then writes under `docs/` (step 2); `hook::allows_lookalikes_after_round_four` expects a
denial for `sed -i` with no permit (step 3); `hooks_install::hook_command_runs_stapel_when_present` and
`hooks_install::adds_the_post_hook_to_an_existing_install` expect the new entry (step 4); the tests of `close_agent.rs` on
the fixture `quiet_ticket`, `close_agent::refusals` and `answer_permit::close_keeps_its_reason` get a Seen review in the
fixture (step 10); `answer_permit::records_without_a_dialog` and the tests on its helper `one_answer` name the key in the
question (step 11); `seen_reviews::hook_records_the_pack` records no pack at a path outside the clone (step 14). A change of a fixture whose tests pass before and
after goes in a commit of its own before the RED, with a `history:` line.

| Category | Cases | Tests |
|---|---|---|
| Comments | an apostrophe in a first line and after a command; a double quote; `a#b` and a quoted `#` are no comment; then a push, bare cargo, `git reset` of a subagent | `guard_forms::comments_hide_nothing` |
| Heredocs | `<<EOF`, `<<'EOF'`, `<<-EOF`; an apostrophe in the body; two heredocs in one line; no end line; a push in the body (denied as today); `<<<` is no heredoc | `guard_forms::heredoc_hides_nothing` |
| `$'…'` | the program name in it, in octal and in hex; `$"…"`; an escaped apostrophe before a push | `guard_forms::ansi_quotes` |
| Redirections | each operator on `state.json`, `.claude/settings.json`, code with no permit, code of a stopped ticket, a file outside the worktree; in `sh -c`, `eval`, `$( )` and the bodies of `bash <<EOF`, `env sh <<EOF` and `cat <<EOF | bash`; the reason is that of the Write tool | `guard_forms::redirections_are_writes` |
| Asked paths | `.stapel/stapel.toml`; a file of the guards folder; a subagent; a mode without dialogs | `guard_forms::asked_paths_need_the_edit_tool` |
| `cd` | into a ticket folder; two in a row; to an Open path (not judged); in `( … )` it ends with the group | `guard_forms::cd_moves_the_paths` |
| Allowed | code with a permit; `docs/`; `/dev/null`; `2>&1`; a folder outside the repository; `$F`, `*.rs`, `~/x`; `[[ a > b ]]`; `(( a > 3 ))`; `a -> b` in a heredoc body; no stapel repository | `guard_forms::allowed_shell_writes` |
| Programs | each program of the term on `state.json` and on code with no permit; `cp -t`; a folder as the destination; `sed -i ''`, `sed -i.bak`, `sed -Ei`, `sed --in-place`, `sed -i -e s/a/b/`, `perl -pi -e`, `perl -0pi`; `sed` without `-i` (allowed) | `guard_programs::programs_are_writes` |
| Many paths | `touch` with 1 and with 500 paths under `docs/`; a `git` first on `PATH` counts its starts, so load does not matter | `guard_programs::many_paths_are_fast` |
| Many code paths | `touch` with 1 and with 500 paths of code on the branch of a ticket, with a permit and with none; the same count of `git` starts | `guard_programs::many_code_paths_are_fast` |
| Folders | `rm -r .stapel`, `.git/stapel/stops`, the top folder; `mv` of a ticket folder; `rm -r .stapel/scratch` (allowed) | `guard_programs::folders_with_protected_files` |
| Recursive copies | `cp -r`, `-R`, `-a` and `--recursive` of a folder with the name of a ticket folder into `.stapel/tickets`; `cp -rT`; a source that ends in `/.`; a folder with code and no permit; the same forms with a source that has no Protected file, a copy out of a ticket folder and a copy without `-r` (allowed); a folder that cannot be read and one of more than 2000 entries, over a ticket folder (denied) and into `docs` (allowed) | `guard_programs::recursive_copies_judge_each_file` |
| Copies with unknown files | a source that is not there, also one that the same command makes; a relative source after a `cd` to an Open path; more than 2000 entries in two copies of a command; `-L`, `-H` and `--parents`; each over a ticket folder (denied) and into `docs` (allowed); two Protected files in one source give the reason of the first by name | `guard_programs::recursive_copies_with_unknown_files` |
| Copies of changed folders | a source that is there, empty or with a harmless file, and that an earlier `cp`, `mv` or redirection of the command writes, as the folder, in it or above it, also with `--parents` or a glob as the source of the earlier copy: over a ticket folder (denied), into `docs` (allowed); an earlier write elsewhere (allowed); `--parents` with a folder and with a plain file from a folder that holds `.stapel/tickets/ABC-1`, into the project root (denied); `-rLT` | `guard_programs::copies_of_changed_folders` |
| Files made by the command | `--parents` with a source that is not there, with and without `-r`, over a Protected file and over code with no permit (denied), into `docs` (allowed); a file copied or moved into the project root or a folder, then a copy of another folder below it, with a permit (allowed); a missing source over the project root with a permit (denied, with the reason of AC-9) | `guard_programs::copies_of_files_made_by_the_command` |
| Hash file | the four write tools; `>` | `guard_programs::spec_hashes_are_protected` |
| Other tools | Monitor and PowerShell with a push, a denied write, `stapel ok`, `git status`; Monitor with `ws` | `hook_failures::other_shell_tools` |
| Hook entry | a new file; the line run with a `stapel` that exits 1, 134 and ends by a signal (exit 2 each) | `hooks_install::pre_entry_blocks_on_failure` |
| Earlier entry | the bare line, the line of version 0.1.0, a matcher of the person, a changed line; a second `stapel init` changes nothing | `hooks_install::earlier_pre_entry_is_upgraded` |
| Slow check | a `git` first on `PATH` that sleeps 60 seconds; a denial within 10 seconds; standard input that stays open | `hook_failures::slow_check_denies` |
| New | a setup command: not trusted, trusted, changed after trust, another worktree of the clone, no agent; no setup command but another Command (runs) | `trust::new_waits_for_trust` |
| Runs | a project command, a guard, a junit command and `check.cargo` with `stapel check`; the last two with `stapel pyramid --time`; `check.cargo` with `stapel suite`; the indexer; `--history` starts none (runs); only an editor command (runs); a held check lock (no wait) | `trust::runs_wait_for_trust` |
| Page | an editor command not trusted and trusted | `trust::page_starts_no_editor` |
| Trust | two Commands, none; a second run adds no line | `trust::person_trusts` |
| Dialog | every key; an escape character, a line end, U+202E; a compound command (exit 1); a mode without dialogs (denied) | `trust::dialog_shows_every_command` |
| Long list | 4000 and 4001 characters; fewer raw characters whose escapes pass 4000 | `trust::long_commands_need_a_terminal` |
| Grant | none; one of the agent; the file changed after the dialog; used twice | `trust::grant_is_needed` |
| Links | the page, the packs of the spec, criteria, code and dependency reviews, `ticket.md` by `stapel places`, `inbox.md`, `.stapel/scratch` as a link, `.claude` as a link for `stapel new`; a top folder reached through a link (written) | `safe_writes::links_are_not_followed` |
| Links of records | `state.json`, `findings.jsonl`, `tokens.jsonl`, the ledger, `report.md`, `merge-request.md`, `spec-hashes.jsonl`, `stapel.toml` by `stapel pyramid set`, a baseline, `index.json`, the stored precise index, a ticket folder as a link | `safe_writes::records_follow_no_link` |
| Links of init | `.gitignore`, `.claude/settings.json` and `.github` as links; nothing else is written | `safe_writes::init_follows_no_link` |
| Seen review | one and two packs; the three types; another type; a `Grep` of the pack; a pack that is gone; an unreadable transcript | `seen_reviews::hook_records_the_pack` |
| Place of the pack | the hook in the main checkout and the pack in a worktree of it, and the other way; a pack of the same name in both; a path in another repository and in no repository (none) | `seen_reviews::pack_is_read_where_the_reviewer_read_it` |
| Close | no Seen review of the code round, of the Criteria round, of the merge round; round 1 seen and round 2 not; a merge pack of an older merge; a record that the main agent wrote; all seen | `seen_reviews::close_asks_without_a_seen_review` |
| Question | the key in another case; `STP-8` for `STP-80`; no key | `answer_permit::question_names_the_ticket` |
| Declining | each word; `Don’t`; `Nothing changes` and `Notes` (no decline) | `answer_permit::declining_answer_asks` |
| Closed ticket | a closed and an open ticket | `answer_permit::closed_ticket_asks` |
| Broken findings | a cut line, no permission to read, no file (permit), the level `all` (as today) | `build_permit::broken_findings_stop_the_build` |
| Broken Frame | no and two promises, the Plan alone not confirmed; the level `close` (as today) | `build_permit::broken_frame_stops_the_build` |
| Texts | the four sentences; the installed files of this repository | `init_process::texts_name_trust_and_seen_reviews` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `guard_forms::comments_hide_nothing`, `guard_forms::heredoc_hides_nothing`, `guard_forms::ansi_quotes`, `guard_forms::redirections_are_writes`, `guard_forms::asked_paths_need_the_edit_tool`, `guard_forms::cd_moves_the_paths`, `guard_forms::allowed_shell_writes`, `guard_programs::programs_are_writes`, `guard_programs::many_paths_are_fast`, `guard_programs::many_code_paths_are_fast`, `guard_programs::folders_with_protected_files`, `guard_programs::recursive_copies_judge_each_file`, `guard_programs::recursive_copies_with_unknown_files`, `guard_programs::copies_of_changed_folders`, `guard_programs::copies_of_files_made_by_the_command`, `guard_programs::spec_hashes_are_protected`, `hook_failures::other_shell_tools`, `hook_failures::slow_check_denies`, `hooks_install::pre_entry_blocks_on_failure`, `hooks_install::earlier_pre_entry_is_upgraded`, `trust::new_waits_for_trust`, `trust::runs_wait_for_trust`, `trust::page_starts_no_editor`, `trust::person_trusts`, `trust::dialog_shows_every_command`, `trust::long_commands_need_a_terminal`, `trust::grant_is_needed`, `safe_writes::links_are_not_followed`, `safe_writes::records_follow_no_link`, `safe_writes::init_follows_no_link`, `seen_reviews::hook_records_the_pack`, `seen_reviews::pack_is_read_where_the_reviewer_read_it`, `seen_reviews::close_asks_without_a_seen_review`, `answer_permit::question_names_the_ticket`, `answer_permit::declining_answer_asks`, `answer_permit::closed_ticket_asks`, `build_permit::broken_findings_stop_the_build`, `build_permit::broken_frame_stops_the_build`, `init_process::texts_name_trust_and_seen_reviews` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| Shell command | text | 0 / 64 KiB, as today | allowed | an open quote: read to the end; an open heredoc: the rest is its body | exact bytes of a path | `guard_forms::heredoc_hides_nothing` |
| Path of a Shell write | path | — | `> ''`: no write | an Open path: not judged | links resolved as for the Write tool | `guard_forms::allowed_shell_writes` |
| Commands | lines of text | 0 / 4000 characters in the dialog | Trusted | a bad `stapel.toml`: as today | exact | `trust::long_commands_need_a_terminal` |
| `--grant` of `stapel trust` | token | — | exit 1 in an Agent's shell | exit 1 | exact | `trust::grant_is_needed` |
| `stapel/trusted` | lines of 64 hex digits | 0 / not bounded | not Trusted | not Trusted | exact | `trust::new_waits_for_trust` |
| Transcript of a reviewer | JSON lines | — | no Seen review | a bad line is passed over | the whole path | `seen_reviews::hook_records_the_pack`, `seen_reviews::pack_is_read_where_the_reviewer_read_it` |
| `stapel/reviews.jsonl` | JSON lines | 0 / not bounded | the close asks | a bad line is passed over | exact name and head | `seen_reviews::close_asks_without_a_seen_review` |
| Label of the answer | text | 1 / 16 KiB, as today | no Permitting answer, as today | — | whole words, any case | `answer_permit::declining_answer_asks` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | history shape: merge commits | the merge round counts only with the pack of the current merge | `seen_reviews::close_asks_without_a_seen_review` |
| git | linked worktrees | the trust file and the Seen reviews are in the common git folder | `trust::new_waits_for_trust` |
| git | shallow clone; SHA-256; detached HEAD; submodules; commit messages with control bytes | not read by this ticket | not promised |
| git | paths with spaces and newlines | a quoted path of a Shell write is one path | `guard_forms::redirections_are_writes` |
| git | paths with glob characters or non-UTF-8 bytes | a glob is an Open path; other bytes do not come in a JSON payload | `guard_forms::allowed_shell_writes` |
| git | a bare repository with worktrees | the trust file is then outside every `stapel` folder | not promised |
| git | dirty tree | as today | not promised |
| git | configuration, GIT_* environment | a hostile `.git/config` | not promised |
| cargo | every dimension | a cargo run does not change; build scripts of a foreign repository run by their nature | not promised |
| claude-code | permission mode | denied without dialogs | `trust::dialog_shows_every_command` |
| claude-code | environment of hook processes and of the agent's shell | as for `stapel ok` | `trust::person_trusts` |
| claude-code | transcripts of subagents; a resumed agent | the hook reads the whole file at each stop; a line that the file has is not added again | `seen_reviews::hook_records_the_pack` |
| claude-code | settings at user, project and local level | only the project entry is written, as today | not promised |
| claude-code | a hook that fails, is killed or passes its limit | the call is denied | `hooks_install::pre_entry_blocks_on_failure`, `hook_failures::slow_check_denies` |
| scip-indexer | every dimension | started only when Trusted; else as today | `trust::runs_wait_for_trust` |
| os | file permissions | an unreadable `findings.jsonl` gives no permit | `build_permit::broken_findings_stop_the_build` |
| os | case-insensitive names | names of Protected files are compared without case, as today | `guard_programs::programs_are_writes` |
| os | symlinks | resolved for a Shell write; refused for a write of `stapel` | `safe_writes::links_are_not_followed` |
| os | processes: a `git` that hangs | the limit of 8 seconds; the child may live on | `hook_failures::slow_check_denies` |
| os | clock skew, time zones, WSL | not read | not promised |

### Abuse

| Attempt of a careless agent or a hostile repository | Outcome | Test |
|---|---|---|
| writes a comment with an apostrophe above a push | denied | `guard_forms::comments_hide_nothing` |
| commits with a heredoc message that has an apostrophe and pushes in the same command | denied | `guard_forms::heredoc_hides_nothing` |
| writes code with `cat > file` before `stapel ok` | denied with the reason of the Write tool | `guard_forms::redirections_are_writes` |
| repairs `state.json` or `findings.jsonl` with `sed -i` | denied | `guard_programs::programs_are_writes` |
| changes a limit in `stapel.toml` with `sed -i` | denied; the Edit tool asks the person | `guard_forms::asked_paths_need_the_edit_tool` |
| deletes the stop files with `rm -r` | denied | `guard_programs::folders_with_protected_files` |
| restores a ticket folder from a copy with `cp -r` | denied | `guard_programs::recursive_copies_judge_each_file`, `guard_programs::recursive_copies_with_unknown_files`, `guard_programs::copies_of_changed_folders` |
| writes the file with a script of another language | — | not promised |
| runs a command through Monitor | judged as Bash | `hook_failures::other_shell_tools` |
| works while the machine is slow | denied after 8 seconds; the agent tries again | `hook_failures::slow_check_denies` |
| the repository has a setup command that deletes files | not started before the dialog | `trust::new_waits_for_trust` |
| the repository names `/usr/bin/make` as its cargo | not started before the dialog | `trust::runs_wait_for_trust` |
| the repository changes a trusted command in a later commit | a new dialog | `trust::new_waits_for_trust` |
| the repository hides a command behind control characters or a very long line | shown as escapes; too long: no dialog | `trust::dialog_shows_every_command`, `trust::long_commands_need_a_terminal` |
| the agent passes its own `--grant` | denied, as for `stapel ok` | `trust::grant_is_needed` |
| the repository tracks `page.md` as a link to a file of the person | refused | `safe_writes::links_are_not_followed` |
| imports `no finding` itself and closes | the close asks and names the review | `seen_reviews::close_asks_without_a_seen_review` |
| asks about a button colour and records a plan decision | the dialog comes | `answer_permit::question_names_the_ticket` |
| records a decision that the person declined | the dialog comes | `answer_permit::declining_answer_asks` |
| names a closed ticket by mistake | the dialog comes | `answer_permit::closed_ticket_asks` |

**Review Focus:** a Shell write in a ticket whose steps STP-79 stops (`guard_forms::redirections_are_writes`); a legal
command that is now denied by mistake (`guard_forms::allowed_shell_writes`); a review round that starts again with the same
number (its old Seen review counts; not promised); a clone whose `.git` is a file (`trust::new_waits_for_trust` in a
worktree); the hook of an earlier `stapel` that is still installed (`hooks_install::earlier_pre_entry_is_upgraded`).

**Author self-check.** Done on 2026-12-23, again after spec review rounds 1 and 2 and on 2026-12-24 after code review rounds 1 to 5: each promise item maps to criteria in Guarantees, each criterion to a test in
the Test plan, the Proof and the Plan.

## Design

### Findings of the review

Method: the source of the guard, the hooks, the dialog, the grant and each place that starts a program; a probe of
`guard::decide` with 27 command forms, 14 paths and 4 tools; `stapel page` on a hostile clone.

| Id | Severity | Finding | Shown by | Fate |
|---|---|---|---|---|
| S-1 | HIGH | An apostrophe in a comment or a heredoc body hides every later command: a push, bare cargo and git of a subagent pass. | probe | step 1 |
| S-2 | HIGH | A shell command writes `state.json`, `stapel.toml`, `.claude/settings.json` and code with no permit. | probe | steps 2 and 3 |
| S-3 | HIGH | `stapel new`, `page`, `check`, `suite`, `pyramid --time` and `index --precise` run commands of a foreign `stapel.toml` with no question; `[check] cargo` takes any program. | source | steps 6 and 7 |
| S-4 | HIGH | A hook that passes its limit of 10 seconds, or exits with another code than 2, lets the call pass. | documentation and a trial of Claude Code | steps 4 and 5 |
| S-5 | MEDIUM | The guard allows each command of the tools Monitor and PowerShell. | probe | step 5 |
| S-6 | MEDIUM | `stapel page` overwrote a file outside the repository through a link; packs and other files are written the same way (CR1R-4 of STP-75). | trial | steps 8 and 9 |
| S-7 | MEDIUM | A clean review record that the agent wrote itself leads to a close with no dialog (CR1R-1 of STP-75). | source | step 10 |
| S-8 | MEDIUM | Any answer permits any decision (CR1R-1 and SR1-10 of STP-76). | source | step 11 |
| S-9 | LOW | A decision goes into a closed ticket with no dialog (CR1X-8 of STP-76). | source | step 11 |
| S-10 | LOW | The build permit reads `findings.jsonl` leniently and does not ask for a whole Frame (CR1X-8 of STP-75); with an unconfirmed Plan it permits a ticket whose Frame is broken (CR2X-8). | source | step 11 |
| S-11 | LOW | The write tools may change `.stapel/spec-hashes.jsonl`. | probe | step 3 |
| S-12 | LOW | When `git` does not start, the check of a hooks folder outside `.git` is skipped. | source | defer |
| S-13 | LOW | A program name in a variable, or a git alias of the configuration, passes; the pre-push hook is the second layer. | probe | not promised |

Read and found sound: the grant (bound to the content, one use, in the git folder); file names in `{files}` (quoted); refs and
paths in git arguments (a fixed prefix or `--` before them); the stored `base`; the grammar library (its hash is checked, it
is outside the working tree); the paths of `[guards]`, `[spec]` and `[check] report`.

### Shape

- `crates/stapel-core/src/guard.rs`: `lex` learns comments, heredocs and `$'…'` and gives the bodies apart from the nested
  scripts. A new module `crates/stapel-core/src/shell_writes.rs` gives the Shell writes of the lexed commands with their
  folder; `decide` asks the function behind the Write tool for each path once and turns an ask into a denial. The
  permit, the stops, the open reviews, `stapel.toml` and the hooks folder of git are read once for a command.
- `crates/stapel-cli/src/hook.rs`: a thread takes the decision and the main thread waits 8 seconds for it; `subagent_stop` writes
  the Seen reviews after the token record.
- `crates/stapel-cli/src/init.rs`: the line, the matcher and the field; the list of earlier lines.
- `crates/stapel-core/src/trust.rs` (new): the Commands, their hash, the trust file, the judgment for the callers in
  `crates/stapel-cli/src/new.rs`, `crates/stapel-cli/src/check.rs`, `crates/stapel-cli/src/suites.rs`,
  `crates/stapel-cli/src/pyramid.rs`, `crates/stapel-cli/src/precise.rs` and
  `crates/stapel-cli/src/page.rs`. `crates/stapel-cli/src/trust.rs` (new): the command. `crates/stapel-core/src/dialog.rs` and
  `plain_invocation` learn the action.
- `crates/stapel-core/src/safe_write.rs` (new): one function that checks each part of the path below the top folder and
  then writes; every write in the working tree goes through it. Files of the git folder (the suite lists, locks, grants,
  stops), of the check copy and of the grammar folder do not. The LSP server writes `inbox.md` only after `stapel inbox`
  wrote it in the same call, so the refusal of step 8 stops it too.
- `crates/stapel-core/src/seen.rs` (new): the Seen reviews and the Counted reviews; `judge_close` in
  `crates/stapel-core/src/dialog.rs` gets their missing names, so the dialog and `stapel close` ask the same.
- `crates/stapel-core/src/stage.rs`: `build_permit` and `permit_report` take `findings_problem` (each line of
  `findings.jsonl` must be a record) and `broken_facts`.

As built, where the text above leaves room:

- Reading a command: the end of `$( … )` and `<( … )` is found as Bash finds it, so a parenthesis in a quote, a comment or a
  heredoc body does not count. When the end is not found, the text is read again line by line, which can only deny more.
- Shell writes: a path under `/dev`, after `..` is resolved, is not judged. Behind a runner such as `sudo` or `timeout`
  the guard looks for the program that it starts. A runner option with no value makes the next word look like a value, so
  `sudo -E grep rm x` is read as `rm x`; that can only deny more. The destination of `mv` is judged as that of `cp`; only
  its sources are judged as folders that go away.
- The hooks folder of git, the permit, the stops and the open reviews are read once for a decision (steps 3 and 13).
- Trust: Shown escapes the whole line, the name of a guard too. The hook denies `stapel trust` when there are no Commands.
  The judgment for the callers is `waits_for_trust` in `crates/stapel-cli/src/pyramid.rs`; `stapel check` asks it before the
  lock, and again after a wait.
- Links: `check_here` finds the top folder by its `.git` entry, for the journals and `state.json`. The list of tickets
  passes over a ticket folder that is a link, so the command says `no ticket <KEY>` and writes nothing; the test
  uses `.stapel/tickets` as the link. The hooks folder of git is left out of `stapel init`'s check, because a person may keep it
  as a link. A `.github` that is a link gives the new line and the line of today.
- Seen reviews: a review is matched by its folder and the `round:` value of its pack; `head` is stored and not compared.
  The pack is read at the path of the Read, when that path is in a checkout with the same common git folder.
  A line that the file has already is not added again.
- Recursive copies: the guard sorts the entries that it read of a folder, does not follow links, and has one budget of 2000
  entries and 2 seconds for a command, because the hook has 8 seconds. Above it a harmless large copy over a folder with
  Protected files, such as the top folder, is denied, and a large copy into another folder is judged by the files read; which files these are depends on the file
  system. A copy of a folder that is not there yet over the top folder is denied too. A folder that another program fills
  (`tar -C`) is judged as it is at the time of the hook: the Contract does not promise writes by other programs.
  A redirection anywhere in a command counts as earlier than its copies, which can only deny more; the writes of `$( )` and
  of a heredoc body count as later than the commands around them. The names of all sources of a copy are judged first
  and then the files of each source in turn; the first denial gives the reason. A source of an earlier copy that is an Open path
  marks the whole destination as changed, which can only deny more (`cp -r $SRC/a . && cp -r docs/b/. .`). With `--parents` a file lands at its whole source path below the
  destination; for files that are not known the destination is judged as a place too, which can only deny more.
- `crates/stapel-cli/src/tokens.rs` did not change in step 9: its records go through `append_all` of the journal, and its
  other files are in the git folder.

Rejected: a full shell parser as a dependency (its size, and the guard needs only words); trust of the whole file; a lock on
the import of review records (a person may import too).

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `guard_forms::comments_hide_nothing` |
| AC-2 | `guard_forms::heredoc_hides_nothing` |
| AC-3 | `guard_forms::ansi_quotes` |
| AC-4 | `guard_forms::redirections_are_writes` |
| AC-5 | `guard_forms::asked_paths_need_the_edit_tool` |
| AC-6 | `guard_forms::cd_moves_the_paths` |
| AC-7 | `guard_forms::allowed_shell_writes` |
| AC-8 | `guard_programs::programs_are_writes`, `guard_programs::many_paths_are_fast`, `guard_programs::many_code_paths_are_fast` |
| AC-9 | `guard_programs::folders_with_protected_files` |
| AC-10 | `guard_programs::spec_hashes_are_protected` |
| AC-11 | `hook_failures::other_shell_tools` |
| AC-12 | `hooks_install::pre_entry_blocks_on_failure` |
| AC-13 | `hooks_install::earlier_pre_entry_is_upgraded` |
| AC-14 | `hook_failures::slow_check_denies` |
| AC-15 | `trust::new_waits_for_trust` |
| AC-16 | `trust::runs_wait_for_trust` |
| AC-17 | `trust::page_starts_no_editor` |
| AC-18 | `trust::person_trusts` |
| AC-19 | `trust::dialog_shows_every_command` |
| AC-20 | `trust::long_commands_need_a_terminal` |
| AC-21 | `trust::grant_is_needed` |
| AC-22 | `safe_writes::links_are_not_followed`, `safe_writes::records_follow_no_link`, `safe_writes::init_follows_no_link` |
| AC-23 | `seen_reviews::hook_records_the_pack`, `seen_reviews::pack_is_read_where_the_reviewer_read_it` |
| AC-24 | `seen_reviews::close_asks_without_a_seen_review` |
| AC-25 | `answer_permit::question_names_the_ticket` |
| AC-26 | `answer_permit::declining_answer_asks` |
| AC-27 | `answer_permit::closed_ticket_asks` |
| AC-28 | `build_permit::broken_findings_stop_the_build` |
| AC-29 | `build_permit::broken_frame_stops_the_build` |
| AC-30 | `init_process::texts_name_trust_and_seen_reviews` |
| AC-31 | `guard_programs::recursive_copies_judge_each_file`, `guard_programs::recursive_copies_with_unknown_files`, `guard_programs::copies_of_changed_folders`, `guard_programs::copies_of_files_made_by_the_command` |

## Plan

Route: full (tags `security`, `guard`, `interface`, `data`), auto. The build starts when STP-79 is on main and main is
merged into the branch.

1. Reading a command (AC-1, AC-2, AC-3; tests `guard_forms::comments_hide_nothing`, `guard_forms::heredoc_hides_nothing`,
   `guard_forms::ansi_quotes`): RED in `crates/stapel-cli/tests/guard_forms.rs`; GREEN in
   `crates/stapel-core/src/guard.rs`.
2. Redirections (AC-4, AC-5, AC-6; tests `guard_forms::redirections_are_writes`,
   `guard_forms::asked_paths_need_the_edit_tool`, `guard_forms::cd_moves_the_paths`): RED in
   `crates/stapel-cli/tests/guard_forms.rs` and `crates/stapel-cli/tests/hook.rs`; GREEN in
   `crates/stapel-core/src/shell_writes.rs`, `crates/stapel-core/src/lib.rs` and `crates/stapel-core/src/guard.rs`. After
   the GREEN, a coverage commit `step 2 coverage:` adds only `guard_forms::allowed_shell_writes` (AC-7), which passes
   before the code too.
3. Programs that write (AC-8, AC-9, AC-10; tests `guard_programs::programs_are_writes`,
   `guard_programs::folders_with_protected_files`,
   `guard_programs::spec_hashes_are_protected`): RED in
   `crates/stapel-cli/tests/guard_programs.rs`; GREEN in `crates/stapel-core/src/shell_writes.rs` and
   `crates/stapel-core/src/guard.rs`. After the GREEN, a coverage commit `step 3 coverage:` adds only
   `guard_programs::many_paths_are_fast`.
4. The hook entry (AC-12, AC-13; tests `hooks_install::pre_entry_blocks_on_failure`,
   `hooks_install::earlier_pre_entry_is_upgraded`): RED in `crates/stapel-cli/tests/hooks_install.rs`; GREEN in
   `crates/stapel-cli/src/init.rs`.
5. The hook run (AC-11, AC-14; tests `hook_failures::other_shell_tools`, `hook_failures::slow_check_denies`): RED in
   `crates/stapel-cli/tests/hook_failures.rs`; GREEN in `crates/stapel-core/src/guard.rs` and
   `crates/stapel-cli/src/hook.rs`.
6. `stapel trust` (AC-18, AC-19, AC-20, AC-21; tests `trust::person_trusts`, `trust::dialog_shows_every_command`,
   `trust::long_commands_need_a_terminal`, `trust::grant_is_needed`): RED in `crates/stapel-cli/tests/trust.rs`; GREEN in
   `crates/stapel-core/src/trust.rs`, `crates/stapel-core/src/lib.rs`, `crates/stapel-cli/src/trust.rs`,
   `crates/stapel-cli/src/main.rs`, `crates/stapel-core/src/dialog.rs` and `crates/stapel-core/src/guard.rs`.
7. The commands wait (AC-15, AC-16, AC-17; tests `trust::new_waits_for_trust`, `trust::runs_wait_for_trust`,
   `trust::page_starts_no_editor`): RED in `crates/stapel-cli/tests/trust.rs`; GREEN in `crates/stapel-cli/src/new.rs`,
   `crates/stapel-cli/src/check.rs`, `crates/stapel-cli/src/suites.rs`, `crates/stapel-cli/src/pyramid.rs`,
   `crates/stapel-cli/src/precise.rs` and `crates/stapel-cli/src/page.rs`.
8. Links of the packs and pages (AC-22; test `safe_writes::links_are_not_followed`): RED in
   `crates/stapel-cli/tests/safe_writes.rs`; GREEN in `crates/stapel-core/src/safe_write.rs`,
   `crates/stapel-core/src/lib.rs`, `crates/stapel-cli/src/page.rs`, `crates/stapel-cli/src/review.rs`,
   `crates/stapel-cli/src/depends.rs`, `crates/stapel-cli/src/places.rs`, `crates/stapel-cli/src/inbox.rs` and
   `crates/stapel-cli/src/new.rs`.
9. Links of the records and of init (AC-22; tests `safe_writes::records_follow_no_link`,
   `safe_writes::init_follows_no_link`): RED in `crates/stapel-cli/tests/safe_writes.rs`; GREEN in
   `crates/stapel-core/src/state.rs`, `crates/stapel-core/src/journal.rs`, `crates/stapel-core/src/review_block.rs`,
   `crates/stapel-core/src/spec_delta.rs`, `crates/stapel-cli/src/check.rs`, `crates/stapel-cli/src/close.rs`,
   `crates/stapel-cli/src/export.rs`, `crates/stapel-cli/src/pyramid.rs`, `crates/stapel-cli/src/precise.rs`,
   `crates/stapel-cli/src/upkeep.rs`, `crates/stapel-cli/src/tokens.rs`, `crates/stapel-cli/src/index.rs` and
   `crates/stapel-cli/src/init.rs`.
10. Seen reviews (AC-23, AC-24; tests `seen_reviews::hook_records_the_pack`,
   `seen_reviews::close_asks_without_a_seen_review`): RED in `crates/stapel-cli/tests/seen_reviews.rs` and
   `crates/stapel-cli/tests/close_agent.rs`; GREEN in `crates/stapel-core/src/seen.rs`, `crates/stapel-core/src/lib.rs`,
   `crates/stapel-core/src/dialog.rs`, `crates/stapel-cli/src/hook.rs` and `crates/stapel-cli/src/close.rs`.
11. The answer and the permit (AC-25, AC-26, AC-27, AC-28, AC-29; tests `answer_permit::question_names_the_ticket`,
    `answer_permit::declining_answer_asks`, `answer_permit::closed_ticket_asks`,
    `build_permit::broken_findings_stop_the_build`, `build_permit::broken_frame_stops_the_build`): RED in
    `crates/stapel-cli/tests/answer_permit.rs` and `crates/stapel-cli/tests/build_permit.rs`; GREEN in
    `crates/stapel-core/src/dialog.rs`, `crates/stapel-core/src/answer.rs` and `crates/stapel-core/src/stage.rs`.
12. The texts (AC-30; test `init_process::texts_name_trust_and_seen_reviews`): RED in
    `crates/stapel-cli/tests/init_process.rs`; GREEN in `crates/stapel-cli/assets/skill.md`, `docs/install.md` and the
    installed files under `.claude/` that `stapel init` of the branch writes.
13. Many code paths (AC-8, CX1-1; test `guard_programs::many_code_paths_are_fast`): RED in
    `crates/stapel-cli/tests/guard_programs.rs`; GREEN in `crates/stapel-core/src/guard.rs`.
14. The place of a pack (AC-23, CX1-2, CR1-6; test `seen_reviews::pack_is_read_where_the_reviewer_read_it`): RED in
    `crates/stapel-cli/tests/seen_reviews.rs`; GREEN in `crates/stapel-core/src/seen.rs`.
15. Recursive copies (AC-31, CX1-3; test `guard_programs::recursive_copies_judge_each_file`): RED in
    `crates/stapel-cli/tests/guard_programs.rs`; GREEN in `crates/stapel-core/src/shell_writes.rs` and
    `crates/stapel-core/src/guard.rs`.
16. Copies with unknown files (AC-31, CX2-1, CR2-1; test
    `guard_programs::recursive_copies_with_unknown_files`): RED in `crates/stapel-cli/tests/guard_programs.rs`; GREEN in
    `crates/stapel-core/src/guard.rs` and `crates/stapel-core/src/shell_writes.rs`.
17. Copies of changed folders (AC-31, CX3-1, CX3-2; test `guard_programs::copies_of_changed_folders`): RED in
    `crates/stapel-cli/tests/guard_programs.rs`; GREEN in `crates/stapel-core/src/guard.rs` and
    `crates/stapel-core/src/shell_writes.rs`.
18. Files made by the command (AC-31, CX4-3; test `guard_programs::copies_of_files_made_by_the_command`): RED in
    `crates/stapel-cli/tests/guard_programs.rs`; GREEN in `crates/stapel-core/src/guard.rs` and
    `crates/stapel-core/src/shell_writes.rs`.
19. Places of an earlier copy (AC-31, CX5-1; test `guard_programs::copies_of_changed_folders`): RED in
    `crates/stapel-cli/tests/guard_programs.rs`; GREEN in `crates/stapel-core/src/guard.rs`.

## Review

Reviewers: spec review by `stapel-spec-reviewer`, two rounds; criteria review by `stapel-spec-reviewer`, six rounds. Code
review:

| Round | Scope | Reviewers |
|---|---|---|
| 1 | steps 1 to 12, the whole ticket | reviewer, external, drift |
| 2 | steps 13 to 15; the test files that round 1 left out | reviewer, external, drift |
| 3 | step 16 | reviewer, external, drift |
| 4 | step 17 | reviewer, external |
| 5 | step 18, AC-31 | reviewer, external |
| 6 | step 19 | reviewer, external |
| merge | the merge 435193f3 of STP-79 | reviewer |

No round has a HIGH finding. Round 1 found that a command with many files of code started `git` for each path, that a review
pack was looked up in another place than where the reviewer read it, and that `cp -r` over a ticket folder replaced its
journals. Rounds 2 to 5 are all about that `cp -r`: a source that the guard cannot know, and a source that the same command
changes. Round 6 has no HIGH and no MEDIUM finding, and the merge round has no finding.

The person decided two criteria findings on 2026-12-24: the guard judges each file that a recursive `cp` writes (CC1-1), and
this rule is a criterion of its own, AC-31 (CC5-1).

The full check at `12a910d` passes: 19 steps, 1880 tests, 0 failed, the pyramid holds; the tests ran 1186 s.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 1 | 9 | 12 | 0 | defer 1, patch 21 |
| spec-review | 2 | external | 0 | 1 | 5 | 0 | patch 6 |
| code-review | 1 | drift, external, reviewer | 0 | 3 | 20 | 0 | defer 18, patch 5 |
| code-review | 2 | drift, external, reviewer | 0 | 4 | 11 | 0 | defer 5, patch 10 |
| code-review | 3 | drift, external, reviewer | 0 | 3 | 9 | 0 | defer 2, no-change 1, patch 9 |
| code-review | 4 | external, reviewer | 0 | 1 | 6 | 0 | defer 2, patch 5 |
| code-review | 5 | external, reviewer | 0 | 2 | 2 | 0 | patch 4 |
| code-review | 6 | external, reviewer | 0 | 0 | 4 | 0 | defer 1, no-change 1, patch 2 |
| code-review | merge:435193f3 | reviewer | 0 | 0 | 1 | 0 | no-change 1 |
| criteria-review | c-47972d6afc73 | external | 0 | 0 | 1 | 0 | no-change 1 |
| criteria-review | c-5e9e0a4ab2f3 | external | 0 | 0 | 1 | 0 | no-change 1 |
| criteria-review | c-7115f3357279 | external | 0 | 1 | 2 | 0 | no-change 1, patch 2 |
| criteria-review | c-a3ab58ac3545 | external | 0 | 0 | 1 | 0 | no-change 1 |
| criteria-review | c-a6ac76ee4a53 | external | 0 | 1 | 2 | 0 | no-change 2, patch 1 |
| criteria-review | c-a8c75553d960 | external | 0 | 0 | 2 | 0 | no-change 2 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | 12a910d | 2026-12-24T17:31:37Z | cached 18, pass 1 |
| head | pass | 12a910d | 2026-12-24T17:54:07Z | cached 19 |
<!-- stapel:review:end -->

## Summary

The guard, the hooks and the commands that `stapel` starts were reviewed as a whole and repaired (plan item 5.8):

- A comment, a heredoc body and a `$'…'` word hide no later command from the guard.
- A shell write by a redirection or by `cp`, `mv`, `rm`, `tee`, `sed -i` and the other named programs gets the answer of the
  Write tool. A recursive `cp` is judged by each file that it writes.
- A PreToolUse hook that fails or needs more than 8 seconds denies the call. Monitor and PowerShell are judged as Bash.
- `stapel` starts a command of `stapel.toml` in an agent's shell only after the person trusted the commands of this clone.
- `stapel` writes no file of the repository through a symbolic link.
- A close with no dialog needs a reviewer agent that read the pack of each review.
- An answer permits a ledger decision only when its question names the ticket, the label does not decline and the ticket is
  open. Broken findings or a Frame with a missing part give no build permit.

What a person notices: after the merge, `stapel init` runs once in each clone, and one dialog of `stapel trust` comes there. An
agent that writes files through the shell gets more denials.

Known limits. The guard judges no path with a variable, a glob or `~`: `cp -r "$BAK/STP-1" .stapel/tickets` passes (CR3-1). It
does not see what another program writes: `tar -xf x.tar -C .stapel/tickets` passes. The Contract promises neither. The guard
denies some harmless commands: `sudo -E grep rm x`, and a `cp -r` over the top folder when its files are not known or are more
than 2000.

Proposals outside the promise, for the person:

- CR2-7 (MEDIUM): judge the files of a folder that `mv` moves into a ticket folder, as for `cp -r`.
- SR1-19: expand globs in the guard, so that `rm .stapel/tickets/*/state.json` is judged.
- CX1-13: read `pushd` and `popd` as `cd`.

Decisions of the agent, for the person to overrule: all are in Decisions with the mark `agent`. The one of the build: when the
guard cannot know the files of a recursive copy, it denies the copy only over a folder with protected files.

Deferred, all LOW:

- Rare forms that pass: CR1-1 and CX1-6 (`ln` with one operand), CR3-3 (a shortened long option), CX1-4, CX1-5 and CX4-1 (nested
  scripts), CX1-11 (`\cX`), CR4-2 (another case of letters), CX6-1 (`cp --parents` after `cd -`).
- Only more denials or dialogs, or another text: CR1-2, CX1-7, CR1-3, CX1-10, CX1-14, CR2-6, CR3-4.
- Tests to add: CR1-4 and CX1-15 (trust after a wait), CR2-3 and DR2-1 (many paths with a stop), CX2-5 (two roots in one
  command).
- Accepted: CR1-5 and CX1-8 (a link made between check and write), CR1-7 (files of the git folder), CX1-9 (the hand permit),
  DR1-1 (a review round started again under the same number).

Measures: 19 steps; 12 were planned and 7 came from code review. Six code review rounds against 3 in STP-79. `ticket.md` has
about 65 KB against 50 KB. The wall time is about 24 h against 8 h, with 6 returns of the person in each. The builder used
490 000 output tokens against 388 000. The change has about 2500 source and 3900 test lines; the Frame estimated 700 and 1100.
What did not improve: steps 15 to 19 repaired one command, `cp -r`, five times. The
spec named `cp` but not a copy of a folder, and each repair was tested only with the case of its finding. A guard ticket needs
a table of the forms of each command (source, target, options, earlier writes) before the first step.
