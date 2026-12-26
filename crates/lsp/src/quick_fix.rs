use crate::diagnostic::convert;
use crate::diagnostic::position;
use shitlint_engine::Document;
use shitlint_engine::Engine;
use shitlint_engine::validated_edits;
use tower_lsp_server::ls_types::*;

pub(crate) struct QuickFixes {
    version: i32,
    fixes: Vec<(Diagnostic, Vec<TextEdit>)>,
}

impl QuickFixes {
    pub(crate) fn collect(
        engine: &Engine,
        document: &Document<'_>,
        version: i32,
    ) -> (Vec<Diagnostic>, Self) {
        let mut diagnostics = Vec::new();
        let mut fixes = Vec::new();
        for finding in engine.lint(document) {
            let edits: Vec<_> = validated_edits([document], finding.fix())
                .unwrap_or_default()
                .into_iter()
                .flat_map(|group| group.edits)
                .map(|edit| {
                    let range = edit.target.range();
                    TextEdit::new(
                        Range::new(
                            position(document, range.start),
                            position(document, range.end),
                        ),
                        edit.replacement.clone(),
                    )
                })
                .collect();
            let diagnostic = convert(document, finding);
            if !edits.is_empty() {
                fixes.push((diagnostic.clone(), edits));
            }
            diagnostics.push(diagnostic);
        }
        (diagnostics, Self { version, fixes })
    }

    pub(crate) fn actions(&self, params: CodeActionParams) -> CodeActionResponse {
        let uri = params.text_document.uri;
        if params
            .context
            .only
            .as_ref()
            .is_some_and(|kinds| !kinds.contains(&CodeActionKind::QUICKFIX))
        {
            return vec![];
        }
        let mut actions = Vec::new();
        for (diagnostic, edits) in &self.fixes {
            if diagnostic.range.start > params.range.end
                || diagnostic.range.end < params.range.start
            {
                continue;
            }
            let change = TextDocumentEdit {
                text_document: OptionalVersionedTextDocumentIdentifier {
                    uri: uri.clone(),
                    version: Some(self.version),
                },
                edits: edits.iter().cloned().map(OneOf::Left).collect(),
            };
            actions.push(CodeActionOrCommand::CodeAction(CodeAction {
                title: diagnostic.message.clone(),
                kind: Some(CodeActionKind::QUICKFIX),
                diagnostics: Some(vec![diagnostic.clone()]),
                edit: Some(WorkspaceEdit {
                    document_changes: Some(DocumentChanges::Edits(vec![change])),
                    ..Default::default()
                }),
                ..Default::default()
            }));
        }
        actions
    }
}
