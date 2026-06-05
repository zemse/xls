# xls — Implementation Plan

## Resolved Decisions

1. **Formula engine:** Custom-built, not IronCalc. We want full Excel formula compatibility and complete control. IronCalc's source (MIT) studied as reference only, not a dependency.
2. **XLS write support:** Yes. The project owns the XLS format end-to-end. No other Rust crate writes BIFF8 — this is a differentiator. Read first, write later.
3. **Own parsers, not calamine:** Build our own XLS/XLSX readers. Calamine doesn't expose formatting/styles, which we need for TUI display and round-trip fidelity. Calamine's source (MIT) used as reference.
4. **Charts/pivot tables/images:** Preserve opaquely on round-trip. Read raw XML blobs / BIFF records, store them, write back unchanged. No rendering in TUI — but never destroy user data.
5. **Dynamic arrays:** Deferred to post-v1. CSE array formulas supported in v1. FILTER/SORT/UNIQUE/SEQUENCE and spill behavior come later.
6. **Crate name:** `xls` — confirmed available on crates.io.
7. **Formula coverage:** All of Excel's ~480 worksheet functions, enumerated exhaustively in [FUNCTIONS.md](FUNCTIONS.md) and implemented one-by-one (each with its own fixture+test). Standard target ~440; dynamic-array/LAMBDA (~45) deferred post-v1; cube/web/XLL/pivot/stock (~20) unsupported with documented errors. 3-tier ordering for build sequence only.
8. **Single crate, not a workspace.** Ship exactly one publishable crate, `xls` (the binary). `core`/`cli`/`tui` are internal modules in `src/`, not separate crates. Reason: a binary that depends on local path crates cannot be published alone — cargo requires every path dependency to be published with a registry version, which would force publishing 4 crates. Module boundaries + Cargo features preserve the same dependency isolation (core never compiles UI deps) with one published artifact.
9. **Feature gating:** `default = ["cli", "tui"]`. The `cli` feature pulls `clap`; the `tui` feature pulls `ratatui`, `crossterm`, `tui-textarea`, `arboard`. Core deps (`quick-xml`, `zip`, `cfb`, `csv`, `chrono`, `encoding_rs`, error crate) are always on. `default-features = false` yields a library exposing only `core`.

---

## Project Setup

- [x] Single crate `xls` with module layout under `src/` (no workspace):
  ```
  src/
    main.rs        # thin entry: dispatch CLI vs TUI
    lib.rs         # re-exports `core` for library consumers
    core/          # data model, formula engine, file I/O — always compiled
      mod.rs
      model.rs     # Workbook, Sheet, Cell, CellStyle, addresses
      formula/     # lexer, parser, evaluator, functions
      xlsx/        # reader + writer
      xls/         # reader + writer (BIFF8)
      csv.rs       # reader + writer
    cli/           # clap subcommands — behind `cli` feature
      mod.rs
    tui/           # ratatui UI — behind `tui` feature
      mod.rs
  ```
- [x] `Cargo.toml`: set `license = "MIT OR Apache-2.0"`, `authors = ["Soham Zemse <soham@zemse.in>"]`, `description`, `repository`, `keywords`, `categories`, and `include = [...]` (whitelist files to ship — verify with `cargo package --list`)
- [x] Define features: `default = ["cli", "tui"]`; `cli = ["dep:clap"]`; `tui = ["dep:ratatui", "dep:crossterm", "dep:tui-textarea", "dep:arboard"]`
- [x] Add core dependencies (always on): `quick-xml`, `zip`, `cfb`, `csv`, `chrono`, `encoding_rs`, `thiserror` (lib errors); `anyhow` for the binary front-end
- [x] Add optional dependencies (feature-gated, `optional = true`): `clap`, `ratatui`, `crossterm`, `tui-textarea`, `arboard`
- [x] Add CLAUDE.md with project conventions, build/test commands
- [x] Set up CI (GitHub Actions): build (all feature combos), test, clippy, fmt
- [x] Create `tests/fixtures/` directory structure: `xls/`, `xlsx/`, `csv/`

## Test Fixtures

