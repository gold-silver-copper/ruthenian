//! Grammatika iz ishodnogo koda.
//!
//! Rusinskij jazyk opisan toljko v kodje: pravilo — eto objavljenije, a jego
//! objasnjenije — dokumentacionnyj kommjentarij nad nim. Etot modulj czitajet
//! ishodnyje fajly i vydajet kazzdoje objavljenije vmjestje s jego kommjentarijem,
//! niczego nje dobavljaja ot sjebja. Stranica grammatiki na sajtje pokazyvajet
//! imjenno eti dannyje.

#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::missing_docs_in_private_items)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Pakjety, iz kotoryh sostoit jazyk, v porjadkje izlozzenija:
/// pisjmo, slovoizmjenjenije, zvukovyje zakony, slovoobrazovanije, drjevo rjeczi i intjerfjejs.
pub const CRATES: [&str; 6] = [
    "ruthenian-orthography",
    "ruthenian-core",
    "slovnik-phonology",
    "slovnik-ling",
    "ruthenian-ast",
    "slovnik-interface",
];

/// Odno objavljenije koda s jego kommjentarijem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// Vid objavljenija: `fn`, `const`, `struct`, `enum`, `variant`, `field`, `rule` i t. d.
    pub kind: String,
    /// Imja objavljenija.
    pub name: String,
    /// Glubina vlozzenija: 0 — objavljenije modulja, 1 — vnutri drugogo objavljenija.
    pub depth: usize,
    /// Nomjer pjervoj stroki objavljenija v fajlje.
    pub line: usize,
    /// Tjekst kommjentarija v razmjetkje `Markdown`, bjez znakov `///`.
    pub doc: String,
    /// Tjekst objavljenija, kak on zapisan v kodje.
    pub code: String,
}

/// Odin ishodnyj fajl: kommjentarij modulja i jego objavljenija po porjadku.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Module {
    /// Pakjet, v kotorom ljezzit fajl.
    pub krate: String,
    /// Putj fajla vnutri `src/`.
    pub file: String,
    /// Kommjentarij modulja (`//!`).
    pub doc: String,
    /// Objavljenija fajla v porjadkje zapisi.
    pub entries: Vec<Entry>,
}

/// Czitajet vsje moduli jazyka iz kornja rjepozitorija `root`.
///
/// Porjadok djetjerminirovan: pakjety po [`CRATES`], v kazzdom `lib.rs` pjervym,
/// ostaljnyje fajly po alfavitu.
pub fn read_grammar(root: &Path) -> io::Result<Vec<Module>> {
    let mut modules = Vec::new();
    for krate in CRATES {
        let src = root.join("crates").join(krate).join("src");
        let mut files = Vec::new();
        collect_sources(&src, &mut files)?;
        files.sort_by_key(|p| {
            let rel = p.strip_prefix(&src).unwrap_or(p).to_path_buf();
            (rel != Path::new("lib.rs"), rel)
        });
        for path in files {
            let text = fs::read_to_string(&path)?;
            let file = path
                .strip_prefix(&src)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            modules.push(parse_module(krate, &file, &text));
        }
    }
    Ok(modules)
}

/// Sobirajet vsje fajly `.rs` pod `dir`, krome tjestov (`tests.rs`, `tests/`).
fn collect_sources(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        if path.is_dir() {
            if name.as_deref() != Some("tests") && name.as_deref() != Some("bin") {
                collect_sources(&path, out)?;
            }
        } else if path.extension().is_some_and(|e| e == "rs") && name.as_deref() != Some("tests.rs")
        {
            out.push(path);
        }
    }
    Ok(())
}

