//! Integration tests over the handcrafted fixtures in `tests/fixtures/`.

use std::path::PathBuf;

use xls::core::value::CellValue;
use xls::core::{CellError, open_path};

fn fixture(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(rel)
}

#[test]
fn csv_basic_quoted_comma() {
    let wb = open_path(&fixture("csv/basic.csv")).unwrap();
    let s = &wb.sheets[0];
    assert_eq!(s.value(0, 0), CellValue::Text("name".into()));
    assert_eq!(s.value(1, 0), CellValue::Text("Alice".into()));
    assert_eq!(s.value(1, 1), CellValue::Number(30.0));
    // quoted field containing a comma stays one field
    assert_eq!(s.value(2, 2), CellValue::Text("Portland, OR".into()));
}

#[test]
fn csv_bom_is_stripped() {
    let wb = open_path(&fixture("csv/bom_utf8.csv")).unwrap();
    // header "id" must not carry the BOM bytes
    assert_eq!(wb.sheets[0].value(0, 0), CellValue::Text("id".into()));
    assert_eq!(wb.sheets[0].value(1, 1), CellValue::Number(100.0));
}

#[test]
fn csv_semicolon_autodetect() {
    let wb = open_path(&fixture("csv/semicolon.csv")).unwrap();
    assert_eq!(wb.sheets[0].value(1, 1), CellValue::Number(2.0));
}

#[test]
fn csv_quoted_newlines_and_escapes() {
    let wb = open_path(&fixture("csv/quoted_newlines.csv")).unwrap();
    let s = &wb.sheets[0];
    assert_eq!(s.value(0, 1), CellValue::Text("multi\nline".into()));
    assert_eq!(
        s.value(1, 1),
        CellValue::Text("has \"quotes\" inside".into())
    );
}

#[test]
fn csv_crlf_and_cr() {
    let crlf = open_path(&fixture("csv/crlf.csv")).unwrap();
    assert_eq!(crlf.sheets[0].value(2, 2), CellValue::Number(6.0));
    let cr = open_path(&fixture("csv/cr_only.csv")).unwrap();
    assert_eq!(cr.sheets[0].value(1, 0), CellValue::Number(1.0));
}

#[test]
fn csv_leading_zero_stays_text() {
    let wb = open_path(&fixture("csv/edge_types.csv")).unwrap();
    // "007" must not be coerced to the number 7
    assert_eq!(wb.sheets[0].value(2, 0), CellValue::Text("007".into()));
    assert_eq!(
        wb.sheets[0].value(1, 0),
        CellValue::Text("Widget, Deluxe".into())
    );
}

#[test]
fn xlsx_known_values() {
    let wb = open_path(&fixture("xlsx/sample.xlsx")).unwrap();
    assert_eq!(wb.sheets.len(), 2);
    let s = &wb.sheets[0];
    assert_eq!(s.name, "Data");
    assert_eq!(s.value(0, 0), CellValue::Number(42.0));
    assert_eq!(s.value(0, 1), CellValue::Text("hello".into()));
    assert_eq!(s.value(1, 0), CellValue::Bool(true));
    assert_eq!(s.value(1, 1), CellValue::Error(CellError::Div0));
    // formula cached value
    assert_eq!(s.value(2, 2), CellValue::Number(30.0));
    // merged region preserved
    assert!(s.merged.iter().any(|m| m.to_a1() == "A5:C5"));
    // date format applied on display
    assert_eq!(wb.display_cell(0, 0, 2), "2023-03-15");
    // second sheet
    assert_eq!(wb.sheets[1].value(4, 0), CellValue::Number(5.0));
}

#[test]
fn xls_known_values() {
    let wb = open_path(&fixture("xls/sample.xls")).unwrap();
    assert_eq!(wb.sheets.len(), 2);
    let s = &wb.sheets[0];
    assert_eq!(s.name, "Data");
    assert_eq!(s.value(0, 0), CellValue::Number(42.0));
    assert_eq!(s.value(0, 1), CellValue::Text("hello".into()));
    assert_eq!(s.value(1, 0), CellValue::Bool(true));
    assert_eq!(s.value(1, 1), CellValue::Error(CellError::Div0));
    assert_eq!(s.value(2, 2), CellValue::Number(30.0));
    assert!(s.merged.iter().any(|m| m.to_a1() == "A5:C5"));
    assert_eq!(wb.sheets[1].value(4, 0), CellValue::Number(5.0));
}
