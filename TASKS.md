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

- [ ] **Range read to stdout** — `xls get <file> 'Sheet0!A1:J200'` should accept a range (not just one cell) and print it, with `--format table|csv|tsv|json`. This is the highest-leverage gap: today there is no "dump a range to stdout" at all.
- [ ] **Raw / unformatted mode** — `--raw` on `get`/`eval`/`export`: emit stored values, not display text — numbers without thousands separators, booleans as `true`/`false`, dates as serial or ISO via `--dates iso|serial`. Mirrors the Sheets API `UNFORMATTED_VALUE`. Eliminates comma-stripping and AM/PM→24h re-parsing downstream.
- [ ] **JSON records output** — `xls get <file> 'A1:J200' --format json --header` returns an array of objects keyed by the header row, so callers skip manual column-index mapping (`r[6]`=remarks, …).
- [ ] **stdout for `export`** — support `-o -` (e.g. `xls export <file> -f csv -o -`) to stream to stdout instead of always writing a file on disk.
- [ ] **Per-cell number-format introspection** — `xls format <file> C2` prints the cell's number format (e.g. `DATE dd/mm/yyyy`, `DATE_TIME dd/mm/yyyy hh:mm:ss`). Needed to replicate a source column's formatting on write; for an xlsx this info is in the file but currently unexposed.
- [ ] **Array-returning `eval`** — let `=FILTER(...)` / `=QUERY(...)` print a grid instead of only scalars, so "keep rows where col A is a number" can be done in-tool rather than in an external script.
- [ ] **Update the global `xls` skill** (`~/.claude/skills/xls`, symlinked into `~/dotfiles/claude/skills/`) to document the above once shipped — replace the "`get` is one cell at a time / no stdout CSV mode, convert and read back" guidance with the new range-read / `--raw` / `--format json` / `export -o -` workflow, so agents stop reaching for the CSV intermediate. Commit + push the dotfiles repo after editing.

# data manipulation (new verbs)
_★ = would have directly helped a real bank-statement→Google-Sheets task (append rows, tag/total by category, reconcile)._

- [ ] ★ **`append` / concat with header alignment** — `xls append base.xlsx new.xlsx` (or `--into`) that aligns by header name and appends the new rows. Directly models the recurring "add latest statement rows under the existing ones" task that's otherwise done by hand.
- [ ] ★ **`pivot` / `groupby`** — `xls pivot <file> --rows K --values H --agg sum|count|mean` to get category totals (e.g. petrol / wazirx crypto) in one command instead of eyeballing.
- [ ] ★ **Keyed diff** — `xls diff a.xlsx b.xlsx --key B` reports rows added/removed/changed *by key* (not positionally, like today's diff), and can emit a JSON patch. The right tool when rows shift between two versions of a statement.
- [ ] **`sort`** — `xls sort <file> --by H --desc` (stable, multi-key).
- [ ] **`dedup`** — `xls dedup <file> --on B` (drop duplicate rows by key column(s)).
- [ ] **`filter` to a new sheet/file** — extract rows matching a predicate without an external script.
- [ ] **`join`** two sheets/files on a key — `xls join a.xlsx b.xlsx --on id`, for cross-source reconciliation.

# write-side formatting
- [ ] ★ **`format-set`** — `xls format-set <file> C2:C154 'dd/mm/yyyy'` to set a cell/range number format. The write-side mirror of the "per-cell number-format introspection" read task; needed whenever dates/currency are written so they display correctly.
- [ ] **Column auto-width** — fit column width to contents on write.
- [ ] **Basic cell styling** — bold / color / borders from the CLI (lower priority for a headless tool).

# profiling / discovery
- [ ] **`profile` / `stats`** — `xls profile <file> 'B:B'` → count, sum, mean, min/max, nulls, distinct, and **flag text-stored numbers** (the bank-export gotcha behind two of the fixed tasks above) so it's a visible warning instead of a silent zero-sum.
- [ ] **`grep` / `find`** — `xls grep <file> 'ZANMAI'` returns matching rows *with their addresses*; `xls find <file> <value>` locates occurrences.
- [ ] **`head` / `tail`** — `xls head <file> -n 20` for quick top/bottom-of-sheet peeks.

# batch & safety (current model: one edit per process, no undo)
- [ ] **Batch mutations in one invocation** — `xls batch <file> ops.json` or repeated `--set A1=x --set B2=y`. Today each `set` reopens + re-saves the whole workbook (N edits = N full saves, non-atomic); one open/edit/save is a perf + atomicity win.
- [ ] **`--dry-run` / `--backup` / `-o <copy>` on mutations** — the docs themselves warn "no dry-run and no undo." `--dry-run` prints the diff before saving; `-o`/`--backup` removes the manual "cp first" ritual.

# interop
- [ ] **JSONL export/import** — `-f jsonl` with typed, round-trippable values for pipelines.
- [ ] **Markdown table export** — `-f md` for pasting tables into PRs/docs.
- [ ] **stdin for writes** — write commands currently require a real path; allow piping CSV in for quick convert-and-edit (reads already support `-`).

# stretch (bigger scope)
- [ ] **`query` (SQL over a sheet)** — `xls query <file> 'SELECT K, SUM(H) GROUP BY K'`; a superset of pivot/filter/sort but a real engine to build and maintain.
- [ ] **Streaming read for huge files** — avoid loading the whole workbook into memory.
- [ ] **Named-range / Excel-table support** — read + write Excel named ranges and table objects.

# later
- [ ] Test on macOS Terminal, iTerm2, WezTerm — verify mouse, colors, Unicode _(requires interactive human verification on real terminals — logic + render math are unit-tested)_
- [ ] Publish to crates.io as `xls` _(deferred: publishing is an irreversible public action — left for the maintainer to run `cargo publish`)_
