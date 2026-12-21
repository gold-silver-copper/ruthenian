//! Deterministic output emitters:
//! - Standard Wiktextract JSONL dump (`slovnik-qru.jsonl`)
//! - Pure-Ruthenian `site-data/colophon.json`
//! - Pure-Ruthenian sharded search index (`site-data/search/qru/<prefix>.json`)
//! - Pure-Ruthenian sharded entry detail pages (`site-data/entries/<prefix>.json`)
//!
//! Uses automatic 3-char prefix sub-sharding whenever any 2-char bucket exceeds
//! `SUBSHARD_THRESHOLD` (2,500 items), guaranteeing compact fast browser shards
//! and 100% byte-identical output across repeated runs.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use slovnik_ling::{lang_name_to_ruthenian, layer_to_ruthenian, pos_to_ruthenian};

use crate::CompileError;
use crate::compiler::CompiledLexicon;
use crate::model::{CompiledEntry, Layer, Provenance, WiktextractForm};
use crate::qru_site::{
    SiteProvenanceOut, SiteSenseOut, failure_category_to_ruthenian, sanitize_etymon_ascii,
    short_layer_qru, site_provenance, site_senses, source_file_to_ruthenian,
};

/// A shard holding more rows than this is split by one more prefix letter.
const SUBSHARD_THRESHOLD: usize = 2_500;
/// Longest prefix of a search shard: a typed prefix must reach every match in few files.
const SEARCH_SHARD_DEPTH: usize = 3;
/// Longest prefix of an entry shard: one article loads one small file.
const ENTRY_SHARD_DEPTH: usize = 6;

fn slice_is_empty<T>(s: &&[T]) -> bool {
    s.is_empty()
}

#[derive(Debug, Serialize)]
struct WiktextractSenseOut<'a> {
    glosses: &'a [String],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tags: Vec<&'a str>,
}

#[derive(Debug, Serialize)]
struct WiktextractSynonymOut<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<usize>,
    word: &'a str,
    #[serde(skip_serializing_if = "String::is_empty")]
    sense: String,
    tags: Vec<String>,
}

/// Standard Wiktextract JSONL output record (`lang_code: "qru"`, `lang: "Rusinskij"`).
#[derive(Debug, Serialize)]
struct WiktextractEntryOut<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<usize>,
    word: &'a str,
    pos: &'a str,
    lang: &'static str,
    lang_code: &'static str,
    syllables: &'a [String],
    etymology_text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    hidden_stem: Option<char>,
    senses: Vec<WiktextractSenseOut<'a>>,
    #[serde(skip_serializing_if = "slice_is_empty")]
    forms: &'a [WiktextractForm],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    synonyms: Vec<WiktextractSynonymOut<'a>>,
    provenance: &'a Provenance,
}

/// Compact pure-Ruthenian search index entry for instant static prefix lookup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchIndexRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<usize>,
    /// Ruthenian headword.
    pub w: String,
    /// Canonical POS key (for entry lookup / WASM routing).
    pub p: String,
    /// Short Ruthenian layer tag (`S1`, `S1a`, `S2`, `S2m`, `S3`, `S4f`, `S4o`, `S5v`, `S5o`).
    pub l: String,
    /// Concise first Ruthenian gloss (truncated to 96 chars).
    pub g: String,
}

/// Pure-Ruthenian entry detail payload for static Wiktionary entry pages.
///
/// Only what cannot be derived on the page is stored: labels come from
/// `ui_qru.json`, pronunciation and syllables from the WebAssembly engine.
#[derive(Debug, Serialize)]
struct EntryDetailOut<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    hidden_stem: Option<char>,
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<usize>,
    word: &'a str,
    pos: &'a str,
    provenance: SiteProvenanceOut,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    senses: Vec<SiteSenseOut>,
    #[serde(skip_serializing_if = "Option::is_none")]
    word_family_root: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    derived_words: Vec<&'a str>,
}

/// Shard index. A word lives in the shard named by its longest letter prefix
/// (at most `max_depth` letters) that is listed in `shards`.
#[derive(Debug, Serialize)]
struct ShardManifest {
    threshold: usize,
    max_depth: usize,
    shards: BTreeMap<String, usize>,
}

#[derive(Debug, Serialize)]
struct SearchManifest {
    languages: BTreeMap<String, ShardManifest>,
}

#[derive(Debug, Serialize)]
struct SampleEntrySummary {
    word: String,
    pos: String,
    pos_qru: &'static str,
    layer: String,
    layer_qru: &'static str,
    source_etymon: Option<String>,
    gloss: String,
    sources: Vec<String>,
}

