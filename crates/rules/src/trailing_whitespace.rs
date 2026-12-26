use shitlint_engine::Rule;

pub fn rule() -> Rule {
    Rule::new("trailing-whitespace", |document, reporter| {
        for line in document.lines() {
            let trimmed = line.body.trim_end_matches([' ', '\t']);
            if trimmed.len() < line.body.len() {
                reporter
                    .report(
                        line.offset + trimmed.len()..line.offset + line.body.len(),
                        "Remove trailing spaces and tabs.",
                    )
                    .expect("Trimming spaces and tabs preserves character boundaries");
            }
        }
    })
}
