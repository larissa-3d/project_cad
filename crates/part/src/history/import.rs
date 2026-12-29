//! The STEP file a part stands on, kept whole as the first thing done to it.

use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, OnceLock};

use larissa_solid::Body;
use larissa_solid::step::{self, Unread};

use super::{History, Operation, Step, StepKind};

/// The longest STEP file a part stands on, in bytes: the whole of it is held in
/// memory, and a damaged archive can claim any length.
pub const LONGEST_IMPORT: u64 = 256 * 1024 * 1024;

/// Why no part stands on an import.
#[derive(Debug)]
pub(crate) enum NoBody {
    /// The reader's reason for declining its file.
    Unread(Unread),
    /// Its file holds several solids, and a part stands on one.
    Several,
}

/// A STEP file another program wrote, and the solid it holds.
///
/// A replay works on a clone of the history, so the reading is shared by every
/// clone: the file is read once, however many times the part is rebuilt. It is
/// packed once too, however many times the part is saved.
#[derive(Clone)]
pub struct Import {
    name: String,
    /// As they were read, and not the text they stand for: an exporter may
    /// write a name in another encoding, which a text would lose.
    bytes: Arc<Vec<u8>>,
    read: Arc<OnceLock<Result<Vec<Body>, Unread>>>,
    packed: Arc<OnceLock<Vec<u8>>>,
    digest: Arc<OnceLock<u64>>,
}

impl Import {
    pub(crate) fn new(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            bytes: Arc::new(bytes.into()),
            read: Arc::default(),
            packed: Arc::default(),
            digest: Arc::default(),
        }
    }

    /// The same import, `body` being what its file was already read as.
    pub(crate) fn read_as(self, body: Body) -> Self {
        Self {
            read: Arc::new(OnceLock::from(Ok(vec![body]))),
            ..self
        }
    }

    /// The name of the file, its extension included.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// A digest of its name and of its bytes, made at the first call and kept:
    /// the same for the same file in every process of one build.
    pub fn digest(&self) -> u64 {
        *self.digest.get_or_init(|| {
            let mut digest = DefaultHasher::new();
            (&self.name, &self.bytes).hash(&mut digest);
            digest.finish()
        })
    }

    pub(crate) fn is_too_long(&self) -> bool {
        self.bytes.len() as u64 > LONGEST_IMPORT
    }

    /// What `pack` makes of the file, made at the first call and kept.
    pub(crate) fn packed<E>(
        &self,
        pack: impl FnOnce(&[u8]) -> Result<Vec<u8>, E>,
    ) -> Result<&[u8], E> {
        if let Some(packed) = self.packed.get() {
            return Ok(packed);
        }
        let packed = pack(&self.bytes)?;
        Ok(self.packed.get_or_init(|| packed))
    }

    /// The solids the file holds, never none, read again at every call.
    ///
    /// Bytes that are not text are left for the reader to decline: an
    /// exporter writing a name in another encoding has still written solids.
    pub(crate) fn bodies(&self) -> Result<Vec<Body>, Unread> {
        step::read(&String::from_utf8_lossy(&self.bytes), 1.0)
    }

    /// The solid the file holds, or why a part does not stand on it.
    pub(crate) fn body(&self) -> Result<&Body, NoBody> {
        match self.read.get_or_init(|| self.bodies()).as_deref() {
            Ok([body]) => Ok(body),
            Ok(_) => Err(NoBody::Several),
            Err(unread) => Err(NoBody::Unread(unread.clone())),
        }
    }
}

impl PartialEq for Import {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && (Arc::ptr_eq(&self.bytes, &other.bytes) || self.bytes == other.bytes)
    }
}

/// The name of the file and how long it is, and not a megabyte of its bytes.
impl fmt::Debug for Import {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (&self.name, self.bytes.len()).fmt(f)
    }
}

impl History {
    /// The file the part stands on, when it stands on one.
    pub(crate) fn import(&self) -> Option<&Import> {
        match self.operations.first() {
            Some(Operation::Import(import)) => Some(import),
            _ => None,
        }
    }

    /// How few operations undo and rewinding leave in effect: the import, when
    /// there is one. Undone, it would be dropped by the next thing drawn, and
    /// the part would have lost the file it stands on.
    pub(super) fn floor(&self) -> usize {
        usize::from(self.import().is_some())
    }

    /// Where rewinding to `applied` operations stops: no further than the last,
    /// nor than the import.
    pub(crate) fn nearest_to(&self, applied: usize) -> usize {
        applied.min(self.operations.len()).max(self.floor())
    }

    /// Whether there is anything to compact: something was done to the part,
    /// undone or not, other than laying the import it stands on.
    pub fn can_compact(&self) -> bool {
        self.operations.len() > self.floor()
    }

    /// Whether an import listed first is the first thing done, and in effect:
    /// a file altered by hand may say otherwise.
    pub(super) fn stands_on_what_it_lists(&self) -> bool {
        let listed = self.steps.first().map(Step::kind) == Some(StepKind::Import);
        listed == self.import().is_some() && self.floor() <= self.applied
    }
}

#[cfg(test)]
mod tests;
