use crate::diagnostic::convert;
use shitlint_engine::Document;
use shitlint_engine::Engine;
use shitlint_engine::Source;
use tower_lsp_server::Client;
use tower_lsp_server::LanguageServer;
use tower_lsp_server::jsonrpc::Result;
use tower_lsp_server::ls_types::*;

pub(crate) struct Linter {
    pub(crate) client: Client,
    pub(crate) engine: Engine,
}

impl Linter {
    async fn publish(&self, uri: Uri, version: i32, text: &str) {
        let document = Document::new(Source::Uri(uri.as_str()), text);
        let diagnostics = self
            .engine
            .lint(&document)
            .into_iter()
            .map(|finding| convert(&document, finding))
            .collect();
        self.client
            .publish_diagnostics(uri, diagnostics, Some(version))
            .await;
    }
}

impl LanguageServer for Linter {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            offset_encoding: None,
            server_info: Some(ServerInfo {
                name: "shitlint".into(),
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
        self.client
            .publish_diagnostics(params.text_document.uri, vec![], None)
            .await;
    }
}
