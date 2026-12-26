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

#[test]
fn fixes_are_idempotent_and_preserve_the_first_line_ending() {
    use shitlint_engine::Document;
    use shitlint_engine::Source;
    let engine = engine();
    for (before, after) in [
        ("", ""),
        ("😀 \t", "😀\n"),
        ("\t", "\n"),
        ("é\r\nx \ny\tz  ", "é\r\nx\r\ny\tz\r\n"),
        ("a\rb\r\nc", "a\rb\rc\r"),
        ("a\nb\r", "a\nb\n"),
    ] {
        for input in [before, after] {
            let fixed = engine
                .fix(&Document::new(Source::Anonymous, input))
                .unwrap();
            assert_eq!(fixed, after);
            assert!(
                engine
                    .lint(&Document::new(Source::Anonymous, &fixed))
                    .is_empty()
            );
        }
    }
}
