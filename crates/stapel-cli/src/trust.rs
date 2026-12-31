//! `stapel trust [--grant TOKEN]` (STP-80 AC-18 to AC-21): the person trusts the Commands of
//! `.stapel/stapel.toml` for this clone; an agent needs the grant of a permission dialog.

use crate::fail::Fail;

/// The refusal in an agent's shell without a grant.
const AGENT_SHELL_TRUST: &str = "only a person trusts the commands of .stapel/stapel.toml: this \
     shell belongs to an agent (CLAUDECODE or CLAUDE_CODE_ENTRYPOINT is set); run the command as \
     one plain command so that Claude Code shows the permission dialog, or run it in your own \
     terminal";

/// The text of a grant that matches no dialog of `stapel trust`.
const MISMATCH_TRUST: &str = "the grant does not match: the commands of .stapel/stapel.toml or the \
     stapel build changed since the dialog, or the grant was used already; ask the agent to run \
     stapel trust again";

/// Trust the commands of `.stapel/stapel.toml` for this clone; an agent needs the permission dialog.
#[derive(clap::Args)]
pub struct Args {
    /// One-time grant from the permission dialog; set by the guard, never by hand.
    #[arg(long, hide = true)]
    grant: Option<String>,
}

/// Runs `stapel trust`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> std::process::ExitCode {
    let Args { grant } = args;
    crate::fail::finish(run(grant.as_deref()))
}

pub fn run(grant: Option<&str>) -> Result<(), Fail> {
    let agent = stapel_core::identity::in_agent_shell();
    if agent && grant.is_none() {
        return Err(Fail::failed(AGENT_SHELL_TRUST));
    }
    let (root, config) = crate::repo::open().map_err(Fail::failed)?;
    let commands = stapel_core::trust::commands(&config);
    if agent {
        if let Some(token) = grant {
            stapel_core::grant::consume_with(
                &root,
                token,
                &stapel_core::trust::facts(&commands),
                MISMATCH_TRUST,
            )
            .map_err(Fail::failed)?;
        }
    }
    if commands.is_empty() {
        say!("nothing to trust");
        return Ok(());
    }
    for line in stapel_core::trust::shown(&commands) {
        say!("{line}");
    }
    stapel_core::trust::trust(&root, &commands).map_err(Fail::failed)?;
    say!("trusted: {} commands", commands.len());
    Ok(())
}
