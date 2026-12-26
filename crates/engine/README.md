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

## Fix text

Call `report_replacement(bytes, message, replacement)` to replace a highlighted
range. An empty range inserts text. An empty replacement deletes the range.
Use `report_with_fix(bytes, message, edits)` when the edits differ from the
highlight. `Engine::fix(&document)` applies one pass to a single document and
returns a new string. Call `Engine::lint` on the result to check it again.

## Rename a symbol across unsaved documents

Your language integration resolves each reference to its declaration and
checks whether the new name is valid in that scope. Give each `Symbol` one
definition and the locations of its references. The example changes only
the first occurrence of `x` in the second document.

```rust
use shitlint_engine::{Document, Source, Symbol, apply_edits, symbol_at};

let a = Document::new(Source::Uri("untitled:a"), "let x = 1");
let b = Document::new(Source::Uri("untitled:b"), "x + other.x");
let symbols = [Symbol {
    definition: a.location(4..5).unwrap(),
    references: vec![b.location(0..1).unwrap()],
}];
let symbol = symbol_at(&symbols, b.id(), 0).unwrap();
let edits = symbol.rename("count");
let changed = apply_edits([&a, &b], &edits).unwrap();
assert_eq!(changed[&a.id()], "let count = 1");
assert_eq!(changed[&b.id()], "count + other.x");
```

`symbol_at` takes a document ID and byte offset. It returns a symbol only
when exactly one matches. Each new `Document` gets its own ID, even if its URI
and text match a previous version. Recompute locations after an edit.

Use `validated_edits` to get edits grouped by document with access to
`document.source()`. Both `validated_edits` and `apply_edits` reject the whole
plan if a document is missing, a version has changed or edits conflict.
Neither changes the input documents.
