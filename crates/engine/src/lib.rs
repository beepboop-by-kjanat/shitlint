use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub byte: usize,
    pub line: usize,
    pub column: usize,
    pub utf16_column: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub rule: &'static str,
    pub message: String,
    pub range: Range<Position>,
}
mod document;
pub use document::Document;
pub use document::Line;
pub use document::LineEnding;
pub use document::Source;

type Check = dyn Fn(&Document<'_>, &mut Reporter<'_>) + Send + Sync;

pub struct Rule {
    id: &'static str,
    check: Box<Check>,
}

impl Rule {
    pub fn new(
        id: &'static str,
        check: impl Fn(&Document<'_>, &mut Reporter<'_>) + Send + Sync + 'static,
    ) -> Self {
        Self {
            id,
            check: Box::new(check),
        }
    }

    pub fn id(&self) -> &'static str {
        self.id
    }
}

pub struct Reporter<'a> {
    rule: &'static str,
    document: &'a Document<'a>,
    diagnostics: &'a mut Vec<Diagnostic>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidRange {
    pub rule: &'static str,
    pub bytes: Range<usize>,
}

impl std::fmt::Display for InvalidRange {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "Rule {} reported an invalid byte range {:?}.",
            self.rule, self.bytes
        )
    }
}

impl std::error::Error for InvalidRange {}

impl Reporter<'_> {
    pub fn report(
        &mut self,
        bytes: Range<usize>,
        message: impl Into<String>,
    ) -> Result<(), InvalidRange> {
        let range = self.document.range(bytes.clone()).ok_or(InvalidRange {
            rule: self.rule,
            bytes,
        })?;
        self.diagnostics.push(Diagnostic {
            rule: self.rule,
            message: message.into(),
            range,
        });
        Ok(())
    }
}

pub struct Engine {
    rules: Vec<Rule>,
}

impl Engine {
    pub fn new(rules: impl IntoIterator<Item = Rule>) -> Result<Self, String> {
        let rules: Vec<_> = rules.into_iter().collect();
        let mut ids = std::collections::HashSet::new();
        for rule in &rules {
            if rule.id.trim().is_empty() {
                return Err("Supply a rule ID.".into());
            }
            if !ids.insert(rule.id) {
                return Err(format!("Duplicate rule ID '{}'.", rule.id));
            }
        }
        Ok(Self { rules })
    }

    pub fn lint(&self, document: &Document<'_>) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        for rule in &self.rules {
            let mut reporter = Reporter {
                rule: rule.id,
                document,
                diagnostics: &mut diagnostics,
            };
            (rule.check)(document, &mut reporter);
        }
        diagnostics.sort_by_key(|d| (d.range.start.byte, d.range.end.byte, d.rule));
        diagnostics
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_and_duplicate_rule_ids() {
        let rule = || Rule::new("same", |_, _| {});
        assert!(Engine::new([rule(), rule()]).is_err());
        assert!(Engine::new([Rule::new(" ", |_, _| {})]).is_err());
    }

    #[test]
    fn rejects_invalid_ranges_and_keeps_valid_reports() {
        let engine = Engine::new([Rule::new("example", |_, reporter| {
            for bytes in [1..4, 4..5, 6..7] {
                let error = reporter.report(bytes.clone(), "invalid").unwrap_err();
                assert_eq!(
                    error,
                    InvalidRange {
                        rule: "example",
                        bytes
                    }
                );
            }
            reporter.report(4..6, "valid").unwrap();
        })])
        .unwrap();
        let findings = engine.lint(&Document::new(Source::Anonymous, "😀\r\n"));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].message, "valid");
    }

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
            findings
                .iter()
                .map(|d| d.message.as_str())
                .collect::<Vec<_>>(),
            ["first", "second", "last"]
        );
    }
}
