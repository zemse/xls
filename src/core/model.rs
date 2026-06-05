//! The in-memory spreadsheet data model: [`Workbook`], [`Sheet`], [`Cell`].

use std::collections::BTreeMap;

use super::addr::{CellAddress, CellRange};
use super::dates::DateSystem;
use super::error::CellError;
use super::numfmt;
use super::styles::StyleTable;
use super::value::CellValue;

/// A single stored cell. Mirrors the variants Excel persists; the cell's *style*
/// is held separately on the [`Sheet`] (a sparse map keyed by position) so that
/// blank-but-formatted cells round-trip.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// Empty (but possibly styled — see [`Sheet::style_at`]).
    Empty,
    Number(f64),
    Text(String),
    Bool(bool),
    Error(CellError),
    /// A formula cell: the source expression plus its last cached value.
    Formula {
        expr: String,
        cached: CellValue,
    },
}

impl Cell {
    /// The scalar value of this cell (formula → cached value).
    pub fn value(&self) -> CellValue {
        match self {
            Cell::Empty => CellValue::Empty,
            Cell::Number(n) => CellValue::Number(*n),
            Cell::Text(s) => CellValue::Text(s.clone()),
            Cell::Bool(b) => CellValue::Bool(*b),
            Cell::Error(e) => CellValue::Error(*e),
            Cell::Formula { cached, .. } => cached.clone(),
        }
    }

    pub fn from_value(v: CellValue) -> Cell {
        match v {
            CellValue::Empty => Cell::Empty,
            CellValue::Number(n) => Cell::Number(n),
            CellValue::Text(s) => Cell::Text(s),
            CellValue::Bool(b) => Cell::Bool(b),
            CellValue::Error(e) => Cell::Error(e),
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Cell::Empty)
    }

    pub fn is_formula(&self) -> bool {
        matches!(self, Cell::Formula { .. })
    }

    pub fn formula_text(&self) -> Option<&str> {
        match self {
            Cell::Formula { expr, .. } => Some(expr),
            _ => None,
        }
    }
}

/// Column metadata (width / hidden state).
#[derive(Debug, Clone, Copy)]
pub struct ColInfo {
    /// Width in character units (Excel's measure). `None` means default.
    pub width: Option<f64>,
    pub hidden: bool,
    pub style: Option<u32>,
}

impl Default for ColInfo {
    fn default() -> Self {
        ColInfo {
            width: None,
            hidden: false,
            style: None,
        }
    }
}

/// Row metadata (height / hidden state).
#[derive(Debug, Clone, Copy, Default)]
pub struct RowInfo {
    /// Height in points. `None` means default.
    pub height: Option<f64>,
    pub hidden: bool,
    pub style: Option<u32>,
}

/// Frozen-pane configuration: number of frozen rows/columns at the top-left.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrozenPanes {
    pub rows: u32,
    pub cols: u32,
}

/// Sheet visibility state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Visibility {
    #[default]
    Visible,
    Hidden,
    VeryHidden,
}

/// An opaque part preserved verbatim for round-trip (charts, drawings, pivots,
/// VBA, unknown XML parts or BIFF records).
#[derive(Debug, Clone)]
pub struct OpaquePart {
    /// Logical name/path (zip part name, or OLE stream name).
    pub name: String,
    pub data: Vec<u8>,
}

/// One worksheet.
#[derive(Debug, Clone)]
pub struct Sheet {
    pub name: String,
    pub visibility: Visibility,
    /// Sparse cell storage, ordered for writer convenience.
    pub cells: BTreeMap<(u32, u32), Cell>,
    /// Sparse style indices, keyed by cell position (into the workbook's [`StyleTable`]).
    pub styles: BTreeMap<(u32, u32), u32>,
    pub columns: BTreeMap<u32, ColInfo>,
    pub rows: BTreeMap<u32, RowInfo>,
    pub merged: Vec<CellRange>,
    pub frozen: FrozenPanes,
    /// Default column width / row height (character units / points).
    pub default_col_width: f64,
    pub default_row_height: f64,
    /// Sheet-scoped opaque parts (drawings, etc.).
    pub opaque: Vec<OpaquePart>,
}

impl Sheet {
    pub fn new(name: impl Into<String>) -> Self {
        Sheet {
            name: name.into(),
            visibility: Visibility::Visible,
            cells: BTreeMap::new(),
            styles: BTreeMap::new(),
            columns: BTreeMap::new(),
            rows: BTreeMap::new(),
            merged: Vec::new(),
            frozen: FrozenPanes::default(),
            default_col_width: 8.43,
            default_row_height: 15.0,
            opaque: Vec::new(),
        }
    }

    pub fn get(&self, row: u32, col: u32) -> Option<&Cell> {
        self.cells.get(&(row, col))
    }

    pub fn get_a1(&self, a1: &str) -> Option<&Cell> {
        let a = CellAddress::parse_a1(a1)?;
        self.get(a.row, a.col)
    }

    pub fn set(&mut self, row: u32, col: u32, cell: Cell) {
        if cell.is_empty() && !self.styles.contains_key(&(row, col)) {
            self.cells.remove(&(row, col));
        } else {
            self.cells.insert((row, col), cell);
        }
    }

    pub fn set_a1(&mut self, a1: &str, cell: Cell) -> bool {
        match CellAddress::parse_a1(a1) {
            Some(a) => {
                self.set(a.row, a.col, cell);
                true
            }
            None => false,
        }
    }

    pub fn style_at(&self, row: u32, col: u32) -> Option<u32> {
        self.styles.get(&(row, col)).copied()
    }

