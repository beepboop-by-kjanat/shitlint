use crate::Edit;
use crate::Location;

/// A language integration resolves references to a specific declaration.
#[derive(Debug)]
pub struct Symbol {
    pub definition: Location,
    pub references: Vec<Location>,
}

impl Symbol {
    pub fn rename(&self, new_name: &str) -> Vec<Edit> {
        std::iter::once(&self.definition)
            .chain(&self.references)
            .map(|location| location.clone().replace(new_name))
            .collect()
    }
}

/// Find a declaration or use at a zero-based byte offset. Ambiguous matches have no unique target.
pub fn symbol_at(symbols: &[Symbol], document: crate::DocumentId, byte: usize) -> Option<&Symbol> {
    let mut matches = symbols.iter().filter(|symbol| {
        std::iter::once(&symbol.definition)
            .chain(&symbol.references)
            .any(|location| location.document() == document && location.bytes().contains(&byte))
    });
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}
