# Contributing to Shitlint

From the repository root, run `cargo run -- check README.md src` to try
your changes. Rustup uses the [project toolchain](rust-toolchain.toml).

## Where to make changes

`shitlint` starts in [src/main.rs](src/main.rs). It calls
[`shitlint_rules::engine()`](crates/rules/src/lib.rs) to load the built-in
rules and passes that engine to the command you chose.

| Change                                            | Start here                                                                                         |
| ------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Command arguments or help                         | [CLI commands](crates/cli/src/command.rs)                                                          |
| Directory traversal and ignore patterns           | [CLI file selection](crates/cli/src/files.rs)                                                      |
| CLI output and exit codes                         | [CLI reporting](crates/cli/src/output.rs)                                                          |
| UTF-8 decoding, line endings and source positions | [Documents](crates/engine/src/document.rs)                                                         |
| Rule registration and execution                   | [Rule IDs](crates/engine/src/rule.rs) and [the lint loop](crates/engine/src/engine.rs)             |
| Diagnostic messages and ranges                    | [Reporter](crates/engine/src/diagnostic.rs)                                                        |
| Editor events and UTF-16 positions                | [Document lifecycle](crates/lsp/src/linter.rs) and [LSP diagnostics](crates/lsp/src/diagnostic.rs) |
| MCP requests and responses                        | [Tools](crates/mcp/src/tools.rs) and [schemas](crates/mcp/src/schema.rs)                           |
| MCP file access                                   | [Path checks](crates/mcp/src/files.rs)                                                             |

## Add a built-in rule

1. Create a module in [crates/rules/src](crates/rules/src). The
   [trailing whitespace rule](crates/rules/src/trailing_whitespace.rs)
   shows how to inspect each line and report an exact byte range.
2. Give the rule a unique ID. Declare its module and add its constructor
   to [`builtins()`](crates/rules/src/lib.rs).
3. Use `report` for findings without fixes. Use `report_replacement` to replace
   the highlighted range, or `report_with_fix` for a group of edits. See the
   [engine API](crates/engine/README.md) for cross-document edits.
4. Test valid input and the exact range of each finding in the rule module.
   Check the corrected text and verify that a second pass leaves it unchanged.
   Run `cargo test --locked -p shitlint-rules`.

## Test the change

Run `cargo test --locked --workspace` for the whole workspace.
The [CLI](tests/cli.rs), [LSP](tests/lsp.rs) and [MCP](tests/mcp.rs) tests
run the three commands. The [custom rule test](tests/custom_rule.rs)
registers a rule outside `shitlint-rules` and checks its output through all
three interfaces.

## Format the code

Run: `kprint fmt`.

Use [https://github.com/kjanat/kprint/releases/latest](https://github.com/kjanat/kprint/releases/latest),
npm:@kprint/kprint, or (mise) github:kjanat/kprint.
