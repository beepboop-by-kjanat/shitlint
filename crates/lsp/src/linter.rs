use crate::quick_fix::QuickFixes;
use shitlint_engine::Document;
use shitlint_engine::Engine;
use shitlint_engine::Source;
use std::collections::HashMap;
use std::sync::Mutex;
use tower_lsp_server::Client;
use tower_lsp_server::LanguageServer;
use tower_lsp_server::jsonrpc::Result;
use tower_lsp_server::ls_types::*;

pub(crate) struct Linter {
    pub(crate) client: Client,
    pub(crate) engine: Engine,
    pub(crate) documents: Mutex<HashMap<Uri, QuickFixes>>,
}

impl Linter {
    async fn publish(&self, uri: Uri, version: i32, text: &str) {
        let document = Document::new(Source::Uri(uri.as_str()), text);
        let (diagnostics, fixes) = QuickFixes::collect(&self.engine, &document, version);
        self.documents.lock().unwrap().insert(uri.clone(), fixes);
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
                code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                ..Default::default()
            },
        })
    }

    async fn code_action(&self, params: CodeActionParams) -> Result<Option<CodeActionResponse>> {
        let documents = self.documents.lock().unwrap();
        Ok(documents
            .get(&params.text_document.uri)
            .map(|fixes| fixes.actions(params)))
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
        self.documents
            .lock()
            .unwrap()
            .remove(&params.text_document.uri);
        self.client
            .publish_diagnostics(params.text_document.uri, vec![], None)
            .await;
    }
}
