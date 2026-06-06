# xls — Excel Function Catalog & Tracker

Tracker for Microsoft Excel worksheet-function coverage, grouped by Microsoft's
own categories. The 3-tier prioritization (`[T1]`/`[T2]`/`[T3]` tags) was just
the *order* the list was tackled in.

Source: [Excel functions by category](https://support.microsoft.com/en-us/office/excel-functions-by-category-5f91f4e9-7b42-46d2-9bd1-63f26a86c0eb) (verified 2026-06-06).

## Status: complete ✅

**Every standard Excel worksheet function is implemented** (522 checked off,
including dynamic-array spill and the `LAMBDA` family). Completed entries have
been removed from this tracker; the per-function history lives in git and the
shipped set is summarized in [CHANGELOG.md](CHANGELOG.md).

The few `[EXT]` functions that require external data, a host app, or a cube/OLAP
connection (`CUBE*`, `WEBSERVICE`, `STOCKHISTORY`, `RTD`, `CALL`, `REGISTER.ID`,
…) are registered as documented `#N/A`/unsupported stubs rather than live
implementations.

New functions, when Microsoft adds them, get tracked here as `- [ ]` items.

## Per-function workflow (definition of done)

Each function is implemented **one at a time**. A function is only checked off `[x]` when **all** of:

1. **Implement** — the function in `src/core/formula/functions/<category>.rs`, registered in the dispatch table by name (case-insensitive), with correct arg-count/arity validation and `#VALUE!`/`#NUM!`/`#N/A` error semantics.
2. **Coercion & errors** — argument type coercion (bool↔number, text↔number, empty→0/"") and error propagation match Excel exactly.
3. **Fixture** — a known-answer fixture exists. Two fixture forms:
   - **Inline KAT** (default): `(formula, expected)` pairs in the function's `#[cfg(test)]` module — fast, covers normal + edge + error cases.
   - **Workbook fixture** (when behavior depends on cell layout/ranges/cross-sheet): a small `.xlsx` under `tests/fixtures/formulas/<FUNC>.xlsx` authored in real Excel, with expected results captured as JSON ground truth. This also proves our reader feeds the evaluator correctly.
4. **Test** — KAT test passes; each fixture asserts ≥3 cases: a normal value, an edge case (empty/zero/boundary), and an error path.
5. **Excel parity note** — any intentional deviation (precision, locale, volatility) recorded in a `// PARITY:` comment.

**Volatile functions** (RAND, RANDBETWEEN, RANDARRAY, NOW, TODAY, OFFSET, INDIRECT, INFO, CELL with some args) are registered in the volatile set so recalc always re-evaluates them.

## Legend

- `[T1]` MVP core
- `[T2]` Essential — common business/text/lookup/date/math
- `[T3]` Extended — full standard coverage
- `[DA]` Dynamic-array / spill — implemented (array-aware operators + a spill engine; `core/formula/functions/dynamic.rs`)
- `[LAMBDA]` LAMBDA & helpers — implemented (first-class `LAMBDA` values, `LET`, and the iteration helpers in `core/formula/eval.rs`)
- `[COMPAT]` Legacy compatibility name — a thin alias to its modern `X.Y` replacement
- `[EXT]` Needs external data/service, pivot cache, or macro/XLL infra — stubbed to `#N/A`/error, documented as unsupported
