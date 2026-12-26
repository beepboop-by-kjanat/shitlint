# shitlint-lsp

Run `shitlint lsp` from your editor or call `shitlint_lsp::serve(engine)`
to use your own rules. Both use the Language Server Protocol over stdio.

Your editor sends the URI, version and full text when you open or change a
document. Shitlint publishes warnings for that version and clears them when
you close the document.

LSP positions count lines and UTF-16 code units from zero. In `"😀 \r\n"`,
the trailing space spans columns 2 to 3 on line 0.

Request `textDocument/codeAction` with kind `quickfix` for the affected range.
Each action includes all edits for one finding and the document version
the edits apply to. Your editor decides whether to apply them.
