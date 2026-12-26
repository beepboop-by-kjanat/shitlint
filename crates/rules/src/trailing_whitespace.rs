use shitlint_engine::Rule;

pub fn rule() -> Rule {
    Rule::new("trailing-whitespace", |document, reporter| {
        for line in document.lines() {
            let trimmed = line.body().trim_end_matches([' ', '\t']);
            if trimmed.len() < line.body().len() {
                let body = line.body_range();
                reporter
                    .report_replacement(
                        body.start + trimmed.len()..body.end,
                        "Remove trailing spaces and tabs.",
                        "",
                    )
                    .expect("Trimming spaces and tabs preserves character boundaries");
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
        for text in ["", "a b\nx\ty\n", "x\u{a0}"] {
            assert!(lint(rule(), text).is_empty());
        }
    }

    #[test]
    fn reports_exact_byte_ranges() {
        let findings = lint(rule(), "😀 \t\r\né\nend ");
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].bytes(), 4..6);
        assert_eq!(findings[1].bytes(), 14..15);
    }
}
