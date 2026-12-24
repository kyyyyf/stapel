# Install stapel

`stapel init` writes the CI workflow `.github/workflows/stapel-check.yml`. The workflow installs `stapel`
with `cargo install --git https://github.com/kyyyyf/stapel --rev <commit> --locked stapel-cli`, where
`<commit>` is the git commit the running binary was built from. So the binary must know its build commit:
`stapel --version` prints it, and `stapel init` writes no workflow without it.

Install from a clean checkout of this repository with this command:

```sh
STAPEL_BUILD_COMMIT="$(git rev-parse HEAD)$(test -z "$(git status --porcelain)" || echo -dirty)" cargo install --path crates/stapel-cli --locked
```

- `git rev-parse HEAD` gives the full commit id (64 hex digits in a SHA-256 repository).
- `git status --porcelain` prints a line for any change, untracked files included. The command then adds
  `-dirty`, and `stapel init` writes no workflow from a dirty build, because CI cannot fetch that tree.
- Commit and push the change before you install, so that the commit is on `github.com/kyyyyf/stapel`.

## Your own install command

A project may set its own install command in `.stapel/stapel.toml`: the table `[ci]` with the key `install`,
one non-empty line of shell. `stapel init` then puts this line in the step `Install stapel` of every
workflow it writes (check, push, release and schedule) in place of the pinned `cargo install`. The workflows
name no commit, so the build commit above is not needed, and `stapel init` writes them also from a binary
with no build commit or a dirty one. After you add, change or remove `install`, run `stapel init` again to
rewrite the workflows.

The key `check_install` beside `install` gives the check workflow a command of its own, under the same rules; the
push, release and schedule workflows keep `install`. Use it when `install` builds `stapel` from the checked-out
code: the check of a ticket branch then runs a `stapel` that the branch did not change, for example the one of
`main`. `check_install` needs `install`. Its limit: that `stapel` does not know what the branch adds. The check of
a ticket that changes the format of `stapel.toml`, or that needs its own new `stapel`, fails until the change is on
`main`.

## After an update

Run `stapel init` once after you install a build that holds the new hook entry. In a clone whose
`.stapel/stapel.toml` holds commands, run `stapel trust` once; the permission dialog shows the commands, and
changed commands ask again. A linked `.stapel/scratch` or `.claude` must become a folder.
