mod command;
pub use command::Command;

use shitlint_engine::Document;
use shitlint_engine::Engine;
use shitlint_engine::Source;
use shitlint_files::read_text;
use shitlint_files::visit_files;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::ExitCode;

pub fn check(engine: &Engine, paths: Vec<OsString>) -> ExitCode {
    let mut status = 0;
    let mut report = |result: Result<(&Path, String), String>| match result {
        Ok((path, text)) => status = status.max(render(engine, path, &text)),
        Err(error) => {
            eprintln!("{error}");
            status = 2;
        }
    };
    for path in paths {
        if path == "-" {
            report(
                read_text(io::stdin().lock())
                    .map(|text| (Path::new("-"), text))
                    .map_err(|error| format!("-: {error}")),
            );
        } else {
            visit_files(Path::new(&path), &mut report);
        }
    }
    status.into()
}

fn render(engine: &Engine, path: &Path, text: &str) -> u8 {
    let source = if path == Path::new("-") {
        Source::Anonymous
    } else {
        Source::Path(path)
    };
    let diagnostics = engine.lint(&Document::new(source, text));
    let path = path.display();
    for diagnostic in &diagnostics {
        let start = diagnostic.range.start;
        println!(
            "{path}:{}:{}: {}: {}",
            start.line + 1,
            start.column + 1,
            diagnostic.rule,
            diagnostic.message
        );
    }
    u8::from(!diagnostics.is_empty())
}
