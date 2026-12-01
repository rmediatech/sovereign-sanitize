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
    let timer = sovereign_telemetry::ExecutionTimer::start();
    let cli = Cli::parse();
    let (ok, op) = match cli.command {
        Commands::Ansi { input } => { print!("{}", scrub_ansi(&read_or_arg(input))); (true, "sanitize.ansi") }
        Commands::Csv { input } => { println!("{}", neutralize_formula(&read_or_arg(input))); (true, "sanitize.csv") }
        Commands::Path { base, rel } => match contain_path(&base, &rel) {
            Ok(p) => { println!("{}", p.display()); (true, "sanitize.path") }
            Err(e) => { eprintln!("{e}"); (false, "sanitize.path") }
        },
    };
    if let Ok(sst) = sovereign_telemetry::TelemetryEngine::open("sovereign_sanitize_telemetry.db", None, 128) {
        let (sev, code) = if ok { (sovereign_telemetry::Severity::Info, Some(0)) } else { (sovereign_telemetry::Severity::Warn, Some(1)) };
        let ev = sovereign_telemetry::TelemetryEvent::new("sovereign-sanitize", op, "local", "sovereign-sanitize", "exec", op, sev, sovereign_telemetry::RetentionTier::Forensic)
            .with_timing(code, timer.elapsed_nanos());
        sst.record(ev);
    }
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
