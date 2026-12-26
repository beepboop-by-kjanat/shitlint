# shitlint-engine

Pass your rules to [`Engine::new`](src/engine.rs) and call `Engine::lint` with a
[`Document`](src/document.rs). Each rule can inspect the full text, individual
lines and the source path or URI. Use `Source::Anonymous` for standard input
or text from `lint_text`.

[`Rule::new`](src/rule.rs) takes a unique ID and a function or closure.
`Engine::new` returns `RegistrationError` for a blank or duplicate ID.

[`Reporter::report`](src/diagnostic.rs) takes a byte range and a message.
In `"😀 \r\n"`, the space occupies bytes `4..5` and starts at column 1 when
counting Unicode scalar values from zero. A range of `5..6` splits the CRLF
pair, so `report` returns `InvalidRange`.
