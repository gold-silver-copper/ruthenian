#![forbid(unsafe_code)]

use slovnik_flexion_eval::evaluate_corpus;
use std::{
    env,
    fs::{self, File},
    io::BufReader,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let (mut input, mut output, mut limit) = (None, None, None);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {flag:?}"))?;
        match flag.to_str() {
            Some("--qru-jsonl") => input = Some(value),
            Some("--out") => output = Some(value),
            Some("--max-per-pos") => limit = Some(value.to_str().ok_or("invalid limit")?.parse()?),
            _ => return Err(format!("unknown option: {flag:?}").into()),
        }
    }
    let path = output.ok_or("missing --out")?;
    let reader = BufReader::new(File::open(input.ok_or("missing --qru-jsonl")?)?);
    let report = evaluate_corpus(reader, limit)?;
    fs::write(path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}