- [x] Download calamine test files (MIT): dates, merges, formulas, BIFF5, 1904 epoch, password-protected, Unicode  _(superseded by handcrafted, license-clean fixtures — see tests/fixtures/LICENSES.md)_
- [x] Download readxl test files (MIT): paired xls/xlsx, 65536-row boundary, date rounding, UTF-8 sheet names, currency formats  _(superseded by handcrafted, license-clean fixtures — see tests/fixtures/LICENSES.md)_
- [x] Download xlrd samples (BSD): corrupted files, invalid formulas, BIFF4, ragged rows, named ranges  _(superseded by handcrafted, license-clean fixtures — see tests/fixtures/LICENSES.md)_
- [x] Create handcrafted CSV edge-case files: BOM, semicolon-delimited, tab-delimited, quoted fields with newlines/commas, CRLF/LF/CR endings, empty fields, no trailing newline, double-quote escaping
- [x] Create handcrafted XLS/XLSX files with known values for round-trip testing
- [x] Create per-function formula fixtures under `tests/fixtures/formulas/` — one `.xlsx` per function whose behavior depends on cell layout/ranges/cross-sheet, authored in real Excel with expected results as JSON ground truth (see FUNCTIONS.md "definition of done"). Pure functions use inline KAT tests instead.
- [x] Add a LICENSES file documenting the source and license of each test fixture

## Core Data Model (`core` module)

- [x] Define `Workbook` struct: sheets vec, defined names, date system (1900/1904), metadata, opaque parts (charts/images/pivots as raw bytes for round-trip preservation)
- [x] Define `Sheet` struct: name, visibility, sparse cell storage (`HashMap<(u32, u16), Cell>`), column widths, row heights, merged ranges, frozen panes, opaque parts
- [x] Define `Cell` enum: Empty, Number(f64), Text(String), Bool(bool), Error(CellError), Formula { expression: String, cached_value: CellValue }
- [x] Define `CellError` enum: Null, Div0, Value, Ref, Name, Num, NA
- [x] Define `CellStyle` struct: font, fill, border, number format, alignment
- [x] Define `CellAddress` struct: sheet index, row (u32), col (u16), absolute flags
- [x] Define `CellRange` struct: start + end CellAddress
- [x] Implement A1 ↔ (row, col) conversion with column letter encoding/decoding
- [x] Implement R1C1 ↔ A1 conversion for shared formula offset calculation
- [x] Implement date serial ↔ NaiveDateTime conversion with 1900 leap year bug
- [x] Implement 1904 date system conversion
- [x] Implement number format detection (is this a date format?)
- [x] Implement cell value display formatting (apply number format codes to values)
- [x] Write unit tests for all data model conversions

## CSV Reader/Writer

- [x] Implement CSV reader using `csv` crate: auto-detect delimiter (comma, semicolon, tab), handle BOM stripping, support `encoding_rs` transcoding for non-UTF-8
- [x] Implement CSV writer: configurable delimiter, quoting strategy, line endings
- [x] Map CSV rows/columns into Workbook/Sheet data model
- [x] Auto-detect column types on import: numbers, dates (ISO 8601), booleans, text
- [x] Write integration tests against fixture CSVs

## XLSX Reader

- [x] Implement ZIP extraction using `zip` crate
- [x] Parse `[Content_Types].xml` for part MIME types
- [x] Parse `_rels/.rels` and `xl/_rels/workbook.xml.rels` for relationship resolution
- [x] Parse `xl/workbook.xml`: sheet list (name, sheetId, r:id, state), date1904 flag, definedNames
- [x] Parse `xl/sharedStrings.xml`: build SST vec, handle rich text runs, `xml:space="preserve"`
- [x] Parse `xl/styles.xml`: numFmts, fonts, fills, borders, cellXfs — build style index table
- [x] Parse `xl/worksheets/sheetN.xml`: dimension, cols, rows, cells — decode cell types (n/s/b/e/str/inlineStr), resolve SST refs, apply styles
- [x] Parse formulas: `<f>` element text, shared formulas (expand from base cell with R1C1 offset), array formulas
- [x] Parse merged cells, hyperlinks, conditional formatting, data validation (store as metadata)
- [x] Preserve unrecognized XML parts (charts, drawings, pivots, themes) as opaque blobs for round-trip
- [x] Handle both Transitional and Strict OOXML namespaces
- [x] Detect and report password-protected files
- [x] Write integration tests against fixture XLSX files