#[derive(Debug, Serialize)]
struct PureManifestFile {
    label_qru: String,
    sha256: Option<String>,
    bytes: u64,
    matched: bool,
}

#[derive(Debug, Serialize)]
struct PureManifestReport {
    manifest_present: bool,
    verified: bool,
    files: Vec<PureManifestFile>,
}

#[derive(Debug, Serialize)]
struct PureSourceAuditRow {
    lang_qru: String,
    lemmas_total: usize,
    lemmas_mapped: usize,
    senses_total: usize,
    senses_mapped: usize,
    form_of_skipped: usize,
}

#[derive(Debug, Serialize)]
struct PureSupersetAudit {
    total_qru_entries: usize,
    total_qru_unique_headwords: usize,
    totality_verified: bool,
    layer_counts: BTreeMap<String, usize>,
    sources: Vec<PureSourceAuditRow>,
    english_origin_counts: BTreeMap<String, usize>,
}

#[derive(Debug, Serialize)]
struct ColophonOut {
    compiler: &'static str,
    schema_version: &'static str,
    lang: &'static str,
    lang_code: &'static str,
    deterministic_tie_break: &'static str,
    manifest: PureManifestReport,
    layer0_loaded: BTreeMap<String, usize>,
    superset_audit: PureSupersetAudit,
    commuting_square_summary: CommutingColophonSummary,
    honest_english_tail_samples: Vec<SampleEntrySummary>,
    honest_fallback_samples: Vec<SampleEntrySummary>,
}

#[derive(Debug, Serialize)]
struct CommutingColophonSummary {
    total_psl_entries: usize,
    valid_ruthenian_ascii_count: usize,
    ru_uk_pl_nonempty_count: usize,
    ocs_doublets_generated: usize,
    all_ru_exact_pos_aware: usize,
    all_ru_ed1_pos_aware: usize,
    all_ru_with_words: usize,
    ru_uk_pl_ru_exact_pos_aware: usize,
    ru_uk_pl_ru_ed1_pos_aware: usize,
    ru_uk_pl_uk_exact_pos_aware: usize,
    ru_uk_pl_uk_ed1_pos_aware: usize,
    failure_categories: BTreeMap<String, usize>,
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (idx, c) in s.chars().enumerate() {
        if idx >= max_chars {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}

/// Compute a safe filesystem prefix key (at most `len` letters) for a string.
/// Lowercase ASCII letters & Cyrillic letters are kept; anything else maps to `_`.
pub fn shard_prefix(s: &str, len: usize, ascii_only: bool) -> String {
    let mut out = String::with_capacity(len);
    for c in s.chars() {
        let lc = c.to_lowercase().next().unwrap_or(c);
        if ascii_only {
            if lc.is_ascii_lowercase() {
                out.push(lc);
            }
        } else if lc.is_alphabetic() {
            out.push(lc);
        }
        if out.len() >= len && out.chars().count() >= len {
            break;
        }
    }
    if out.is_empty() {
        "_other".to_owned()
    } else {
        let exact: String = out.chars().take(len).collect();
        if exact.chars().count() < 2 {
            format!("{exact}_")
        } else {
            exact
        }
    }
}

fn write_json_pretty<T: Serialize>(path: &Path, value: &T) -> Result<(), CompileError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| CompileError::Io {
            path: parent.display().to_string(),
            source: e,
        })?;
    }
    let file = File::create(path).map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    let mut writer = BufWriter::with_capacity(64 * 1024, file);
    serde_json::to_writer_pretty(&mut writer, value).map_err(|e| CompileError::Serialize {
        path: path.display().to_string(),
        source: e,
    })?;
    writer.write_all(b"\n").map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    writer.flush().map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    Ok(())
}

fn write_json_compact<T: Serialize>(path: &Path, value: &T) -> Result<(), CompileError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| CompileError::Io {
            path: parent.display().to_string(),
            source: e,
        })?;
    }
    let file = File::create(path).map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    let mut writer = BufWriter::with_capacity(64 * 1024, file);
    serde_json::to_writer(&mut writer, value).map_err(|e| CompileError::Serialize {
        path: path.display().to_string(),
        source: e,
    })?;
    writer.write_all(b"\n").map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    writer.flush().map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    Ok(())
}

