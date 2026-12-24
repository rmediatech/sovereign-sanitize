//! # Sovereign Sanitize CLI — Thin OJP Shell (<= 75 lines)

use clap::{Parser, Subcommand};
use sovereign_sanitize::{contain_path, neutralize_formula, scrub_ansi, verify_sovereign_watermark};
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "sovereign-sanitize", version, about = "ANSI Scrubbing, Formula Defense & Path Containment Filter")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scrub ANSI escape codes & control chars (reads stdin if input omitted)
    Ansi { input: Option<String> },
    /// Neutralize spreadsheet formula triggers (=,+,-,@)
    Csv { input: Option<String> },
    /// Verify & contain a relative path within a base directory
    Path { #[arg(long)] base: PathBuf, rel: String },
}

fn read_or_arg(arg: Option<String>) -> String {
    if let Some(s) = arg {
        return s;
    }
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);
    buf
}

fn main() -> ExitCode {
    assert!(verify_sovereign_watermark(), "Sovereign provenance tamper detected!");
    let cli = Cli::parse();
    let ok = match cli.command {
        Commands::Ansi { input } => { print!("{}", scrub_ansi(&read_or_arg(input))); true }
        Commands::Csv { input } => { println!("{}", neutralize_formula(&read_or_arg(input))); true }
        Commands::Path { base, rel } => match contain_path(&base, &rel) {
            Ok(p) => { println!("{}", p.display()); true }
            Err(e) => { eprintln!("{e}"); false }
        },
    };
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
