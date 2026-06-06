- [ ] Should be able to edit the cell in place as well as in top bar for full width, should be able to click mouse to change the cursor index also left right arrows should work.
- [ ] In TUI when we enter a formula that has a range it should highlight the range on which we have the cursor on.
- [x] Formula doesnt seem to work, I tried doing SUM(H20:H30) in /Users/sohamzemse/Downloads/DetailedStatement.xlsx it gave zero _(those cells are text — a bank export stores amounts as strings like "6,000.00", so SUM correctly returns 0 as Excel does too. Investigating it surfaced and fixed a real bug: scalar/IS* functions (ABS, N, ISNUMBER, ISTEXT, …) returned wrong results on single-cell references because args weren't dereferenced.)_
- [x] Horizontal scroll should work right now it works only with arrow keys not with mouse.
- [x] Mouse scroll should scroll the page and not move the cursor
- [ ] Horizontal and vertical scrollbars -> you can refer to the project at ../md-tui to see how scroll bar is implemented
- [ ] Ability to increase decrease the width of a column, by dragging mouse near the top column title bar it should allow changing the width by dragging


# later
- [ ] Test on macOS Terminal, iTerm2, WezTerm — verify mouse, colors, Unicode _(requires interactive human verification on real terminals — logic + render math are unit-tested)_
- [ ] Publish to crates.io as `xls` _(deferred: publishing is an irreversible public action — left for the maintainer to run `cargo publish`)_
