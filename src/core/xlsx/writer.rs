//! XLSX writer. (Implementation in progress.)

use std::io::{Seek, Write};

use crate::core::error::{Error, Result};
use crate::core::model::Workbook;

/// Write a workbook as XLSX to any seekable writer.
pub fn write<W: Write + Seek>(_wb: &Workbook, _writer: W) -> Result<()> {
    Err(Error::Unsupported("XLSX writing not yet implemented".into()))
}
