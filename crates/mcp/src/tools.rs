use crate::files::read_file;
use crate::schema::FileInput;
use crate::schema::Finding;
use crate::schema::FixedText;
use crate::schema::Report;
use crate::schema::TextInput;
use cap_std::fs::Dir;
use rmcp::ServerHandler;
use rmcp::handler::server::wrapper::Json;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::Implementation;
use rmcp::model::ServerCapabilities;
use rmcp::model::ServerConfig;
use rmcp::tool;
use rmcp::tool_handler;
use rmcp::tool_router;
use shitlint_engine::Document;
use shitlint_engine::Engine;
use shitlint_engine::Source;
use std::path::Path;

pub(crate) struct Linter {
    pub(crate) engine: Engine,
    pub(crate) root: Dir,
}

impl Linter {
    fn report(&self, source: Source<'_>, text: &str) -> Json<Report> {
        let diagnostics = self
            .engine
            .lint(&Document::new(source, text))
            .into_iter()
            .map(Finding::from)
            .collect();
        Json(Report { diagnostics })
    }
}

#[tool_router]
impl Linter {
    #[tool(
        description = "Lint UTF-8 text. Byte offsets start at zero and exclude the end. Lines and Unicode columns start at one."
    )]
    fn lint_text(&self, Parameters(input): Parameters<TextInput>) -> Json<Report> {
        self.report(Source::Anonymous, &input.text)
    }

    #[tool(description = "Return corrected text and remaining diagnostics without writing files.")]
    fn fix_text(
        &self,
        Parameters(input): Parameters<TextInput>,
    ) -> Result<Json<FixedText>, String> {
        let text = self
            .engine
            .fix(&Document::new(Source::Anonymous, &input.text))
            .map_err(|error| error.to_string())?;
        let Json(report) = self.report(Source::Anonymous, &text);
        Ok(Json(FixedText {
            text,
            diagnostics: report.diagnostics,
        }))
    }

    #[tool(
        description = "Lint a regular UTF-8 file relative to the server working directory. Byte offsets start at zero and exclude the end. Lines and Unicode columns start at one."
    )]
    fn lint_file(&self, Parameters(input): Parameters<FileInput>) -> Result<Json<Report>, String> {
        let path = Path::new(&input.path);
        let text = read_file(&self.root, path)?;
        Ok(self.report(Source::Path(path), &text))
    }
}

#[tool_handler]
impl ServerHandler for Linter {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("shitlint", env!("CARGO_PKG_VERSION")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cap_std::ambient_authority;
    use shitlint_engine::Rule;

    #[test]
    fn tools_validate_files_and_lint_client_text_directly() {
        let dir = tempfile::tempdir_in(".").unwrap();
        let root = Dir::open_ambient_dir(dir.path(), ambient_authority()).unwrap();
        root.write("nul", "😀\0").unwrap();
        root.write("invalid", [255]).unwrap();
        root.write("sample", "😀 ").unwrap();
        let engine = Engine::new([Rule::new("example", |document, reporter| {
            reporter.report(4..5, document.text()).unwrap();
        })])
        .unwrap();
        let tools = Linter { engine, root };
        let file = |path: &str| tools.lint_file(Parameters(FileInput { path: path.into() }));
        for path in ["nul", "invalid", "../outside", ".", "missing"] {
            assert!(file(path).is_err(), "{path}");
        }
        let Json(text) = tools.lint_text(Parameters(TextInput {
            text: "😀\0".into(),
        }));
        assert_eq!(text.diagnostics[0].message, "😀\0");
        let Json(report) = file("sample").unwrap();
        let finding = &report.diagnostics[0];
        assert_eq!(finding.message, "😀 ");
        assert_eq!(finding.rule, "example");
        assert_eq!((finding.line, finding.column), (1, 2));
        assert_eq!(finding.start..finding.end, 4..5);
    }
}
