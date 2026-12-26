use crate::tools::Linter;
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use rmcp::ServiceExt;
use shitlint_engine::Engine;

#[tokio::main(flavor = "current_thread")]
pub async fn serve(engine: Engine) -> Result<(), Box<dyn std::error::Error>> {
    Linter {
        engine,
        root: Dir::open_ambient_dir(".", ambient_authority())?,
    }
    .serve(rmcp::transport::stdio())
    .await?
    .waiting()
    .await?;
    Ok(())
}
