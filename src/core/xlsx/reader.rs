//! XLSX reader. (Implementation in progress.)

use std::io::{Read, Seek};

use crate::core::error::{Error, Result};
use crate::core::model::Workbook;

/// Read an XLSX workbook from any seekable reader.
pub fn read<R: Read + Seek>(_reader: R) -> Result<Workbook> {
    Err(Error::Unsupported("XLSX reading not yet implemented".into()))
}
