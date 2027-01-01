# Report STP-90

## Decisions

- 2027-01-01: Decision (agent): the trial ran on small new repositories (Design, Facts). `GIT_DIR` alone is a defect too: the check passes and leaves `HEAD` detached.
- 2027-01-01: Decision (agent): `stapel new` stays out. The trial showed no change of the repository with `GIT_DIR`, with `GIT_WORK_TREE` beside it, or with `GIT_INDEX_FILE`.
- 2027-01-01: Decision (agent): the check drops the variables and does not refuse. A git hook sets some of them by itself, and the folder already names the repository.
- 2027-01-01: Decision (agent): no message. In a hook the line would come at each run, and nobody has to act on it.
- 2027-01-01: Assumption (agent): `GIT_COMMON_DIR` is dropped although the trial showed no damage with the right folder in it; with another repository in it the check would read foreign commits.
- 2027-01-01: Decision (agent): `core.worktree` through `GIT_CONFIG_COUNT` stays not promised. In the trial it named the real worktree, and the check passed with no damage, because the check copy is a linked worktree.
- 2027-01-01: Decision (agent): a repository that git finds only through `GIT_DIR` is refused from now on. Until now the check of such a repository moved its `HEAD` or cleaned its files.
- 2027-01-01: Decision (agent): after code review round 1 a step 2 with tests only closes the gaps: the refusal in `pre-commit`, and a stricter look at the git folder and the ticket folder (AC-9, AC-10).
- 2027-01-01: Decision (agent): when the folder with no `.git` lies inside another repository, that one is the repository of the folder, as for every git command; AC-7 says so.

## Spec changes

```diff
- | AC-7 | IF git finds the repository only through `GIT_DIR` THEN `stapel check` exits 2, its message holds `not a git repository`, and nothing changes. | `check_git_variables::only_through_git_dir` |
+ | AC-7 | IF git finds the repository only through `GIT_DIR` and no folder above is one THEN `stapel check` exits 2, its message holds `not a git repository`, and nothing changes. | `check_git_variables::only_through_git_dir` |
+ | AC-9 | IF a `pre-commit` hook starts `stapel check` while a tracked file is staged or changed THEN the check exits 2, its message holds `uncommitted changes`, and the State of the repository stays as it was. | `check_git_variables::refused_in_pre_commit` |
+ | AC-10 | WHEN all four Repository variables name the repository THE `stapel check` with each of its options leaves every branch, the settings and the list of worktrees in the git folder, and the files of the ticket folder, as they were, apart from the records of a check. | `check_git_variables::git_folder_and_ticket_stay` |
- - **Promised:** item 1 by AC-1, AC-3, AC-4, AC-6, AC-7 and AC-8; item 2 by AC-2, AC-3, AC-6 and AC-8; item 3 by AC-5.
+ - **Promised:** item 1 by AC-1, AC-3, AC-4, AC-6, AC-7 and AC-8; item 2 by AC-2, AC-3, AC-6, AC-8 and AC-10; item 3 by AC-5 and AC-9.
```

## Deferred findings

- R1-1 LOW inside: The test helpers strip inherited GIT_ variables only for the `stapel` process. `git_in`, `git_repo`, `commit` and `state()` in `check_git_variables.rs`, and `run_hook`, do not strip them (`run_hook` only removes the STAPEL and Claude variables). If `cargo test` runs inside a git hook or a shell with GIT_DIR exported, these fixture commands act on the wrong repository. Case: a pre-push hook that runs the tests, with GIT_DIR set by git. The Test plan (SR1-9 patch) says the helper removes the GIT_ variables of the test process, but only `stapel()` does.
- X1-4 LOW inside: The triage note of SR1-9 says 'the helper removes the GIT_ variables of the test process'. Only the `stapel` helper of check_git_variables.rs does that. `common::git_repo`, `git_config`, `git_in`, `commit`, `state()` and the git of `run_hook` all pass on the GIT_ variables of the test process. Case: `cargo test --test check_git_variables` run from a shell or a hook with GIT_DIR exported. Then `git_in(repo, [symbolic-ref, HEAD, refs/heads/master])` and the commits of the fixture act on the developer's repository. The common helpers did this before; the new tests add many more such calls.
- D2-1 LOW inside: AC-9 says the State of the repository stays as it was. `refused_in_pre_commit` compares the hook's `before` and `after` files. The hook script runs `git ls-files --stage` under the hook's own GIT_INDEX_FILE (the temporary index of `git commit -a`, or .git/index). So in the `-a` cases the index entries of .git/index are never compared. If the check wrote to .git/index, the test would pass. The files, HEAD and refs are compared, so the risk is small.
- R2-1 LOW inside: R1-3 is patched with the note 'AC-10 compares the loose refs'. `only_through_git_dir` is unchanged and still compares only `packed-refs`, `HEAD`, the index and the files of the moved git folder. `git_folder_and_ticket_stay` reads loose refs, but only in a successful run. A refusal run has no loose-ref assertion. The risk is small, because the refusal exits before any write.
- R2-2 LOW inside: `refused_in_pre_commit` cannot fail because of the new handling of `GIT_INDEX_FILE`. All four cases (staged, `-a`, main, linked) change a tracked file in the work tree, so the file differs from HEAD in the work tree whatever index the check reads. A wrong change that made the check read the wrong index still gives exit 2 with `uncommitted changes`. The case 'staged in the index, work tree equal to HEAD' is not covered. X1-1 named that concern for `git commit -a`, where git passes a temporary index. The test is therefore a regression guard for the refusal text, not a test of the index view.
- X2-1 LOW inside: The patch of R1-3 ('AC-10 compares the loose refs') does not close R1-3. `git_folder_and_ticket_stay` reads the refs of a normal repository. `only_through_git_dir`, the test that R1-3 is about, is unchanged: it still compares only `gitdir/packed-refs`, which is empty in a fresh repository. Case: a regression that runs `git update-ref refs/heads/master <other>` in the git folder named only by GIT_DIR, before it refuses, still passes `only_through_git_dir`.
- X2-2 LOW inside: X1-3 is closed only for the case of AC-10 (all four variables naming the own repository). The two other parts stay. (b) `another_repository` still leaves out all of `.git` of the other repository. If GIT_COMMON_DIR were no longer dropped, `git worktree add` could register a check copy in `other/.git/worktrees` or change `other/.git/config`, and that test would not see it; only the golden of `git_calls` would fail. (d) In `empty_or_missing` the main State is still taken after the check on both sides of `assert_state` (line 366), so that half cannot fail. It is harmless only because top == main there.
- X2-3 LOW inside: The module comment of `crates/stapel-cli/tests/check_git_variables.rs` still says 'STP-90 AC-1 to AC-8', but the file now holds the tests of AC-9 and AC-10 too.
