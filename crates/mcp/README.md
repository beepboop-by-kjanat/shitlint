# shitlint-mcp

Launch `shitlint mcp` in the project directory. The [executable](../../src/main.rs)
calls [`serve(engine)`](src/lib.rs) to offer two tools over standard input
and output.

- Call `lint_text` with `{"text":"hello"}` to check a draft. The missing newline
  appears at line 1, column 6. Both byte offsets are 5, the insertion point.
- Call `lint_file` with `{"path":"src/main.rs"}` to check a regular file. The
  server resolves the path inside its working directory and uses
  [`read_text`](../files/src/lib.rs) to validate the input.

Both tools return a `diagnostics` array in `structuredContent`. The
[protocol test](../../tests/interfaces.rs) compares their results and checks
how the server handles paths outside the project.
