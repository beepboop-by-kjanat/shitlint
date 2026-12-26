mod support;

use serde_json::Value;
use serde_json::json;
use shitlint_engine::Engine;
use shitlint_engine::Rule;
use shitlint_engine::Source;
use std::env;
use std::fs;
use std::io::BufRead;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use support::Session;

const TEXT: &str = "first\n😀FIXME\n";

fn custom_engine() -> Engine {
    let marker = String::from("FIXME");
    let mut rules = shitlint_rules::builtins();
    rules.push(Rule::new("unfinished", move |document, reporter| {
        let identity = match document.source() {
            Source::Anonymous => "anonymous".into(),
            Source::Path(path) => format!("path {}", path.display()),
            Source::Uri(uri) => format!("uri {uri}"),
        };
        for (start, matched) in document.text().match_indices(&marker) {
            reporter
                .report(
                    start..start + matched.len(),
                    format!("Resolve {marker} in {identity}."),
                )
                .expect("Marker matches have valid text boundaries");
        }
    }));
    rules.push(Rule::new("wrap", |document, reporter| {
        if document.text() == "😀A+B\n" {
            reporter
                .report_with_fix(
                    5..6,
                    "Wrap the sum.",
                    [
                        document.location(7..7).unwrap().replace(")"),
                        document.location(4..4).unwrap().replace("("),
                    ],
                )
                .unwrap();
        }
    }));
    Engine::new(rules).unwrap()
}

const CHILD: &str = "SHITLINT_TEST_INTERFACE";

fn child(mode: &str) -> Command {
    let mut command = Command::new(env::current_exe().unwrap());
    command
        .args(["--exact", "custom_rule", "--nocapture"])
        .env(CHILD, mode);
    command
}

fn start(mode: &str, dir: &Path) -> Session {
    let mut server = Session::start(&mut child(mode), mode, dir);
    let mut banner = Vec::new();
    server.reader.read_until(0, &mut banner).unwrap();
    assert_eq!(banner.last(), Some(&0));
    server
}

#[test]
fn custom_rule() {
    if let Ok(mode) = env::var(CHILD) {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(10));
            eprintln!("Custom rule test timed out.");
            std::process::exit(1);
        });
        let engine = custom_engine();
        print!("\0");
        std::io::stdout().flush().unwrap();
        match mode.as_str() {
            "check" => {
                assert_eq!(
                    shitlint_cli::check(&engine, vec!["sample".into()]),
                    shitlint_cli::Status::Findings
                );
                print!("\0");
            }
            "fix" => assert_eq!(
                shitlint_cli::fix(&engine, vec!["sample".into()]),
                shitlint_cli::Status::Clean
            ),
            "lsp" => shitlint_lsp::serve(engine).unwrap(),
            "mcp" => shitlint_mcp::serve(engine).unwrap(),
            _ => panic!("Unknown adapter {mode}"),
        }
        return;
    }

    let root = tempfile::tempdir_in(".").unwrap();
    let dir = root.path();
    fs::write(dir.join("sample"), TEXT).unwrap();
    let output = child("check").current_dir(dir).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let (_, body) = stdout.split_once('\0').unwrap();
    let (diagnostics, _) = body.rsplit_once('\0').unwrap();
    assert_eq!(
        diagnostics,
        "sample:2:2: unfinished: Resolve FIXME in path sample.\n"
    );
    verify_lsp(dir);
    verify_mcp(dir);
    fs::write(dir.join("sample"), "😀A+B\n").unwrap();
    let output = child("fix").current_dir(dir).output().unwrap();
    assert!(output.status.success());
    assert_eq!(fs::read_to_string(dir.join("sample")).unwrap(), "😀(A+B)\n");
}

fn verify_lsp(dir: &Path) {
    let mut server = start("lsp", dir);
    server.initialize();
    server.notify("textDocument/didOpen",json!({"textDocument":{"uri":"untitled:sample","languageId":"plaintext","version":1,"text":TEXT}}));
    let publication = server.read();
    let diagnostic = &publication["params"]["diagnostics"][0];
    assert_eq!(diagnostic["code"], "unfinished");
    assert_eq!(
        diagnostic["message"],
        "Resolve FIXME in uri untitled:sample."
    );
    assert_eq!(
        diagnostic["range"],
        json!({"start":{"line":1,"character":2},"end":{"line":1,"character":7}})
    );
    server.notify("textDocument/didChange",json!({"textDocument":{"uri":"untitled:sample","version":2},"contentChanges":[{"text":"😀A+B\n"}]}));
    let event = server.read();
    let diagnostic = &event["params"]["diagnostics"][0];
    assert_eq!(diagnostic["code"], "wrap");
    let actions = server.request(
        3,
        "textDocument/codeAction",
        json!({
            "textDocument":{"uri":"untitled:sample"},
            "range":diagnostic["range"],
            "context":{"diagnostics":[diagnostic]}
        }),
    );
    let change = &actions[0]["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["version"], 2);
    let at = |column| json!({"line":0,"character":column});
    assert_eq!(diagnostic["range"], json!({"start":at(3),"end":at(4)}));
    assert_eq!(
        change["edits"],
        json!([
            {"range":{"start":at(2),"end":at(2)},"newText":"("},
            {"range":{"start":at(5),"end":at(5)},"newText":")"}
        ])
    );
    server.request(2, "shutdown", Value::Null);
    server.notify("exit", Value::Null);
    server.finish();
}

fn verify_mcp(dir: &Path) {
    let mut server = start("mcp", dir);
    server.initialize();
    for (name, arguments, identity) in [
        ("lint_text", json!({"text":TEXT}), "anonymous"),
        ("lint_file", json!({"path":"sample"}), "path sample"),
    ] {
        let result = server.request(2, "tools/call", json!({"name":name,"arguments":arguments}));
        assert_eq!(
            result["structuredContent"]["diagnostics"],
            json!([{"rule":"unfinished","message":format!("Resolve FIXME in {identity}."),"start":10,"end":15,"line":2,"column":2}])
        );
    }
    let fixed = server.request(
        3,
        "tools/call",
        json!({"name":"fix_text","arguments":{"text":"😀A+B\n"}}),
    );
    assert_eq!(
        fixed["structuredContent"],
        json!({"text":"😀(A+B)\n","diagnostics":[]})
    );
    let unresolved = server.request(
        4,
        "tools/call",
        json!({"name":"fix_text","arguments":{"text":TEXT}}),
    );
    assert_eq!(
        unresolved["structuredContent"]["diagnostics"][0]["rule"],
        "unfinished"
    );
    server.finish();
}
