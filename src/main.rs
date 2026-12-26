use std::env;
use std::process::ExitCode;

const USAGE: &str = "Usage:
  shitlint check <paths...>  Check files and directories. Use - for standard input.
  shitlint lsp               Run the language server over standard input and output.
  shitlint mcp               Run the MCP server over standard input and output.";

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let command = args.next();
    let paths: Vec<_> = args.collect();
    let engine = shitlint_rules::engine();
    let result = match command.as_deref().and_then(|arg| arg.to_str()) {
        Some("check") if !paths.is_empty() && paths.iter().filter(|p| *p == "-").count() <= 1 => {
            return shitlint_cli::check(&engine, paths);
        }
        Some("lsp") if paths.is_empty() => shitlint_lsp::serve(engine),
        Some("mcp") if paths.is_empty() => shitlint_mcp::serve(engine),
        Some("--help" | "-h") => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return 2.into();
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            2.into()
        }
    }
}
