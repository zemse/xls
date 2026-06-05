//! XLS (BIFF8) reader. (Implementation in progress.)

use std::io::{Read, Seek};

use crate::core::error::{Error, Result};
use crate::core::model::Workbook;

/// Read an XLS workbook from any seekable reader.
pub fn read<R: Read + Seek>(_reader: R) -> Result<Workbook> {
    Err(Error::Unsupported("XLS reading not yet implemented".into()))
}
