#![allow(dead_code)]

//! Reading the committed corpus. Shared by `conformance.rs` and `guards.rs`.

use std::path::PathBuf;

/// One cell of one paradigm.
pub struct Row {
    pub pos: String,
    pub lemma: String,
    pub features: String,
    pub form: String,
    pub section: String,
}

/// The crate root, so tests do not depend on the working directory.
pub fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn corpus_path() -> PathBuf {
    crate_dir().join("tests/corpus/paradigms.tsv")
}

/// The corpus text, including its header comments.
pub fn corpus_text() -> String {
    let path = corpus_path();
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// A `# key\tvalue` header field.
pub fn corpus_header(key: &str) -> String {
    let want = format!("# {key}\t");
    corpus_text()
        .lines()
        .find_map(|l| l.strip_prefix(&want))
        .unwrap_or_else(|| panic!("the corpus has no `# {key}` header"))
        .trim()
        .to_string()
}

/// Every data row, header and comments dropped.
pub fn corpus() -> Vec<Row> {
    corpus_text()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .skip(1) // the column-name line
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 5, "malformed corpus row: {line:?}");
            Row {
                pos: f[0].to_string(),
                lemma: f[1].to_string(),
                features: f[2].to_string(),
                form: f[3].to_string(),
                section: f[4].to_string(),
            }
        })
        .collect()
}
