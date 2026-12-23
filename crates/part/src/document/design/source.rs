//! The STEP file a part stands on, in the archive as it was imported.

use std::io::{self, Cursor, ErrorKind, Read, Seek, Write};

use zip::result::ZipError;

use crate::errors::PartFileError;
use crate::history::{Import, LONGEST_IMPORT};

/// The import is the first step of the part and the only one of its kind, so the
/// file has one place.
const SOURCE_ENTRY: &str = "design/import-0/source.step";

/// A part is written at the end of every gesture and its file never changes, so
/// it is deflated once and copied as it is from then on.
pub(super) fn write<W: Write + Seek>(
    archive: &mut zip::ZipWriter<W>,
    options: zip::write::SimpleFileOptions,
    import: &Import,
) -> Result<(), PartFileError> {
    let packed = import.packed(|bytes| packed(bytes, options))?;
    let mut alone = zip::ZipArchive::new(Cursor::new(packed))?;
    archive.raw_copy_file(alone.by_index_raw(0)?)?;
    Ok(())
}

/// An archive of the file alone, under the name it has in a part's.
fn packed(bytes: &[u8], options: zip::write::SimpleFileOptions) -> Result<Vec<u8>, ZipError> {
    let mut alone = zip::ZipWriter::new(Cursor::new(Vec::new()));
    alone.start_file(SOURCE_ENTRY, options)?;
    alone.write_all(bytes)?;
    Ok(alone.finish()?.into_inner())
}

/// The file the archive holds, imported under `name`. No more of it is inflated
/// than an import takes, whatever length the archive claims for it.
pub(super) fn read<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    name: String,
) -> Result<Import, PartFileError> {
    let entry = archive
        .by_name(SOURCE_ENTRY)
        .map_err(|_| PartFileError::MissingEntry(SOURCE_ENTRY.to_string()))?;
    let mut bytes = Vec::new();
    entry
        .take(LONGEST_IMPORT + 1)
        .read_to_end(&mut bytes)
        .map_err(ZipError::from)?;
    let import = Import::new(name, bytes);
    if import.is_too_long() {
        return Err(ZipError::from(io::Error::from(ErrorKind::FileTooLarge)).into());
    }
    Ok(import)
}
