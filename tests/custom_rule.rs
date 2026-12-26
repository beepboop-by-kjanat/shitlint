mod support;

use serde_json::Value;
use serde_json::json;
use shitlint_engine::Engine;
use shitlint_engine::Rule;
use shitlint_engine::Source;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::process::ExitCode;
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
    Engine::new(rules).unwrap()
}

const CHILD: &str = "--custom-rule-child";

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    if let [flag, mode] = args.as_slice()
        && flag == CHILD
    {
        let engine = custom_engine();
        match mode.as_str() {
            "check" => return shitlint_cli::check(&engine, vec!["sample".into()]),
            "lsp" => shitlint_lsp::serve(engine).unwrap(),
            "mcp" => shitlint_mcp::serve(engine).unwrap(),
            _ => panic!("Unknown adapter {mode}"),
        }
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|arg| arg == "--list") {
        println!("custom_rule: test");
        return ExitCode::SUCCESS;
    }
    if let Some(filter) = args.first()
        && !filter.starts_with('-')
        && !"custom_rule".contains(filter)
    {
        return ExitCode::SUCCESS;
    }
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(10));
        eprintln!("Custom rule test timed out.");
        std::process::exit(1);
    });
    let root = tempfile::tempdir_in(".").unwrap();
    let dir = root.path();
    fs::write(dir.join("sample"), TEXT).unwrap();
    let bin = env::current_exe().unwrap();
    let output = Command::new(&bin)
        .current_dir(dir)
        .args([CHILD, "check"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "sample:2:2: unfinished: Resolve FIXME in path sample.\n"
    );
    verify_lsp(&bin, dir);
    verify_mcp(&bin, dir);
    println!("test custom_rule ... ok");
    ExitCode::SUCCESS
}

fn verify_lsp(bin: &Path, dir: &Path) {
    let mut server = Session::start(Command::new(bin).arg(CHILD), "lsp", dir);
    server.request(1, "initialize", json!({"capabilities":{}}));
    server.notify("initialized", json!({}));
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
    server.request(2, "shutdown", Value::Null);
    server.notify("exit", Value::Null);
    server.finish();
}

fn verify_mcp(bin: &Path, dir: &Path) {
    let mut server = Session::start(Command::new(bin).arg(CHILD), "mcp", dir);
    server.request(1,"initialize",json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}));
    server.notify("notifications/initialized", json!({}));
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
    server.finish();
}