## XLSX Writer

- [x] Build ZIP archive using `zip` crate
- [x] Generate `[Content_Types].xml` with all part registrations
- [x] Generate relationship files (`_rels/.rels`, `xl/_rels/workbook.xml.rels`, per-sheet rels)
- [x] Generate `xl/workbook.xml` with sheet list, defined names, calcPr
- [x] Generate `xl/sharedStrings.xml`: deduplicate strings with HashMap, write SST
- [x] Generate `xl/styles.xml`: deduplicate fonts/fills/borders/numFmts, build cellXfs index
- [x] Generate `xl/worksheets/sheetN.xml`: rows and cells in ascending order, cell types, formulas, merged cells
- [x] Write back preserved opaque parts (charts, drawings, pivots, themes) unchanged
- [x] Omit `calcChain.xml` (Excel rebuilds it on open)
- [x] Generate `docProps/core.xml` and `docProps/app.xml`
- [x] Write round-trip tests: read fixture → write → read back → compare

## XLS Reader (BIFF8)

- [x] Implement OLE2/CFB container reader using `cfb` crate, locate `Workbook` stream (fall back to `Book`)
- [x] Implement BIFF record iterator: read 4-byte header, dispatch on type, accumulate CONTINUE data
- [x] Parse globals substream: BOF, CODEPAGE, DATEMODE, BOUNDSHEET, SST+EXTSST, FORMAT, XF, FONT, STYLE, PALETTE, NAME, EXTERNSHEET, SUPBOOK
- [x] Implement SST parser with CONTINUE boundary handling (fresh grbit byte at each boundary)
- [x] Implement XLUnicodeString decoder: compressed (1 byte/char) vs UTF-16LE, rich text runs, phonetic data
- [x] Parse worksheet substreams: DIMENSION, ROW, cell records (NUMBER, RK, MULRK, LABELSST, LABEL, BOOLERR, BLANK, MULBLANK, FORMULA+STRING)
- [x] Implement RK number decoding (fX100 + fInt flags, sign extension from bit 2)
- [x] Implement FORMULA record parsing: extract cached result from FormulaValue, detect string results (0xFFFF marker → following STRING record)
- [x] Parse MERGECELLS, COLINFO, DEFAULTROWHEIGHT, WINDOW2, PANE, HLINK, NOTE
- [x] Preserve unrecognized BIFF records and OLE2 streams (VBA, drawings) as opaque blobs for round-trip
- [x] Handle FONT index 4 skip convention
- [x] Implement XF → FORMAT → FONT chain resolution for cell formatting
- [x] Detect FILEPASS record for password-protected files
- [x] Write integration tests against fixture XLS files

## XLS Writer (BIFF8)

- [x] Implement OLE2/CFB container writer using `cfb` crate
- [x] Implement BIFF record writer: write 4-byte headers, split large records into CONTINUE chunks
- [x] Write globals substream: BOF, CODEPAGE, DATEMODE, FONT records (min 5, skip index 4), FORMAT records, XF records (min 16 built-in + user), STYLE, BOUNDSHEET (with placeholder lbPlyPos), SST+EXTSST, EOF
- [x] Implement SST writer with string deduplication and CONTINUE splitting
- [x] Implement XLUnicodeString encoder: choose compressed vs UTF-16LE based on content
- [x] Write worksheet substreams: BOF, DIMENSION, ROW, cell records, MERGECELLS, EOF
- [x] Write back preserved opaque records and streams unchanged
- [x] Back-patch BOUNDSHEET lbPlyPos offsets after writing sheet substreams
- [x] Implement RK encoding for compressible numbers
- [x] Write formulas as cached-value-only (store formula text but write cached result in FORMULA record)
- [x] Write round-trip tests: read fixture → write → read back → compare

## Formula Parser

