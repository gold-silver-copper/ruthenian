//! CLI entrypoint for the deterministic 5-layer Ruthenian Wiktionary compiler.
//!
//! Usage:
//! `slovnik-compile --dumps-dir <dir> --bibles-dir <dir> --out-dir <dir> [--verify-manifest] [--max-entries-per-lang N]`

#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic
    )
)]

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use slovnik_compile::{CompileConfig, CompileError, run_full_build};

fn print_usage() {
    eprintln!(
        "Usage: slovnik-compile --dumps-dir <dir> --bibles-dir <dir> --out-dir <dir> [--verify-manifest] [--max-entries-per-lang N]"
    );
}

fn parse_args() -> Result<CompileConfig, CompileError> {
    let mut dumps_dir: Option<PathBuf> = None;
    let mut bibles_dir: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut verify_manifest = false;
    let mut max_entries_per_lang: Option<usize> = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dumps-dir" => {
                let val = args.next().ok_or_else(|| {
                    CompileError::CliUsage("--dumps-dir requires a path argument".to_owned())
                })?;
                dumps_dir = Some(PathBuf::from(val));
            }
            "--bibles-dir" => {
                let val = args.next().ok_or_else(|| {
                    CompileError::CliUsage("--bibles-dir requires a path argument".to_owned())
                })?;
                bibles_dir = Some(PathBuf::from(val));
            }
            "--out-dir" => {
                let val = args.next().ok_or_else(|| {
                    CompileError::CliUsage("--out-dir requires a path argument".to_owned())
                })?;
                out_dir = Some(PathBuf::from(val));
            }
            "--verify-manifest" => {
                verify_manifest = true;
            }
            "--max-entries-per-lang" => {
                let val = args.next().ok_or_else(|| {
                    CompileError::CliUsage(
                        "--max-entries-per-lang requires a positive integer".to_owned(),
                    )
                })?;
                let parsed: usize = val.parse().map_err(|_| {
                    CompileError::CliUsage(format!("invalid --max-entries-per-lang: {val}"))
                })?;
                max_entries_per_lang = Some(parsed);
            }
            "-h" | "--help" => {
                print_usage();
                std::process::exit(0);
            }
            other => {
                return Err(CompileError::CliUsage(format!("unknown argument: {other}")));
            }
        }
    }

    let dumps_dir = dumps_dir
        .ok_or_else(|| CompileError::CliUsage("missing required --dumps-dir".to_owned()))?;
    let bibles_dir = bibles_dir
        .ok_or_else(|| CompileError::CliUsage("missing required --bibles-dir".to_owned()))?;
    let out_dir = out_dir
        .ok_or_else(|| CompileError::CliUsage("missing required --out-dir".to_owned()))?;

    Ok(CompileConfig {
        dumps_dir,
        bibles_dir,
        out_dir,
        verify_manifest,
        max_entries_per_lang,
    })
}

fn main() -> ExitCode {
    let config = match parse_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            print_usage();
            return ExitCode::from(2);
        }
    };

    match run_full_build(&config) {
        Ok(lex) => {
            println!(
                "slovnik-compile complete: {} qru entries ({} unique headwords), totality_verified={}",
                lex.audit.total_qru_entries,
                lex.audit.total_qru_unique_headwords,
                lex.audit.totality_verified
            );
            for (layer, count) in &lex.audit.layer_counts {
                println!("  {layer}: {count}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