    pub fn set_style(&mut self, row: u32, col: u32, style: u32) {
        self.styles.insert((row, col), style);
    }

    pub fn value(&self, row: u32, col: u32) -> CellValue {
        self.get(row, col)
            .map(Cell::value)
            .unwrap_or(CellValue::Empty)
    }

    /// The used range as `(max_row, max_col)` exclusive bounds (0,0 if empty).
    pub fn dimensions(&self) -> (u32, u32) {
        let mut max_row = 0;
        let mut max_col = 0;
        for &(r, c) in self.cells.keys().chain(self.styles.keys()) {
            max_row = max_row.max(r + 1);
            max_col = max_col.max(c + 1);
        }
        (max_row, max_col)
    }

    /// Is `(row, col)` covered by (but not the anchor of) a merged region?
    pub fn is_merged_continuation(&self, row: u32, col: u32) -> bool {
        self.merged
            .iter()
            .any(|m| m.contains(row, col) && (m.start.row != row || m.start.col != col))
    }
}

/// A workbook-scoped or sheet-scoped defined name (named range / constant).
#[derive(Debug, Clone)]
pub struct DefinedName {
    pub name: String,
    /// The formula text the name refers to (e.g. `Sheet1!$A$1:$B$2`).
    pub refers_to: String,
    /// `None` for workbook scope, else the sheet index it is local to.
    pub scope: Option<usize>,
    pub hidden: bool,
}

/// Document metadata (Dublin Core-ish).
#[derive(Debug, Clone, Default)]
pub struct Metadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub company: Option<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
    pub application: Option<String>,
}

/// The top-level spreadsheet: a collection of [`Sheet`]s plus shared state.
#[derive(Debug, Clone)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
    pub styles: StyleTable,
    pub defined_names: Vec<DefinedName>,
    pub date_system: DateSystem,
    pub metadata: Metadata,
    /// Workbook-level opaque parts (themes, pivot caches, VBA project, …).
    pub opaque: Vec<OpaquePart>,
    /// Active sheet index for the TUI.
    pub active_sheet: usize,
}

impl Default for Workbook {
    fn default() -> Self {
        Workbook::new()
    }
}

impl Workbook {
    /// An empty workbook with a single blank sheet named `Sheet1`.
    pub fn new() -> Self {
        Workbook {
            sheets: vec![Sheet::new("Sheet1")],
            styles: StyleTable::default(),
            defined_names: Vec::new(),
            date_system: DateSystem::Date1900,
            metadata: Metadata::default(),
            opaque: Vec::new(),
            active_sheet: 0,
        }
    }

    /// A completely empty workbook with no sheets.
    pub fn empty() -> Self {
        Workbook {
            sheets: Vec::new(),
            styles: StyleTable::default(),
            defined_names: Vec::new(),
            date_system: DateSystem::Date1900,
            metadata: Metadata::default(),
            opaque: Vec::new(),
            active_sheet: 0,
        }
    }

    pub fn add_sheet(&mut self, name: impl Into<String>) -> usize {
        self.sheets.push(Sheet::new(name));
        self.sheets.len() - 1
    }

    pub fn sheet_by_name(&self, name: &str) -> Option<&Sheet> {
        self.sheets
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(name))
    }

    pub fn sheet_index(&self, name: &str) -> Option<usize> {
        self.sheets
            .iter()
            .position(|s| s.name.eq_ignore_ascii_case(name))
    }

    pub fn sheet_mut(&mut self, idx: usize) -> Option<&mut Sheet> {
        self.sheets.get_mut(idx)
    }

    /// Display text for a cell, applying its number format (date-aware).
    pub fn display_cell(&self, sheet_idx: usize, row: u32, col: u32) -> String {
        let Some(sheet) = self.sheets.get(sheet_idx) else {
            return String::new();
        };
        let value = sheet.value(row, col);
        match value {
            CellValue::Number(n) => {
                if let Some(style_idx) = sheet.style_at(row, col) {
                    if let Some(style) = self.styles.get(style_idx) {
                        if !style.number_format.is_empty()
                            && !style.number_format.eq_ignore_ascii_case("general")
                        {
                            return numfmt::format_value(n, &style.number_format, self.date_system);
                        }
                    }
                }
                super::value::format_number_general(n)
            }
            other => other.to_display_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::styles::CellStyle;
    use super::*;

    #[test]
    fn basic_workbook() {
        let mut wb = Workbook::new();
        assert_eq!(wb.sheets.len(), 1);
        let s = wb.sheet_mut(0).unwrap();
        s.set_a1("A1", Cell::Number(42.0));
        s.set_a1("B2", Cell::Text("hi".into()));
        assert_eq!(s.value(0, 0), CellValue::Number(42.0));
        assert_eq!(s.dimensions(), (2, 2));
    }

    #[test]
    fn empty_cells_pruned() {
        let mut s = Sheet::new("x");
        s.set(0, 0, Cell::Number(1.0));
        s.set(0, 0, Cell::Empty);
        assert!(s.get(0, 0).is_none());
    }

    #[test]
    fn display_with_format() {
        let mut wb = Workbook::new();
        let style_idx = {
            let mut st = CellStyle::default();
            st.number_format = "0.00".into();
            wb.styles.intern(st)
        };
        let s = wb.sheet_mut(0).unwrap();
        s.set(0, 0, Cell::Number(3.5));
        s.set_style(0, 0, style_idx);
        assert_eq!(wb.display_cell(0, 0, 0), "3.50");
    }
}
