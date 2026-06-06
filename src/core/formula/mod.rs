//! The formula engine: lexer/parser, evaluator, recalculation, and the function
//! library.
//!
//! Layering:
//! * [`ast`] — the expression tree (parser output / evaluator input).
//! * [`parse`] — text → [`ast::Expr`].
//! * [`value`] — the evaluator's value type ([`value::Value`]).
//! * [`coerce`] — Excel coercion + comparison rules.
//! * [`context`] — the [`context::Context`] trait functions use.
//! * [`eval`] — the tree-walking [`eval::Evaluator`].
//! * [`engine`] — dependency graph + recalculation ([`engine::Engine`]).
//! * [`functions`] — the worksheet-function library + dispatch [`functions::Registry`].

pub mod ast;
pub mod coerce;
pub mod context;
pub mod engine;
pub mod eval;
pub mod functions;
pub mod parse;
pub mod value;

pub use ast::Expr;
pub use context::{CellRef, Context};
pub use engine::{Engine, RecalcReport};
pub use eval::Evaluator;
pub use parse::{parse, parse_detailed};
pub use value::{Array, RefRange, Value};

#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::core::model::{Cell, Workbook};
    use crate::core::value::CellValue;

    fn eval_str(formula: &str) -> Value {
        let wb = Workbook::new();
        let mut eng = Engine::new();
        eng.eval_formula(
            &wb,
            CellRef {
                sheet: 0,
                row: 0,
                col: 0,
            },
            formula,
        )
    }

    #[test]
    fn arithmetic() {
        assert_eq!(eval_str("=1+2*3"), Value::Number(7.0));
        assert_eq!(eval_str("=(1+2)*3"), Value::Number(9.0));
        assert_eq!(eval_str("=2^3^2"), Value::Number(512.0)); // right-assoc
        assert_eq!(eval_str("=-2^2"), Value::Number(4.0)); // unary binds tighter
        assert_eq!(
            eval_str("=10/0"),
            Value::Error(crate::core::error::CellError::Div0)
        );
    }

    #[test]
    fn comparisons_and_text() {
        assert_eq!(eval_str("=1<2"), Value::Bool(true));
        assert_eq!(eval_str(r#"="a"&"b""#), Value::Text("ab".into()));
        assert_eq!(eval_str("=5%"), Value::Number(0.05));
    }

    #[test]
    fn functions_basic() {
        assert_eq!(eval_str("=SUM(1,2,3)"), Value::Number(6.0));
        assert_eq!(eval_str("=IF(1>2,10,20)"), Value::Number(20.0));
        assert_eq!(eval_str("=IFERROR(1/0,99)"), Value::Number(99.0));
        assert_eq!(eval_str("=PRODUCT(2,3,4)"), Value::Number(24.0));
    }

    #[test]
    fn refs_and_recalc() {
        let mut wb = Workbook::new();
        let s = wb.sheet_mut(0).unwrap();
        s.set_a1("A1", Cell::Number(2.0));
        s.set_a1("A2", Cell::Number(3.0));
        s.set_a1(
            "A3",
            Cell::Formula {
                expr: "=SUM(A1:A2)*2".into(),
                cached: CellValue::Empty,
            },
        );
        let mut eng = Engine::new();
        eng.recalc(&mut wb);
        assert_eq!(
            wb.sheet_mut(0).unwrap().value(2, 0),
            CellValue::Number(10.0)
        );
    }

    fn approx(formula: &str, expected: f64) {
        match eval_str(formula) {
            Value::Number(v) => assert!(
                (v - expected).abs() < 1e-9,
                "{formula} = {v}, expected {expected}"
            ),
            other => panic!("{formula} => {other:?}, expected number {expected}"),
        }
    }

    #[test]
    fn legacy_compat_aliases_resolve() {
        // Pure synonyms delegate to their modern replacement.
        assert_eq!(eval_str("=MODE(1,2,2,3)"), eval_str("=MODE.SNGL(1,2,2,3)"));
        assert_eq!(
            eval_str("=POISSON(2,3,TRUE)"),
            eval_str("=POISSON.DIST(2,3,TRUE)")
        );
        assert_eq!(
            eval_str("=CRITBINOM(10,0.5,0.9)"),
            eval_str("=BINOM.INV(10,0.5,0.9)")
        );
        assert_eq!(eval_str("=NORMSINV(0.5)"), eval_str("=NORM.S.INV(0.5)"));

        // Wrappers add the implicit argument the modern signature expects.
        assert_eq!(eval_str("=NORMSDIST(0)"), eval_str("=NORM.S.DIST(0,TRUE)"));
        assert_eq!(
            eval_str("=LOGNORMDIST(4,3.5,1.2)"),
            eval_str("=LOGNORM.DIST(4,3.5,1.2,TRUE)")
        );
        assert_eq!(
            eval_str("=BETADIST(0.5,2,3)"),
            eval_str("=BETA.DIST(0.5,2,3,TRUE)")
        );
        assert_eq!(
            eval_str("=NEGBINOMDIST(10,5,0.25)"),
            eval_str("=NEGBINOM.DIST(10,5,0.25,FALSE)")
        );
        assert_eq!(
            eval_str("=HYPGEOMDIST(1,4,8,20)"),
            eval_str("=HYPGEOM.DIST(1,4,8,20,FALSE)")
        );
        // TDIST tails selector.
        assert_eq!(eval_str("=TDIST(1.5,10,1)"), eval_str("=T.DIST.RT(1.5,10)"));
        assert_eq!(eval_str("=TDIST(1.5,10,2)"), eval_str("=T.DIST.2T(1.5,10)"));
        assert_eq!(
            eval_str("=TDIST(-1,10,1)"),
            Value::Error(crate::core::error::CellError::Num)
        );
    }

    #[test]
    fn percentof_basic() {
        approx("=PERCENTOF(25,100)", 0.25);
        // subset / total of literal sums
        approx("=PERCENTOF(10,40)", 0.25);
        assert_eq!(
            eval_str("=PERCENTOF(1,0)"),
            Value::Error(crate::core::error::CellError::Div0)
        );
    }
}
