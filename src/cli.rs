use crate::input::{read_text, visit_files};
use std::{ffi::OsString, io, path::Path, process::ExitCode};

pub fn check(paths: Vec<OsString>) -> ExitCode {
    let mut status = 0;
    let mut report = |result: Result<(&Path, String), String>| match result {
        Ok((path, text)) => status = status.max(render(path, &text)),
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

fn render(path: &Path, text: &str) -> u8 {
    let path = path.display();
    let diagnostics = shitlint_engine::lint(text);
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
