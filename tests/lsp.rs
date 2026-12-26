#[path = "support/fixture.rs"]
mod fixture;
mod support;

use fixture::TEXT;
use serde_json::Value;
use serde_json::json;
use std::path::Path;
use std::process::Command;
use support::Session;

#[test]
fn lsp_publishes_utf16_ranges_and_clears_diagnostics() {
    let mut server = Session::start(
        Command::new(env!("CARGO_BIN_EXE_shitlint")).arg("lsp"),
        "lsp",
        Path::new("."),
    );
    let init = server.initialize();
    assert_eq!(init["capabilities"]["textDocumentSync"], 1);
    assert_eq!(init["serverInfo"]["name"], "shitlint");
    let uri = "untitled:sample";
    server.notify(
        "textDocument/didOpen",
        json!({"textDocument":{"uri":uri,"languageId":"plaintext","version":1,"text":TEXT}}),
    );
    let publication = server.read();
    assert_eq!(publication["method"], "textDocument/publishDiagnostics");
    let diagnostics = &publication["params"]["diagnostics"];
    for (i, (code, start, end)) in [
        ("trailing-whitespace", (0, 2), (0, 3)),
        ("mixed-line-endings", (1, 1), (2, 0)),
        ("missing-final-newline", (2, 1), (2, 1)),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(diagnostics[i]["code"], code);
        assert_eq!(
            diagnostics[i]["range"],
            json!({"start":{"line":start.0,"character":start.1},"end":{"line":end.0,"character":end.1}})
        );
    }
    for (version, text, count) in [(2, "clean\n", 0), (3, "dirty", 1)] {
        server.notify(
            "textDocument/didChange",
            json!({"textDocument":{"uri":uri,"version":version},"contentChanges":[{"text":text}]}),
        );
        let update = server.read();
        assert_eq!(update["params"]["version"], version);
        assert_eq!(
            update["params"]["diagnostics"].as_array().unwrap().len(),
            count
        );
    }
    server.notify("textDocument/didClose", json!({"textDocument":{"uri":uri}}));
    assert_eq!(server.read()["params"], json!({"uri":uri,"diagnostics":[]}));
    server.request(2, "shutdown", Value::Null);
    server.notify("exit", Value::Null);
    server.finish();
}
