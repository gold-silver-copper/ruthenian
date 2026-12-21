//! Zapisyvajet stroki intjerfjejsogo, vyvedjennyje po pravilam jazykogo, v `site/ui/strings.json`.

#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::missing_docs_in_private_items)]

use std::path::Path;
use std::process::ExitCode;

/// Glavnaja funkcija gjenjeratorogo: pjerjezapisyvajet `site/ui/strings.json`.
fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = root.join("site/ui");
    let json = slovnik_interface::render_strings_json();
    let count = slovnik_interface::STRINGS.len();
    match std::fs::create_dir_all(&out)
        .and_then(|()| std::fs::write(out.join("strings.json"), json))
    {
        Ok(()) => {
            println!("site/ui/strings.json: {count} strok");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("slovnik-interface: {err}");
            ExitCode::FAILURE
        }
    }
}
