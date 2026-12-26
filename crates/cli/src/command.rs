use clap::CommandFactory;
use clap::Parser;
use clap::error::ErrorKind;
use std::ffi::OsString;

#[derive(Parser)]
#[command(
    name = "shitlint",
    version,
    about = "Lint text files from the command line, an editor or an MCP client.",
    after_help = "Try 'shitlint check .' to check the current directory."
)]
pub enum Command {
    #[command(
        about = "Check files, directories or standard input.",
        after_help = "Examples:
  shitlint check README.md src
  shitlint check - < README.md
  shitlint check -- -notes.txt

Exit codes:
  0  All files passed.
  1  The linter found issues.
  2  An argument or input error occurred."
    )]
    Check {
        #[arg(
            required = true,
            value_name = "PATH",
            help = "File or directory to check recursively. Use '-' once to read standard input."
        )]
        paths: Vec<OsString>,
    },
    #[command(
        about = "Fix files in place or write corrected standard input to stdout.",
        after_help = "Examples:
  shitlint fix README.md src
  shitlint fix - < README.md

Exit codes:
  0  No findings remain.
  1  Some findings remain.
  2  An argument, input or output error occurred."
    )]
    Fix {
        #[arg(
            required = true,
            value_name = "PATH",
            help = "File or directory to update. Use '-' alone for standard input."
        )]
        paths: Vec<OsString>,
    },
    #[command(
        about = "Run the language server over standard input and output.",
        after_help = "Configure your editor to launch 'shitlint lsp' for live diagnostics."
    )]
    Lsp,
    #[command(
        about = "Run the MCP server over standard input and output.",
        after_help = "Configure your MCP client to launch 'shitlint mcp' in the project directory.
Use lint_text for text or lint_file for paths relative to the working directory.
Use fix_text to get corrected text."
    )]
    Mcp,
}

impl Command {
    pub fn from_args() -> Self {
        let command = Self::parse();
        if let Self::Check { paths } = &command
            && paths.iter().filter(|path| *path == "-").count() > 1
        {
            let mut app = Self::command();
            app.build();
            app.find_subcommand_mut("check")
                .expect("The Check variant defines this command")
                .error(
                    ErrorKind::ArgumentConflict,
                    "Use '-' only once to read standard input. Use './-' for a file named '-'.",
                )
                .exit();
        }
        command
    }
}
