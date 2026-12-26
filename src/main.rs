use shitlint_cli::Command;
use std::process::ExitCode;

fn main() -> ExitCode {
    let command = Command::from_args();
    let engine = shitlint_rules::engine();
    let result = match command {
        Command::Check { paths } => return shitlint_cli::check(&engine, paths),
        Command::Lsp => shitlint_lsp::serve(engine),
        Command::Mcp => shitlint_mcp::serve(engine),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            2.into()
        }
    }
}
