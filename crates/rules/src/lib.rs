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
fn lint(rule: Rule, text: &str) -> Vec<shitlint_engine::Diagnostic> {
    use shitlint_engine::Document;
    use shitlint_engine::Source;
    Engine::new([rule])
        .unwrap()
        .lint(&Document::new(Source::Anonymous, text))
}
