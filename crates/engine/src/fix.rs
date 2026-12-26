use crate::Diagnostic;
use crate::Document;
use crate::EditError;
use crate::Engine;
use crate::apply_edits;

impl Engine {
    /// Apply one pass of fixes to the given snapshot.
    pub fn fix(&self, document: &Document<'_>) -> Result<String, EditError> {
        let diagnostics = self.lint(document);
        let mut changes = apply_edits([document], diagnostics.iter().flat_map(Diagnostic::fix))?;
        Ok(changes
            .remove(&document.id())
            .unwrap_or_else(|| document.text().to_owned()))
    }
}
