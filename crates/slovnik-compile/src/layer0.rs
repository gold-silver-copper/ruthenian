//! Layer 0 — Classical & Proto Ancestor Indexes:
//! - Proto-Indo-European (`ProtoIndoEuropean.jsonl`)
//! - Proto-Balto-Slavic (`ProtoBaltoSlavic.jsonl`)
//! - Latin (`Latin.jsonl`: oblique genitive singular stems for §12.3)
//! - Ancient Greek (`AncientGreek.jsonl`: romanizations & genitive stems)
//! - Sanskrit (`Sanskrit.jsonl`: romanized stems)

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde::{Deserialize, Serialize};
use slovnik_phonology::normalize_psl;

use crate::CompileError;
use crate::ortho::{normalize_lookup_key, strip_classical_macrons};
use crate::raw::{RawDescendant, RawEntry, extract_sense_glosses};

/// Ancestral PIE + PBS record linked to a Proto-Slavic root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PieAncestor {
    pub pie_root: String,
    pub pie_gloss: String,
    pub pbs_etymon: Option<String>,
}

/// Complete PIE root entry collected for `stations/pie_roots.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PieRootRecord {
    pub pie_root: String,
    pub gloss: String,
    pub pbs_forms: BTreeSet<String>,
    pub psl_forms: BTreeSet<String>,
    pub sanskrit_cognates: BTreeSet<String>,
    pub latin_cognates: BTreeSet<String>,
    pub greek_cognates: BTreeSet<String>,
    pub ruthenian_descendants: BTreeSet<String>,
}

/// Classical and Proto-language lookup tables built in Layer 0.
#[derive(Debug, Default)]
pub struct Layer0Index {
    /// Normalized Proto-Balto-Slavic etymon -> PIE root
    pub pbs_to_pie: BTreeMap<String, PieAncestor>,
    /// Normalized Proto-Slavic etymon -> PIE + optional PBS ancestor
    pub psl_to_pie: BTreeMap<String, PieAncestor>,
    /// PIE root string -> rich comparative cognates catalog
    pub pie_catalog: BTreeMap<String, PieRootRecord>,
    /// Normalized Latin lemma -> genitive singular form (e.g. `natio` -> `nationis`)
    pub latin_genitives: BTreeMap<String, String>,
    /// Normalized Ancient Greek lemma (Greek script) -> romanization
    pub greek_romanizations: BTreeMap<String, String>,
    /// Normalized Sanskrit lemma (Devanagari or romanized) -> romanized stem
    pub sanskrit_stems: BTreeMap<String, String>,
    /// Entry counts loaded per classical/proto dump
    pub loaded_counts: BTreeMap<String, usize>,
}

fn clean_proto_key(s: &str) -> String {
    normalize_psl(s)
}

fn stream_jsonl<F>(
    path: &Path,
    max_entries: Option<usize>,
    mut on_entry: F,
) -> Result<usize, CompileError>
where
    F: FnMut(RawEntry),
{
    if !path.exists() {
        return Ok(0);
    }
    let file = File::open(path).map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    let reader = BufReader::with_capacity(128 * 1024, file);
    let mut count = 0usize;

    for line_res in reader.lines() {
        let line = line_res.map_err(|e| CompileError::Io {
            path: path.display().to_string(),
            source: e,
        })?;
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(entry) = serde_json::from_str::<RawEntry>(&line) {
            on_entry(entry);
            count += 1;
            if let Some(limit) = max_entries
                && count >= limit
            {
                break;
            }
        }
    }
    Ok(count)
}

fn walk_pie_descendants(
    nodes: &[RawDescendant],
    pie_root: &str,
    pie_gloss: &str,
    current_pbs: Option<&str>,
    record: &mut PieRootRecord,
    pbs_to_pie: &mut BTreeMap<String, PieAncestor>,
    psl_to_pie: &mut BTreeMap<String, PieAncestor>,
) {
    for node in nodes {
        let mut next_pbs = current_pbs.map(str::to_owned);
        if let Some(ref w) = node.word {
            let trimmed = w.trim();
            if !trimmed.is_empty() {
                match node.lang_code.as_str() {
                    "ine-bsl-pro" => {
                        let pbs_display = if trimmed.starts_with('*') {
                            trimmed.to_owned()
                        } else {
                            format!("*{trimmed}")
                        };
                        record.pbs_forms.insert(pbs_display.clone());
                        let key = clean_proto_key(trimmed);
                        if !key.is_empty() {
                            pbs_to_pie.entry(key).or_insert_with(|| PieAncestor {
                                pie_root: pie_root.to_owned(),
                                pie_gloss: pie_gloss.to_owned(),
                                pbs_etymon: Some(pbs_display.clone()),
                            });
                        }
                        next_pbs = Some(pbs_display);
                    }
                    "sla-pro" => {
                        let psl_display = if trimmed.starts_with('*') {
                            trimmed.to_owned()
                        } else {
                            format!("*{trimmed}")
                        };
                        record.psl_forms.insert(psl_display);
                        let key = clean_proto_key(trimmed);
                        if !key.is_empty() {
                            psl_to_pie.entry(key).or_insert_with(|| PieAncestor {
                                pie_root: pie_root.to_owned(),
                                pie_gloss: pie_gloss.to_owned(),
                                pbs_etymon: next_pbs.clone(),
                            });
                        }
                    }
                    "sa" => {
                        if record.sanskrit_cognates.len() < 8 {
                            record.sanskrit_cognates.insert(trimmed.to_owned());
                        }
                    }
                    "la" => {
                        if record.latin_cognates.len() < 8 {
                            record.latin_cognates.insert(trimmed.to_owned());
                        }
                    }
                    "grc" if record.greek_cognates.len() < 8 => {
                        record.greek_cognates.insert(trimmed.to_owned());
                    }
                    _ => {}
                }
            }
        }
        walk_pie_descendants(
            &node.descendants,
            pie_root,
            pie_gloss,
            next_pbs.as_deref(),
            record,
            pbs_to_pie,
            psl_to_pie,
        );
    }
}

