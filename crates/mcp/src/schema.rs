use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;
use shitlint_engine::Diagnostic;

#[derive(Deserialize, JsonSchema)]
pub(crate) struct TextInput {
    pub(crate) text: String,
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct FileInput {
    pub(crate) path: String,
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct Report {
    pub(crate) diagnostics: Vec<Finding>,
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct Finding {
    pub(crate) rule: &'static str,
    pub(crate) message: String,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) line: usize,
    pub(crate) column: usize,
}

impl From<Diagnostic> for Finding {
    fn from(diagnostic: Diagnostic) -> Self {
        let start = diagnostic.range().start;
        let bytes = diagnostic.bytes();
        Self {
            rule: diagnostic.rule(),
            line: start.line() + 1,
            column: start.column() + 1,
            start: bytes.start,
            end: bytes.end,
            message: diagnostic.into_message(),
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct FixedText {
    pub(crate) text: String,
    pub(crate) diagnostics: Vec<Finding>,
}
