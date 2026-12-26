use tower_lsp_server::{Client, LanguageServer, LspService, Server, jsonrpc::Result, ls_types::*};

struct Linter(Client);

fn position(point: shitlint_engine::Position) -> Position {
    Position::new(point.line as u32, point.utf16_column as u32)
}

impl Linter {
    async fn publish(&self, uri: Uri, version: i32, text: &str) {
        let diagnostics = shitlint_engine::lint(text)
            .into_iter()
            .map(|finding| Diagnostic {
                range: Range::new(position(finding.range.start), position(finding.range.end)),
                severity: Some(DiagnosticSeverity::WARNING),
                code: Some(NumberOrString::String(finding.rule.into())),
                source: Some("shitlint".into()),
                message: finding.message,
                ..Default::default()
            })
            .collect();
        self.0
            .publish_diagnostics(uri, diagnostics, Some(version))
            .await;
    }
}

impl LanguageServer for Linter {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            offset_encoding: None,
            server_info: Some(ServerInfo {
                name: env!("CARGO_PKG_NAME").into(),
                version: Some(env!("CARGO_PKG_VERSION").into()),
            }),
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                ..Default::default()
            },
        })
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let doc = params.text_document;
        self.publish(doc.uri, doc.version, &doc.text).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let doc = params.text_document;
        if let Some(change) = params.content_changes.last()
            && change.range.is_none()
        {
            self.publish(doc.uri, doc.version, &change.text).await;
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        self.0
            .publish_diagnostics(params.text_document.uri, vec![], None)
            .await;
    }
}

#[tokio::main(flavor = "current_thread")]
pub async fn serve() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let (service, socket) = LspService::new(Linter);
    Server::new(tokio::io::stdin(), tokio::io::stdout(), socket)
        .concurrency_level(1)
        .serve(service)
        .await;
    Ok(())
}
