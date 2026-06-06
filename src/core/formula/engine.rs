//! The recalculation engine: parse formulas, build a dependency graph among
//! formula cells, order them with a topological sort, evaluate, and write back
//! cached values. Detects circular references and always re-evaluates volatile
//! formulas.

use std::collections::{HashMap, HashSet, VecDeque};

use super::ast::{Expr, SheetSpec};
use super::context::CellRef;
use super::eval::Evaluator;
use super::functions::Registry;
use super::parse;
use super::value::Value;
use crate::core::error::CellError;
use crate::core::model::{Cell, Workbook};

/// A cell coordinate including its sheet.
pub type Coord = (usize, u32, u32);

/// A resolved range of cells (for dependency overlap tests).
#[derive(Clone, Copy)]
struct RangeDep {
    sheet: usize,
    r0: u32,
    c0: u32,
    r1: u32,
    c1: u32,
}

impl RangeDep {
    fn contains(&self, sheet: usize, row: u32, col: u32) -> bool {
        sheet == self.sheet && row >= self.r0 && row <= self.r1 && col >= self.c0 && col <= self.c1
    }
}

/// The persistent calculation engine for a workbook. Holds the function
/// registry and a cache of parsed ASTs keyed by formula text.
pub struct Engine {
    pub registry: Registry,
    ast_cache: HashMap<String, std::rc::Rc<Expr>>,
}

impl Default for Engine {
    fn default() -> Self {
        Engine::new()
    }
}

