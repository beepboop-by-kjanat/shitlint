use shitlint_engine::Rule;

pub fn rule() -> Rule {
    Rule::new("missing-final-newline", |document, reporter| {
        let text = document.text();
        if !text.is_empty() && !text.ends_with(['\r', '\n']) {
            reporter
                .report(text.len()..text.len(), "Add a final newline.")
                .expect("EOF is a document boundary");
        }
    })
}
