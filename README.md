# shitlint

Shitlint checks plain text and source files for trailing spaces and tabs, mixed
line endings and a missing final newline. The command line, language server
and MCP tools run the same checks.

## Install

With [Rust](https://rustup.rs/) installed, run these commands to build and
install `shitlint` from source.

```sh
git clone https://github.com/beepboop-by-kjanat/shitlint.git
cd shitlint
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

## Fix files

`shitlint fix` rewrites changed files in place. It removes trailing spaces and
tabs, matches every line ending to the first one and adds a final newline to
nonempty files. A file with no line endings gets LF. Check your paths first.
Removing two trailing spaces from Markdown can remove a hard line break.

```sh
shitlint check src
shitlint fix src
shitlint fix notes.txt
printf 'hello  \nworld' | shitlint fix -
```

The last command writes `hello\nworld\n` to standard output. Use `-` alone.
Directory scans follow the same ignore rules as `check`. Shitlint refuses to
replace symbolic links, read-only files and, on Unix, files with multiple
hard links. Each file is independent. A failure leaves earlier fixes in place.

After fixing, Shitlint prints any remaining findings to standard error. Exit
code 0 means the corrected text passes, 1 means findings remain and 2 means
an argument, input or output error occurred.

## Connect an editor

Set your editor's language server command to `shitlint` and its arguments to
`["lsp"]`. Select stdio as the transport. `shitlint lsp` checks the document
when you open it and after each edit, even before you save. Use your editor’s
Quick Fix command on a warning to apply its edits to the open document.

## Connect an MCP client

Run `shitlint mcp` over standard input and output with the project directory
as the working directory. `lint_file` accepts relative paths within that
directory.

| Tool        | Example arguments        |
| ----------- | ------------------------ |
| `lint_text` | `{"text":"hello  \n"}`   |
| `lint_file` | `{"path":"src/main.rs"}` |
| `fix_text`  | `{"text":"hello"}`       |

All three tools return a `diagnostics` array. Each finding includes the rule,
message, line and column, plus byte offsets `start` and `end`. The line and
column match the CLI. Byte offsets start at zero. The range includes `start` and
excludes `end`.

`fix_text` returns the corrected `text` and any diagnostics that remain. For
the example above it returns `{"text":"hello\n","diagnostics":[]}`. The MCP
server never writes files.

[Contributing to Shitlint](CONTRIBUTING.md)
