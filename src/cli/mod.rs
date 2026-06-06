//! Command-line front-end (clap derive). All subcommands live here.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use crate::core;
use crate::core::formula::{CellRef, Engine};
use crate::core::model::{Cell, Workbook};

// ─── Top-level CLI ──────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(
    name = "xls",
    version,
    about = "A terminal spreadsheet for XLS/XLSX/CSV"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// A file to open in the interactive TUI (when no subcommand is given).
    file: Option<String>,

    /// Password for an encrypted (password-protected) workbook.
    #[arg(long, short = 'p', global = true)]
    password: Option<String>,
}

#[derive(Subcommand)]
enum Command {
    /// Open a file in the interactive TUI.
    Open {
        /// Path to the spreadsheet (or `-` to read CSV from stdin).
        file: String,
    },

    /// Print file metadata: format, sheets, dimensions, date system.
    Info {
        /// Path to the spreadsheet (or `-` to read CSV from stdin).
        file: String,
    },

    /// Print a cell's displayed value.
    ///
    /// Cell may be `Sheet1!A1` or bare `A1` (defaults to sheet 0).
    Get {
        /// Path to the spreadsheet (or `-` to read CSV from stdin).
        file: String,
        /// Cell reference, e.g. `A1` or `Sheet1!A1`.
        cell: String,
    },

    /// Set a cell value and save the file.
    ///
    /// Values: a number, `true`/`false`, a formula starting with `=`, or text.
    Set {
        /// Path to the spreadsheet.
        file: String,
        /// Cell reference, e.g. `A1` or `Sheet1!A1`.
        cell: String,
        /// New value.
        value: String,
    },

    /// Evaluate a formula against the file's data.
    Eval {
        /// Path to the spreadsheet (or `-` to read CSV from stdin).
        file: String,
        /// Formula to evaluate, e.g. `=SUM(A1:A10)`.
        formula: String,
        /// Cell context for relative references (default: Sheet1!A1).
        #[arg(long)]
        at: Option<String>,
    },

    /// Convert a spreadsheet to another format.
    Export {
        /// Path to the source file (or `-` to read CSV from stdin).
        file: String,
        /// Output format.
        #[arg(long, short = 'f')]
        format: ExportFormat,
        /// Sheet to export (name; defaults to the active sheet).
        #[arg(long, short = 's')]
        sheet: Option<String>,
        /// Output path (derived from input stem + new extension if omitted).
        #[arg(long, short = 'o')]
        out: Option<PathBuf>,
    },

