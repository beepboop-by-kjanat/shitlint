use crate::Document;
use crate::DocumentId;
use crate::Position;
use std::collections::BTreeMap;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    document: DocumentId,
    range: Range<Position>,
}

impl Document<'_> {
    pub fn location(&self, bytes: Range<usize>) -> Option<Location> {
        Some(Location {
            document: self.id(),
            range: self.range(bytes)?,
        })
    }
}

impl Location {
    pub fn document(&self) -> DocumentId {
        self.document
    }

    pub fn range(&self) -> &Range<Position> {
        &self.range
    }

    pub fn bytes(&self) -> Range<usize> {
        self.range.start.byte()..self.range.end.byte()
    }

    pub fn replace(self, replacement: impl Into<String>) -> Edit {
        Edit {
            target: self,
            replacement: replacement.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub target: Location,
    pub replacement: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum EditError {
    MissingSnapshot(DocumentId),
    Conflict(Location, Location),
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingSnapshot(_) => {
                f.write_str("An edited document is missing or has changed. Recompute the edits.")
            }
            Self::Conflict(a, b) => write!(
                f,
                "Edits at byte ranges {:?} and {:?} conflict.",
                a.bytes(),
                b.bytes()
            ),
        }
    }
}
impl std::error::Error for EditError {}

fn normalize(group: &mut Vec<&Edit>) -> Result<(), EditError> {
    group.sort_by_key(|edit| {
        let bytes = edit.target.bytes();
        (bytes.start, bytes.end)
    });
    group.dedup();
    for pair in group.windows(2) {
        let a = &pair[0].target;
        let b = &pair[1].target;
        if a.bytes().end > b.bytes().start || a == b {
            return Err(EditError::Conflict(a.clone(), b.clone()));
        }
    }
    Ok(())
}

#[derive(Debug)]
pub struct DocumentEdits<'a> {
    pub document: &'a Document<'a>,
    pub edits: Vec<&'a Edit>,
}

/// Validate the complete plan before handing any group to an editor or renderer.
pub fn validated_edits<'a>(
    documents: impl IntoIterator<Item = &'a Document<'a>>,
    edits: impl IntoIterator<Item = &'a Edit>,
) -> Result<Vec<DocumentEdits<'a>>, EditError> {
    let originals: BTreeMap<_, _> = documents.into_iter().map(|d| (d.id(), d)).collect();
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for edit in edits {
        let id = edit.target.document();
        let original = originals.get(&id).ok_or(EditError::MissingSnapshot(id))?;
        if original.text()[edit.target.bytes()] != edit.replacement {
            groups.entry(id).or_default().push(edit);
        }
    }
    groups
        .into_iter()
        .map(|(id, mut edits)| {
            normalize(&mut edits)?;
            Ok(DocumentEdits {
                document: originals[&id],
                edits,
            })
        })
        .collect()
}

/// Return only changed documents. No input is mutated, even if a later edit fails.
pub fn apply_edits<'a>(
    documents: impl IntoIterator<Item = &'a Document<'a>>,
    edits: impl IntoIterator<Item = &'a Edit>,
) -> Result<BTreeMap<DocumentId, String>, EditError> {
    let mut changes = BTreeMap::new();
    for group in validated_edits(documents, edits)? {
        let original = group.document.text();
        let mut text = String::with_capacity(original.len());
        let mut cursor = 0;
        for edit in group.edits {
            let bytes = edit.target.bytes();
            text.push_str(&original[cursor..bytes.start]);
            text.push_str(&edit.replacement);
            cursor = bytes.end;
        }
        text.push_str(&original[cursor..]);
        if text != original {
            changes.insert(group.document.id(), text);
        }
    }
    Ok(changes)
}
