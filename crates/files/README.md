# shitlint-files

Use [`visit_files`](src/lib.rs) to check a path or scan a directory. It respects
`.gitignore` and `.ignore` and calls your function with each file's path and text
or an error.

Suppose `assets/logo.png` contains a NUL byte. The [CLI](../cli/src/lib.rs)
skips the image during `shitlint check assets`. If you run
`shitlint check assets/logo.png`, the CLI reports the NUL byte and exits with
code 2. Invalid UTF-8 follows the same rule.

Use [`read_text`](src/lib.rs) for an open stream. The CLI uses it for standard
input. The [MCP server](../mcp/src/lib.rs) opens one file inside its working
directory and passes it to `read_text` for `lint_file`. Both MCP's `lint_text`
and the [language server](../lsp/src/lib.rs) pass client text directly to the
engine.