/// The outcome of a recalculation pass.
#[derive(Debug, Default)]
pub struct RecalcReport {
    /// Formula cells that participate in a circular reference.
    pub circular: Vec<Coord>,
    /// Number of formula cells evaluated.
    pub evaluated: usize,
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            registry: Registry::standard(),
            ast_cache: HashMap::new(),
        }
    }

    fn parse_cached(&mut self, text: &str) -> Result<std::rc::Rc<Expr>, String> {
        if let Some(e) = self.ast_cache.get(text) {
            return Ok(e.clone());
        }
        let expr = parse::parse(text).map_err(|e| e.to_string())?;
        let rc = std::rc::Rc::new(expr);
        self.ast_cache.insert(text.to_string(), rc.clone());
        Ok(rc)
    }

    /// Evaluate a single standalone formula string against the workbook, as if it
    /// were entered at `at`. Used by the `eval` CLI subcommand.
    pub fn eval_formula(&mut self, wb: &Workbook, at: CellRef, formula: &str) -> Value {
        let text = formula.strip_prefix('=').unwrap_or(formula);
        let expr = match self.parse_cached(text) {
            Ok(e) => e,
            Err(_) => return Value::Error(CellError::Name),
        };
        let (now, today) = now_today(wb);
        let mut ev = Evaluator::new(wb, &self.registry, at, now, today);
        ev.eval(&expr)
    }

    /// Full recalculation: re-evaluate every formula cell in dependency order and
    /// store cached values back into the workbook.
    pub fn recalc(&mut self, wb: &mut Workbook) -> RecalcReport {
        // 1. Collect all formula cells with parsed ASTs.
        let mut formulas: Vec<(Coord, std::rc::Rc<Expr>)> = Vec::new();
        for (si, sheet) in wb.sheets.iter().enumerate() {
            for (&(row, col), cell) in &sheet.cells {
                if let Cell::Formula { expr, .. } = cell {
                    let text = expr.strip_prefix('=').unwrap_or(expr).to_string();
                    if let Ok(ast) = self.parse_cached(&text) {
                        formulas.push(((si, row, col), ast));
                    }
                }
            }
        }

        // Index from coord → node id.
        let index: HashMap<Coord, usize> = formulas
            .iter()
            .enumerate()
            .map(|(i, (c, _))| (*c, i))
            .collect();

        // 2. Extract referenced ranges per formula.
        let mut ranges: Vec<Vec<RangeDep>> = Vec::with_capacity(formulas.len());
        for ((si, _, _), ast) in &formulas {
            let mut acc = Vec::new();
            collect_ranges(ast, *si, wb, &mut acc);
            ranges.push(acc);
        }

        // 3. Build edges precedent → dependent among formula cells.
        //
        // For each dependent's referenced ranges we find the *formula* cells that
        // fall inside them. Small ranges (the overwhelmingly common case — a cell
        // referencing a neighbour or a modest block) are resolved by enumerating
        // their cells and probing the coord→node index, which is O(area). Only
        // genuinely huge ranges (e.g. whole columns) fall back to scanning the
        // formula set. This keeps recalc near-linear instead of O(F²).
        const ENUM_THRESHOLD: u64 = 4096;
        let n = formulas.len();
        let mut deps: Vec<Vec<usize>> = vec![Vec::new(); n]; // node -> dependents
        let mut indeg = vec![0usize; n];
        for (dependent, rngs) in ranges.iter().enumerate() {
            let mut precedents: HashSet<usize> = HashSet::new();
            for rg in rngs {
                let area = (rg.r1 - rg.r0 + 1) as u64 * (rg.c1 - rg.c0 + 1) as u64;
                if area <= ENUM_THRESHOLD {
                    for r in rg.r0..=rg.r1 {
                        for c in rg.c0..=rg.c1 {
                            if let Some(&prec_id) = index.get(&(rg.sheet, r, c))
                                && prec_id != dependent
                            {
                                precedents.insert(prec_id);
                            }
                        }
                    }
                } else {
                    // Large range: scan the (sparse) formula set instead.
                    for (coord, &prec_id) in &index {
                        if prec_id != dependent && rg.contains(coord.0, coord.1, coord.2) {
                            precedents.insert(prec_id);
                        }
                    }
                }
            }
            for p in precedents {
                deps[p].push(dependent);
                indeg[dependent] += 1;
            }
        }

        // 4. Kahn topological sort.
        let mut queue: VecDeque<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
        let mut order = Vec::with_capacity(n);
        let mut indeg_work = indeg.clone();
        while let Some(node) = queue.pop_front() {
            order.push(node);
            for &d in &deps[node] {
                indeg_work[d] -= 1;
                if indeg_work[d] == 0 {
                    queue.push_back(d);
                }
            }
        }

        let mut report = RecalcReport::default();
        // Any node not emitted by Kahn's algorithm participates in a cycle. Use a
        // boolean marker (O(n)) rather than `order.contains` (which would be O(n²)).
        let in_cycle: HashSet<usize> = if order.len() < n {
            let mut placed = vec![false; n];
            for &node in &order {
                placed[node] = true;
            }
            (0..n).filter(|&i| !placed[i]).collect()
        } else {
            HashSet::new()
        };

        // 5. Evaluate in topo order, writing cached values immediately so that
        //    dependents observe fresh precedents.
        let (now, today) = now_today(wb);
        for &node in &order {
            let (coord, ast) = &formulas[node];
            let (si, row, col) = *coord;
            let value = {
                let mut ev = Evaluator::new(
                    wb,
                    &self.registry,
                    CellRef {
                        sheet: si,
                        row,
                        col,
                    },
                    now,
                    today,
                );
                ev.eval(ast)
            };
            write_cached(wb, si, row, col, value.to_cell_value());
            report.evaluated += 1;
        }

        // 6. Circular cells: store a circular error so it is visible.
        for node in in_cycle {
            let (coord, _) = &formulas[node];
            let (si, row, col) = *coord;
            report.circular.push((si, row, col));
            write_cached(
                wb,
                si,
                row,
                col,
                crate::core::value::CellValue::Error(CellError::Ref),
            );
        }

        report
    }
}

fn write_cached(
    wb: &mut Workbook,
    si: usize,
    row: u32,
    col: u32,
    value: crate::core::value::CellValue,
) {
    if let Some(sheet) = wb.sheets.get_mut(si)
        && let Some(Cell::Formula { cached, .. }) = sheet.cells.get_mut(&(row, col))
    {
        *cached = value;
    }
}