fn walk_pbs_descendants(
    nodes: &[RawDescendant],
    pbs_display: &str,
    pie_ancestor: Option<&PieAncestor>,
    psl_to_pie: &mut BTreeMap<String, PieAncestor>,
    pie_catalog: &mut BTreeMap<String, PieRootRecord>,
) {
    for node in nodes {
        if node.lang_code == "sla-pro"
            && let Some(ref w) = node.word
        {
            let trimmed = w.trim();
            let key = clean_proto_key(trimmed);
            if !key.is_empty() {
                if let Some(anc) = pie_ancestor {
                    let psl_display = if trimmed.starts_with('*') {
                        trimmed.to_owned()
                    } else {
                        format!("*{trimmed}")
                    };
                    if let Some(rec) = pie_catalog.get_mut(&anc.pie_root) {
                        rec.psl_forms.insert(psl_display);
                        rec.pbs_forms.insert(pbs_display.to_owned());
                    }
                    psl_to_pie.entry(key).or_insert_with(|| PieAncestor {
                        pie_root: anc.pie_root.clone(),
                        pie_gloss: anc.pie_gloss.clone(),
                        pbs_etymon: Some(pbs_display.to_owned()),
                    });
                } else {
                    psl_to_pie.entry(key).or_insert_with(|| PieAncestor {
                        pie_root: String::new(),
                        pie_gloss: String::new(),
                        pbs_etymon: Some(pbs_display.to_owned()),
                    });
                }
            }
        }
        walk_pbs_descendants(
            &node.descendants,
            pbs_display,
            pie_ancestor,
            psl_to_pie,
            pie_catalog,
        );
    }
}

/// Extract PIE root reference from PBS `etymology_templates` (e.g. `ine-pro:*ǵómbʰos`).
fn extract_pie_from_pbs_etym(entry: &RawEntry) -> Option<String> {
    for tpl in &entry.etymology_templates {
        if matches!(tpl.name.as_str(), "ety" | "etymon") {
            for val in tpl.args.values() {
                if let Some(s) = val.as_str()
                    && let Some(rest) = s.strip_prefix("ine-pro:")
                {
                    let clean = rest.split('<').next().unwrap_or(rest).trim();
                    if !clean.is_empty() {
                        return Some(if clean.starts_with('*') {
                            clean.to_owned()
                        } else {
                            format!("*{clean}")
                        });
                    }
                }
            }
        } else if matches!(tpl.name.as_str(), "inh" | "inh+" | "der" | "root")
            && tpl.arg_str("2") == Some("ine-pro")
            && let Some(w) = tpl.arg_str("3")
        {
            let clean = w.trim();
            if !clean.is_empty() {
                return Some(if clean.starts_with('*') {
                    clean.to_owned()
                } else {
                    format!("*{clean}")
                });
            }
        }
    }
    None
}

