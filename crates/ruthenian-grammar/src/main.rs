//! Zapisyvajet grammatiku, proczitannuju iz koda, v `site/grammatika/grammatika.json`.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = root.join("site/grammatika");
    let written = ruthenian_grammar::read_grammar(&root).and_then(|modules| {
        std::fs::create_dir_all(&out)?;
        let json = serde_json::to_string(&modules).map_err(std::io::Error::other)?;
        std::fs::write(out.join("grammatika.json"), json + "\n")?;
        Ok(modules.iter().map(|m| m.entries.len()).sum::<usize>())
    });
    match written {
        Ok(entries) => {
            println!("site/grammatika/grammatika.json: {entries} objavljenij");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("grammatika: {err}");
            ExitCode::FAILURE
        }
    }
}
