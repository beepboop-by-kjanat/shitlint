use shitlint_cli::Command;
use shitlint_cli::Status;
use std::process::ExitCode;

fn main() -> ExitCode {
    let command = Command::from_args();
    let engine = shitlint_rules::engine();
    let result = match command {
        Command::Check { paths } => return shitlint_cli::check(&engine, paths).into(),
        Command::Fix { paths } => return shitlint_cli::fix(&engine, paths).into(),
        Command::Lsp => shitlint_lsp::serve(engine),
        Command::Mcp => shitlint_mcp::serve(engine),
    };
    match result {
        Ok(()) => Status::Clean.into(),
        Err(error) => {
            eprintln!("{error}");
            Status::Error.into()
        }
    }
}
