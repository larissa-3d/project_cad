//! A file written by an earlier version of the format, brought to the current
//! one step by step, version n to n + 1.
//!
//! Knows nothing of a part: it works on the document as a JSON value, whose
//! `schema_version` field says which version wrote it.

use serde_json::Value;

/// What turns a document written at version `from` into the same document at
/// `from + 1`. The chain stamps the new version; the step only reshapes.
pub struct Step {
    pub from: u32,
    pub apply: fn(Value) -> Value,
}

/// The steps leading to `current`, each taken from the version it leaves.
pub struct Chain<'a> {
    current: u32,
    steps: &'a [Step],
}

/// Why a document could not be brought to the current version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationError {
    NewerThanCurrent { version: u32, current: u32 },
    NoStepFrom { version: u32 },
    NoVersion,
    StepReturnedNoObject { from: u32 },
}

/// The chain of the format as it stands.
pub fn chain() -> Chain<'static> {
    Chain::new(1, &[])
}

impl<'a> Chain<'a> {
    pub fn new(current: u32, steps: &'a [Step]) -> Self {
        Self { current, steps }
    }

    pub fn migrate(&self, mut document: Value) -> Result<Value, MigrationError> {
        let mut version = version_of(&document)?;
        if version > self.current {
            return Err(MigrationError::NewerThanCurrent {
                version,
                current: self.current,
            });
        }
        while version < self.current {
            let step = self
                .steps
                .iter()
                .find(|step| step.from == version)
                .ok_or(MigrationError::NoStepFrom { version })?;
            document = (step.apply)(document);
            let fields = document
                .as_object_mut()
                .ok_or(MigrationError::StepReturnedNoObject { from: version })?;
            version += 1;
            fields.insert("schema_version".to_owned(), Value::from(version));
        }
        Ok(document)
    }
}

fn version_of(document: &Value) -> Result<u32, MigrationError> {
    document
        .get("schema_version")
        .and_then(Value::as_u64)
        .and_then(|version| u32::try_from(version).ok())
        .ok_or(MigrationError::NoVersion)
}
