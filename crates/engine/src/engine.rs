use crate::Diagnostic;
use crate::Document;
use crate::RegistrationError;
use crate::Reporter;
use crate::Rule;
use crate::rule::register;

pub struct Engine {
    rules: Vec<Rule>,
}

impl Engine {
    pub fn new(rules: impl IntoIterator<Item = Rule>) -> Result<Self, RegistrationError> {
        Ok(Self {
            rules: register(rules)?,
        })
    }

    pub fn lint(&self, document: &Document<'_>) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        for rule in &self.rules {
            let mut reporter = Reporter::new(rule.id(), document, &mut diagnostics);
            (rule.check)(document, &mut reporter);
        }
        diagnostics.sort_by_key(|d| (d.range().start.byte(), d.range().end.byte(), d.rule()));
        diagnostics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Source;

    #[test]
    fn sorts_across_rules_and_preserves_ties() {
        let engine = Engine::new([
            Rule::new("z", |_, r| {
                r.report(2..2, "last").unwrap();
                r.report(0..1, "second").unwrap();
            }),
            Rule::new("a", |_, r| r.report(0..1, "first").unwrap()),
        ])
        .unwrap();
        let findings = engine.lint(&Document::new(Source::Anonymous, "ab"));
        assert_eq!(
            findings.iter().map(|d| d.message()).collect::<Vec<_>>(),
            ["first", "second", "last"]
        );
    }
}
