use shitlint_engine::Diagnostic;
use std::io;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Clean,
    Findings,
    Error,
}

impl From<Status> for ExitCode {
    fn from(status: Status) -> Self {
        match status {
            Status::Clean => Self::SUCCESS,
            Status::Findings => Self::FAILURE,
            Status::Error => Self::from(2),
        }
    }
}

pub(crate) fn report(
    output: impl Write,
    mut errors: impl Write,
    result: Result<(&Path, Vec<Diagnostic>), String>,
) -> Status {
    let error = match result {
        Ok((_, diagnostics)) if diagnostics.is_empty() => return Status::Clean,
        Ok((path, diagnostics)) => match render(output, path, &diagnostics) {
            Ok(()) => return Status::Findings,
            Err(error) => error.to_string(),
        },
        Err(error) => error,
    };
    let _ = writeln!(errors, "{error}");
    Status::Error
}

fn render(mut output: impl Write, path: &Path, diagnostics: &[Diagnostic]) -> io::Result<()> {
    let path = path.display();
    for diagnostic in diagnostics {
        let start = diagnostic.range().start;
        writeln!(
            output,
            "{path}:{}:{}: {}: {}",
            start.line() + 1,
            start.column() + 1,
            diagnostic.rule(),
            diagnostic.message()
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shitlint_engine::Document;
    use shitlint_engine::Engine;
    use shitlint_engine::Rule;
    use shitlint_engine::Source;

    fn diagnostics() -> Vec<Diagnostic> {
        let engine = Engine::new([Rule::new("example", |_, reporter| {
            reporter.report(4..5, "Remove space.").unwrap()
        })])
        .unwrap();
        engine.lint(&Document::new(Source::Anonymous, "😀 "))
    }

    #[test]
    fn renders_one_based_unicode_columns() {
        let diagnostics = diagnostics();
        let mut output = Vec::new();
        render(&mut output, Path::new("-"), &diagnostics).unwrap();
        assert_eq!(output, b"-:1:2: example: Remove space.\n");
    }

    #[test]
    fn reports_output_errors_without_panicking() {
        let mut errors = Vec::new();
        let result = Ok((Path::new("-"), diagnostics()));
        assert_eq!(report(&mut [][..], &mut errors, result), Status::Error);
        assert!(!errors.is_empty());
        assert_eq!(
            report(io::sink(), &mut [][..], Err("missing".into())),
            Status::Error
        );
    }
}
