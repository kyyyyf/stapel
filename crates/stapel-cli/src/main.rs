#[macro_use]
mod out;
mod before;
mod brief;
mod build_commit;
mod cargo;
mod check;
mod check_run;
mod close;
mod depends;
mod export;
mod fail;
mod findings;
mod grammar;
mod index;
mod hook;
mod inbox;
mod init;
mod ledger;
mod libtest_output;
mod lint;
mod new;
mod next;
mod ok;
mod page;
mod places;
mod places_block;
mod plan_kinds;
mod repo;
mod review;
mod spec_check;
mod status;
mod suites;
#[cfg(test)]
mod table_props;
mod token_records;
mod precise;
mod pyramid;
mod test_kinds;
mod tokens;
mod trust;
mod unnamed;
mod upkeep;

use clap::{Parser, Subcommand};
use std::process::ExitCode;

/// Carries a development ticket from description to merge.
#[derive(Parser)]
#[command(name = "stapel", version = build_commit::version_text())]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Prepare this repository: create .stapel/ and install Claude Code hooks.
    Init {
        /// Ticket key prefix, 2 to 8 uppercase Latin letters (STP gives STP-1, STP-2, ...).
        /// Asked interactively when omitted.
        #[arg(long)]
        prefix: Option<String>,
        /// Keep the process files out of the shared history (first run only).
        #[arg(long)]
        local: bool,
    },
    /// Create a ticket: a folder with ticket.md and state.json.
    New {
        /// The ticket title.
        title: String,
        /// Link to the ticket in an external tracker.
        #[arg(long)]
        tracker: Option<String>,
    },
    /// Confirm a section, `stapel ok [KEY] <section>`, or every waiting section, `stapel ok KEY`.
    /// Only a person confirms.
    Ok {
        /// One argument: a section id, else a ticket key. Two: the ticket key and the section id.
        #[arg(num_args = 1..=2, required = true, value_names = ["KEY", "SECTION"])]
        args: Vec<String>,
        /// One-time grant from the permission dialog; set by the guard, never by hand.
        #[arg(long, hide = true)]
        grant: Option<String>,
    },
    /// Write the page of the waiting sections of a ticket to `.stapel/tickets/<KEY>/page.md`.
    Page {
        /// The ticket key; without it, the only open ticket.
        key: Option<String>,
    },
    /// Show whose decision a ticket waits for and which confirmations went stale.
    Status {
        /// The ticket key; without it, the only open ticket.
        key: Option<String>,
    },
    /// Trust the commands of `.stapel/stapel.toml` for this clone; an agent needs the permission dialog.
    Trust {
        /// One-time grant from the permission dialog; set by the guard, never by hand.
        #[arg(long, hide = true)]
        grant: Option<String>,
    },
    /// Name the next action of a ticket from the facts on disk. Writes nothing.
    Next {
        /// The ticket key; without it, the only open ticket.
        key: Option<String>,
        /// Print the action as one JSON line.
        #[arg(long)]
        json: bool,
    },
    /// Write `.stapel/inbox.md`: the decisions that wait for the person.
    Inbox,
    Answer(findings::AnswerArgs),
    /// Print the brief of one Plan step to a builder. Writes nothing.
    Brief {
        /// The ticket key.
        key: String,
        /// The Plan step, such as `2` or `2c`.
        step: String,
    },
    /// Write the places a ticket changes and their blast radius into the Frame.
    Places {
        /// The ticket key.
        key: String,
        /// The paths the ticket changes, from the current folder; a path that starts with `-` needs `--`.
        #[arg(required = true, value_name = "PATH")]
        paths: Vec<String>,
    },
    /// Write the dependency review pack of a ticket against each earlier parallel ticket.
    Depends {
        /// The ticket key; without it, the branch ticket.
        key: Option<String>,
    },
    /// Write the branch `export/<KEY>`: the ticket's commits without the process files.
    Export {
        /// The ticket key; without it, the current branch.
        #[arg(allow_hyphen_values = true)]
        key: Option<String>,
        /// The ref the commits are taken onto.
        #[arg(long, allow_hyphen_values = true)]
        onto: Option<String>,
    },
    /// Close a ticket: its confirmations stop permitting code writes. Only a person closes.
    Close {
        /// The ticket key; without it, the only open ticket.
        key: Option<String>,
        /// Why the ticket is done.
        #[arg(long)]
        reason: String,
        /// One-time grant from the permission dialog; set by the guard, never by hand.
        #[arg(long, hide = true)]
        grant: Option<String>,
    },
    Tokens(tokens::Args),
    /// Check that every step's tests failed at its RED commit and pass at its GREEN commit and HEAD.
    Check {
        /// The ticket key; without it, the only open ticket.
        key: Option<String>,
        /// Print the steps, their commits and their tests without running anything.
        #[arg(long)]
        list: bool,
        /// Print the outcomes history alone gives, without cargo; other steps read `needs-run`.
        #[arg(long, conflicts_with = "list")]
        history: bool,
        /// How much to run: steps, head or full; the flag wins over `[check] level`.
        #[arg(long)]
        level: Option<String>,
    },
    /// Report the tests a ticket names that do not exist and the step tests no ticket names.
    Lint {
        /// The ticket key; without it, the branch ticket or the only open ticket.
        key: Option<String>,
    },
    /// Run `cargo` under the machine-wide cargo lock; agents run cargo only this way.
    Cargo {
        /// The arguments of `cargo`, passed as given.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
        args: Vec<String>,
    },
    Grammar(grammar::Args),
    Index(index::Args),
    Pyramid(pyramid::Args),
    Q(index::QueryArgs),
    /// Run the language server for an editor on standard input and output.
    Lsp,
    /// Run the member tests of a named suite of `.stapel/stapel.toml` (`[suites.<name>]`).
    Suite {
        /// One of `ticket`, `push`, `release`, `schedule`.
        name: String,
    },
    Findings(findings::Args),
    Review(review::Args),
    Ledger(ledger::Args),
    Hook(hook::Args),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Init { prefix, local } => return fail::finish(init::run(prefix, local)),
        Command::New { title, tracker } => {
            return fail::finish(new::run(&title, tracker.as_deref()));
        }
        Command::Tokens(args) => return tokens::command(args),
        Command::Close { key, reason, grant } => {
            if let Some(refusal) = fail::branch_refusal(key.as_deref(), false) {
                return refusal;
            }
            close::run(key.as_deref(), &reason, grant.as_deref())
        }
        Command::Ok { args, grant } => {
            let first = args.first().map(String::as_str);
            if let Some(refusal) = fail::branch_refusal(first, args.len() == 1) {
                return refusal;
            }
            match args.as_slice() {
                [arg] => ok::run_one(arg, grant.as_deref()),
                [key, section] => ok::run(Some(key), section, grant.as_deref()),
                _ => unreachable!("clap limits the arguments"),
            }
        }
        Command::Page { key } => {
            if let Some(refusal) = fail::branch_refusal(key.as_deref(), false) {
                return refusal;
            }
            page::run(key.as_deref())
        }
        Command::Findings(args) => return findings::command(args),
        Command::Review(args) => return review::command(args),
        Command::Ledger(args) => return ledger::command(args),
        Command::Hook(args) => return hook::command(args),
        Command::Check {
            key,
            list,
            history,
            level,
        } => {
            return check::run(key.as_deref(), list, history, level.as_deref());
        }
        Command::Export { key, onto } => {
            return fail::finish(export::run(key.as_deref(), onto.as_deref()));
        }
        Command::Lint { key } => return lint::run(key.as_deref()),
        Command::Cargo { args } => return cargo::run(&args),
        Command::Grammar(args) => return grammar::command(args),
        Command::Index(args) => return index::command(args),
        Command::Pyramid(args) => return pyramid::command(args),
        Command::Q(args) => return index::query_command(args),
        Command::Suite { name } => return fail::finish(suites::run(&name)),
        Command::Lsp => return ExitCode::from(stapel_lsp::run() as u8),
        Command::Brief { key, step } => return fail::finish(brief::run(&key, &step)),
        Command::Places { key, paths } => return fail::finish(places::run(&key, &paths)),
        Command::Depends { key } => return fail::finish(depends::run(key.as_deref())),
        Command::Inbox => return fail::finish(inbox::run()),
        Command::Answer(args) => return findings::answer_command(args),
        Command::Next { key, json } => return fail::finish(next::run(key.as_deref(), json)),
        Command::Trust { grant } => return fail::finish(trust::run(grant.as_deref())),
        Command::Status { key } => match status::run(key.as_deref()) {
            Ok(code) => return code,
            Err(message) => Err(message),
        },
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            warn!("stapel: {message}");
            ExitCode::FAILURE
        }
    }
}
