# shitlint-lsp

Configure your editor to launch `shitlint lsp`. The [executable](../../src/main.rs)
calls [`serve(engine)`](src/lib.rs) to exchange Language Server Protocol messages
over standard input and output.

The editor sends the URI, version and full text when you open or change a
document. The server checks unsaved edits and publishes warnings for that
version. For example, in `"😀 \r\n"` the trailing space spans UTF-16 columns
2 to 3 on line 0. Removing the space clears the warning on the next change.

The [protocol test](../../tests/interfaces.rs) checks ranges, edits and the
empty diagnostic list the server sends when you close the document.