/// Load all Layer 0 Classical & Proto ancestor indexes from `dumps_dir`.
pub fn load_layer0(
    dumps_dir: &Path,
    max_entries_per_lang: Option<usize>,
) -> Result<Layer0Index, CompileError> {
    let mut index = Layer0Index::default();

    // 1. Proto-Indo-European
    let pie_count = stream_jsonl(
        &dumps_dir.join("ProtoIndoEuropean.jsonl"),
        max_entries_per_lang,
        |entry| {
            let trimmed = entry.word.trim();
            if trimmed.is_empty() {
                return;
            }
            let pie_root = if trimmed.starts_with('*') {
                trimmed.to_owned()
            } else {
                format!("*{trimmed}")
            };
            let gloss = entry
                .senses
                .iter()
                .flat_map(extract_sense_glosses)
                .next()
                .unwrap_or_default();

            let rec = index
                .pie_catalog
                .entry(pie_root.clone())
                .or_insert_with(|| PieRootRecord {
                    pie_root: pie_root.clone(),
                    gloss: gloss.clone(),
                    pbs_forms: BTreeSet::new(),
                    psl_forms: BTreeSet::new(),
                    sanskrit_cognates: BTreeSet::new(),
                    latin_cognates: BTreeSet::new(),
                    greek_cognates: BTreeSet::new(),
                    ruthenian_descendants: BTreeSet::new(),
                });
            if rec.gloss.is_empty() && !gloss.is_empty() {
                rec.gloss = gloss.clone();
            }
            walk_pie_descendants(
                &entry.descendants,
                &pie_root,
                &gloss,
                None,
                rec,
                &mut index.pbs_to_pie,
                &mut index.psl_to_pie,
            );
        },
    )?;
    if pie_count > 0 {
        index.loaded_counts.insert("ine-pro".to_owned(), pie_count);
    }

    // 2. Proto-Balto-Slavic
    let pbs_count = stream_jsonl(
        &dumps_dir.join("ProtoBaltoSlavic.jsonl"),
        max_entries_per_lang,
        |entry| {
            let trimmed = entry.word.trim();
            if trimmed.is_empty() {
                return;
            }
            let pbs_display = if trimmed.starts_with('*') {
                trimmed.to_owned()
            } else {
                format!("*{trimmed}")
            };
            let pbs_key = clean_proto_key(trimmed);
            let mut ancestor = index.pbs_to_pie.get(&pbs_key).cloned();
            if ancestor.is_none()
                && let Some(pie_ref) = extract_pie_from_pbs_etym(&entry)
            {
                let pie_gloss = index
                    .pie_catalog
                    .get(&pie_ref)
                    .map(|r| r.gloss.clone())
                    .unwrap_or_default();
                let anc = PieAncestor {
                    pie_root: pie_ref.clone(),
                    pie_gloss,
                    pbs_etymon: Some(pbs_display.clone()),
                };
                index.pbs_to_pie.insert(pbs_key, anc.clone());
                ancestor = Some(anc);
            }
            walk_pbs_descendants(
                &entry.descendants,
                &pbs_display,
                ancestor.as_ref(),
                &mut index.psl_to_pie,
                &mut index.pie_catalog,
            );
        },
    )?;
    if pbs_count > 0 {
        index
            .loaded_counts
            .insert("ine-bsl-pro".to_owned(), pbs_count);
    }

    // 3. Latin oblique genitive singular stems
    let la_count = stream_jsonl(
        &dumps_dir.join("Latin.jsonl"),
        max_entries_per_lang,
        |entry| {
            if entry.word.trim().is_empty() {
                return;
            }
            let key = normalize_lookup_key("la", &entry.word);
            if key.is_empty() || index.latin_genitives.contains_key(&key) {
                return;
            }
            for f in &entry.forms {
                let is_gen = f.tags.iter().any(|t| t == "genitive");
                let is_pl = f.tags.iter().any(|t| t == "plural");
                if is_gen && !is_pl && !f.form.trim().is_empty() && f.form != "no-table-tags" {
                    let clean_gen = strip_classical_macrons(&f.form);
                    if !clean_gen.is_empty() {
                        index.latin_genitives.insert(key, clean_gen);
                        break;
                    }
                }
            }
        },
    )?;
    if la_count > 0 {
        index.loaded_counts.insert("la".to_owned(), la_count);
    }

    // 4. Ancient Greek romanizations
    let grc_count = stream_jsonl(
        &dumps_dir.join("AncientGreek.jsonl"),
        max_entries_per_lang,
        |entry| {
            if entry.word.trim().is_empty() {
                return;
            }
            let key = normalize_lookup_key("grc", &entry.word);
            if key.is_empty() || index.greek_romanizations.contains_key(&key) {
                return;
            }
            for f in &entry.forms {
                if f.tags.iter().any(|t| t == "romanization") && !f.form.trim().is_empty() {
                    let rom = strip_classical_macrons(&f.form);
                    if !rom.is_empty() {
                        index.greek_romanizations.insert(key, rom);
                        break;
                    }
                }
            }
        },
    )?;
    if grc_count > 0 {
        index.loaded_counts.insert("grc".to_owned(), grc_count);
    }

    // 5. Sanskrit romanized stems
    let sa_count = stream_jsonl(
        &dumps_dir.join("Sanskrit.jsonl"),
        max_entries_per_lang,
        |entry| {
            if entry.word.trim().is_empty() {
                return;
            }
            let key = normalize_lookup_key("sa", &entry.word);
            if key.is_empty() || index.sanskrit_stems.contains_key(&key) {
                return;
            }
            for f in &entry.forms {
                if f.tags.iter().any(|t| t == "romanization") && !f.form.trim().is_empty() {
                    let rom = f.form.trim().to_owned();
                    if !rom.is_empty() {
                        index.sanskrit_stems.insert(key, rom);
                        break;
                    }
                }
            }
        },
    )?;
    if sa_count > 0 {
        index.loaded_counts.insert("sa".to_owned(), sa_count);
    }

    Ok(index)
}
