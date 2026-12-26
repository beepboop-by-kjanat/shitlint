#[path = "support/fixture.rs"]
mod fixture;
mod support;

use fixture::TEXT;
use serde_json::json;
use std::fs;
use std::process::Command;
use support::Session;
use tempfile::tempdir_in;

#[test]
fn mcp_exposes_identical_text_and_file_results_and_confines_paths() {
    let root = tempdir_in(".").unwrap();
    let dir = root.path().join("workspace");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("sample"), TEXT).unwrap();
    fs::write(root.path().join("outside"), "outside").unwrap();
    let mut server = Session::start(
        Command::new(env!("CARGO_BIN_EXE_shitlint")).arg("mcp"),
        "mcp",
        &dir,
    );
    let init = server.initialize();
    assert_eq!(init["serverInfo"]["name"], "shitlint");
    let tools = server.request(2, "tools/list", json!({}));
    let mut names: Vec<_> = tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["fix_text", "lint_file", "lint_text"]);
    let text = server.request(
        3,
        "tools/call",
        json!({"name":"lint_text","arguments":{"text":TEXT}}),
    );
    let file = server.request(
        4,
        "tools/call",
        json!({"name":"lint_file","arguments":{"path":"sample"}}),
    );
    assert_eq!(text, file);
    assert_eq!(
        text["structuredContent"]["diagnostics"],
        json!([
            {"rule":"trailing-whitespace","message":"Remove trailing spaces and tabs.","start":4,"end":5,"line":1,"column":2},
            {"rule":"mixed-line-endings","message":"Replace LF with CRLF.","start":9,"end":10,"line":2,"column":2},
            {"rule":"missing-final-newline","message":"Add a final newline.","start":11,"end":11,"line":3,"column":2}
        ])
    );
    let fixed = server.request(
        6,
        "tools/call",
        json!({"name":"fix_text","arguments":{"text":TEXT}}),
    );
    assert_eq!(
        fixed["structuredContent"],
        json!({"text":"😀\r\né\r\nx\r\n","diagnostics":[]})
    );
    assert_eq!(fs::read_to_string(dir.join("sample")).unwrap(), TEXT);
    #[cfg(unix)]
    std::os::unix::fs::symlink("../outside", dir.join("link")).unwrap();
    for path in ["../outside", ".", "missing", "/absolute", "link"] {
        let result = server.request(
            5,
            "tools/call",
            json!({"name":"lint_file","arguments":{"path":path}}),
        );
        assert_eq!(result["isError"], true, "{path} {result}");
    }
    server.finish();
}
