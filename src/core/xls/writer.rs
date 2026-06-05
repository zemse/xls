//! XLS (BIFF8) writer. (Implementation in progress.)

use std::io::{Seek, Write};

use crate::core::error::{Error, Result};
use crate::core::model::Workbook;

/// Write a workbook as XLS (BIFF8) to any seekable writer.
pub fn write<W: Write + Seek>(_wb: &Workbook, _writer: W) -> Result<()> {
    Err(Error::Unsupported("XLS writing not yet implemented".into()))
}
