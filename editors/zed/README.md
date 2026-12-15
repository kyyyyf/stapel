# stapel for Zed

This extension only starts `stapel lsp` for Markdown. It finds `stapel` on `PATH`; when there is none, Zed shows
`stapel not found on PATH`. The extension is outside the cargo workspace of the repository.

## Install as a dev extension

1. Put `stapel` on `PATH` (`cargo install --path crates/stapel-cli`).
2. Install Rust with `rustup`; Zed builds the extension to wasm.
3. In Zed run `zed: install dev extension` and choose the folder `editors/zed` of a checkout that stays, such as the main checkout. Do not choose
   a worktree: the link breaks when the worktree is removed.
4. Open a ticket of a stapel repository and a `ticket.md` or `page.md`; the code actions show the buttons.

## Open the page

`stapel page KEY` opens `page.md` in the editor when `.stapel/stapel.toml` sets `[editor] open`, a command with the
placeholder `{path}`, for example `open = "open -a Zed {path}"`. The command runs with no shell and without waiting
for the editor. Without `[editor]` the command only prints the path.

The highlights of waiting sections and changed lines are Warning diagnostics, which Zed shows with its default
settings.

The wasm build and the lock file stay out of git (`editors/zed/target`, `editors/zed/Cargo.lock`).