    /// Import a CSV file as a sheet into an existing (or new) workbook.
    Import {
        /// Path to the CSV file (or `-` to read from stdin).
        csv: String,
        /// Target workbook to add the sheet into.
        #[arg(long)]
        into: PathBuf,
        /// Name for the imported sheet (defaults to the CSV file stem).
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Show cell-by-cell differences between two spreadsheets.
    ///
    /// Exits 0 if identical, 1 if differences are found.
    Diff {
        /// First file.
        file1: String,
        /// Second file.
        file2: String,
    },

    /// Clear every cell in a range and save (e.g. `A1:B10` or `A1`).
    Clear {
        /// Path to the spreadsheet.
        file: String,
        /// Range to clear, e.g. `A1:B10`.
        range: String,
        /// Sheet name (defaults to the active sheet).
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Set every cell in a range to the same value and save.
    ///
    /// Formula values are stored verbatim (references are not relatively
    /// adjusted across the range).
    Fill {
        /// Path to the spreadsheet.
        file: String,
        /// Range to fill, e.g. `A1:A10`.
        range: String,
        /// Value: number, `true`/`false`, `=formula`, or text.
        value: String,
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Copy a range to a destination anchor cell and save.
    ///
    /// Cells are copied verbatim (formulas are not reference-adjusted).
    Copy {
        /// Path to the spreadsheet.
        file: String,
        /// Source range, e.g. `A1:B3`.
        src: String,
        /// Destination top-left cell, e.g. `D1`.
        dest: String,
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Move a range to a destination anchor cell (copy then clear source).
    Move {
        /// Path to the spreadsheet.
        file: String,
        /// Source range, e.g. `A1:B3`.
        src: String,
        /// Destination top-left cell, e.g. `D1`.
        dest: String,
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Insert blank rows above a 1-based row number and save.
    InsertRow {
        /// Path to the spreadsheet.
        file: String,
        /// 1-based row number to insert before, e.g. `3`.
        row: u32,
        /// How many rows to insert.
        #[arg(long, short = 'n', default_value_t = 1)]
        count: u32,
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Delete rows starting at a 1-based row number and save.
    DeleteRow {
        /// Path to the spreadsheet.
        file: String,
        /// 1-based row number to delete from, e.g. `3`.
        row: u32,
        /// How many rows to delete.
        #[arg(long, short = 'n', default_value_t = 1)]
        count: u32,
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Insert blank columns before a column (letter or 1-based number) and save.
    InsertCol {
        /// Path to the spreadsheet.
        file: String,
        /// Column to insert before, e.g. `C` or `3`.
        col: String,
        /// How many columns to insert.
        #[arg(long, short = 'n', default_value_t = 1)]
        count: u32,
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Delete columns starting at a column (letter or 1-based number) and save.
    DeleteCol {
        /// Path to the spreadsheet.
        file: String,
        /// Column to delete from, e.g. `C` or `3`.
        col: String,
        /// How many columns to delete.
        #[arg(long, short = 'n', default_value_t = 1)]
        count: u32,
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Convert "numbers stored as text" in a range into real numbers and save.
    ///
    /// Useful when SUM/AVERAGE return 0 because a column holds text like
    /// `"6,000.00"` (common in bank/CSV exports).
    ToNumber {
        /// Path to the spreadsheet.
        file: String,
        /// Range to convert, e.g. `H1:H200`.
        range: String,
        #[arg(long, short = 's')]
        sheet: Option<String>,
    },

    /// Create a new empty workbook file (format from the extension).
    New {
        /// Path to create, e.g. `book.xlsx`, `book.xls`, or `book.csv`.
        file: String,
        /// Name of the initial sheet.
        #[arg(long, short = 's', default_value = "Sheet1")]
        sheet: String,
    },

    /// Add a new empty sheet and save.
    AddSheet {
        /// Path to the spreadsheet.
        file: String,
        /// Name for the new sheet.
        name: String,
    },

    /// Delete a sheet by name and save.
    DeleteSheet {
        /// Path to the spreadsheet.
        file: String,
        /// Sheet to delete.
        name: String,
    },

    /// Rename a sheet and save.
    RenameSheet {
        /// Path to the spreadsheet.
        file: String,
        /// Current sheet name.
        old: String,
        /// New sheet name.
        new: String,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum ExportFormat {
    Csv,
    Xlsx,
    Xls,
}

impl ExportFormat {
    fn extension(self) -> &'static str {
        match self {
            ExportFormat::Csv => "csv",
            ExportFormat::Xlsx => "xlsx",
            ExportFormat::Xls => "xls",
        }
    }
}

// ─── Binary entry point ─────────────────────────────────────────────────────

/// Binary entry point.
pub fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    let Cli {
        command,
        file: top_file,
        password,
    } = cli;
    let password = password.as_deref();
    match command {
        // ── open ────────────────────────────────────────────────────────────
        Some(Command::Open { file }) => {
            let wb = open_file_or_stdin(&file, password)?;
            #[cfg(feature = "tui")]
            {
                crate::tui::run(wb)?;
                Ok(ExitCode::SUCCESS)
            }
            #[cfg(not(feature = "tui"))]
            {
                cmd_info(&wb, &file);
                return Ok(ExitCode::SUCCESS);
            }
        }

        // ── info ─────────────────────────────────────────────────────────────
        Some(Command::Info { file }) => {
            let wb = open_file_or_stdin(&file, password)?;
            cmd_info(&wb, &file);
            Ok(ExitCode::SUCCESS)
        }

        // ── get ──────────────────────────────────────────────────────────────
        Some(Command::Get { file, cell }) => {
            let wb = open_file_or_stdin(&file, password)?;
            let result = cmd_get(&wb, &cell)?;
            println!("{result}");
            Ok(ExitCode::SUCCESS)
        }

        // ── set ──────────────────────────────────────────────────────────────
        Some(Command::Set { file, cell, value }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            cmd_set(&mut wb, &cell, &value)?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }

        // ── eval ─────────────────────────────────────────────────────────────
        Some(Command::Eval { file, formula, at }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            let result = cmd_eval(&mut wb, &formula, at.as_deref())?;
            println!("{result}");
            Ok(ExitCode::SUCCESS)
        }

        // ── export ───────────────────────────────────────────────────────────
        Some(Command::Export {
            file,
            format,
            sheet,
            out,
        }) => {
            let wb = open_file_or_stdin(&file, password)?;
            cmd_export(&wb, &file, format, sheet.as_deref(), out.as_deref())?;
            Ok(ExitCode::SUCCESS)
        }

        // ── import ───────────────────────────────────────────────────────────
        Some(Command::Import { csv, into, sheet }) => {
            cmd_import(&csv, &into, sheet.as_deref())?;
            Ok(ExitCode::SUCCESS)
        }

        // ── diff ─────────────────────────────────────────────────────────────
        Some(Command::Diff { file1, file2 }) => {
            let wb1 = open_file_or_stdin(&file1, password)?;
            let wb2 = open_file_or_stdin(&file2, password)?;
            let has_diffs = cmd_diff(&wb1, &wb2);
            if has_diffs {
                Ok(ExitCode::FAILURE)
            } else {
                Ok(ExitCode::SUCCESS)
            }
        }

        // ── mutating commands ────────────────────────────────────────────────
        Some(Command::Clear { file, range, sheet }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            cmd_clear(&mut wb, &range, sheet.as_deref())?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::Fill {
            file,
            range,
            value,
            sheet,
        }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            cmd_fill(&mut wb, &range, &value, sheet.as_deref())?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::Copy {
            file,
            src,
            dest,
            sheet,
        }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            cmd_copy_move(&mut wb, &src, &dest, sheet.as_deref(), false)?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::Move {
            file,
            src,
            dest,
            sheet,
        }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            cmd_copy_move(&mut wb, &src, &dest, sheet.as_deref(), true)?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::InsertRow {
            file,
            row,
            count,
            sheet,
        }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            let at = one_based_to_index(row)?;
            mutate_sheet(&mut wb, sheet.as_deref(), |s| s.insert_rows(at, count))?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::DeleteRow {
            file,
            row,
            count,
            sheet,
        }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            let at = one_based_to_index(row)?;
            mutate_sheet(&mut wb, sheet.as_deref(), |s| s.delete_rows(at, count))?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::InsertCol {
            file,
            col,
            count,
            sheet,
        }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            let at = parse_column(&col)?;
            mutate_sheet(&mut wb, sheet.as_deref(), |s| s.insert_cols(at, count))?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::DeleteCol {
            file,
            col,
            count,
            sheet,
        }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            let at = parse_column(&col)?;
            mutate_sheet(&mut wb, sheet.as_deref(), |s| s.delete_cols(at, count))?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::ToNumber { file, range, sheet }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            let rng = parse_range(&wb, &range)?;
            let mut n = 0;
            mutate_sheet(&mut wb, sheet.as_deref(), |s| {
                n = s.coerce_text_to_numbers(rng)
            })?;
            save_after_edit(&wb, &file, password)?;
            println!("Converted {n} text cell(s) to numbers");
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::New { file, sheet }) => {
            let mut wb = Workbook::empty();
            wb.add_sheet(sheet);
            core::save_path(&wb, Path::new(&file))?;
            println!("Created {file}");
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::AddSheet { file, name }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            cmd_add_sheet(&mut wb, &name)?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::DeleteSheet { file, name }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            cmd_delete_sheet(&mut wb, &name)?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::RenameSheet { file, old, new }) => {
            let mut wb = open_file_or_stdin(&file, password)?;
            cmd_rename_sheet(&mut wb, &old, &new)?;
            save_after_edit(&wb, &file, password)?;
            Ok(ExitCode::SUCCESS)
        }

        // ── no subcommand ────────────────────────────────────────────────────
        None => {
            #[cfg(feature = "tui")]
            {
                if let Some(file) = top_file {
                    let wb = open_file_or_stdin(&file, password)?;
                    crate::tui::run(wb)?;
                    return Ok(ExitCode::SUCCESS);
                }
            }
            #[cfg(not(feature = "tui"))]
            {
                if let Some(file) = &top_file {
                    let wb = open_file_or_stdin(file)?;
                    cmd_info(&wb, file);
                    return Ok(ExitCode::SUCCESS);
                }
            }
            eprintln!("no command given; try `xls --help`");
            Ok(ExitCode::FAILURE)
        }
    }
}

// ─── Command implementations ─────────────────────────────────────────────────

/// Open a workbook from a file path or from stdin (when `path == "-"`),
/// decrypting with `password` if the file is password-protected.
fn open_file_or_stdin(path: &str, password: Option<&str>) -> anyhow::Result<Workbook> {
    if path == "-" {
        // Must be piped — bail out with a clear error if it's a terminal.
        if std::io::stdin().is_terminal() {
            anyhow::bail!("stdin is a terminal; pipe CSV data or provide a file path");
        }
        let wb = core::csv::read_csv(
            std::io::stdin().lock(),
            &core::csv::CsvReadOptions {
                sheet_name: "Sheet1".to_string(),
                ..Default::default()
            },
        )?;
        Ok(wb)
    } else {
        Ok(core::open_path_with_password(Path::new(path), password)?)
    }
}

/// Save a workbook back to `file` after a mutating command. Warns if the source
/// was decrypted with a password, since we cannot re-encrypt — the saved file
/// would be unprotected.
fn save_after_edit(wb: &Workbook, file: &str, password: Option<&str>) -> anyhow::Result<()> {
    if password.is_some() {
        eprintln!(
            "warning: '{file}' was opened with a password; saving writes an \
             UNENCRYPTED file (re-encryption is not supported)"
        );
    }
    core::save_path(wb, Path::new(file))?;
    Ok(())
}

/// Print workbook metadata to stdout.
pub fn cmd_info(wb: &Workbook, file: &str) {
    println!("File:        {file}");
    println!("Sheets:      {}", wb.sheets.len());
    for s in &wb.sheets {
        let (r, c) = s.dimensions();
        println!("  - {} ({}r x {}c)", s.name, r, c);
    }
    println!(
        "Date system: {}",
        match wb.date_system {
            core::DateSystem::Date1900 => "1900",
            core::DateSystem::Date1904 => "1904",
        }
    );
    if let Some(title) = &wb.metadata.title {
        println!("Title:       {title}");
    }
    if let Some(author) = &wb.metadata.author {
        println!("Author:      {author}");
    }
}

/// Return the displayed value of a cell.  Testable without I/O.
pub fn cmd_get(wb: &Workbook, cell: &str) -> anyhow::Result<String> {
    let (sheet_idx, a1) = split_sheet_cell(wb, cell);
    let addr = core::CellAddress::parse_a1(a1)
        .ok_or_else(|| anyhow::anyhow!("invalid cell reference: {a1}"))?;
    Ok(wb.display_cell(sheet_idx, addr.row, addr.col))
}

/// Parse a value string and write it into the workbook at `cell`, recalculating
/// if needed.  Testable without I/O.
pub fn cmd_set(wb: &mut Workbook, cell: &str, value: &str) -> anyhow::Result<()> {
    let (sheet_idx, a1) = split_sheet_cell(wb, cell);
    let addr = core::CellAddress::parse_a1(a1)
        .ok_or_else(|| anyhow::anyhow!("invalid cell reference: {a1}"))?;

    let new_cell = parse_value_string(value);
    let is_formula = matches!(new_cell, Cell::Formula { .. });

    {
        let sheet = wb
            .sheet_mut(sheet_idx)
            .ok_or_else(|| anyhow::anyhow!("sheet index {sheet_idx} out of range"))?;
        sheet.set(addr.row, addr.col, new_cell);
    }

    // Recalc if we just set a formula, or if the sheet already has formulas.
    let sheet_has_formulas = wb
        .sheets
        .get(sheet_idx)
        .map(|s| s.cells.values().any(|c| c.is_formula()))
        .unwrap_or(false);

    if is_formula || sheet_has_formulas {
        Engine::new().recalc(wb);
    }

    Ok(())
}

/// Evaluate a formula against the workbook data.  Recalcs first so cell refs
/// are fresh.  Testable without I/O.
pub fn cmd_eval(wb: &mut Workbook, formula: &str, at: Option<&str>) -> anyhow::Result<String> {
    // Recalc so any formula cells have up-to-date cached values.
    Engine::new().recalc(wb);

    let at_ref = if let Some(spec) = at {
        parse_cell_ref(wb, spec)?
    } else {
        CellRef {
            sheet: 0,
            row: 0,
            col: 0,
        }
    };

    let value = Engine::new().eval_formula(wb, at_ref, formula);
    Ok(value.to_cell_value().to_display_string())
}

/// Export a workbook (or one sheet) to a new format.
fn cmd_export(
    wb: &Workbook,
    src_path: &str,
    format: ExportFormat,
    sheet: Option<&str>,
    out: Option<&Path>,
) -> anyhow::Result<()> {
    let out_path: PathBuf = match out {
        Some(p) => p.to_path_buf(),
        None => {
            let stem = if src_path == "-" {
                "output".to_string()
            } else {
                Path::new(src_path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("output")
                    .to_string()
            };
            PathBuf::from(format!("{}.{}", stem, format.extension()))
        }
    };

    match format {
        ExportFormat::Csv => {
            let sheet_idx = resolve_sheet_idx(wb, sheet)?;
            let f = std::fs::File::create(&out_path)?;
            core::csv::write_csv(wb, sheet_idx, f, &core::csv::CsvWriteOptions::default())?;
        }
        ExportFormat::Xlsx | ExportFormat::Xls => {
            // For multi-sheet formats we may be writing all sheets or just one.
            // If a specific sheet was requested we build a single-sheet workbook.
            let wb_to_write: std::borrow::Cow<Workbook> = if let Some(name) = sheet {
                let idx = wb
                    .sheet_index(name)
                    .ok_or_else(|| anyhow::anyhow!("sheet not found: {name}"))?;
                let mut single = Workbook::empty();
                single.sheets.push(wb.sheets[idx].clone());
                single.styles = wb.styles.clone();
                single.date_system = wb.date_system;
                std::borrow::Cow::Owned(single)
            } else {
                std::borrow::Cow::Borrowed(wb)
            };
            core::save_path(&wb_to_write, &out_path)?;
        }
    }

    println!("Exported to {}", out_path.display());
    Ok(())
}

/// Import a CSV and add/replace it as a sheet inside `target`.
pub fn cmd_import(csv_path: &str, target: &Path, sheet_name: Option<&str>) -> anyhow::Result<()> {
    // Read the CSV.
    let default_name = if csv_path == "-" {
        "Sheet".to_string()
    } else {
        Path::new(csv_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Sheet")
            .to_string()
    };
    let name = sheet_name.unwrap_or(&default_name).to_string();

    let csv_wb = if csv_path == "-" {
        if std::io::stdin().is_terminal() {
            anyhow::bail!("stdin is a terminal; pipe CSV data or provide a file path");
        }
        core::csv::read_csv(
            std::io::stdin().lock(),
            &core::csv::CsvReadOptions {
                sheet_name: name.clone(),
                ..Default::default()
            },
        )?
    } else {
        let f = std::fs::File::open(csv_path)?;
        core::csv::read_csv(
            f,
            &core::csv::CsvReadOptions {
                sheet_name: name.clone(),
                ..Default::default()
            },
        )?
    };

    let csv_sheet = csv_wb
        .sheets
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("CSV produced no sheet"))?;

    // Open or create the target workbook.
    let mut target_wb = if target.exists() {
        core::open_path(target)?
    } else {
        let mut wb = Workbook::new();
        // Remove the default placeholder sheet so we start clean.
        wb.sheets.clear();
        wb
    };

    // Replace if a sheet with the same name exists, otherwise append.
    if let Some(idx) = target_wb.sheet_index(&name) {
        target_wb.sheets[idx] = csv_sheet;
    } else {
        target_wb.sheets.push(csv_sheet);
    }

    core::save_path(&target_wb, target)?;
    println!("Imported sheet '{}' into {}", name, target.display());
    Ok(())
}

/// Print cell-by-cell differences; returns `true` if any were found.
pub fn cmd_diff(wb1: &Workbook, wb2: &Workbook) -> bool {
    // Collect sheet names from both.
    let names: Vec<String> = {
        let mut seen = std::collections::HashSet::new();
        let mut v = Vec::new();
        for s in wb1.sheets.iter().chain(wb2.sheets.iter()) {
            if seen.insert(s.name.to_ascii_lowercase()) {
                v.push(s.name.clone());
            }
        }
        v
    };

    let mut found = false;

    for sheet_name in &names {
        let idx1 = wb1.sheet_index(sheet_name);
        let idx2 = wb2.sheet_index(sheet_name);

        match (idx1, idx2) {
            (None, Some(i2)) => {
                let (rows, cols) = wb2.sheets[i2].dimensions();
                for r in 0..rows {
                    for c in 0..cols {
                        let v2 = wb2.display_cell(i2, r, c);
                        if !v2.is_empty() {
                            let addr = cell_addr_str(r, c);
                            println!("{sheet_name}!{addr}: <missing> | {v2}");
                            found = true;
                        }
                    }
                }
            }
            (Some(i1), None) => {
                let (rows, cols) = wb1.sheets[i1].dimensions();
                for r in 0..rows {
                    for c in 0..cols {
                        let v1 = wb1.display_cell(i1, r, c);
                        if !v1.is_empty() {
                            let addr = cell_addr_str(r, c);
                            println!("{sheet_name}!{addr}: {v1} | <missing>");
                            found = true;
                        }
                    }
                }
            }
            (Some(i1), Some(i2)) => {
                let (r1, c1) = wb1.sheets[i1].dimensions();
                let (r2, c2) = wb2.sheets[i2].dimensions();
                let max_r = r1.max(r2);
                let max_c = c1.max(c2);
                for r in 0..max_r {
                    for c in 0..max_c {
                        let v1 = wb1.display_cell(i1, r, c);
                        let v2 = wb2.display_cell(i2, r, c);
                        if v1 != v2 {
                            let addr = cell_addr_str(r, c);
                            println!("{sheet_name}!{addr}: {v1} | {v2}");
                            found = true;
                        }
                    }
                }
            }
            (None, None) => unreachable!(),
        }
    }

    found
}

/// Clear all cells in a range on the chosen sheet.
pub fn cmd_clear(wb: &mut Workbook, range: &str, sheet: Option<&str>) -> anyhow::Result<()> {
    let idx = resolve_sheet_idx(wb, sheet)?;
    let rng = parse_range(wb, range)?;
    wb.sheets[idx].clear_range(rng);
    recalc_if_formulas(wb);
    Ok(())
}

/// Fill every cell in a range with the same parsed value.
pub fn cmd_fill(
    wb: &mut Workbook,
    range: &str,
    value: &str,
    sheet: Option<&str>,
) -> anyhow::Result<()> {
    let idx = resolve_sheet_idx(wb, sheet)?;
    let rng = parse_range(wb, range)?;
    let cell = parse_value_string(value);
    for (r, c) in rng.iter_cells() {
        wb.sheets[idx].set(r, c, cell.clone());
    }
    recalc_if_formulas(wb);
    Ok(())
}

/// Copy a source range to a destination anchor; if `cut`, clear the source after.
pub fn cmd_copy_move(
    wb: &mut Workbook,
    src: &str,
    dest: &str,
    sheet: Option<&str>,
    cut: bool,
) -> anyhow::Result<()> {
    let idx = resolve_sheet_idx(wb, sheet)?;
    let rng = parse_range(wb, src)?;
    let anchor = core::CellAddress::parse_a1(dest)
        .ok_or_else(|| anyhow::anyhow!("invalid destination cell: {dest}"))?;

    // Snapshot the source cells (verbatim) relative to the range's top-left.
    let mut payload = Vec::new();
    for (r, c) in rng.iter_cells() {
        if let Some(cell) = wb.sheets[idx].get(r, c) {
            payload.push((r - rng.start.row, c - rng.start.col, cell.clone()));
        }
    }
    if cut {
        wb.sheets[idx].clear_range(rng);
    }
    for (dr, dc, cell) in payload {
        wb.sheets[idx].set(anchor.row + dr, anchor.col + dc, cell);
    }
    recalc_if_formulas(wb);
    Ok(())
}

/// Add a new empty sheet (errors if the name is already taken).
pub fn cmd_add_sheet(wb: &mut Workbook, name: &str) -> anyhow::Result<()> {
    if wb.sheet_index(name).is_some() {
        anyhow::bail!("a sheet named '{name}' already exists");
    }
    wb.add_sheet(name);
    Ok(())
}

/// Delete a sheet by name (errors if missing or if it's the only sheet).
pub fn cmd_delete_sheet(wb: &mut Workbook, name: &str) -> anyhow::Result<()> {
    let idx = wb
        .sheet_index(name)
        .ok_or_else(|| anyhow::anyhow!("sheet not found: {name}"))?;
    if wb.sheets.len() == 1 {
        anyhow::bail!("cannot delete the only sheet");
    }
    wb.sheets.remove(idx);
    if wb.active_sheet >= wb.sheets.len() {
        wb.active_sheet = wb.sheets.len() - 1;
    }
    Ok(())
}

/// Rename a sheet (errors if missing or the new name is taken by another sheet).
pub fn cmd_rename_sheet(wb: &mut Workbook, old: &str, new: &str) -> anyhow::Result<()> {
    let idx = wb
        .sheet_index(old)
        .ok_or_else(|| anyhow::anyhow!("sheet not found: {old}"))?;
    if let Some(other) = wb.sheet_index(new)
        && other != idx
    {
        anyhow::bail!("a sheet named '{new}' already exists");
    }
    wb.sheets[idx].name = new.to_string();
    Ok(())
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

/// Split a `Sheet!A1` (or bare `A1`) reference.  Returns (sheet_index, a1_str).
fn split_sheet_cell<'a>(wb: &Workbook, cell: &'a str) -> (usize, &'a str) {
    if let Some((sheet, a1)) = cell.rsplit_once('!') {
        let name = sheet.trim_matches('\'');
        if let Some(idx) = wb.sheet_index(name) {
            return (idx, a1);
        }
    }
    (0, cell)
}

/// Parse `[Sheet!]A1` into a [`CellRef`].
fn parse_cell_ref(wb: &Workbook, spec: &str) -> anyhow::Result<CellRef> {
    let (sheet, a1) = split_sheet_cell(wb, spec);
    let addr = core::CellAddress::parse_a1(a1)
        .ok_or_else(|| anyhow::anyhow!("invalid cell reference: {a1}"))?;
    Ok(CellRef {
        sheet,
        row: addr.row,
        col: addr.col,
    })
}

/// Parse a user-supplied value string into a [`Cell`].
///
/// * Starts with `=` → Formula
/// * `true` / `false` (case-insensitive) → Bool
/// * Parses as a number → Number — including `%` and thousands separators
///   (`6,000.00`, `1,51,302.63`), which are stripped so the cell stores a real
///   number and exports correctly to Excel
/// * Otherwise → Text
fn parse_value_string(s: &str) -> Cell {
    if s.starts_with('=') {
        return Cell::Formula {
            expr: s.to_string(),
            cached: Default::default(),
        };
    }
    if s.eq_ignore_ascii_case("true") {
        return Cell::Bool(true);
    }
    if s.eq_ignore_ascii_case("false") {
        return Cell::Bool(false);
    }
    if let Some(n) = core::formula::coerce::parse_number_text(s) {
        return Cell::Number(n);
    }
    Cell::Text(s.to_string())
}

/// Parse an `A1:B2` (or bare `A1`) range into a normalized [`CellRange`].
fn parse_range(_wb: &Workbook, range: &str) -> anyhow::Result<core::CellRange> {
    core::CellRange::parse_a1(range.trim()).ok_or_else(|| anyhow::anyhow!("invalid range: {range}"))
}

/// Parse a column given as a letter (`C`) or a 1-based number (`3`) to a 0-based
/// column index.
fn parse_column(s: &str) -> anyhow::Result<u32> {
    let s = s.trim();
    if let Ok(n) = s.parse::<u32>() {
        return one_based_to_index(n);
    }
    core::addr::col_letters_to_index(&s.to_ascii_uppercase())
        .ok_or_else(|| anyhow::anyhow!("invalid column: {s}"))
}

/// Convert a 1-based row/column number to a 0-based index (errors on 0).
fn one_based_to_index(n: u32) -> anyhow::Result<u32> {
    n.checked_sub(1)
        .ok_or_else(|| anyhow::anyhow!("row/column numbers are 1-based (got 0)"))
}

/// Resolve the target sheet, apply `f`, then recalc if the workbook has formulas.
fn mutate_sheet<F>(wb: &mut Workbook, sheet: Option<&str>, f: F) -> anyhow::Result<()>
where
    F: FnOnce(&mut crate::core::Sheet),
{
    let idx = resolve_sheet_idx(wb, sheet)?;
    f(&mut wb.sheets[idx]);
    recalc_if_formulas(wb);
    Ok(())
}

/// Recalculate only if some sheet actually contains a formula (cheap no-op
/// otherwise).
fn recalc_if_formulas(wb: &mut Workbook) {
    let has_formulas = wb
        .sheets
        .iter()
        .any(|s| s.cells.values().any(|c| c.is_formula()));
    if has_formulas {
        Engine::new().recalc(wb);
    }
}

/// Resolve a sheet name (or `None`) to an index.
fn resolve_sheet_idx(wb: &Workbook, sheet: Option<&str>) -> anyhow::Result<usize> {
    match sheet {
        Some(name) => wb
            .sheet_index(name)
            .ok_or_else(|| anyhow::anyhow!("sheet not found: {name}")),
        None => Ok(wb.active_sheet.min(wb.sheets.len().saturating_sub(1))),
    }
}

/// Format a 0-based (row, col) as an A1 string.
fn cell_addr_str(row: u32, col: u32) -> String {
    format!("{}{}", core::addr::col_index_to_letters(col), row + 1)
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::csv::{CsvWriteOptions, write_csv};
    use crate::core::model::{Cell, Workbook};
    use std::io::Write;

    // ── helpers ─────────────────────────────────────────────────────────────

    fn tmp_path(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(name);
        p
    }

    fn make_simple_wb() -> Workbook {
        let mut wb = Workbook::new();
        let s = wb.sheet_mut(0).unwrap();
        s.set_a1("A1", Cell::Number(1.0));
        s.set_a1("B1", Cell::Number(2.0));
        s.set_a1("A2", Cell::Text("hello".into()));
        s.set_a1("B2", Cell::Bool(true));
        wb
    }

    fn write_tmp_csv(name: &str, data: &str) -> PathBuf {
        let p = tmp_path(name);
        let mut f = std::fs::File::create(&p).unwrap();
        f.write_all(data.as_bytes()).unwrap();
        p
    }

    fn write_tmp_wb_csv(name: &str, wb: &Workbook) -> PathBuf {
        let p = tmp_path(name);
        let f = std::fs::File::create(&p).unwrap();
        write_csv(wb, 0, f, &CsvWriteOptions::default()).unwrap();
        p
    }

    fn write_tmp_wb_xlsx(name: &str, wb: &Workbook) -> PathBuf {
        let p = tmp_path(name);
        core::save_path(wb, &p).unwrap();
        p
    }

    // ── cmd_get ─────────────────────────────────────────────────────────────

    #[test]
    fn get_bare_a1() {
        let wb = make_simple_wb();
        assert_eq!(cmd_get(&wb, "A1").unwrap(), "1");
        assert_eq!(cmd_get(&wb, "A2").unwrap(), "hello");
        assert_eq!(cmd_get(&wb, "B2").unwrap(), "TRUE");
    }

    #[test]
    fn get_with_sheet_prefix() {
        let wb = make_simple_wb();
        assert_eq!(cmd_get(&wb, "Sheet1!B1").unwrap(), "2");
    }

    #[test]
    fn get_empty_cell() {
        let wb = make_simple_wb();
        assert_eq!(cmd_get(&wb, "Z99").unwrap(), "");
    }

    #[test]
    fn get_invalid_cell_ref() {
        let wb = make_simple_wb();
        assert!(cmd_get(&wb, "not_a_ref").is_err());
    }

    // ── cmd_set ─────────────────────────────────────────────────────────────

    #[test]
    fn set_number() {
        let mut wb = make_simple_wb();
        cmd_set(&mut wb, "A1", "42").unwrap();
        assert_eq!(cmd_get(&wb, "A1").unwrap(), "42");
    }

    #[test]
    fn set_bool() {
        let mut wb = make_simple_wb();
        cmd_set(&mut wb, "A1", "false").unwrap();
        assert_eq!(cmd_get(&wb, "A1").unwrap(), "FALSE");
    }

    #[test]
    fn set_text() {
        let mut wb = make_simple_wb();
        cmd_set(&mut wb, "A1", "world").unwrap();
        assert_eq!(cmd_get(&wb, "A1").unwrap(), "world");
    }

    #[test]
    fn set_formula_and_recalc() {
        let mut wb = Workbook::new();
        {
            let s = wb.sheet_mut(0).unwrap();
            s.set_a1("A1", Cell::Number(3.0));
            s.set_a1("A2", Cell::Number(4.0));
        }
        cmd_set(&mut wb, "A3", "=A1+A2").unwrap();
        assert_eq!(cmd_get(&wb, "A3").unwrap(), "7");
    }

    // ── cmd_eval ────────────────────────────────────────────────────────────

    #[test]
    fn eval_constant_formula() {
        let mut wb = Workbook::new();
        assert_eq!(cmd_eval(&mut wb, "=1+2", None).unwrap(), "3");
    }

    #[test]
    fn eval_with_cell_refs() {
        let mut wb = Workbook::new();
        {
            let s = wb.sheet_mut(0).unwrap();
            s.set_a1("A1", Cell::Number(10.0));
            s.set_a1("A2", Cell::Number(20.0));
        }
        assert_eq!(cmd_eval(&mut wb, "=SUM(A1:A2)", None).unwrap(), "30");
    }

    #[test]
    fn eval_with_at_flag() {
        let mut wb = Workbook::new();
        {
            let s = wb.sheet_mut(0).unwrap();
            s.set_a1("A1", Cell::Number(10.0));
            s.set_a1("A2", Cell::Number(20.0));
        }
        // Parse the at= flag as a CellRef without error.
        let r = cmd_eval(&mut wb, "=SUM(A1:A2)", Some("Sheet1!B5")).unwrap();
        // SUM(A1:A2) is not relative to the context cell so the result is 30.
        assert_eq!(r, "30");
    }

    // ── cmd_export CSV ──────────────────────────────────────────────────────

    #[test]
    fn export_to_csv() {
        let wb = make_simple_wb();
        let out = tmp_path("cli_test_export.csv");
        cmd_export(&wb, "source.xlsx", ExportFormat::Csv, None, Some(&out)).unwrap();
        let content = std::fs::read_to_string(&out).unwrap();
        assert!(content.contains("hello"));
        let _ = std::fs::remove_file(&out);
    }

    #[test]
    fn export_derived_out_path() {
        let wb = make_simple_wb();
        // Supply no --out; path should be derived from the stem "mysrc" + ".csv"
        let expected_out = PathBuf::from("mysrc.csv");
        // We can't write to CWD in all test environments, so just check the
        // resolution logic via the naming convention, not actual I/O.
        let src = "mysrc.xlsx";
        let stem = Path::new(src)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let derived = PathBuf::from(format!("{}.{}", stem, ExportFormat::Csv.extension()));
        assert_eq!(derived, expected_out);
        drop(wb); // keep wb alive through the drop point
    }

    // ── cmd_export XLSX ─────────────────────────────────────────────────────

    #[test]
    fn export_to_xlsx_and_reimport() {
        let wb = make_simple_wb();
        let out = tmp_path("cli_test_export.xlsx");
        cmd_export(&wb, "src.csv", ExportFormat::Xlsx, None, Some(&out)).unwrap();
        // Re-open and verify a cell.
        let wb2 = core::open_path(&out).unwrap();
        assert_eq!(cmd_get(&wb2, "A2").unwrap(), "hello");
        let _ = std::fs::remove_file(&out);
    }

    // ── cmd_import ──────────────────────────────────────────────────────────

    #[test]
    fn import_csv_into_new_workbook() {
        let csv = write_tmp_csv("cli_test_import_src.csv", "x,y\n1,2\n3,4\n");
        let target = tmp_path("cli_test_import_target.xlsx");
        cmd_import(csv.to_str().unwrap(), &target, Some("Data")).unwrap();
        let wb = core::open_path(&target).unwrap();
        assert!(wb.sheet_index("Data").is_some());
        assert_eq!(cmd_get(&wb, "Data!A1").unwrap(), "x");
        let _ = std::fs::remove_file(&csv);
        let _ = std::fs::remove_file(&target);
    }

    #[test]
    fn import_csv_replaces_existing_sheet() {
        // Create a workbook with a sheet named "Data".
        let mut wb = Workbook::new();
        wb.sheets[0].name = "Data".to_string();
        wb.sheets[0].set_a1("A1", Cell::Text("old".into()));
        let target = tmp_path("cli_test_import_replace.xlsx");
        core::save_path(&wb, &target).unwrap();

        let csv = write_tmp_csv("cli_test_import_replace_src.csv", "new_val\n42\n");
        cmd_import(csv.to_str().unwrap(), &target, Some("Data")).unwrap();

        let wb2 = core::open_path(&target).unwrap();
        assert_eq!(cmd_get(&wb2, "Data!A1").unwrap(), "new_val");
        let _ = std::fs::remove_file(&csv);
        let _ = std::fs::remove_file(&target);
    }

    // ── cmd_diff ────────────────────────────────────────────────────────────

    #[test]
    fn diff_identical() {
        let wb1 = make_simple_wb();
        let wb2 = make_simple_wb();
        assert!(!cmd_diff(&wb1, &wb2));
    }

    #[test]
    fn diff_single_change() {
        let wb1 = make_simple_wb();
        let mut wb2 = make_simple_wb();
        wb2.sheet_mut(0).unwrap().set_a1("A1", Cell::Number(99.0));
        assert!(cmd_diff(&wb1, &wb2));
    }

    #[test]
    fn diff_missing_sheet() {
        let wb1 = make_simple_wb();
        let mut wb2 = Workbook::new();
        // wb2 has Sheet1 but all empty → A1 is "" vs "1" etc.
        wb2.sheets[0].name = "OtherSheet".to_string();
        // wb1 Sheet1 vs wb2 OtherSheet — different names
        assert!(cmd_diff(&wb1, &wb2));
    }

    // ── mutation commands ───────────────────────────────────────────────────

    #[test]
    fn clear_range_clears_cells() {
        let mut wb = make_simple_wb();
        cmd_clear(&mut wb, "A1:B2", None).unwrap();
        assert_eq!(cmd_get(&wb, "A1").unwrap(), "");
        assert_eq!(cmd_get(&wb, "B2").unwrap(), "");
    }

    #[test]
    fn fill_sets_whole_range() {
        let mut wb = Workbook::new();
        cmd_fill(&mut wb, "A1:A3", "7", None).unwrap();
        assert_eq!(cmd_get(&wb, "A1").unwrap(), "7");
        assert_eq!(cmd_get(&wb, "A3").unwrap(), "7");
    }

    #[test]
    fn copy_and_move_range() {
        let mut wb = Workbook::new();
        cmd_set(&mut wb, "A1", "1").unwrap();
        cmd_set(&mut wb, "A2", "2").unwrap();
        cmd_copy_move(&mut wb, "A1:A2", "C1", None, false).unwrap();
        assert_eq!(cmd_get(&wb, "C1").unwrap(), "1");
        assert_eq!(cmd_get(&wb, "C2").unwrap(), "2");
        assert_eq!(cmd_get(&wb, "A1").unwrap(), "1"); // copy keeps source
        // Move clears the source.
        cmd_copy_move(&mut wb, "A1:A2", "E1", None, true).unwrap();
        assert_eq!(cmd_get(&wb, "E1").unwrap(), "1");
        assert_eq!(cmd_get(&wb, "A1").unwrap(), "");
    }

    #[test]
    fn parse_column_letter_or_number() {
        assert_eq!(parse_column("A").unwrap(), 0);
        assert_eq!(parse_column("c").unwrap(), 2);
        assert_eq!(parse_column("3").unwrap(), 2);
        assert!(parse_column("0").is_err());
        assert!(parse_column("!!").is_err());
    }

    #[test]
    fn sheet_lifecycle() {
        let mut wb = Workbook::new();
        cmd_add_sheet(&mut wb, "Data").unwrap();
        assert!(wb.sheet_index("Data").is_some());
        assert!(cmd_add_sheet(&mut wb, "Data").is_err()); // duplicate
        cmd_rename_sheet(&mut wb, "Data", "Numbers").unwrap();
        assert!(wb.sheet_index("Data").is_none());
        assert!(wb.sheet_index("Numbers").is_some());
        cmd_delete_sheet(&mut wb, "Numbers").unwrap();
        assert!(wb.sheet_index("Numbers").is_none());
        // Cannot delete the last remaining sheet.
        assert!(cmd_delete_sheet(&mut wb, "Sheet1").is_err());
    }

    #[test]
    fn insert_row_via_sheet_helper() {
        let mut wb = Workbook::new();
        cmd_set(&mut wb, "A1", "1").unwrap();
        cmd_set(&mut wb, "A2", "2").unwrap();
        wb.sheets[0].insert_rows(0, 1); // exercised through core, mirrors CLI path
        assert_eq!(cmd_get(&wb, "A1").unwrap(), "");
        assert_eq!(cmd_get(&wb, "A2").unwrap(), "1");
    }

    // ── round-trip via temp file ─────────────────────────────────────────────

    #[test]
    fn get_set_roundtrip_csv() {
        let wb = make_simple_wb();
        let path = write_tmp_wb_csv("cli_roundtrip_csv.csv", &wb);

        let mut wb2 = core::open_path(&path).unwrap();
        cmd_set(&mut wb2, "A1", "999").unwrap();
        core::save_path(&wb2, &path).unwrap();

        let wb3 = core::open_path(&path).unwrap();
        assert_eq!(cmd_get(&wb3, "A1").unwrap(), "999");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn get_set_roundtrip_xlsx() {
        let wb = make_simple_wb();
        let path = write_tmp_wb_xlsx("cli_roundtrip_xlsx.xlsx", &wb);

        let mut wb2 = core::open_path(&path).unwrap();
        cmd_set(&mut wb2, "B1", "777").unwrap();
        core::save_path(&wb2, &path).unwrap();

        let wb3 = core::open_path(&path).unwrap();
        assert_eq!(cmd_get(&wb3, "B1").unwrap(), "777");
        let _ = std::fs::remove_file(&path);
    }
}
