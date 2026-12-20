use ruthenian_core::{self as core, Animacy, Case, Gender, Number, Person};
use serde::Deserialize;
use std::{collections::BTreeMap, io::BufRead};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Pos {
    Noun,
    Adjective,
    Verb,
}

#[derive(Clone, Copy)]
pub(crate) enum Cell {
    Noun(Case, Number),
    Adj(bool, Case, Number, Gender, Animacy),
    NonPast(Person, Number),
    Imperative(Person, Number),
    Participle(Gender, Number),
}

impl Cell {
    pub fn name(self) -> String {
        match self {
            Self::Noun(c, n) => format!("{c:?}_{n:?}"),
            Self::Adj(long, c, n, g, a) => format!(
                "{}_{c:?}_{n:?}_{g:?}_{a:?}",
                if long { "long" } else { "short" }
            ),
            Self::NonPast(p, n) => format!("non_past_{p:?}_{n:?}"),
            Self::Imperative(p, n) => format!("imperative_{p:?}_{n:?}"),
            Self::Participle(g, n) => format!("l_participle_{g:?}_{n:?}"),
        }
        .to_ascii_lowercase()
    }
    pub fn form(self, word: &str) -> String {
        match self {
            Self::Noun(c, n) => core::noun(word, c, n),
            Self::Adj(true, c, n, g, a) => {
                core::adjective(Pos::Adjective.stem(word.trim_end_matches('\'')), c, n, g, a)
            }
            Self::Adj(false, c, n, g, a) => {
                core::short_adjective(Pos::Adjective.stem(word.trim_end_matches('\'')), c, n, g, a)
            }
            Self::NonPast(p, n) => core::verb(word, p, n),
            Self::Imperative(p, n) => core::imperative(word, p, n),
            Self::Participle(g, n) => core::l_participle(word, g, n),
        }
    }
}

impl Pos {
    pub fn cells(self) -> Vec<Cell> {
        let mut cells = Vec::new();
        for n in Number::ALL {
            match self {
                Self::Noun => cells.extend(Case::ALL.map(|c| Cell::Noun(c, n))),
                Self::Adjective => {
                    for long in [true, false] {
                        for a in Animacy::ALL {
                            for g in Gender::ALL {
                                cells.extend(Case::ALL.map(|c| Cell::Adj(long, c, n, g, a)));
                            }
                        }
                    }
                }
                Self::Verb => {
                    cells.extend(Person::ALL.map(|p| Cell::NonPast(p, n)));
                    // Other imperatives are periphrases: don't rescore the indicative.
                    cells.push(Cell::Imperative(Person::Second, n));
                    if n != Number::Singular {
                        cells.push(Cell::Imperative(Person::First, n));
                    }
                    cells.extend(Gender::ALL.map(|g| Cell::Participle(g, n)));
                }
            }
        }
        cells
    }

    // Strip the citation ending, not internal separators or derivational prefixes.
    fn stem(self, bare: &str) -> &str {
        let suffixes: &[&str] = match self {
            Self::Noun => &["ja", "je", "a", "o", "j"],
            Self::Adjective => &["yj", "ij"],
            Self::Verb => &["tj"],
        };
        suffixes
            .iter()
            .find_map(|s| bare.strip_suffix(s))
            .unwrap_or(bare)
    }
}

pub(crate) fn bare(word: &str) -> String {
    word.trim_end_matches('\'').to_ascii_lowercase()
}

pub(crate) fn held(pos: Pos, word: &str) -> bool {
    let hash = pos
        .stem(&bare(word))
        .bytes()
        .fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
    hash % 10 == 9
}

#[derive(Deserialize)]
struct Row {
    lang_code: String,
    word: String,
    pos: String,
    #[serde(default)]
    forms: Vec<Form>,
}
#[derive(Deserialize)]
struct Form {
    form: String,
    #[serde(default)]
    tags: Vec<String>,
}

pub(crate) struct Word {
    pub lemma: String,
    pub forms: Vec<String>,
}

#[derive(Default)]
pub(crate) struct Bucket {
    pub words: Vec<Word>,
    pub unreadable: usize,
    pub complete_tables: usize,
}

// A complete noun table is authoritative. Join by tags, never by row order.
fn supplied(forms: &[Form], cells: &[Cell]) -> Option<Vec<String>> {
    if forms.len() < cells.len() {
        return None;
    }
    cells
        .iter()
        .map(|cell| {
            let name = cell.name();
            forms
                .iter()
                .filter(|f| {
                    name.split('_')
                        .all(|t| f.tags.iter().any(|tag| tag.eq_ignore_ascii_case(t)))
                })
                .map(|f| &f.form)
                .min()
                .map(|form| form.to_ascii_lowercase())
        })
        .collect()
}

pub(crate) fn read(
    reader: impl BufRead,
    limit: Option<usize>,
) -> Result<BTreeMap<Pos, Bucket>, String> {
    let mut rows = BTreeMap::new();
    let noun_cells = Pos::Noun.cells();
    for (i, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let row: Row = serde_json::from_str(&line).map_err(|e| format!("line {}: {e}", i + 1))?;
        if row.lang_code != "qru" {
            continue;
        }
        let pos = match row.pos.as_str() {
            "noun" => Pos::Noun,
            "adj" | "adjective" => Pos::Adjective,
            "verb" => Pos::Verb,
            _ => continue,
        };
        let table = if pos == Pos::Noun {
            supplied(&row.forms, &noun_cells)
        } else {
            None
        };
        let slot = rows
            .entry(pos)
            .or_insert_with(BTreeMap::new)
            .entry(row.word)
            .or_insert(None);
        if table.is_some() && slot.is_some() && table != *slot {
            return Err(format!("conflicting noun tables at line {}", i + 1));
        }
        if table.is_some() {
            *slot = table;
        }
    }
    let mut corpus = BTreeMap::new();
    for (pos, entries) in rows {
        let cells = pos.cells();
        let mut bucket = Bucket::default();
        for (lemma, table) in entries {
            if limit == Some(bucket.words.len()) {
                break;
            }
            if cells
                .first()
                .is_none_or(|cell| core::fallback::is_unreadable(&cell.form(&lemma)))
            {
                bucket.unreadable += 1;
                continue;
            }
            let forms = if let Some(forms) = table {
                if forms.iter().any(|f| {
                    f.is_empty() || !f.chars().all(|c| c.is_ascii_alphabetic() || c == '\'')
                }) {
                    return Err(format!("invalid noun form for {lemma}"));
                }
                bucket.complete_tables += 1;
                forms
            } else {
                cells.iter().map(|c| c.form(&lemma)).collect()
            };
            bucket.words.push(Word { lemma, forms });
        }
        corpus.insert(pos, bucket);
    }
    Ok(corpus)
}
