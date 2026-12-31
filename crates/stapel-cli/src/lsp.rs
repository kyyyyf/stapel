//! `stapel lsp`: the language server for an editor.

use std::process::ExitCode;

/// Run the language server for an editor on standard input and output.
#[derive(clap::Args)]
pub struct Args;

/// Runs `stapel lsp`.
pub fn command(_args: Args) -> ExitCode {
    ExitCode::from(stapel_lsp::run() as u8)
}
