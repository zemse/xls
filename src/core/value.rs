//! Scalar cell values — the result type for evaluated cells and formula caches.

use super::error::CellError;

/// A scalar value that can live in a cell or be the cached result of a formula.
///
/// This is deliberately *scalar*: the formula engine has a richer internal
/// `Value` type (in `core::formula`) that additionally models arrays and range
/// references. Anything stored on a [`crate::core::model::Cell`] reduces to one
/// of these.
#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    /// A genuinely empty cell.
    Empty,
    Number(f64),
    Text(String),
    Bool(bool),
    Error(CellError),
}

impl CellValue {
    pub fn is_empty(&self) -> bool {
        matches!(self, CellValue::Empty)
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            CellValue::Number(n) => Some(*n),
            CellValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            CellValue::Empty => Some(0.0),
            _ => None,
        }
    }

    /// Plain, unformatted text rendering (no number-format applied).
    pub fn to_display_string(&self) -> String {
        match self {
            CellValue::Empty => String::new(),
            CellValue::Number(n) => format_number_general(*n),
            CellValue::Text(s) => s.clone(),
            CellValue::Bool(b) => {
                if *b {
                    "TRUE".into()
                } else {
                    "FALSE".into()
                }
            }
            CellValue::Error(e) => e.as_str().to_string(),
        }
    }
}

impl Default for CellValue {
    fn default() -> Self {
        CellValue::Empty
    }
}

/// Render a number the way Excel's "General" format does: shortest round-trip
/// representation, no trailing zeros, integers without a decimal point.
pub fn format_number_general(n: f64) -> String {
    if n == 0.0 {
        return "0".to_string();
    }
    if !n.is_finite() {
        return if n.is_nan() {
            "NaN".into()
        } else if n > 0.0 {
            "Inf".into()
        } else {
            "-Inf".into()
        };
    }
    if n.fract() == 0.0 && n.abs() < 1e15 {
        return format!("{}", n as i64);
    }
    // Use Rust's shortest float formatting, which round-trips.
    let s = format!("{n}");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn general_number_format() {
        assert_eq!(format_number_general(0.0), "0");
        assert_eq!(format_number_general(1.0), "1");
        assert_eq!(format_number_general(1.5), "1.5");
        assert_eq!(format_number_general(-42.0), "-42");
        assert_eq!(format_number_general(1000000.0), "1000000");
    }

    #[test]
    fn coercion() {
        assert_eq!(CellValue::Bool(true).as_number(), Some(1.0));
        assert_eq!(CellValue::Empty.as_number(), Some(0.0));
        assert_eq!(CellValue::Text("x".into()).as_number(), None);
    }
}
