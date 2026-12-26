use shitlint_engine::Rule;

pub fn rule() -> Rule {
    Rule::new("missing-final-newline", |document, reporter| {
        let text = document.text();
        if !text.is_empty() && !text.ends_with(['\r', '\n']) {
            reporter
                .report_replacement(
                    text.len()..text.len(),
                    "Add a final newline.",
                    document
                        .line(0)
                        .and_then(|line| line.ending())
                        .unwrap_or(shitlint_engine::LineEnding::Lf)
                        .as_str(),
                )
                .expect("EOF is a document boundary");
        }
    })
}

#[cfg(test)]
mod tests {
    use super::rule;
    use crate::lint;

    #[test]
    fn accepts_valid_text() {
        for text in ["", "\n", "a\r", "a\r\n"] {
            assert!(lint(rule(), text).is_empty());
        }
    }

    #[test]
    fn reports_exact_byte_ranges() {
        let findings = lint(rule(), "😀\né");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].bytes(), 7..7);
    }
}
