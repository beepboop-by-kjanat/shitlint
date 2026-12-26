# shitlint

Shitlint checks plain text and source files for trailing spaces and tabs, mixed
line endings and a missing final newline. The command line, language server
and MCP tools run the same checks.

## Install

The repository selects nightly Rust in [rust-toolchain.toml](rust-toolchain.toml).
Run this from the repository root.

```sh
cargo install --locked --path .
```

## Check files

```sh
shitlint check README.md src
printf 'hello  \nworld' | shitlint check -
```

The second command prints

```text
-:1:6: trailing-whitespace: Remove trailing spaces and tabs.
-:2:6: missing-final-newline: Add a final newline.
```

Line and column numbers start at 1. Columns count Unicode scalar values.
Directory scans respect `.gitignore` and `.ignore` and skip hidden files,
symbolic links and binary data. Explicit file paths and stdin require UTF-8
text without NUL bytes.

If an ignore pattern is invalid, Shitlint reports it on standard error,
continues checking files and exits with code 2.

| Exit code | Meaning                                          |
| --------- | ------------------------------------------------ |
| 0         | All inputs passed.                               |
| 1         | Shitlint found at least one problem.             |
| 2         | An argument or input prevented a complete check. |

## Connect an editor

Set your editor's language server command to `shitlint` with the argument
`lsp`. The server uses standard input and output. It checks the full buffer
on open and on each change, including unsaved edits. Closing the document
clears its diagnostics. LSP ranges use zero-based lines and UTF-16 columns.

## Connect an MCP client

Run `shitlint mcp` over standard input and output with the project directory
as the working directory. `lint_file` accepts relative paths within that
directory.

| Tool        | Example arguments        |
| ----------- | ------------------------ |
| `lint_text` | `{"text":"hello  \n"}`   |
| `lint_file` | `{"path":"src/main.rs"}` |

Both tools return a `diagnostics` array. Each finding includes the rule,
message, line and column, plus byte offsets `start` and `end`. The line and
column match the CLI. Byte offsets start at zero. The range includes `start` and
excludes `end`.

## Add a check

The [engine](crates/engine/src/lib.rs) accepts a string and returns diagnostics.
It keeps the original line endings and tracks byte offsets, Unicode columns
and UTF-16 columns. To add a line check, write a function alongside
`trailing_whitespace`, call it in `lint` and test the reported range.

[File input](src/input.rs) handles directory walks and text decoding.
The [CLI](src/cli.rs), [language server](src/lsp.rs) and [MCP server](src/mcp.rs)
each translate the same diagnostics for their clients.

Run `cargo test --locked` to check the engine and exercise all three commands
through the executable.