/// Emit `slovnik-qru.jsonl` in deterministic `(word, pos)` order.
pub fn emit_jsonl(out_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    fs::create_dir_all(out_dir).map_err(|e| CompileError::Io {
        path: out_dir.display().to_string(),
        source: e,
    })?;
    let path = out_dir.join("slovnik-qru.jsonl");
    let file = File::create(&path).map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    let mut writer = BufWriter::with_capacity(256 * 1024, file);

    for entry in lexicon.entries.values() {
        let etym_text = if entry.provenance.derivation_steps.is_empty() {
            entry
                .provenance
                .source_etymon
                .clone()
                .unwrap_or_else(|| entry.provenance.layer.as_str().to_owned())
        } else {
            entry.provenance.derivation_steps.join(" ; ")
        };

        let senses_out: Vec<WiktextractSenseOut<'_>> = if entry.senses.is_empty() {
            vec![WiktextractSenseOut {
                glosses: &[],
                tags: vec![entry.provenance.layer.as_str()],
            }]
        } else {
            entry
                .senses
                .iter()
                .map(|s| WiktextractSenseOut {
                    glosses: &s.glosses,
                    tags: s.tags.iter().map(String::as_str).collect(),
                })
                .collect()
        };

        let synonyms_out: Vec<WiktextractSynonymOut<'_>> = entry
            .synonyms
            .iter()
            .map(|syn| WiktextractSynonymOut {
                h: syn.h,
                word: &syn.word,
                sense: syn.shared_concept.clone(),
                tags: vec![
                    syn.layer.as_str().to_owned(),
                    format!("rank-{}", syn.rank_score),
                ],
            })
            .collect();

        let rec = WiktextractEntryOut {
            h: entry.h,
            word: &entry.word,
            pos: &entry.pos,
            lang: "Rusinskij",
            lang_code: "qru",
            syllables: &entry.syllables,
            etymology_text: etym_text,
            hidden_stem: entry.hidden_stem,
            senses: senses_out,
            forms: &entry.forms,
            synonyms: synonyms_out,
            provenance: &entry.provenance,
        };

        serde_json::to_writer(&mut writer, &rec).map_err(|e| CompileError::Serialize {
            path: path.display().to_string(),
            source: e,
        })?;
        writer.write_all(b"\n").map_err(|e| CompileError::Io {
            path: path.display().to_string(),
            source: e,
        })?;
    }

    writer.flush().map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    Ok(())
}

