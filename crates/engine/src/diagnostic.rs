use crate::Document;
use crate::Edit;
use crate::Position;
use std::ops::Range;

#[derive(Debug, PartialEq, Eq)]
pub struct Diagnostic {
    rule: &'static str,
    message: String,
    fix: Vec<Edit>,
    range: Range<Position>,
}

impl Diagnostic {
    pub fn rule(&self) -> &'static str {
        self.rule
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn range(&self) -> &Range<Position> {
        &self.range
    }

    pub fn bytes(&self) -> Range<usize> {
        self.range.start.byte()..self.range.end.byte()
    }

    pub fn fix(&self) -> &[Edit] {
        &self.fix
    }

    pub fn into_message(self) -> String {
        self.message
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

impl<'a> Reporter<'a> {
    pub(crate) fn new(
        rule: &'static str,
        document: &'a Document<'a>,
        diagnostics: &'a mut Vec<Diagnostic>,
    ) -> Self {
        Self {
            rule,
            document,
            diagnostics,
        }
    }

    pub fn report(
        &mut self,
        bytes: Range<usize>,
        message: impl Into<String>,
    ) -> Result<(), InvalidRange> {
        self.report_with_fix(bytes, message, [])
    }

    /// Replace the highlighted text.
    pub fn report_replacement(
        &mut self,
        bytes: Range<usize>,
        message: impl Into<String>,
        replacement: impl Into<String>,
    ) -> Result<(), InvalidRange> {
        self.push(bytes, message.into(), |location| {
            vec![location.replace(replacement)]
        })
    }

    /// The highlight and the edits can cover different spans.
    pub fn report_with_fix(
        &mut self,
        bytes: Range<usize>,
        message: impl Into<String>,
        edits: impl IntoIterator<Item = Edit>,
    ) -> Result<(), InvalidRange> {
        self.push(bytes, message.into(), |_| edits.into_iter().collect())
    }

    fn push(
        &mut self,
        bytes: Range<usize>,
        message: String,
        fix: impl FnOnce(crate::Location) -> Vec<Edit>,
    ) -> Result<(), InvalidRange> {
        let location = self.document.location(bytes.clone()).ok_or(InvalidRange {
            rule: self.rule,
            bytes,
        })?;
        self.diagnostics.push(Diagnostic {
            rule: self.rule,
            message,
            range: location.range().clone(),
            fix: fix(location),
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Document;
    use crate::Engine;
    use crate::Rule;
    use crate::Source;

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
}
