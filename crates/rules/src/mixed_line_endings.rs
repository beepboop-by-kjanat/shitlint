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
        let Some(expected) = document.line(0).and_then(|line| line.ending()) else {
            return;
        };
        for line in document.lines().skip(1) {
            if let Some(actual) = line.ending()
                && actual != expected
            {
                reporter
                    .report_replacement(
                        line.ending_range(),
                        format!("Replace {} with {}.", name(actual), name(expected)),
                        expected.as_str(),
                    )
                    .expect("The span covers a complete line ending");
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::rule;
    use crate::lint;

    #[test]
    fn accepts_valid_text() {
        for text in ["", "x", "\n", "a\rb\r", "a\r\nb\r\n"] {
            assert!(lint(rule(), text).is_empty());
        }
    }

    #[test]
    fn reports_exact_byte_ranges() {
        let findings = lint(rule(), "😀\r\né\na\rb\r\nend");
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].bytes(), 8..9);
        assert_eq!(findings[0].message(), "Replace LF with CRLF.");
        assert_eq!(findings[1].bytes(), 10..11);
        assert_eq!(findings[1].message(), "Replace CR with CRLF.");
        let crlf = lint(rule(), "\n\r\n");
        assert_eq!(crlf[0].bytes(), 1..3);
    }
}