/// Emit pure-Ruthenian `site-data/colophon.json` (deterministic — NO wall-clock timestamps!).
pub fn emit_colophon(site_data_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    let mut en_tail_samples = Vec::new();
    let mut fallback_samples = Vec::new();

    for entry in lexicon.entries.values() {
        let mut src_qru: Vec<String> = entry
            .provenance
            .attested_sources
            .keys()
            .map(|k| lang_name_to_ruthenian(k).to_owned())
            .collect();
        src_qru.sort();
        src_qru.dedup();

        if en_tail_samples.len() < 25
            && matches!(
                entry.provenance.layer,
                Layer::Layer4ModernIpaLoan | Layer::Layer4ModernSpellingLoan
            )
        {
            en_tail_samples.push(SampleEntrySummary {
                word: entry.word.clone(),
                pos: entry.pos.clone(),
                pos_qru: pos_to_ruthenian(&entry.pos),
                layer: entry.provenance.layer.as_str().to_owned(),
                layer_qru: layer_to_ruthenian(entry.provenance.layer.as_str()),
                source_etymon: entry
                    .provenance
                    .source_etymon
                    .as_deref()
                    .map(sanitize_etymon_ascii),
                gloss: truncate_chars(&entry.first_gloss(), 80),
                sources: src_qru.clone(),
            });
        }
        if fallback_samples.len() < 25
            && matches!(
                entry.provenance.layer,
                Layer::Layer5FallbackAligned | Layer::Layer5FallbackOrtho
            )
        {
            fallback_samples.push(SampleEntrySummary {
                word: entry.word.clone(),
                pos: entry.pos.clone(),
                pos_qru: pos_to_ruthenian(&entry.pos),
                layer: entry.provenance.layer.as_str().to_owned(),
                layer_qru: layer_to_ruthenian(entry.provenance.layer.as_str()),
                source_etymon: entry
                    .provenance
                    .source_etymon
                    .as_deref()
                    .map(sanitize_etymon_ascii),
                gloss: truncate_chars(&entry.first_gloss(), 80),
                sources: src_qru,
            });
        }
        if en_tail_samples.len() >= 25 && fallback_samples.len() >= 25 {
            break;
        }
    }

    let manifest = PureManifestReport {
        manifest_present: lexicon.manifest.manifest_present,
        verified: lexicon.manifest.verified,
        files: lexicon
            .manifest
            .files
            .iter()
            .map(|f| PureManifestFile {
                label_qru: source_file_to_ruthenian(&f.filename),
                sha256: f
                    .actual_sha256
                    .clone()
                    .or_else(|| f.expected_sha256.clone()),
                bytes: f.bytes,
                matched: f.matched,
            })
            .collect(),
    };

    let mut layer0_loaded: BTreeMap<String, usize> = BTreeMap::new();
    for (k, &v) in &lexicon.layer0.loaded_counts {
        *layer0_loaded
            .entry(lang_name_to_ruthenian(k).to_owned())
            .or_default() += v;
    }

    let mut layer_counts: BTreeMap<String, usize> = BTreeMap::new();
    for (k, &v) in &lexicon.audit.layer_counts {
        *layer_counts
            .entry(layer_to_ruthenian(k).to_owned())
            .or_default() += v;
    }

    let sources: Vec<PureSourceAuditRow> = lexicon
        .audit
        .source_lemmas_total
        .iter()
        .map(|(lang, &total)| PureSourceAuditRow {
            lang_qru: lang_name_to_ruthenian(lang).to_owned(),
            lemmas_total: total,
            lemmas_mapped: lexicon
                .audit
                .source_lemmas_mapped
                .get(lang)
                .copied()
                .unwrap_or(0),
            senses_total: lexicon
                .audit
                .source_senses_total
                .get(lang)
                .copied()
                .unwrap_or(0),
            senses_mapped: lexicon
                .audit
                .source_senses_mapped
                .get(lang)
                .copied()
                .unwrap_or(0),
            form_of_skipped: lexicon
                .audit
                .form_of_skipped
                .get(lang)
                .copied()
                .unwrap_or(0),
        })
        .collect();

    let mut english_origin_counts: BTreeMap<String, usize> = BTreeMap::new();
    for (k, &v) in &lexicon.audit.english_origin_counts {
        let label = match k.as_str() {
            "SlavicTranslationJoined" => "Sojedinjeno so slavjanskim korjenjem",
            "Layer3LearnedLoan" => "Sloj 3 · Knizznoje zaimstvovanije",
            "Layer4IpaLoan" => "Sloj 4 · Fonjeticzeskoje zaimstvovanije",
            "Layer4SpellingLoan" => "Sloj 4 · Orfograficzeskoje zaimstvovanije",
            _ => "Inoje",
        };
        *english_origin_counts.entry(label.to_owned()).or_default() += v;
    }

    let superset_audit = PureSupersetAudit {
        total_qru_entries: lexicon.audit.total_qru_entries,
        total_qru_unique_headwords: lexicon.audit.total_qru_unique_headwords,
        totality_verified: lexicon.audit.totality_verified,
        layer_counts,
        sources,
        english_origin_counts,
    };

    let c = &lexicon.commuting_report;
    let mut failure_categories: BTreeMap<String, usize> = BTreeMap::new();
    for (k, &v) in &c.failure_categories {
        *failure_categories
            .entry(failure_category_to_ruthenian(k))
            .or_default() += v;
    }

    let colophon = ColophonOut {
        compiler: "slovnik-kompiljator/0.1.0",
        schema_version: "2.0",
        lang: "Rusinskij",
        lang_code: "qru",
        deterministic_tie_break: "(rang_sloja, rang_urovnja, obratno(czislo_svidjetjeljstv), slovo_askii, czastj_rjeczi)",
        manifest,
        layer0_loaded,
        superset_audit,
        commuting_square_summary: CommutingColophonSummary {
            total_psl_entries: c.total_entries,
            valid_ruthenian_ascii_count: c.valid_ruthenian_ascii_count,
            ru_uk_pl_nonempty_count: c.ru_uk_pl_nonempty_count,
            ocs_doublets_generated: c.ocs_doublets_generated,
            all_ru_exact_pos_aware: c.all_entries.ru_exact_pos_aware,
            all_ru_ed1_pos_aware: c.all_entries.ru_ed1_pos_aware,
            all_ru_with_words: c.all_entries.ru_with_words,
            ru_uk_pl_ru_exact_pos_aware: c.ru_uk_pl_subset.ru_exact_pos_aware,
            ru_uk_pl_ru_ed1_pos_aware: c.ru_uk_pl_subset.ru_ed1_pos_aware,
            ru_uk_pl_uk_exact_pos_aware: c.ru_uk_pl_subset.uk_exact_pos_aware,
            ru_uk_pl_uk_ed1_pos_aware: c.ru_uk_pl_subset.uk_ed1_pos_aware,
            failure_categories,
        },
        honest_english_tail_samples: en_tail_samples,
        honest_fallback_samples: fallback_samples,
    };

    write_json_pretty(&site_data_dir.join("colophon.json"), &colophon)
}

