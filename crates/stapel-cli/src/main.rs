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
mod lsp;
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
    Init(init::Args),
    New(new::Args),
    Ok(ok::Args),
    Page(page::Args),
    Status(status::Args),
    Trust(trust::Args),
    Next(next::Args),
    Inbox(inbox::Args),
    Answer(findings::AnswerArgs),
    Brief(brief::Args),
    Places(places::Args),
    Depends(depends::Args),
    Export(export::Args),
    Close(close::Args),
    Tokens(tokens::Args),
    Check(check::Args),
    Lint(lint::Args),
    Cargo(cargo::Args),
    Grammar(grammar::Args),
    Index(index::Args),
    Pyramid(pyramid::Args),
    Q(index::QueryArgs),
    Lsp(lsp::Args),
    Suite(suites::Args),
    Findings(findings::Args),
    Review(review::Args),
    Ledger(ledger::Args),
    Hook(hook::Args),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Init(args) => init::command(args),
        Command::New(args) => new::command(args),
        Command::Tokens(args) => tokens::command(args),
        Command::Close(args) => close::command(args),
        Command::Ok(args) => ok::command(args),
        Command::Page(args) => page::command(args),
        Command::Findings(args) => findings::command(args),
        Command::Review(args) => review::command(args),
        Command::Ledger(args) => ledger::command(args),
        Command::Hook(args) => hook::command(args),
        Command::Check(args) => check::command(args),
        Command::Export(args) => export::command(args),
        Command::Lint(args) => lint::command(args),
        Command::Cargo(args) => cargo::command(args),
        Command::Grammar(args) => grammar::command(args),
        Command::Index(args) => index::command(args),
        Command::Pyramid(args) => pyramid::command(args),
        Command::Q(args) => index::query_command(args),
        Command::Suite(args) => suites::command(args),
        Command::Lsp(args) => lsp::command(args),
        Command::Brief(args) => brief::command(args),
        Command::Places(args) => places::command(args),
        Command::Depends(args) => depends::command(args),
        Command::Inbox(args) => inbox::command(args),
        Command::Answer(args) => findings::answer_command(args),
        Command::Next(args) => next::command(args),
        Command::Trust(args) => trust::command(args),
        Command::Status(args) => status::command(args),
    }
}
