//! XLSX (OOXML SpreadsheetML) writer.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Seek, Write};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::core::addr::{CellAddress, col_index_to_letters};
use crate::core::dates::DateSystem;
use crate::core::error::{Error, Result};
use crate::core::model::{Cell, Sheet, Visibility, Workbook};
use crate::core::value::CellValue;

use super::styles::write_styles;
use super::xmlutil::{needs_preserve, xml_escape};

/// Write a workbook as XLSX to any seekable writer.
pub fn write<W: Write + Seek>(wb: &Workbook, writer: W) -> Result<()> {
    let mut zip = ZipWriter::new(writer);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    // Build the shared string table (dedup) from all text cells.
    let (sst, sst_index) = build_shared_strings(wb);

    // -- [Content_Types].xml --
    let content_types = build_content_types(wb);
    start(&mut zip, "[Content_Types].xml", &opts)?;
    zip.write_all(content_types.as_bytes())?;

    // -- _rels/.rels --
    start(&mut zip, "_rels/.rels", &opts)?;
    zip.write_all(ROOT_RELS.as_bytes())?;

    // -- xl/workbook.xml --
    start(&mut zip, "xl/workbook.xml", &opts)?;
    zip.write_all(build_workbook_xml(wb).as_bytes())?;

    // -- xl/_rels/workbook.xml.rels --
    start(&mut zip, "xl/_rels/workbook.xml.rels", &opts)?;
    zip.write_all(build_workbook_rels(wb).as_bytes())?;

    // -- xl/sharedStrings.xml --
    start(&mut zip, "xl/sharedStrings.xml", &opts)?;
    zip.write_all(build_shared_strings_xml(&sst).as_bytes())?;

    // -- xl/styles.xml --
    start(&mut zip, "xl/styles.xml", &opts)?;
    zip.write_all(&write_styles(&wb.styles))?;

    // -- worksheets --
    for (i, sheet) in wb.sheets.iter().enumerate() {
        let path = format!("xl/worksheets/sheet{}.xml", i + 1);
        start(&mut zip, &path, &opts)?;
        let xml = build_worksheet_xml(wb, sheet, &sst_index);
        zip.write_all(xml.as_bytes())?;
    }

    // -- docProps/core.xml + app.xml --
    start(&mut zip, "docProps/core.xml", &opts)?;
    zip.write_all(build_core_props(wb).as_bytes())?;
    start(&mut zip, "docProps/app.xml", &opts)?;
    zip.write_all(build_app_props(wb).as_bytes())?;

    // -- preserved opaque parts (verbatim) --
    // Skip parts we generate ourselves and rels/content-types to avoid conflicts.
    for part in &wb.opaque {
        let n = part.name.as_str();
        if is_generated(n) {
            continue;
        }
        start(&mut zip, n, &opts)?;
        zip.write_all(&part.data)?;
    }

    zip.finish().map_err(|e| Error::Zip(e.to_string()))?;
    Ok(())
}

fn is_generated(name: &str) -> bool {
    name == "[Content_Types].xml"
        || name == "_rels/.rels"
        || name == "xl/workbook.xml"
        || name == "xl/_rels/workbook.xml.rels"
        || name == "xl/sharedStrings.xml"
        || name == "xl/styles.xml"
        || name == "xl/calcChain.xml"
        || name == "docProps/core.xml"
        || name == "docProps/app.xml"
        || (name.starts_with("xl/worksheets/sheet") && name.ends_with(".xml"))
}

fn start<W: Write + Seek>(
    zip: &mut ZipWriter<W>,
    name: &str,
    opts: &SimpleFileOptions,
) -> Result<()> {
    zip.start_file(name, *opts)
        .map_err(|e| Error::Zip(e.to_string()))
}

fn build_shared_strings(wb: &Workbook) -> (Vec<String>, HashMap<String, usize>) {
    let mut list: Vec<String> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for sheet in &wb.sheets {
        for cell in sheet.cells.values() {
            if let Cell::Text(s) = cell {
                if !index.contains_key(s) {
                    index.insert(s.clone(), list.len());
                    list.push(s.clone());
                }
            }
        }
    }
    (list, index)
}

