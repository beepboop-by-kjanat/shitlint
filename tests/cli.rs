#[path = "support/fixture.rs"]
mod fixture;
use fixture::TEXT;
use std::fs;
use std::io::Write;
use std::process::Command;
use std::process::Stdio;
use tempfile::tempdir_in;

const BIN: &str = env!("CARGO_BIN_EXE_shitlint");

#[test]
fn cli_reports_unicode_columns_and_rejects_missing_commands() {
    let mut child = Command::new(BIN)
        .args(["check", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(TEXT.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "-:1:2: trailing-whitespace: Remove trailing spaces and tabs.\n-:2:2: mixed-line-endings: Replace LF with CRLF.\n-:3:2: missing-final-newline: Add a final newline.\n"
    );
    assert_eq!(Command::new(BIN).output().unwrap().status.code(), Some(2));
}

#[test]
fn directory_walk_respects_ignores_and_distinguishes_explicit_binary_files() {
    let root = tempdir_in(".").unwrap();
    let dir = root.path();
    fs::create_dir(dir.join("nested")).unwrap();
    for (name, data) in [
        ("nested/z", "b"),
        ("a", "a"),
        (".ignore", "skip\n"),
        (".gitignore", "omit\n"),
        ("skip", "x"),
        ("omit", "x"),
        (".hidden", "x"),
        ("binary", "a\0b"),
        ("clean", "ok\n"),
    ] {
        fs::write(dir.join(name), data).unwrap();
    }
    fs::write(dir.join("invalid"), [255]).unwrap();
    let run = |paths: &[&str]| {
        Command::new(BIN)
            .current_dir(dir)
            .arg("check")
            .args(paths)
            .output()
            .unwrap()
    };
    let output = run(&["."]);
    assert_eq!(output.status.code(), Some(1));
    let printed = String::from_utf8(output.stdout).unwrap().replace('\\', "/");
    assert_eq!(
        printed,
        "./a:1:2: missing-final-newline: Add a final newline.\n./nested/z:1:2: missing-final-newline: Add a final newline.\n"
    );
    assert!(run(&["clean"]).status.success());
    assert_eq!(run(&["skip"]).status.code(), Some(1));
    for path in ["binary", "invalid", "missing"] {
        let output = run(&[path, "a"]);
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8(output.stderr).unwrap().contains(path));
        assert!(!output.stdout.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn cli_accepts_non_utf8_paths_and_skips_discovered_links_and_sockets() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::symlink;
    use std::os::unix::net::UnixListener;
    let root = tempdir_in(".").unwrap();
    let dir = root.path();
    let name = std::ffi::OsStr::from_bytes(b"file-\xff");
    fs::write(dir.join(name), "ok\n").unwrap();
    symlink("missing", dir.join("link")).unwrap();
    let _socket = UnixListener::bind(dir.join("socket")).unwrap();
    let run = |arg: &std::ffi::OsStr| {
        Command::new(BIN)
            .current_dir(dir)
            .arg("check")
            .arg(arg)
            .output()
            .unwrap()
    };
    assert!(run(name).status.success());
    assert!(run(".".as_ref()).status.success());
    assert_eq!(run("socket".as_ref()).status.code(), Some(2));
}

#[test]
fn malformed_ignore_reports_errors_and_preserves_file_diagnostics() {
    let root = tempdir_in(".").unwrap();
    let dir = root.path();
    fs::write(dir.join(".ignore"), "bad{a,b\n").unwrap();
    for (text, expected) in [
        ("ok\n", ""),
        (
            "x",
            "./file:1:2: missing-final-newline: Add a final newline.\n",
        ),
    ] {
        fs::write(dir.join("file"), text).unwrap();
        let output = Command::new(BIN)
            .current_dir(dir)
            .args(["check", "."])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains(".ignore") && error.contains("bad{a,b"),
            "{error}"
        );
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().replace('\\', "/"),
            expected
        );
    }
}

#[test]
fn cli_prints_command_help_and_version_on_stdout() {
    for flag in ["-h", "--help"] {
        for (command, expected) in [
            (
                None,
                vec!["shitlint <COMMAND>", "check", "lsp", "mcp", "--version"],
            ),
            (
                Some("check"),
                vec![
                    "shitlint check <PATH>...",
                    "standard input",
                    "shitlint check -- -notes.txt",
                    "Exit codes:",
                ],
            ),
            (
                Some("lsp"),
                vec!["shitlint lsp", "standard input and output", "editor"],
            ),
            (
                Some("mcp"),
                vec![
                    "shitlint mcp",
                    "working directory",
                    "lint_text",
                    "lint_file",
                ],
            ),
        ] {
            let output = Command::new(BIN).args(command).arg(flag).output().unwrap();
            assert!(output.status.success());
            assert!(output.stderr.is_empty());
            let help = String::from_utf8(output.stdout).unwrap();
            for phrase in expected {
                assert!(help.contains(phrase), "{help}");
            }
        }
    }
    let version = Command::new(BIN).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert!(version.stderr.is_empty());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap(),
        format!("shitlint {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn cli_reports_specific_argument_errors_before_reading_inputs() {
    for (args, problem, correction) in [
        (vec!["chek"], "unrecognized subcommand 'chek'", "'check'"),
        (
            vec!["check"],
            "required arguments",
            "shitlint check <PATH>...",
        ),
        (
            vec!["check", "--oops"],
            "unexpected argument '--oops'",
            "-- --oops",
        ),
        (
            vec!["lsp", "extra"],
            "unexpected argument 'extra'",
            "shitlint lsp",
        ),
        (
            vec!["mcp", "extra"],
            "unexpected argument 'extra'",
            "shitlint mcp",
        ),
        (
            vec!["check", "unread", "-", "-"],
            "Use '-' only once",
            "'./-'",
        ),
    ] {
        let output = Command::new(BIN).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains(problem) && error.contains(correction),
            "{error}"
        );
        assert!(!error.contains("unread"), "{error}");
    }
}

#[test]
fn cli_checks_dash_prefixed_paths_after_the_option_terminator() {
    let dir = tempdir_in(".").unwrap();
    fs::write(dir.path().join("--help"), "x").unwrap();
    fs::write(dir.path().join("-notes.txt"), "x").unwrap();
    let output = Command::new(BIN)
        .current_dir(dir.path())
        .args(["check", "--", "--help", "-notes.txt"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "--help:1:2: missing-final-newline: Add a final newline.\n-notes.txt:1:2: missing-final-newline: Add a final newline.\n"
    );
}
