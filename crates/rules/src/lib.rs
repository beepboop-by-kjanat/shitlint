mod missing_final_newline;
mod mixed_line_endings;
mod trailing_whitespace;

use shitlint_engine::Engine;
use shitlint_engine::Rule;

pub fn builtins() -> Vec<Rule> {
    vec![
        trailing_whitespace::rule(),
        mixed_line_endings::rule(),
        missing_final_newline::rule(),
    ]
}

pub fn engine() -> Engine {
    Engine::new(builtins()).expect("Built-in rules require unique IDs")
}

#[cfg(test)]
mod tests {
    use super::*;
    use shitlint_engine::Diagnostic;
    use shitlint_engine::Document;
    use shitlint_engine::Position;
    use shitlint_engine::Source;

    fn lint(text: &str) -> Vec<Diagnostic> {
        engine().lint(&Document::new(Source::Anonymous, text))
    }

    #[test]
    fn accepts_empty_and_consistent_text() {
        for text in ["", "\n", "a\rb\r", "a\r\nb\r\n", "a b\nx\ty\n"] {
            assert_eq!(lint(text), []);
        }
    }

    #[test]
    fn reports_exact_unicode_and_newline_ranges_in_source_order() {
        let text = "😀 \t\r\né\na\rb\r\nend ";
        let findings = lint(text);
        assert_eq!(
            findings[0].range.start,
            Position {
                byte: 4,
                line: 0,
                column: 1,
                utf16_column: 2
            }
        );
        assert_eq!(
            findings[1].range.end,
            Position {
                byte: 11,
                line: 2,
                column: 0,
                utf16_column: 0
            }
        );
        assert_eq!(findings[1].message, "Replace LF with CRLF.");
        assert_eq!(findings[2].message, "Replace CR with CRLF.");
        let slices: Vec<_> = findings
            .iter()
            .map(|d| (d.rule, &text[d.range.start.byte..d.range.end.byte]))
            .collect();
        assert_eq!(
            slices,
            [
                ("trailing-whitespace", " \t"),
                ("mixed-line-endings", "\n"),
                ("mixed-line-endings", "\r"),
                ("trailing-whitespace", " "),
                ("missing-final-newline", ""),
            ]
        );
        assert_eq!(lint("\n\r\n")[0].range.end.byte, 3);
    }
}