/// Partition items into letter-prefix shards. Prefixes start at two letters; a
/// shard holding more than `SUBSHARD_THRESHOLD` items is split by one more
/// letter, down to `max_depth`. Items whose key has no further letter stay in
/// the shard named by the shorter prefix.
fn write_sharded_bucket<T, FKey, FVal>(
    dir: &Path,
    items: Vec<T>,
    ascii_only: bool,
    max_depth: usize,
    key_fn: FKey,
    val_fn: FVal,
) -> Result<ShardManifest, CompileError>
where
    FKey: Fn(&T) -> &str,
    FVal: Fn(&T) -> serde_json::Value,
{
    fs::create_dir_all(dir).map_err(|e| CompileError::Io {
        path: dir.display().to_string(),
        source: e,
    })?;

    let mut shards_meta: BTreeMap<String, usize> = BTreeMap::new();
    let mut pending: Vec<(usize, Vec<T>)> = vec![(2, items)];
    while let Some((depth, group)) = pending.pop() {
        let mut buckets: BTreeMap<String, Vec<T>> = BTreeMap::new();
        for item in group {
            let prefix = shard_prefix(key_fn(&item), depth, ascii_only);
            buckets.entry(prefix).or_default().push(item);
        }
        for (prefix, bucket) in buckets {
            // `a_` and `_other` hold keys with fewer letters than the depth.
            let full = prefix.chars().count() == depth && !prefix.contains('_');
            if full && depth < max_depth && bucket.len() > SUBSHARD_THRESHOLD {
                pending.push((depth + 1, bucket));
                continue;
            }
            let payload: Vec<serde_json::Value> = bucket.iter().map(&val_fn).collect();
            write_json_compact(&dir.join(format!("{prefix}.json")), &payload)?;
            shards_meta.insert(prefix, bucket.len());
        }
    }

    Ok(ShardManifest {
        threshold: SUBSHARD_THRESHOLD,
        max_depth,
        shards: shards_meta,
    })
}

/// Emit pure-Ruthenian (`qru`-only) sharded search index AND pure-Ruthenian entry detail shards.
pub fn emit_search_and_entry_shards(
    site_data_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let mut qru_rows: Vec<SearchIndexRow> = Vec::with_capacity(lexicon.entries.len());

    for entry in lexicon.entries.values() {
        let gloss = truncate_chars(&entry.first_gloss(), 96);
        let ltag = short_layer_qru(entry.provenance.layer).to_owned();
        qru_rows.push(SearchIndexRow {
            h: entry.h,
            w: entry.word.clone(),
            p: entry.pos.clone(),
            l: ltag,
            g: gloss,
        });
    }

    // Sort deterministically before sharding
    qru_rows.sort_by(|a, b| (&a.w, &a.p).cmp(&(&b.w, &b.p)));

    let search_dir = site_data_dir.join("search");
    let mut lang_manifests: BTreeMap<String, ShardManifest> = BTreeMap::new();

    let qru_manifest = write_sharded_bucket(
        &search_dir.join("qru"),
        qru_rows,
        true,
        SEARCH_SHARD_DEPTH,
        |r| r.w.as_str(),
        |r| serde_json::to_value(r).unwrap_or(serde_json::Value::Null),
    )?;
    lang_manifests.insert("qru".to_owned(), qru_manifest);

    write_json_pretty(
        &search_dir.join("manifest.json"),
        &SearchManifest {
            languages: lang_manifests,
        },
    )?;

    // Emit Pure-Ruthenian Entry Detail Shards (`site-data/entries/<prefix>.json`)
    let entries_dir = site_data_dir.join("entries");
    let all_entries: Vec<&CompiledEntry> = lexicon.entries.values().collect();
    let en_lex = &lexicon.en_qru_lexicon;
    let entries_manifest = write_sharded_bucket(
        &entries_dir,
        all_entries,
        true,
        ENTRY_SHARD_DEPTH,
        |e| e.word.as_str(),
        |e| {
            let detail = EntryDetailOut {
                h: e.h,
                hidden_stem: e.hidden_stem,
                word: &e.word,
                pos: &e.pos,
                provenance: site_provenance(&e.provenance, en_lex),
                senses: site_senses(&e.senses, en_lex)
                    .into_iter()
                    .filter(|s| s.glosses.iter().any(|g| !g.is_empty()))
                    .collect(),
                word_family_root: e.word_family_root.as_deref(),
                derived_words: e.derived_words.iter().map(String::as_str).collect(),
            };
            serde_json::to_value(detail).unwrap_or(serde_json::Value::Null)
        },
    )?;
    write_json_pretty(&entries_dir.join("manifest.json"), &entries_manifest)?;

    Ok(())
}