/// Walk an AST collecting all referenced ranges, resolving sheet names against
/// the workbook. Unknown sheet names are skipped (they'll evaluate to errors).
fn collect_ranges(expr: &Expr, current_sheet: usize, wb: &Workbook, out: &mut Vec<RangeDep>) {
    match expr {
        Expr::Ref(r) => {
            let sheets: Vec<usize> = match &r.sheet {
                SheetSpec::Current => vec![current_sheet],
                SheetSpec::Name(n) => wb.sheet_index(n).into_iter().collect(),
                SheetSpec::Span(a, b) => match (wb.sheet_index(a), wb.sheet_index(b)) {
                    (Some(i), Some(j)) => (i.min(j)..=i.max(j)).collect(),
                    _ => vec![],
                },
            };
            let start = r.start;
            let end = r.end.unwrap_or(start);
            for s in sheets {
                out.push(RangeDep {
                    sheet: s,
                    r0: start.row.min(end.row),
                    c0: start.col.min(end.col),
                    r1: start.row.max(end.row),
                    c1: start.col.max(end.col),
                });
            }
        }
        Expr::Unary { expr, .. } => collect_ranges(expr, current_sheet, wb, out),
        Expr::Binary { lhs, rhs, .. } => {
            collect_ranges(lhs, current_sheet, wb, out);
            collect_ranges(rhs, current_sheet, wb, out);
        }
        Expr::Func { args, .. } => {
            for a in args {
                collect_ranges(a, current_sheet, wb, out);
            }
        }
        Expr::Array(rows) => {
            for row in rows {
                for e in row {
                    collect_ranges(e, current_sheet, wb, out);
                }
            }
        }
        _ => {}
    }
}

/// Compute NOW and TODAY serials for the workbook's date system.
fn now_today(wb: &Workbook) -> (f64, f64) {
    use chrono::Local;
    let now = Local::now().naive_local();
    let now_serial = wb.date_system.datetime_to_serial(now);
    let today_serial = wb.date_system.date_to_serial(now.date()) as f64;
    (now_serial, today_serial)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Cell;

    fn set_formula(wb: &mut Workbook, a1: &str, f: &str) {
        wb.sheet_mut(0).unwrap().set_a1(
            a1,
            Cell::Formula {
                expr: f.to_string(),
                cached: crate::core::value::CellValue::Empty,
            },
        );
    }

    #[test]
    fn chained_recalc() {
        let mut wb = Workbook::new();
        wb.sheet_mut(0).unwrap().set_a1("A1", Cell::Number(10.0));
        set_formula(&mut wb, "A2", "=A1*2");
        set_formula(&mut wb, "A3", "=A2+5");
        let mut eng = Engine::new();
        eng.recalc(&mut wb);
        assert_eq!(
            wb.sheet_mut(0).unwrap().value(1, 0),
            crate::core::value::CellValue::Number(20.0)
        );
        assert_eq!(
            wb.sheet_mut(0).unwrap().value(2, 0),
            crate::core::value::CellValue::Number(25.0)
        );
    }

    #[test]
    fn scalar_functions_deref_single_cell_refs() {
        // Regression: ABS/ISNUMBER/ISTEXT/N over a single-cell reference must see
        // the cell's value, not the reference. Reference functions still see the
        // reference. (See the "SUM gave zero / formula doesn't work" report — the
        // data was text, but the IS*/scalar-fn deref bug was real.)
        use crate::core::value::CellValue;
        let mut wb = Workbook::new();
        wb.sheet_mut(0).unwrap().set_a1("A1", Cell::Number(-5.0));
        wb.sheet_mut(0)
            .unwrap()
            .set_a1("B1", Cell::Text("hi".into()));
        let mut eng = Engine::new();
        let at = CellRef {
            sheet: 0,
            row: 9,
            col: 9,
        };
        let v = |eng: &mut Engine, f: &str| eng.eval_formula(&wb, at, f).to_cell_value();

        assert_eq!(v(&mut eng, "=ABS(A1)"), CellValue::Number(5.0));
        assert_eq!(v(&mut eng, "=ISNUMBER(A1)"), CellValue::Bool(true));
        assert_eq!(v(&mut eng, "=ISTEXT(B1)"), CellValue::Bool(true));
        assert_eq!(v(&mut eng, "=ISTEXT(A1)"), CellValue::Bool(false));
        assert_eq!(v(&mut eng, "=N(A1)"), CellValue::Number(-5.0));
        assert_eq!(v(&mut eng, "=SUM(A1)"), CellValue::Number(-5.0));
        // Reference functions still receive the raw reference.
        assert_eq!(v(&mut eng, "=ROW(A1)"), CellValue::Number(1.0));
        assert_eq!(v(&mut eng, "=COLUMN(B1)"), CellValue::Number(2.0));
        assert_eq!(v(&mut eng, "=ISREF(A1)"), CellValue::Bool(true));
    }

    #[test]
    fn detects_cycle() {
        let mut wb = Workbook::new();
        set_formula(&mut wb, "A1", "=A2+1");
        set_formula(&mut wb, "A2", "=A1+1");
        let mut eng = Engine::new();
        let report = eng.recalc(&mut wb);
        assert_eq!(report.circular.len(), 2);
    }
}
