//! XLSX (OOXML SpreadsheetML) reader and writer.
//!
//! NOTE: full implementation in progress. The public entry points below are the
//! frozen API the rest of the crate depends on.

use crate::core::error::Result;
use crate::core::model::Workbook;

mod reader;
mod shared_strings;
mod styles;
mod writer;
mod xmlutil;

pub use reader::read;
pub use writer::write;

/// Read an XLSX workbook from a path.
pub fn read_path(path: &std::path::Path) -> Result<Workbook> {
    let file = std::fs::File::open(path)?;
    read(file)
}

/// Write a workbook to an XLSX file at `path`.
pub fn write_path(wb: &Workbook, path: &std::path::Path) -> Result<()> {
    let file = std::fs::File::create(path)?;
    write(wb, file)
}

/// Detect whether bytes look like a ZIP (and therefore possibly XLSX).
pub fn looks_like_zip(magic: &[u8]) -> bool {
    magic.starts_with(b"PK\x03\x04") || magic.starts_with(b"PK\x05\x06")
}