fn build_shared_strings_xml(sst: &[String]) -> String {
    let mut s = String::new();
    s.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    let _ = write!(
        s,
        r#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="{}" uniqueCount="{}">"#,
        sst.len(),
        sst.len()
    );
    for text in sst {
        if needs_preserve(text) {
            let _ = write!(
                s,
                r#"<si><t xml:space="preserve">{}</t></si>"#,
                xml_escape(text)
            );
        } else {
            let _ = write!(s, "<si><t>{}</t></si>", xml_escape(text));
        }
    }
    s.push_str("</sst>");
    s
}

fn build_content_types(wb: &Workbook) -> String {
    let mut s = String::new();
    s.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    s.push_str(r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#);
    s.push_str(r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#);
    s.push_str(r#"<Default Extension="xml" ContentType="application/xml"/>"#);
    // Common media defaults so preserved drawings/images don't break.
    s.push_str(r#"<Default Extension="png" ContentType="image/png"/>"#);
    s.push_str(r#"<Default Extension="jpeg" ContentType="image/jpeg"/>"#);
    s.push_str(r#"<Default Extension="emf" ContentType="image/x-emf"/>"#);
    s.push_str(r#"<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>"#);
    s.push_str(r#"<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#);
    s.push_str(r#"<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>"#);
    for i in 0..wb.sheets.len() {
        let _ = write!(
            s,
            r#"<Override PartName="/xl/worksheets/sheet{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#,
            i + 1
        );
    }
    s.push_str(r#"<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>"#);
    s.push_str(r#"<Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>"#);
    s.push_str("</Types>");
    s
}

const ROOT_RELS: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#,
    r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>"#,
    r#"<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>"#,
    r#"<Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/>"#,
    r#"</Relationships>"#
);

fn build_workbook_xml(wb: &Workbook) -> String {
    let mut s = String::new();
    s.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    s.push_str(r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">"#);
    if wb.date_system == DateSystem::Date1904 {
        s.push_str(r#"<workbookPr date1904="1"/>"#);
    }
    s.push_str("<sheets>");
    for (i, sheet) in wb.sheets.iter().enumerate() {
        let state = match sheet.visibility {
            Visibility::Visible => "",
            Visibility::Hidden => r#" state="hidden""#,
            Visibility::VeryHidden => r#" state="veryHidden""#,
        };
        let _ = write!(
            s,
            r#"<sheet name="{}" sheetId="{}"{} r:id="rId{}"/>"#,
            xml_escape(&sheet.name),
            i + 1,
            state,
            i + 1
        );
    }
    s.push_str("</sheets>");
    if !wb.defined_names.is_empty() {
        s.push_str("<definedNames>");
        for dn in &wb.defined_names {
            s.push_str("<definedName");
            let _ = write!(s, r#" name="{}""#, xml_escape(&dn.name));
            if let Some(scope) = dn.scope {
                let _ = write!(s, r#" localSheetId="{}""#, scope);
            }
            if dn.hidden {
                s.push_str(r#" hidden="1""#);
            }
            let _ = write!(s, ">{}</definedName>", xml_escape(&dn.refers_to));
        }
        s.push_str("</definedNames>");
    }
    s.push_str("</workbook>");
    s
}

fn build_workbook_rels(wb: &Workbook) -> String {
    let mut s = String::new();
    s.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    s.push_str(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    for i in 0..wb.sheets.len() {
        let _ = write!(
            s,
            r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{}.xml"/>"#,
            i + 1,
            i + 1
        );
    }
    let n = wb.sheets.len();
    let _ = write!(
        s,
        r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#,
        n + 1
    );
    let _ = write!(
        s,
        r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/>"#,
        n + 2
    );
    s.push_str("</Relationships>");
    s
}

fn build_worksheet_xml(wb: &Workbook, sheet: &Sheet, sst: &HashMap<String, usize>) -> String {
    let mut s = String::new();
    s.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    s.push_str(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">"#);

    // dimension
    let (max_row, max_col) = sheet.dimensions();
    if max_row > 0 && max_col > 0 {
        let start = CellAddress::new(0, 0).to_a1_relative();
        let end = CellAddress::new(max_row - 1, max_col - 1).to_a1_relative();
        let _ = write!(s, r#"<dimension ref="{}:{}"/>"#, start, end);
    } else {
        s.push_str(r#"<dimension ref="A1"/>"#);
    }

    // sheetViews with frozen panes
    if sheet.frozen.rows > 0 || sheet.frozen.cols > 0 {
        let top_left = CellAddress::new(sheet.frozen.rows, sheet.frozen.cols).to_a1_relative();
        s.push_str("<sheetViews><sheetView workbookViewId=\"0\">");
        let _ = write!(
            s,
            r#"<pane xSplit="{}" ySplit="{}" topLeftCell="{}" activePane="bottomRight" state="frozen"/>"#,
            sheet.frozen.cols, sheet.frozen.rows, top_left
        );
        s.push_str("</sheetView></sheetViews>");
    }

    // cols
    if !sheet.columns.is_empty() {
        s.push_str("<cols>");
        for (col, info) in &sheet.columns {
            let _ = write!(s, r#"<col min="{}" max="{}""#, col + 1, col + 1);
            if let Some(w) = info.width {
                let _ = write!(s, r#" width="{}" customWidth="1""#, w);
            }
            if info.hidden {
                s.push_str(r#" hidden="1""#);
            }
            s.push_str("/>");
        }
        s.push_str("</cols>");
    }

    // sheetData: group cells by row.
    s.push_str("<sheetData>");
    // Build a map row -> sorted cells (already sorted via BTreeMap ordering by (row,col)).
    let mut rows: Vec<u32> = Vec::new();
    // Combine cell rows + style-only rows + row-info rows.
    let mut row_set: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for &(r, _) in sheet.cells.keys() {
        row_set.insert(r);
    }
    for &(r, _) in sheet.styles.keys() {
        row_set.insert(r);
    }
    for &r in sheet.rows.keys() {
        row_set.insert(r);
    }
    rows.extend(row_set);

    for r in rows {
        let _ = write!(s, r#"<row r="{}""#, r + 1);
        if let Some(info) = sheet.rows.get(&r) {
            if let Some(h) = info.height {
                let _ = write!(s, r#" ht="{}" customHeight="1""#, h);
            }
            if info.hidden {
                s.push_str(r#" hidden="1""#);
            }
        }
        s.push('>');

        // Collect columns present in this row from cells and styles.
        let mut cols: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
        for (&(rr, cc), _) in sheet.cells.range((r, 0)..(r + 1, 0)) {
            debug_assert_eq!(rr, r);
            cols.insert(cc);
        }
        for (&(rr, cc), _) in sheet.styles.range((r, 0)..(r + 1, 0)) {
            debug_assert_eq!(rr, r);
            cols.insert(cc);
        }

        for c in cols {
            write_cell(&mut s, wb, sheet, r, c, sst);
        }
        s.push_str("</row>");
    }
    s.push_str("</sheetData>");

    // mergeCells
    if !sheet.merged.is_empty() {
        let _ = write!(s, r#"<mergeCells count="{}">"#, sheet.merged.len());
        for m in &sheet.merged {
            let a = m.start.to_a1_relative();
            let b = m.end.to_a1_relative();
            let _ = write!(s, r#"<mergeCell ref="{}:{}"/>"#, a, b);
        }
        s.push_str("</mergeCells>");
    }

    s.push_str("</worksheet>");
    s
}

fn write_cell(
    s: &mut String,
    _wb: &Workbook,
    sheet: &Sheet,
    r: u32,
    c: u32,
    sst: &HashMap<String, usize>,
) {
    let ref_a1 = format!("{}{}", col_index_to_letters(c), r + 1);
    let style = sheet.style_at(r, c);
    let cell = sheet.get(r, c);

    // Open <c>.
    let _ = write!(s, r#"<c r="{}""#, ref_a1);
    if let Some(si) = style {
        let _ = write!(s, r#" s="{}""#, si);
    }

    match cell {
        None | Some(Cell::Empty) => {
            // Style-only cell.
            s.push_str("/>");
        }
        Some(Cell::Number(n)) => {
            let _ = write!(s, "><v>{}</v></c>", fmt_num(*n));
        }
        Some(Cell::Bool(b)) => {
            let _ = write!(s, r#" t="b"><v>{}</v></c>"#, if *b { 1 } else { 0 });
        }
        Some(Cell::Error(e)) => {
            let _ = write!(s, r#" t="e"><v>{}</v></c>"#, xml_escape(e.as_str()));
        }
        Some(Cell::Text(text)) => {
            let idx = sst.get(text).copied().unwrap_or(0);
            let _ = write!(s, r#" t="s"><v>{}</v></c>"#, idx);
        }
        Some(Cell::Formula { expr, cached }) => {
            write_formula_cell(s, expr, cached);
        }
    }
}

fn write_formula_cell(s: &mut String, expr: &str, cached: &CellValue) {
    // Type attribute depends on cached value.
    let expr_clean = expr.strip_prefix('=').unwrap_or(expr);
    match cached {
        CellValue::Text(t) => {
            let _ = write!(
                s,
                r#" t="str"><f>{}</f><v>{}</v></c>"#,
                xml_escape(expr_clean),
                xml_escape(t)
            );
        }
        CellValue::Bool(b) => {
            let _ = write!(
                s,
                r#" t="b"><f>{}</f><v>{}</v></c>"#,
                xml_escape(expr_clean),
                if *b { 1 } else { 0 }
            );
        }
        CellValue::Error(e) => {
            let _ = write!(
                s,
                r#" t="e"><f>{}</f><v>{}</v></c>"#,
                xml_escape(expr_clean),
                xml_escape(e.as_str())
            );
        }
        CellValue::Number(n) => {
            let _ = write!(
                s,
                "><f>{}</f><v>{}</v></c>",
                xml_escape(expr_clean),
                fmt_num(*n)
            );
        }
        CellValue::Empty => {
            let _ = write!(s, "><f>{}</f></c>", xml_escape(expr_clean));
        }
    }
}

fn fmt_num(n: f64) -> String {
    if n == 0.0 {
        return "0".to_string();
    }
    if n.fract() == 0.0 && n.abs() < 1e15 {
        return format!("{}", n as i64);
    }
    format!("{}", n)
}

fn build_core_props(wb: &Workbook) -> String {
    let mut s = String::new();
    s.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    s.push_str(r#"<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">"#);
    if let Some(t) = &wb.metadata.title {
        let _ = write!(s, "<dc:title>{}</dc:title>", xml_escape(t));
    }
    if let Some(a) = &wb.metadata.author {
        let _ = write!(s, "<dc:creator>{}</dc:creator>", xml_escape(a));
    }
    if let Some(c) = &wb.metadata.created {
        let _ = write!(
            s,
            r#"<dcterms:created xsi:type="dcterms:W3CDTF">{}</dcterms:created>"#,
            xml_escape(c)
        );
    }
    if let Some(m) = &wb.metadata.modified {
        let _ = write!(
            s,
            r#"<dcterms:modified xsi:type="dcterms:W3CDTF">{}</dcterms:modified>"#,
            xml_escape(m)
        );
    }
    s.push_str("</cp:coreProperties>");
    s
}

fn build_app_props(wb: &Workbook) -> String {
    let mut s = String::new();
    s.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    s.push_str(r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes">"#);
    let app = wb.metadata.application.as_deref().unwrap_or("xls-rs");
    let _ = write!(s, "<Application>{}</Application>", xml_escape(app));
    if let Some(co) = &wb.metadata.company {
        let _ = write!(s, "<Company>{}</Company>", xml_escape(co));
    }
    s.push_str("</Properties>");
    s
}