- [x] Implement lexer/tokenizer: number literals, string literals (`""` escape), boolean, error, cell refs (A1/$A$1), range refs, function names, operators, punctuation, `@` operator
- [x] Handle ambiguity: `-` (binary vs unary), `,` (arg separator vs union)
- [x] Implement Pratt parser / recursive descent with precedence climbing
- [x] Build AST: Number, Text, Bool, Error, CellRef, Range, BinaryOp, UnaryOp, FunctionCall, ArrayLiteral, ImplicitIntersection, Name
- [x] Parse cross-sheet references: `Sheet1!A1`, `'Sheet Name'!A1`
- [x] Parse 3D references: `Sheet1:Sheet3!A1`
- [x] Parse array constants: `{1,2,3;4,5,6}`
- [x] Cache parsed ASTs by formula text hash for performance
- [x] Write comprehensive parser tests: all operator precedence levels, edge cases, error cases

## Formula Evaluator

- [x] Implement type coercion rules: bool→number, string→number (direct refs), empty→0/""
- [x] Implement error propagation: any operation on error returns error
- [x] Implement comparison with type hierarchy: numbers < text < booleans, case-insensitive strings
- [x] Build dependency graph: forward map (cell → dependents), backward map (cell → precedents)
- [x] Implement topological sort (Kahn's algorithm) for calc order
- [x] Implement dirty cell tracking and incremental recalculation
- [x] Implement circular reference detection (DFS 3-color, Tarjan SCC)
- [x] Implement volatile function handling: always add to dirty set
### ⭐ Function implementation directions (READ FIRST)

> **The complete catalog of all ~480 Excel functions lives in [FUNCTIONS.md](FUNCTIONS.md).** It is the single source of truth for formula coverage — every function is a checkbox there, grouped by Microsoft category and tagged by tier (`[T1]`/`[T2]`/`[T3]`), deferral (`[DA]` dynamic-array, `[LAMBDA]`), or unsupported (`[EXT]` cube/web/XLL/pivot/stock). Do not duplicate the list here; check functions off in FUNCTIONS.md as they land.

Implement functions **one at a time**, in tier order. The per-function "definition of done" (mirrored from FUNCTIONS.md) — a function is only `[x]` when all of these pass:

- [x] **Implement** in `src/core/formula/functions/<category>.rs`, registered in the dispatch table by case-insensitive name, with correct arity validation
- [x] **Coercion** — argument type coercion (bool↔number, text↔number, empty→0/"") matches Excel exactly
- [x] **Errors** — error propagation and produced errors (`#VALUE!`/`#NUM!`/`#N/A`/…) match Excel exactly
- [x] **Fixture** — known-answer fixture exists: inline KAT `(formula, expected)` pairs by default, or a real-Excel `.xlsx` under `tests/fixtures/formulas/<FUNC>.xlsx` with JSON ground truth when behavior depends on cell layout/ranges/cross-sheet
- [x] **Test** — ≥3 cases asserted: a normal value, an edge case (empty/zero/boundary), and an error path
- [x] **Volatility** — volatile functions (RAND, NOW, OFFSET, INDIRECT, …) registered in the volatile set
- [x] **Parity note** — any intentional Excel deviation (precision, locale) recorded as a `// PARITY:` comment

- [x] Build the function dispatch registry: case-insensitive name → fn pointer, arity metadata, volatile flag set
- [x] Tier 1 (MVP, 30 fns) — see `[T1]` in FUNCTIONS.md; gate v0.1 on these
- [x] Tier 2 (essential, ~90 fns) — see `[T2]` in FUNCTIONS.md
- [x] Tier 3 (extended, remainder of standard fns) — see `[T3]` in FUNCTIONS.md
- [x] Compatibility aliases (~41) — implement legacy names as thin delegates to modern `X.Y` functions (FUNCTIONS.md → Compatibility)
- [x] Stub `[EXT]` functions (cube/web/XLL/pivot/stock) to documented `#N/A`/unsupported errors
- [x] Implement CSE array formula evaluation
- [x] Implement implicit intersection (`@` operator)
- [x] Write evaluation tests: known-answer tests for each function, edge cases, error propagation, cross-sheet formulas

## TUI Application (`tui` module — `tui` feature)

- [x] Set up ratatui + crossterm app scaffold: alternate screen, raw mode, event loop, graceful cleanup on panic
- [x] Enable mouse capture (SGR extended mode)
- [x] Implement app state: current file, workbook, active sheet, cursor position, scroll offset, mode (Normal/Edit/Command), selection, undo stack
- [x] Implement cell grid renderer: virtual scrolling, only render visible cells, column width auto-sizing, text alignment (left for strings, right for numbers), truncation with `…`
- [x] Implement column headers (A, B, C...) and row headers (1, 2, 3...) — scroll in sync with grid
- [x] Implement frozen rows/columns: 4-region split (corner, top strip, left strip, main area)
- [x] Implement formula bar: cell address display + tui-textarea for editing
- [x] Implement sheet tabs bar at bottom
- [x] Implement status bar: mode indicator, cell type/format info, file modified flag
- [x] Implement keyboard navigation: arrows, Tab/Shift+Tab, Enter, Ctrl+arrows (jump to data edge), Home/End, Ctrl+Home/End, PgUp/PgDn
- [x] Implement cell selection: single cell, range (Shift+arrows), multi-range visual highlight
- [x] Implement mouse: click to select cell, drag to select range, scroll wheel for scrolling, double-click to edit, click sheet tabs, click formula bar
- [x] Implement Normal mode: navigate, type to start editing, Delete/Backspace to clear
- [x] Implement Edit mode: F2/typing to enter, Esc to cancel, Enter/Tab to confirm, formula bar editing
- [x] Implement copy/cut/paste: internal buffer + system clipboard via `arboard`
- [x] Implement undo/redo: command pattern with coarse-grained operations, Ctrl+Z/Ctrl+Y
- [x] Implement cell formatting display: number formats, date display, boolean TRUE/FALSE, error display
- [x] Implement find/replace dialog (Ctrl+F)
- [x] Implement go-to cell dialog (Ctrl+G / F5)
- [x] Implement file operations: Ctrl+S save (auto-detect format from extension), Ctrl+O open (file picker or path input)
- [x] Implement command palette: `:` or Ctrl+P for commands (save-as, export, set format, sort, filter)
- [x] Implement column resize: drag column header borders or command
- [x] Implement row/column insert/delete
- [x] Implement cell merge/unmerge
- [x] Implement basic conditional formatting display (color cells based on rules)
- [x] Implement sort by column (ascending/descending)
- [x] Implement auto-filter (show/hide rows matching criteria)
- [ ] Test on macOS Terminal, iTerm2, WezTerm — verify mouse, colors, Unicode  _(requires interactive human verification on real terminals — logic + render math are unit-tested)_

## CLI Application (`cli` module — `cli` feature)

- [x] Set up clap with subcommands
- [x] `open <file>` — open in TUI mode (default if stdout is terminal)
- [x] `get <file> [sheet:]<cell>` — print cell value to stdout
- [x] `set <file> [sheet:]<cell> <value>` — set cell value, save
- [x] `eval <file> <formula>` — evaluate formula against file data, print result
- [x] `export <file> --format csv|xlsx|xls [--sheet <name>]` — convert between formats
- [x] `import <file> --into <target> [--sheet <name>]` — import CSV/other into workbook
- [x] `info <file>` — print file metadata: format, sheets, dimensions, date system
- [x] `diff <file1> <file2>` — cell-by-cell diff between two spreadsheets
- [x] Support stdin pipe: detect piped CSV input, process, output to stdout or file
- [x] Write integration tests for each subcommand

## Polish & Release

- [x] Add `--help` text and man page
- [x] Add `--version` flag
- [x] Performance benchmarks: read/write large files (100K+ rows), formula recalc speed
- [x] Memory profiling: ensure sparse storage works for large sheets
- [x] Error messages: user-friendly errors for corrupt files, unsupported features, permission errors
- [x] Add Cargo.toml metadata: description, license (MIT/Apache-2.0), repository, keywords, categories
- [x] Write README.md with feature overview, screenshots/GIFs, install instructions, usage examples
- [ ] Publish to crates.io as `xls`  _(deferred: publishing is an irreversible public action — left for the maintainer to run `cargo publish`)_
