use shitlint_engine::Document;
use tower_lsp_server::ls_types::Diagnostic;
use tower_lsp_server::ls_types::DiagnosticSeverity;
use tower_lsp_server::ls_types::NumberOrString;
use tower_lsp_server::ls_types::Position;
use tower_lsp_server::ls_types::Range;

pub(crate) fn position(document: &Document<'_>, point: shitlint_engine::Position) -> Position {
    let line = document
        .line(point.line())
        .expect("The document contains the diagnostic");
    let prefix = &document.text()[line.body_range().start..point.byte()];
    Position::new(point.line() as u32, prefix.encode_utf16().count() as u32)
}

pub(crate) fn convert(document: &Document<'_>, finding: shitlint_engine::Diagnostic) -> Diagnostic {
    let range = finding.range();
    Diagnostic {
        range: Range::new(
            position(document, range.start),
            position(document, range.end),
        ),
        severity: Some(DiagnosticSeverity::WARNING),
        code: Some(NumberOrString::String(finding.rule().into())),
        source: Some("shitlint".into()),
        message: finding.into_message(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shitlint_engine::Engine;
    use shitlint_engine::Rule;
    use shitlint_engine::Source;

    #[test]
    fn converts_multiline_ranges_to_utf16() {
        let document = Document::new(Source::Anonymous, "😀x\r\né😀");
        let engine = Engine::new([Rule::new("example", |_, reporter| {
            reporter.report(4..13, "Check this.").unwrap()
        })])
        .unwrap();
        let diagnostic = convert(&document, engine.lint(&document).pop().unwrap());
        assert_eq!(
            diagnostic.range,
            Range::new(Position::new(0, 2), Position::new(1, 3))
        );
        assert_eq!(diagnostic.severity, Some(DiagnosticSeverity::WARNING));
        assert_eq!(
            diagnostic.code,
            Some(NumberOrString::String("example".into()))
        );
        assert_eq!(diagnostic.source.as_deref(), Some("shitlint"));
        assert_eq!(diagnostic.message, "Check this.");
    }
}
