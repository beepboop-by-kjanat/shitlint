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
    assert_eq!(init["capabilities"]["codeActionProvider"], true);
    let params = json!({"textDocument":{"uri":uri},"range":{"start":diagnostics[0]["range"]["start"],"end":diagnostics[2]["range"]["end"]},"context":{"diagnostics":diagnostics,"only":["quickfix"]}});
    let actions = server.request(3, "textDocument/codeAction", params.clone());
    assert_eq!(actions.as_array().unwrap().len(), 3);
    for (index, replacement) in ["", "\r\n", "\r\n"].into_iter().enumerate() {
        let action = &actions[index];
        assert_eq!(action["kind"], "quickfix");
        let change = &action["edit"]["documentChanges"][0];
        assert_eq!(change["textDocument"], json!({"uri":uri,"version":1}));
        assert_eq!(
            change["edits"],
            json!([{"range":diagnostics[index]["range"],"newText":replacement}])
        );
    }
    let mut other = params.clone();
    other["range"] = diagnostics[0]["range"].clone();
    other["context"]["diagnostics"] =
        json!([{"range":other["range"],"source":"other","message":"check"}]);
    assert_eq!(
        server.request(6, "textDocument/codeAction", other.clone()),
        json!([actions[0]])
    );
    other["context"]["only"] = json!(["refactor"]);
    assert_eq!(
        server.request(7, "textDocument/codeAction", other),
        json!([])
    );
    for (version, text, count) in [(2, "clean\n", 0), (3, "dirty", 1)] {
        server.notify(
            "textDocument/didChange",
            json!({"textDocument":{"uri":uri,"version":version},"contentChanges":[{"text":text}]}),
        );
        let update = server.read();
        assert_eq!(update["params"]["version"], version);
        let current = server.request(4, "textDocument/codeAction", params.clone());
        assert_eq!(current.as_array().unwrap().len(), count);
        if count == 1 {
            let change = &current[0]["edit"]["documentChanges"][0];
            assert_eq!(change["textDocument"]["version"], version);
            assert_eq!(
                change["edits"][0]["range"],
                update["params"]["diagnostics"][0]["range"]
            );
        }
        assert_eq!(
            update["params"]["diagnostics"].as_array().unwrap().len(),
            count
        );
    }
    server.notify("textDocument/didClose", json!({"textDocument":{"uri":uri}}));
    assert_eq!(server.read()["params"], json!({"uri":uri,"diagnostics":[]}));
    assert_eq!(
        server.request(5, "textDocument/codeAction", params),
        Value::Null
    );
    server.request(2, "shutdown", Value::Null);
    server.notify("exit", Value::Null);
    server.finish();
}
