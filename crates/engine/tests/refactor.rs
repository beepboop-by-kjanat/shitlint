use shitlint_engine::Document;
use shitlint_engine::EditError;
use shitlint_engine::Engine;
use shitlint_engine::Rule;
use shitlint_engine::Source;
use shitlint_engine::Symbol;
use shitlint_engine::apply_edits;
use shitlint_engine::symbol_at;
use shitlint_engine::validated_edits;

#[test]
fn renames_only_resolved_references_across_unsaved_documents() {
    let a = Document::new(Source::Uri("untitled:a"), "let é = 1");
    let b = Document::new(Source::Uri("untitled:b"), "😀é + é");
    let c = Document::new(Source::Uri("untitled:c"), "let é = 2");
    let first = Symbol {
        definition: a.location(4..6).unwrap(),
        references: vec![b.location(4..6).unwrap()],
    };
    let second = Symbol {
        definition: c.location(4..6).unwrap(),
        references: vec![b.location(9..11).unwrap()],
    };
    assert_ne!(first.definition, second.definition);
    let symbols = [first, second];
    let resolved = symbol_at(&symbols, b.id(), 4).unwrap();
    assert_eq!(resolved.definition, symbols[0].definition);
    assert_eq!(
        symbol_at(&symbols, b.id(), 9).unwrap().definition,
        symbols[1].definition
    );
    assert!(symbol_at(&symbols, b.id(), 6).is_none());
    assert_eq!(
        symbol_at(&symbols, a.id(), 4).unwrap().definition,
        resolved.definition
    );
    let edits = resolved.rename("renamed");
    let groups = validated_edits([&a, &b, &c], &edits).unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[1].document.source(), b.source());
    let changes = apply_edits([&a, &b, &c], &edits).unwrap();
    assert_eq!(changes.len(), 2);
    assert_eq!(changes[&a.id()], "let renamed = 1");
    assert_eq!(changes[&b.id()], "😀renamed + é");
    assert_eq!(b.text(), "😀é + é");
    let mut ambiguous = symbols;
    ambiguous[1].references.push(b.location(4..6).unwrap());
    assert!(symbol_at(&ambiguous, b.id(), 4).is_none());
    let newer = Document::new(b.source(), b.text());
    assert_eq!(
        apply_edits([&a, &newer, &c], &edits),
        Err(EditError::MissingSnapshot(b.id()))
    );
    assert!(a.location(4..5).is_none());
    let mut conflicting = edits;
    conflicting.push(b.location(0..6).unwrap().replace("x"));
    assert!(matches!(
        apply_edits([&a, &b], &conflicting),
        Err(EditError::Conflict(..))
    ));
    assert_eq!(a.text(), "let é = 1");
}

#[test]
fn a_fix_can_edit_multiple_documents_away_from_its_highlight() {
    let a = Document::new(Source::Uri("untitled:a"), "a+b");
    let b = Document::new(Source::Uri("untitled:b"), "a");
    let reference = b.location(0..1).unwrap();
    let engine = Engine::new([Rule::new("rename", move |doc, r| {
        let symbol = Symbol {
            definition: doc.location(0..1).unwrap(),
            references: vec![reference.clone()],
        };
        r.report_with_fix(1..2, "Rename the operand.", symbol.rename("x"))
            .unwrap();
    })])
    .unwrap();
    let diagnostics = engine.lint(&a);
    assert_eq!(diagnostics[0].bytes(), 1..2);
    let edits = diagnostics[0].fix();
    let updates = apply_edits([&a, &b], edits).unwrap();
    assert_eq!(updates[&a.id()], "x+b");
    assert_eq!(updates[&b.id()], "x");
    assert_eq!(engine.fix(&a), Err(EditError::MissingSnapshot(b.id())));
    assert_eq!(
        validated_edits([&a], edits).unwrap_err(),
        EditError::MissingSnapshot(b.id())
    );
}

#[test]
fn validates_duplicate_and_competing_edits() {
    let doc = Document::new(Source::Anonymous, "😀\r\n");
    assert!(doc.location(4..5).is_none());
    let insert = doc.location(4..4).unwrap();
    let edits = [insert.clone().replace("!"), insert.clone().replace("!")];
    assert_eq!(apply_edits([&doc], &edits).unwrap()[&doc.id()], "😀!\r\n");
    let conflict = [insert.clone().replace("!"), insert.replace("?")];
    assert!(matches!(
        validated_edits([&doc], &conflict),
        Err(EditError::Conflict(..))
    ));
    assert!(matches!(
        apply_edits([&doc], &conflict),
        Err(EditError::Conflict(..))
    ));
}
