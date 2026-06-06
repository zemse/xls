- [x] Should be able to edit the cell in place as well as in top bar for full width, should be able to click mouse to change the cursor index also left right arrows should work.
- [x] In TUI when we enter a formula that has a range it should highlight the range on which we have the cursor on.
- [x] Formula doesnt seem to work, I tried doing SUM(H20:H30) in /Users/sohamzemse/Downloads/DetailedStatement.xlsx it gave zero _(those cells are text — a bank export stores amounts as strings like "6,000.00", so SUM correctly returns 0 as Excel does too. Investigating it surfaced and fixed a real bug: scalar/IS* functions (ABS, N, ISNUMBER, ISTEXT, …) returned wrong results on single-cell references because args weren't dereferenced.)_
- [x] Horizontal scroll should work right now it works only with arrow keys not with mouse.
- [x] Mouse scroll should scroll the page and not move the cursor
- [x] Horizontal and vertical scrollbars -> you can refer to the project at ../md-tui to see how scroll bar is implemented
- [x] Ability to increase decrease the width of a column, by dragging mouse near the top column title bar it should allow changing the width by dragging
- [x] i tried doing SUM(H30:H170) in the detailed statement. however it says zero. the colum did have bunch of non zero values. can you debug this and fix. _(those cells are text like "8,965.91" — SUM ignores text, same as Excel. Added a converter: CLI `xls to-number <file> H1:H200` and TUI `:tonum` on a selection turn numeric text into real numbers; SUM(H30:H170) then = 1,196,263.90.)_
- [x] horizontal scroll by mouse does not work i want to be able to go to the right side using mouse horizontal scroll. _(ScrollLeft/Right and Shift+wheel scroll horizontally; added wheel-over-the-horizontal-scrollbar as a terminal-independent fallback, since macOS terminals often don't emit horizontal-scroll events.)_

- [x] **Open password-protected workbooks** — `--password`/`-p` (global) decrypts encrypted `.xlsx` in memory; without it, the file is reported with its scheme. Native ECMA-376 agile (AES + SHA-1/256/384/512) and standard (AES + SHA-1) decryption in `core/xlsx/crypto.rs` (no external decrypt crate); wrong password fails cleanly. Mutating + saving an encrypted file writes an unencrypted copy with a warning (re-encryption unsupported). _(Surfaced by a real SBI statement using AES-128/SHA-1 agile, which the `office-crypto` crate couldn't handle.)_

# headless / agent-pipeline reads
_Motivation: when an agent reads an xlsx to feed another system (e.g. pushing a bank statement into Google Sheets), the current CLI forces a detour — `get` is single-cell and `export` only writes a file, so the only way to scan a grid is `export`→`.csv`→parse. Worse, CSV is **lossy**: it emits formatted text (`"2,00,000.00"`, `17/Mar/2026`, `04:05:50 PM`) so the agent must strip separators and re-parse dates, when the xlsx already stores the raw number and date serial. These tasks let `xls` be the read layer directly, no CSV intermediate._

- [x] **Range read to stdout** — `xls get <file> 'Sheet0!A1:J200'` accepts a range (or single cell) and prints it with `--format table|csv|tsv|json|jsonl|md`. Single-cell + default format stays back-compatible (prints just the value).
- [x] **Raw / unformatted mode** — `--raw` on `get`/`eval`/`export`: numbers without thousands separators, booleans as `true`/`false`, dates as serial or ISO via `--dates iso|serial`. JSON output is always typed (numbers/bools/null).
- [x] **JSON records output** — `xls get <file> 'A1:J200' --format json --header` returns an array of objects keyed by the header row (empty headers fall back to the column letter). `jsonl` emits one object per line.
- [x] **stdout for `export`** — `-o -` streams text formats (csv/tsv/json/jsonl/md) to stdout; binary formats (xlsx/xls) refuse stdout with a clear error.
- [x] **Per-cell number-format introspection** — `xls format <file> C2` prints `DATE dd/mm/yyyy` / `DATE_TIME …` / `NUMBER 0.00` / `GENERAL`.
- [x] **Array-returning `eval`** — array/range results (`=C2:C3`, `=FILTER(...)`) render as a grid in the chosen `--format`; scalars print as one value.
- [x] **Update the global `xls` skill** (`~/.claude/skills/xls`, symlinked into `~/dotfiles/claude/skills/`) — documented the new range-read / `--raw` / `--format json` / `export -o -` / verbs workflow; dotfiles repo committed + pushed.

# data manipulation (new verbs)
_★ = would have directly helped a real bank-statement→Google-Sheets task (append rows, tag/total by category, reconcile)._

- [x] ★ **`append` / concat with header alignment** — `xls append base.xlsx new.xlsx` aligns `add`'s columns to `base`'s headers by name and appends the data rows below the existing ones. Saves into `base` (honors `--output`/`--backup`/`--dry-run`).
- [x] ★ **`pivot` / `groupby`** — `xls pivot <file> --rows category --values amount --agg sum|count|mean|min|max` prints per-key totals (tab-separated). Columns are header names or letters.
- [x] ★ **Keyed diff** — `xls diff a.xlsx b.xlsx --key date` matches rows by key and reports `+ added` / `- removed` / `~ changed: col old | new`. Exits 1 on any difference.
- [x] **`sort`** — `xls sort <file> --by amount --desc` (stable, multi-`--by`; numeric when both sides parse, else lexical; row 0 kept as a header).
- [x] **`dedup`** — `xls dedup <file> --on category` (drops later duplicate rows by key column(s); whole-row when `--on` omitted).
- [x] **`filter`** — `xls filter <file> 'amount>1000'` prints matching rows (header + matches) in any `--format`; operators `== != > >= < <= ~`(contains) and `<col>:number`/`<col>:text` type predicates.
- [x] **`join`** — `xls join a.xlsx b.xlsx --on category` inner-joins on a key column and prints the combined rows.

# write-side formatting
- [x] ★ **`format-set`** — `xls format-set <file> C2:C154 'dd/mm/yyyy'` sets a cell/range number format (preserves other style attributes).
- [x] ★ **`to-date`** — `xls to-date <file> A2:A83 --format dd/mm/yyyy` parses text-stored dates (e.g. an SBI export's `"04/04/2025"`) into real date serials and applies that format, so `get --raw --dates serial|iso` then emits serials/ISO directly. The date twin of `to-number`; Excel-style format tokens, day-first safe (`m` is minute next to `h`/`s`, else month). `profile` now also flags text-stored dates (a hint to run `to-date`).
- [x] **Column auto-width** — `xls autofit <file> [cols]` fits column widths to content (clamped 3–120 char units).
- [x] **Basic cell styling** — `xls style <file> A1:C1 --bold --italic --color RRGGBB --bg RRGGBB`.

# profiling / discovery
- [x] **`profile` / `stats`** — `xls profile <file> amount` → count, nulls, numeric, text, distinct, sum/mean/min/max, and a **warning when numbers are stored as text** (the bank-export zero-sum gotcha).
- [x] **`grep` / `find`** — `xls grep <file> 'ZANMAI'` prints matching cells as `Sheet!Addr<TAB>value` (case-insensitive); exits 1 when nothing matches. (`find` is subsumed by `grep`.)
- [x] **`head` / `tail`** — `xls head <file> -n 20` / `xls tail <file> -n 20`, with the shared `--format`/`--raw` flags.

# batch & safety (current model: one edit per process, no undo)
- [x] **Batch mutations in one invocation** — `xls batch <file> --set A1=x --set B2=y` applies all edits in one open/recalc/save (atomic; formulas evaluated once).
- [x] **`--dry-run` / `--backup` / `--output <copy>` on mutations** — global flags on every mutating command. `--dry-run` prints the cell-level diff and writes nothing; `--backup` writes `<file>.bak`; `--output` writes to a copy and leaves the input untouched.

# interop
- [x] **JSONL export** — `-f jsonl` with typed, round-trippable values (one record per line; `--header` keys objects). _(Import deferred: a JSONL reader needs a JSON parser dependency — left until a parser is added to avoid hand-rolling one.)_
- [x] **Markdown table export** — `-f md` (also `get --format md`) for pasting tables into PRs/docs.
- [x] **stdin for writes** — write commands accept `-` (CSV on stdin) and save via `--output <PATH>` (in-place save to stdin is impossible, so `--output` is required and enforced with a clear error).

# stretch (bigger scope)
- [x] **`query` (SQL over a sheet)** — `xls query <file> 'SELECT category, SUM(amount) AS total FROM Sheet1 GROUP BY category ORDER BY total DESC'`. A real (compact) SQL engine in `core/query.rs`: sheets are tables (row 0 = header; columns by name or letter), with `WHERE` (`= != <> < <= > >= LIKE`, `AND/OR/NOT`, parens), `GROUP BY` + `SUM/COUNT/AVG/MIN/MAX`, `ORDER BY` (name/alias/ordinal, ASC/DESC), `LIMIT`, and an equi-`JOIN` across sheets. Output goes through the shared `--format`/`--raw` renderer (JSON keyed by column names). Keywords aren't reserved at the token level, so columns named `desc`/`order` work.
- [ ] **Streaming read for huge files** — avoid loading the whole workbook into memory. _(Deferred: requires reworking the readers around a streaming API — out of scope for this pass.)_
- [ ] **Named-range / Excel-table support** — read + write Excel named ranges and table objects. _(Deferred: defined-name model exists but full table-object round-trip is a larger effort.)_

# formula engine — dynamic arrays & LAMBDA
_The remaining unchecked entries in FUNCTIONS.md are exactly the `[DA]`
(dynamic-array/spill) and `[LAMBDA]` families. Both need real engine work, not
thin function additions; tackle in the order below. Check each function off in
FUNCTIONS.md as it lands (definition-of-done = impl + coercion/errors + KAT +
parity note, same as every other function)._

## Phase 1 — spill foundation (unblocks all `[DA]`)
- [x] **Spill model in the engine** — a single cell's formula may return an
  array that *spills* into neighboring cells. Needs: a spill-range concept on
  the sheet (anchor cell owns the result; spilled cells are virtual/derived),
  `#SPILL!` on collision with non-empty cells, dependency tracking so edits to
  the source recalc the whole spill, and clearing the old spill region on
  recalc. `formula::value::Value::Array` already exists — this is the recalc +
  write-back + display plumbing around it (`engine.rs`, `model.rs`).
- [x] **CLI/TUI surfacing** — `set A1 '=SORT(B:B)'` writes the anchor + shows
  the spilled cells; `eval` already grids array results, so mostly the
  `set`/recalc/`get` path and the TUI render of a spill range.

## Phase 2 — `[DA]` functions (after spill lands)
_★ priority order — **`SORT` first** (most-requested), then the filter/shape set._
- [x] ★ **`SORT`** — sort an array/range by column(s), asc/desc.
- [x] ★ **`SORTBY`** — sort an array by one or more key arrays.
- [x] ★ **`UNIQUE`** — distinct rows/values.
- [x] ★ **`FILTER`** — keep rows where a condition array is TRUE (the
  "keep rows where col A is a number" case; pairs with `eval`'s grid output).
- [x] **`SEQUENCE`** — generate a rows×cols number sequence.
- [x] **`RANDARRAY`** — random array (register volatile).
- [x] **`VSTACK` / `HSTACK`** — stack arrays vertically / horizontally.
- [x] **`TAKE` / `DROP`** — take/drop first/last rows or columns.
- [x] **`CHOOSEROWS` / `CHOOSECOLS`** — pick rows/columns by index.
- [x] **`TOROW` / `TOCOL`** — flatten an array to a single row/column.
- [x] **`WRAPROWS` / `WRAPCOLS`** — wrap a vector into a 2-D array.
- [x] **`EXPAND`** — pad an array to a target size.
- [x] **`TRIMRANGE`** — trim blank leading/trailing rows/cols.
- [x] **`TEXTSPLIT`** — split text into an array by delimiters (Text category).
- [x] **`MODE.MULT`** — all modes as a spilled array (Statistical category).

## Phase 3 — `[LAMBDA]` (closures + iteration)
- [x] **First-class function values** — a `LAMBDA` value flowing through
  `formula::value::Value` (params + captured body), `LAMBDA(params, body)` to
  construct, and calling a lambda value as a function. Also `ISOMITTED` for
  omitted lambda args.
- [x] **`LET`** — bind names to sub-expressions within one formula (name
  resolution in the evaluator/`context`).
- [x] **`MAP` / `REDUCE` / `SCAN`** — apply a lambda across array element(s).
- [x] **`BYROW` / `BYCOL`** — apply a lambda per row / per column.
- [x] **`MAKEARRAY`** — build an `r×c` array from `LAMBDA(r, c)`.

# later
- [ ] Test on macOS Terminal, iTerm2, WezTerm — verify mouse, colors, Unicode _(requires interactive human verification on real terminals — logic + render math are unit-tested)_
- [ ] Publish to crates.io as `xls` _(deferred: publishing is an irreversible public action — left for the maintainer to run `cargo publish`)_
