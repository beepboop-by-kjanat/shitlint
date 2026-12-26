use shitlint_engine::LineEnding;
use shitlint_engine::Rule;

fn name(ending: LineEnding) -> &'static str {
    match ending {
        LineEnding::Lf => "LF",
        LineEnding::CrLf => "CRLF",
        LineEnding::Cr => "CR",
    }
}

pub fn rule() -> Rule {
    Rule::new("mixed-line-endings", |document, reporter| {
        let Some(expected) = document.line(0).and_then(|line| line.ending) else {
            return;
        };
        for line in document.lines().skip(1) {
            if let Some(actual) = line.ending
                && actual != expected
            {
                let start = line.offset + line.body.len();
                let width = if actual == LineEnding::CrLf { 2 } else { 1 };
                reporter
                    .report(
                        start..start + width,
                        format!("Replace {} with {}.", name(actual), name(expected)),
                    )
                    .expect("The span covers a complete line ending");
            }
        }
    })
}
