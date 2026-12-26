# shitlint-mcp

Run `shitlint mcp` in your project directory or call `shitlint_mcp::serve(engine)`
to use your own rules. Both serve three Model Context Protocol tools over stdio.

- Call `lint_text` with `{"text":"hello"}` to check a draft. The missing newline
  appears at line 1, column 6. Both byte offsets are 5, the insertion point.
- Call `lint_file` with `{"path":"src/main.rs"}` to check a regular UTF-8 file
  inside the working directory. Use a relative path without `..` components.
- Call `fix_text` with `{"text":"hello"}` to get `{"text":"hello\n","diagnostics":[]}`.
  The server reports remaining findings against the corrected text.

All three tools return a `diagnostics` array in `structuredContent`. Each entry
includes `rule`, `message`, `line`, `column`, `start` and `end`.
