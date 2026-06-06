# xls — remaining tasks

Completed work (the TUI fixes, password-protected workbooks, headless reads,
data-manipulation verbs, `query`, write-side formatting, profiling/discovery,
batch & safety, interop, and the full dynamic-array + `LAMBDA` formula engine)
has been removed from this list — it's recorded in [CHANGELOG.md](CHANGELOG.md)
and git history. What remains is deferred by design:

# stretch (bigger scope)
- [ ] **Streaming read for huge files** — avoid loading the whole workbook into memory. _(Deferred: requires reworking the readers around a streaming API.)_
- [ ] **Named-range / Excel-table support** — read + write Excel named ranges and table objects. _(Deferred: defined-name model exists but full table-object round-trip is a larger effort.)_
- [ ] **JSONL import** — read typed JSON Lines back into a sheet. _(Deferred: needs a JSON-parser dependency; export already ships.)_

# later
- [ ] Test on macOS Terminal, iTerm2, WezTerm — verify mouse, colors, Unicode _(requires interactive human verification on real terminals — logic + render math are unit-tested)_
- [ ] Publish to crates.io as `xls` _(deferred: publishing is an irreversible public action — left for the maintainer to run `cargo publish`)_
