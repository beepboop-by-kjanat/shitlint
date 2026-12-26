use crate::linter::Linter;
use shitlint_engine::Engine;
use tower_lsp_server::LspService;
use tower_lsp_server::Server;

#[tokio::main(flavor = "current_thread")]
pub async fn serve(engine: Engine) -> Result<(), Box<dyn std::error::Error>> {
    let (service, socket) = LspService::new(|client| Linter {
        client,
        engine,
        documents: Default::default(),
    });
    Server::new(tokio::io::stdin(), tokio::io::stdout(), socket)
        .concurrency_level(1)
        .serve(service)
        .await;
    Ok(())
}
