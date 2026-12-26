use crate::input::read_text;
use cap_std::{ambient_authority, fs::Dir};
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::wrapper::{Json, Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path};

#[derive(Deserialize, JsonSchema)]
struct TextInput {
    text: String,
}

#[derive(Deserialize, JsonSchema)]
struct FileInput {
    path: String,
}

#[derive(Serialize, JsonSchema)]
struct Report {
    diagnostics: Vec<Finding>,
}

#[derive(Serialize, JsonSchema)]
struct Finding {
    rule: &'static str,
    message: String,
    start: usize,
    end: usize,
    line: usize,
    column: usize,
}

fn report(text: &str) -> Json<Report> {
    Json(Report {
        diagnostics: shitlint_engine::lint(text)
            .into_iter()
            .map(|d| Finding {
                rule: d.rule,
                message: d.message,
                start: d.range.start.byte,
                end: d.range.end.byte,
                line: d.range.start.line + 1,
                column: d.range.start.column + 1,
            })
            .collect(),
    })
}

struct Linter {
    root: Dir,
}

#[tool_router]
impl Linter {
    #[tool(
        description = "Lint UTF-8 text. Byte offsets start at zero and exclude the end. Lines and Unicode columns start at one."
    )]
    fn lint_text(&self, Parameters(input): Parameters<TextInput>) -> Json<Report> {
        report(&input.text)
    }

    #[tool(
        description = "Lint a regular UTF-8 file relative to the server working directory. Byte offsets start at zero and exclude the end. Lines and Unicode columns start at one."
    )]
    fn lint_file(&self, Parameters(input): Parameters<FileInput>) -> Result<Json<Report>, String> {
        let path = Path::new(&input.path);
        if path
            .components()
            .any(|part| !matches!(part, Component::Normal(_) | Component::CurDir))
        {
            return Err("Supply a relative path inside the working directory.".into());
        }
        if !self
            .root
            .metadata(path)
            .map_err(|e| e.to_string())?
            .is_file()
        {
            return Err("Expected a regular file.".into());
        }
        let text = self
            .root
            .open(path)
            .and_then(read_text)
            .map_err(|e| e.to_string())?;
        Ok(report(&text))
    }
}

#[tool_handler]
impl ServerHandler for Linter {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_server_info(
            Implementation::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")),
        )
    }
}

#[tokio::main(flavor = "current_thread")]
pub async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    Linter {
        root: Dir::open_ambient_dir(".", ambient_authority())?,
    }
    .serve(rmcp::transport::stdio())
    .await?
    .waiting()
    .await?;
    Ok(())
}
