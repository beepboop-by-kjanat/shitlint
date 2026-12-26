# shitlint-engine

Pass your rules to [`Engine::new`](src/lib.rs) and call `Engine::lint` with a
[`Document`](src/document.rs). Each rule can inspect the full text, individual
lines and the source path or URI. Use `Source::Anonymous` for text from standard
input.

Rules report half-open byte ranges through `Reporter::report`. For example,
in `"😀 \r\n"` the space occupies bytes `4..5`. It starts at Unicode scalar
column 1 and UTF-16 column 2. The engine counts both from zero.
A range like `5..6` splits the CRLF pair and returns `InvalidRange`.

The [custom rule test](../../tests/custom_rule.rs) adds a rule to the
[built-in checks](../rules/src/lib.rs) and runs it through all three interfaces.
