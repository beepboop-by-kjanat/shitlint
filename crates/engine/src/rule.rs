use crate::Document;
use crate::Reporter;

type Check = dyn Fn(&Document<'_>, &mut Reporter<'_>) + Send + Sync;

pub struct Rule {
    id: &'static str,
    pub(crate) check: Box<Check>,
}

impl Rule {
    pub fn new(
        id: &'static str,
        check: impl Fn(&Document<'_>, &mut Reporter<'_>) + Send + Sync + 'static,
    ) -> Self {
        Self {
            id,
            check: Box::new(check),
        }
    }

    pub fn id(&self) -> &'static str {
        self.id
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegistrationError {
    EmptyId,
    DuplicateId(&'static str),
}

impl std::fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyId => f.write_str("Supply a rule ID."),
            Self::DuplicateId(id) => write!(f, "Duplicate rule ID '{id}'."),
        }
    }
}

impl std::error::Error for RegistrationError {}

pub(crate) fn register(
    rules: impl IntoIterator<Item = Rule>,
) -> Result<Vec<Rule>, RegistrationError> {
    let mut ids = std::collections::HashSet::new();
    rules
        .into_iter()
        .map(|rule| {
            if rule.id.trim().is_empty() {
                return Err(RegistrationError::EmptyId);
            }
            if !ids.insert(rule.id) {
                return Err(RegistrationError::DuplicateId(rule.id));
            }
            Ok(rule)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_and_duplicate_rule_ids() {
        let rule = || Rule::new("same", |_, _| {});
        let duplicate = register([rule(), rule()]).err().unwrap();
        assert_eq!(duplicate, RegistrationError::DuplicateId("same"));
        assert_eq!(duplicate.to_string(), "Duplicate rule ID 'same'.");
        let empty = register([Rule::new(" ", |_, _| {})]).err().unwrap();
        assert_eq!(empty, RegistrationError::EmptyId);
        assert_eq!(empty.to_string(), "Supply a rule ID.");
    }
}