/// Razbirajet odin fajl na kommjentarij modulja i objavljenija.
///
/// Objavljenijem sczitajetsja vsjo, nad czem stoit kommjentarij `///`; tjestovyj
/// modulj (`#[cfg(test)]`) i vsjo poslje njego nje czitajetsja.
pub fn parse_module(krate: &str, file: &str, text: &str) -> Module {
    let lines: Vec<&str> = text.lines().collect();
    let doc = lines
        .iter()
        .take_while(|l| l.trim_start().starts_with("//!") || l.trim().is_empty())
        .filter_map(|l| l.trim_start().strip_prefix("//!"))
        .map(|l| l.strip_prefix(' ').unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned();

    let mut entries: Vec<Entry> = Vec::new();
    let mut ends: Vec<usize> = Vec::new();
    let mut i = 0;
    while let Some(line) = lines.get(i) {
        if line.trim() == "#[cfg(test)]" {
            break;
        }
        if !line.trim_start().starts_with("///") {
            i += 1;
            continue;
        }
        let mut doc_lines = Vec::new();
        while let Some(l) = lines.get(i).map(|l| l.trim_start()) {
            let Some(rest) = l.strip_prefix("///") else {
                break;
            };
            doc_lines.push(rest.strip_prefix(' ').unwrap_or(rest));
            i += 1;
        }
        // Atributy mjezzdu kommjentarijem i objavljenijem k pravilu nje otnosjatsja.
        while lines
            .get(i)
            .is_some_and(|l| l.trim_start().starts_with("#["))
        {
            i += 1;
        }
        let Some(first) = lines.get(i) else {
            break;
        };
        let end = item_end(&lines, i);
        let indent = first.len() - first.trim_start().len();
        let (kind, name) = classify(first.trim());
        entries.push(Entry {
            kind,
            name,
            depth: usize::from(indent > 0),
            line: i + 1,
            doc: doc_lines.join("\n").trim().to_owned(),
            code: lines.get(i..=end).unwrap_or(&[]).join("\n"),
        });
        ends.push(end);
        // Vlozzennyje objavljenija czitajutsja dalee kak otdjeljnyje zapisi.
        i += 1;
    }

    // Objavljenije, vnutri kotorogo jestj opisannyje czasti, pokazyvajet toljko
    // svoj zagolovok: czasti idut sljedom i povtorjatj ih nje nuzzno.
    for at in 0..entries.len() {
        let (Some(end), Some(next)) = (ends.get(at), entries.get(at + 1)) else {
            continue;
        };
        if next.line <= *end + 1 && next.line > entries.get(at).map_or(0, |e| e.line) {
            let own = entries.get(at).map_or(0, |e| e.line);
            let header = lines
                .get(own - 1..next.line - 1)
                .unwrap_or(&[])
                .iter()
                .take_while(|l| {
                    !l.trim_start().starts_with("///") && !l.trim_start().starts_with("#[")
                })
                .copied()
                .collect::<Vec<_>>()
                .join("\n");
            if let Some(entry) = entries.get_mut(at) {
                entry.code = header.trim_end().to_owned();
            }
        }
    }

    Module {
        krate: krate.to_owned(),
        file: file.to_owned(),
        doc,
        entries,
    }
}

/// Nomjer posljednjej stroki objavljenija, naczatogo v strokje `start`.
///
/// Objavljenije konczajetsja tam, gdje skobki uravnovjeszeny i stroka zakryta
/// znakom `}`, `;`, `,` ili `]`. Strokovyje litjeraly i kommjentariji nje sczitajutsja.
fn item_end(lines: &[&str], start: usize) -> usize {
    let mut depth = 0i32;
    let mut opened = false;
    for (offset, line) in lines.iter().enumerate().skip(start) {
        let code = strip_literals(line);
        for c in code.chars() {
            match c {
                '{' | '[' | '(' => {
                    depth += 1;
                    opened = true;
                }
                '}' | ']' | ')' => depth -= 1,
                _ => {}
            }
        }
        let tail = code.trim_end();
        let closed = tail.ends_with(['}', ';', ',', ']']) || (opened && tail.ends_with(')'));
        if depth <= 0 && closed {
            return offset;
        }
    }
    lines.len().saturating_sub(1)
}

/// Stroka koda bjez soderzzimogo strokovyh litjeralov i bjez kommjentarija `//`.
fn strip_literals(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '/' if chars.peek() == Some(&'/') => break,
            // Simvoljnyj litjeral so skobkoj: `'{'`, `'('`.
            '\'' => {
                let mut ahead = chars.clone();
                let inner = ahead.next();
                if ahead.next() == Some('\'') && inner.is_some() {
                    chars.next();
                    chars.next();
                } else {
                    out.push(c);
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// Vid i imja objavljenija po jego pjervoj strokje.
fn classify(first: &str) -> (String, String) {
    let mut rest = first;
    if let Some(after) = rest.strip_prefix("pub") {
        rest = after.trim_start();
        if rest.starts_with('(') {
            rest = rest.split_once(')').map_or(rest, |(_, r)| r).trim_start();
        }
    }
    for word in ["const fn", "async fn", "unsafe fn"] {
        if let Some(after) = rest.strip_prefix(word) {
            return ("fn".to_owned(), ident(after));
        }
    }
    for kind in [
        "fn", "const", "static", "struct", "enum", "type", "trait", "mod", "impl",
    ] {
        if let Some(after) = rest.strip_prefix(kind)
            && after.starts_with([' ', '<'])
        {
            return (kind.to_owned(), ident(after));
        }
    }
    if let Some(after) = rest.strip_prefix("macro_rules!") {
        return ("macro".to_owned(), ident(after));
    }
    let name = ident(rest);
    let after = rest.get(name.len()..).unwrap_or("").trim_start();
    let kind = if first.starts_with("pub") || (after.starts_with(':') && !after.starts_with("::")) {
        // `imja: tip` v strukturje libo `imja: pravilo` v tablicje pravil.
        if rest.contains("=>") || rest.contains('"') {
            "rule"
        } else {
            "field"
        }
    } else if name.chars().next().is_some_and(char::is_uppercase) {
        "variant"
    } else {
        "rule"
    };
    (kind.to_owned(), name)
}

/// Pjervyj idjentifikator stroki.
fn ident(text: &str) -> String {
    text.trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

/// Proza kommjentarija: tjekst bjez blokov koda, bjez vstavok v obratnyh kavyczkah
/// i bjez adrjesov ssylok. Imjenno ona dolzzna bytj napisana po-rusinski.
pub fn prose(doc: &str) -> String {
    let mut out = String::new();
    let mut fenced = false;
    for line in doc.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let mut in_code = false;
        let mut in_target = false;
        for c in line.chars() {
            match c {
                '`' => in_code = !in_code,
                '(' if out.ends_with(']') && !in_code => in_target = true,
                ')' if in_target => in_target = false,
                _ if in_code || in_target => {}
                _ => out.push(c),
            }
        }
        out.push('\n');
    }
    out
}

/// Narusznija normy v prozje kommjentarija: bukvy vnje rusinskogo alfavita
/// (§2.1: latinskije `a`–`z` bjez `q`, `w`, `x`) i `j` mjezzdu szipjaszczim i glasnym.
pub fn orthography_violations(doc: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for word in prose(doc)
        .split(|c: char| !(c.is_alphabetic() || c == '\''))
        .filter(|w| !w.is_empty())
    {
        let lower = word.to_lowercase();
        let foreign = lower
            .chars()
            .any(|c| c != '\'' && (!c.is_ascii_lowercase() || matches!(c, 'q' | 'w' | 'x')));
        let hushing = ["czj", "szj", "zzj"].iter().any(|h| {
            lower.match_indices(h).any(|(at, _)| {
                lower
                    .get(at + 3..)
                    .and_then(|r| r.chars().next())
                    .is_some_and(|v| "aeiouy".contains(v))
            })
        });
        if foreign || hushing {
            bad.push(word.to_owned());
        }
    }
    bad
}

/// Anglijskije sluzzebnyje slova, kotoryh v rusinskoj prozi nje byvajet.
const ENGLISH: [&str; 24] = [
    "the", "of", "and", "is", "are", "with", "which", "from", "this", "not", "for", "be", "an",
    "it", "as", "was", "were", "has", "have", "when", "each", "every", "that", "these",
];

/// Anglijskije slova v prozi kommjentarija.
pub fn english_words(doc: &str) -> Vec<String> {
    prose(doc)
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| ENGLISH.contains(&w.to_lowercase().as_str()))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn a_declaration_is_read_with_its_comment_and_its_parts() {
        let text = "//! Modulj.\n\n/// Padjezz.\n#[derive(Debug)]\npub enum Case {\n    /// Imjenitjeljnyj.\n    Nominative,\n    /// Zvatjeljnyj.\n    Vocative,\n}\n\n/// Pravilo.\npub const A: [&str; 1] = [\n    \"j\",\n];\n\n#[cfg(test)]\nmod tests {\n    /// Nje czitajetsja.\n    fn t() {}\n}\n";
        let m = parse_module("k", "f.rs", text);
        assert_eq!(m.doc, "Modulj.");
        let names: Vec<_> = m
            .entries
            .iter()
            .map(|e| (e.kind.as_str(), e.name.as_str(), e.depth))
            .collect();
        assert_eq!(
            names,
            [
                ("enum", "Case", 0),
                ("variant", "Nominative", 1),
                ("variant", "Vocative", 1),
                ("const", "A", 0)
            ]
        );
        assert_eq!(m.entries[0].code, "pub enum Case {");
        assert_eq!(m.entries[1].code, "    Nominative,");
        assert_eq!(
            m.entries[3].code,
            "pub const A: [&str; 1] = [\n    \"j\",\n];"
        );
    }

    #[test]
    fn prose_leaves_out_code_and_link_targets() {
        let doc =
            "Slovo `the word` i [ssylka](https://example.org/x).\n```\nlet the = 1;\n```\nKonjec.";
        let p = prose(doc);
        assert!(!p.contains("the") && !p.contains("example") && p.contains("Konjec"));
        assert!(orthography_violations("Slovo dom i `word`.").is_empty());
        assert_eq!(
            orthography_violations("The word, слово, czja."),
            ["word", "слово", "czja"]
        );
    }

    /// Every doc comment of the language is written in the language: Ruthenian
    /// letters only, no `j` between a hushing consonant and a vowel, no English.
    #[test]
    fn the_grammar_is_written_in_ruthenian() {
        let modules = read_grammar(&root()).expect("sources are readable");
        let mut bad = Vec::new();
        for m in &modules {
            let docs =
                std::iter::once((0, &m.doc)).chain(m.entries.iter().map(|e| (e.line, &e.doc)));
            for (line, doc) in docs {
                for word in orthography_violations(doc)
                    .into_iter()
                    .chain(english_words(doc))
                {
                    bad.push(format!("{}/{}:{line}: {word}", m.krate, m.file));
                }
            }
        }
        assert!(bad.is_empty(), "not Ruthenian:\n{}", bad.join("\n"));
    }

    /// Every declaration the grammar shows carries its explanation.
    #[test]
    fn every_declaration_is_explained() {
        let modules = read_grammar(&root()).expect("sources are readable");
        let bare: Vec<String> = modules
            .iter()
            .filter(|m| m.doc.is_empty())
            .map(|m| format!("{}/{}", m.krate, m.file))
            .collect();
        assert!(bare.is_empty(), "modules without a comment: {bare:?}");
    }

    /// Stranica grammatiki na sajtje dolzzna sovpadatj s kodom: `site/grammatika/`
    /// pjerjezapisyvajetsja komandoj `cargo run -p ruthenian-grammar`.
    #[test]
    fn the_published_grammar_is_the_code() {
        let modules = read_grammar(&root()).expect("sources are readable");
        let fresh = serde_json::to_string(&modules).expect("serializable");
        let published =
            fs::read_to_string(root().join("site/grammatika/grammatika.json")).unwrap_or_default();
        assert!(
            fresh == published.trim_end(),
            "site/grammatika/grammatika.json is stale: run `cargo run -p ruthenian-grammar`"
        );
    }
}
