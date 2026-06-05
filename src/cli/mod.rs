//! Command-line front-end (clap). (Subcommands filled out incrementally.)

use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::core;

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
}

#[derive(Subcommand)]
enum Command {
    /// Print file metadata: format, sheets, dimensions, date system.
    Info { file: String },
    /// Print a cell value: `xls get file.xlsx Sheet1!A1` or `A1`.
    Get { file: String, cell: String },
}

/// Binary entry point.
pub fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    match cli.command {
        Some(Command::Info { file }) => {
            let wb = core::open_path(std::path::Path::new(&file))?;
            println!("File:        {file}");
            println!("Sheets:      {}", wb.sheets.len());
            for s in &wb.sheets {
                let (r, c) = s.dimensions();
                println!("  - {} ({}x{})", s.name, r, c);
            }
            println!(
                "Date system: {}",
                match wb.date_system {
                    core::DateSystem::Date1900 => "1900",
                    core::DateSystem::Date1904 => "1904",
                }
            );
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::Get { file, cell }) => {
            let wb = core::open_path(std::path::Path::new(&file))?;
            let (sheet_idx, a1) = split_sheet_cell(&wb, &cell);
            let addr = core::CellAddress::parse_a1(a1)
                .ok_or_else(|| anyhow::anyhow!("invalid cell reference: {a1}"))?;
            println!("{}", wb.display_cell(sheet_idx, addr.row, addr.col));
            Ok(ExitCode::SUCCESS)
        }
        None => {
            #[cfg(feature = "tui")]
            {
                if let Some(file) = cli.file {
                    let wb = core::open_path(std::path::Path::new(&file))?;
                    crate::tui::run(wb)?;
                    return Ok(ExitCode::SUCCESS);
                }
            }
            eprintln!("no command given; try `xls --help`");
            Ok(ExitCode::FAILURE)
        }
    }
}

/// Split a `Sheet!A1` reference into (sheet index, cell). Defaults to sheet 0.
fn split_sheet_cell<'a>(wb: &core::Workbook, cell: &'a str) -> (usize, &'a str) {
    if let Some((sheet, a1)) = cell.rsplit_once('!') {
        let name = sheet.trim_matches('\'');
        if let Some(idx) = wb.sheet_index(name) {
            return (idx, a1);
        }
    }
    (0, cell)
}
