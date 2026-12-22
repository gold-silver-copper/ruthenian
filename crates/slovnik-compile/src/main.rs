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

use slovnik_compile::{
    CompileConfig, CompileError, emit_kornjeslov_basis_from_site_data, emit_roots, guess, origin, run_full_build,
};

fn print_usage() {
    eprintln!(
        "Usage: slovnik-compile --dumps-dir <dir> --bibles-dir <dir> --out-dir <dir> [--verify-manifest] [--max-entries-per-lang N]\n       slovnik-compile --emit-kornjeslov-basis <site-data-dir>\n       slovnik-compile --dumps-dir <dir> --emit-roots <site-data-dir>\n       slovnik-compile --dumps-dir <dir> --emit-origins <file.jsonl>"
    );
}

enum CliAction {
    Full(CompileConfig),
    BasisOnly(PathBuf),
    RootsOnly { dumps: PathBuf, site_data: PathBuf },
    Origins { dumps: PathBuf, out: PathBuf },
    Answers { dumps: PathBuf, out: PathBuf },
}

fn parse_args() -> Result<CliAction, CompileError> {
    let mut dumps_dir: Option<PathBuf> = None;
    let mut bibles_dir: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut basis_dir: Option<PathBuf> = None;
    let mut roots_dir: Option<PathBuf> = None;
    let mut origins_out: Option<PathBuf> = None;
    let mut answers_out: Option<PathBuf> = None;
    let mut verify_manifest = false;
    let mut max_entries_per_lang: Option<usize> = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--emit-kornjeslov-basis" => {
                let val = args.next().ok_or_else(|| {
                    CompileError::CliUsage(
                        "--emit-kornjeslov-basis requires a path argument".to_owned(),
                    )
                })?;
                basis_dir = Some(PathBuf::from(val));
            }
            "--emit-roots" => {
                let val = args.next().ok_or_else(|| {
                    CompileError::CliUsage("--emit-roots requires a path argument".to_owned())
                })?;
                roots_dir = Some(PathBuf::from(val));
            }
            "--emit-answers" => {
                let val = args.next().ok_or_else(|| {
                    CompileError::CliUsage("--emit-answers requires a path argument".to_owned())
                })?;
                answers_out = Some(PathBuf::from(val));
            }
            "--emit-origins" => {
                let val = args.next().ok_or_else(|| {
                    CompileError::CliUsage("--emit-origins requires a path argument".to_owned())
                })?;
                origins_out = Some(PathBuf::from(val));
            }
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

    if let Some(dir) = basis_dir {
        return Ok(CliAction::BasisOnly(dir));
    }

    let dumps_dir = dumps_dir
        .ok_or_else(|| CompileError::CliUsage("missing required --dumps-dir".to_owned()))?;
    if let Some(site_data) = roots_dir {
        return Ok(CliAction::RootsOnly {
            dumps: dumps_dir,
            site_data,
        });
    }
    if let Some(out) = answers_out {
        return Ok(CliAction::Answers {
            dumps: dumps_dir,
            out,
        });
    }
    if let Some(out) = origins_out {
        return Ok(CliAction::Origins {
            dumps: dumps_dir,
            out,
        });
    }
    let bibles_dir = bibles_dir
        .ok_or_else(|| CompileError::CliUsage("missing required --bibles-dir".to_owned()))?;
    let out_dir =
        out_dir.ok_or_else(|| CompileError::CliUsage("missing required --out-dir".to_owned()))?;

    Ok(CliAction::Full(CompileConfig {
        dumps_dir,
        bibles_dir,
        out_dir,
        verify_manifest,
        max_entries_per_lang,
    }))
}

fn main() -> ExitCode {
    let action = match parse_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            print_usage();
            return ExitCode::from(2);
        }
    };

    match action {
        CliAction::Answers { dumps, out } => {
            match origin::Graph::load(&dumps)
                .and_then(|graph| guess::emit_answers(&graph, &out, 0.0))
            {
                Ok(summary) => {
                    println!("slovnik-compile answers complete: {summary}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        CliAction::Origins { dumps, out } => {
            match origin::Graph::load(&dumps)
                .and_then(|graph| origin::emit_origins(&graph, &out))
            {
                Ok(summary) => {
                    println!("slovnik-compile origins complete: {summary}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        CliAction::RootsOnly { dumps, site_data } => match emit_roots(&dumps, &site_data) {
            Ok(summary) => {
                println!("slovnik-compile roots complete: {summary}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        CliAction::BasisOnly(site_data_dir) => match emit_kornjeslov_basis_from_site_data(&site_data_dir) {
            Ok(roots) => {
                println!(
                    "slovnik-compile kornjeslov_basis complete: {roots} irreducible roots written to {}/stations/kornjeslov_basis.json",
                    site_data_dir.display()
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        CliAction::Full(config) => match run_full_build(&config) {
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
        },
    }
}
