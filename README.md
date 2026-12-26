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

Run `shitlint --help` to list commands and `shitlint check --help` for examples.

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

Use `-` once to read standard input. Put `--` before a filename that starts
with a dash, as in `shitlint check -- -draft.txt`.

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

## Add a rule

1. Write a check in [crates/rules/src](crates/rules/src). For a line check,
   start with [trailing whitespace](crates/rules/src/trailing_whitespace.rs).
   A rule can also inspect the whole document, including its path or editor URI.
2. Report each match with its start and end byte offsets and a message.
   The engine converts the offsets to line and column numbers for each client.
3. Give the rule a unique ID and register it in [builtins](crates/rules/src/lib.rs).
   Run `cargo test -p shitlint-rules` to check the built-in rules.

To supply your own set of rules, pass them to `Engine::new`. The
[custom rule test](tests/custom_rule.rs) runs a rule from outside the engine
through the CLI, LSP and MCP.

## How the crates fit together

[The executable](src/main.rs) builds one engine and passes it to the selected
interface. A new interface can accept the same engine.

| Crate                            | Responsibility                                                         |
| -------------------------------- | ---------------------------------------------------------------------- |
| [shitlint-engine](crates/engine) | Index text, run rules and order diagnostics by source location.        |
| [shitlint-rules](crates/rules)   | Define the built-in checks and register their IDs.                     |
| [shitlint-files](crates/files)   | Read UTF-8 input and walk directories.                                 |
| [shitlint-cli](crates/cli)       | Check paths and stdin, print findings and set the exit code.           |
| [shitlint-lsp](crates/lsp)       | Publish diagnostics for open editor buffers.                           |
| [shitlint-mcp](crates/mcp)       | Serve the two tools and restrict file access to the working directory. |

Run `cargo test --locked --workspace` to check all crates and exercise the
three commands through the executable.
