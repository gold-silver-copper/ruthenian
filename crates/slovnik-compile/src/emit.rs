//! Deterministic output emitters:
//! - Standard Wiktextract JSONL dump (`slovnik-qru.jsonl`)
//! - `site-data/colophon.json`
//! - Sharded search indexes (`site-data/search/{qru,ru,uk,pl,en}/<prefix>.json`)
//! - Sharded entry detail pages (`site-data/entries/<prefix>.json`)
//!
//! Uses automatic 3-char prefix sub-sharding whenever any 2-char bucket exceeds
//! `SUBSHARD_THRESHOLD` (2,500 items), guaranteeing compact fast browser shards
//! and 100% byte-identical output across repeated runs.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::CompileError;
use crate::compiler::CompiledLexicon;
use crate::model::{
    CompiledEntry, CompiledSense, Layer, Provenance, RankedSynonym, SupersetAudit, WiktextractForm,
};
use crate::ortho::normalize_lookup_key;

const SUBSHARD_THRESHOLD: usize = 2_500;

fn slice_is_empty<T>(s: &&[T]) -> bool {
    s.is_empty()
}

/// Standard Wiktextract JSONL output record (`lang_code: "qru"`, `lang: "Ruthenian"`).
#[derive(Debug, Serialize)]
struct WiktextractSoundOut<'a> {
    ipa: &'a str,
    tags: &'a [&'static str],
}

#[derive(Debug, Serialize)]
struct WiktextractSenseOut<'a> {
    glosses: &'a [String],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tags: Vec<&'a str>,
}

#[derive(Debug, Serialize)]
struct WiktextractSynonymOut<'a> {
    word: &'a str,
    #[serde(skip_serializing_if = "String::is_empty")]
    sense: String,
    tags: Vec<String>,
}

#[derive(Debug, Serialize)]
struct WiktextractEntryOut<'a> {
    word: &'a str,
    pos: &'a str,
    lang: &'static str,
    lang_code: &'static str,
    sounds: Vec<WiktextractSoundOut<'a>>,
    syllables: &'a [String],
    prost_slovo: &'a str,
    etymology_text: String,
    senses: Vec<WiktextractSenseOut<'a>>,
    #[serde(skip_serializing_if = "slice_is_empty")]
    forms: &'a [WiktextractForm],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    synonyms: Vec<WiktextractSynonymOut<'a>>,
    provenance: &'a Provenance,
}

/// Compact search index entry for instant static prefix lookup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchIndexRow {
    /// Query key (Ruthenian headword for `qru`, or source word for `ru`/`uk`/`pl`/`en`).
    pub q: String,
    /// Target Ruthenian headword.
    pub w: String,
    /// Canonical POS.
    pub p: String,
    /// Short layer tag (`L1`, `OCS`, `L2`, `L3`, `L4`, `L5`).
    pub l: String,
    /// Concise first gloss (truncated to 96 chars).
    pub g: String,
}

/// Rich entry detail payload for static Wiktionary entry pages.
#[derive(Debug, Serialize)]
struct EntryDetailOut<'a> {
    word: &'a str,
    pos: &'a str,
    ipa_broad: &'a str,
    ipa_narrow: &'a str,
    syllables: &'a [String],
    prost_slovo: &'a str,
    provenance: &'a Provenance,
    senses: &'a [CompiledSense],
    #[serde(skip_serializing_if = "slice_is_empty")]
    synonyms: &'a [RankedSynonym],
    #[serde(skip_serializing_if = "Option::is_none")]
    word_family_root: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    derived_words: Vec<&'a str>,
}

#[derive(Debug, Serialize)]
struct ShardManifest {
    threshold: usize,
    shards: BTreeMap<String, usize>,
    subsharded_2char_prefixes: Vec<String>,
}

#[derive(Debug, Serialize)]
struct SearchManifest {
    languages: BTreeMap<String, ShardManifest>,
}

#[derive(Debug, Serialize)]
struct SampleEntrySummary {
    word: String,
    pos: String,
    layer: String,
    source_etymon: Option<String>,
    gloss: String,
    sources: Vec<String>,
}

#[derive(Debug, Serialize)]
struct ColophonOut<'a> {
    compiler: &'static str,
    schema_version: &'static str,
    lang: &'static str,
    lang_code: &'static str,
    deterministic_tie_break: &'static str,
    manifest: &'a crate::manifest::ManifestReport,
    layer0_loaded: &'a BTreeMap<String, usize>,
    superset_audit: &'a SupersetAudit,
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

fn short_layer_code(layer: Layer) -> &'static str {
    match layer {
        Layer::Layer1ProtoSlavic => "L1",
        Layer::Layer1OcsDoublet => "OCS",
        Layer::Layer2DerivationReplay => "L2d",
        Layer::Layer2MorphSegmentation => "L2s",
        Layer::Layer3LearnedLoan => "L3",
        Layer::Layer4ModernIpaLoan => "L4i",
        Layer::Layer4ModernSpellingLoan => "L4s",
        Layer::Layer5FallbackAligned => "L5a",
        Layer::Layer5FallbackOrtho => "L5o",
    }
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

/// Compute a safe filesystem prefix key (`len` chars, 2 or 3) for a string.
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
        // Keep exact char count up to `len`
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
                word: &syn.word,
                sense: syn.shared_concept.clone(),
                tags: vec![
                    syn.layer.as_str().to_owned(),
                    format!("rank-{}", syn.rank_score),
                ],
            })
            .collect();

        let rec = WiktextractEntryOut {
            word: &entry.word,
            pos: &entry.pos,
            lang: "Ruthenian",
            lang_code: "qru",
            sounds: vec![
                WiktextractSoundOut {
                    ipa: &entry.ipa_broad,
                    tags: &["broad"],
                },
                WiktextractSoundOut {
                    ipa: &entry.ipa_narrow,
                    tags: &["narrow"],
                },
            ],
            syllables: &entry.syllables,
            prost_slovo: &entry.prost_slovo,
            etymology_text: etym_text,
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

/// Emit `site-data/colophon.json` (deterministic — NO wall-clock timestamps!).
pub fn emit_colophon(site_data_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    let mut en_tail_samples = Vec::new();
    let mut fallback_samples = Vec::new();

    for entry in lexicon.entries.values() {
        if en_tail_samples.len() < 25
            && matches!(
                entry.provenance.layer,
                Layer::Layer4ModernIpaLoan | Layer::Layer4ModernSpellingLoan
            )
        {
            en_tail_samples.push(SampleEntrySummary {
                word: entry.word.clone(),
                pos: entry.pos.clone(),
                layer: entry.provenance.layer.as_str().to_owned(),
                source_etymon: entry.provenance.source_etymon.clone(),
                gloss: truncate_chars(&entry.first_gloss(), 80),
                sources: entry.provenance.attested_sources.keys().cloned().collect(),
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
                layer: entry.provenance.layer.as_str().to_owned(),
                source_etymon: entry.provenance.source_etymon.clone(),
                gloss: truncate_chars(&entry.first_gloss(), 80),
                sources: entry.provenance.attested_sources.keys().cloned().collect(),
            });
        }
        if en_tail_samples.len() >= 25 && fallback_samples.len() >= 25 {
            break;
        }
    }

    let c = &lexicon.commuting_report;
    let colophon = ColophonOut {
        compiler: "slovnik-compile/0.1.0",
        schema_version: "1.0",
        lang: "Ruthenian",
        lang_code: "qru",
        deterministic_tie_break: "(layer_rank, tier_rank, Reverse(attestation_count), lemma_ascii, pos)",
        manifest: &lexicon.manifest,
        layer0_loaded: &lexicon.layer0.loaded_counts,
        superset_audit: &lexicon.audit,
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
            failure_categories: c.failure_categories.clone(),
        },
        honest_english_tail_samples: en_tail_samples,
        honest_fallback_samples: fallback_samples,
    };

    write_json_pretty(&site_data_dir.join("colophon.json"), &colophon)
}

/// Partition items into 2-char prefix buckets, automatically splitting any bucket
/// exceeding `SUBSHARD_THRESHOLD` into 3-char prefix sub-shards.
fn write_sharded_bucket<T, FKey, FVal>(
    dir: &Path,
    items: Vec<T>,
    ascii_only: bool,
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

    let mut buckets_2: BTreeMap<String, Vec<T>> = BTreeMap::new();
    for item in items {
        let p2 = shard_prefix(key_fn(&item), 2, ascii_only);
        buckets_2.entry(p2).or_default().push(item);
    }

    let mut shards_meta: BTreeMap<String, usize> = BTreeMap::new();
    let mut subsharded: Vec<String> = Vec::new();

    for (p2, bucket) in buckets_2 {
        if bucket.len() > SUBSHARD_THRESHOLD && p2 != "_other" {
            subsharded.push(p2.clone());
            let mut buckets_3: BTreeMap<String, Vec<T>> = BTreeMap::new();
            for item in bucket {
                let p3 = shard_prefix(key_fn(&item), 3, ascii_only);
                buckets_3.entry(p3).or_default().push(item);
            }
            for (p3, sub_bucket) in buckets_3 {
                let count = sub_bucket.len();
                let payload: Vec<serde_json::Value> = sub_bucket.iter().map(&val_fn).collect();
                write_json_compact(&dir.join(format!("{p3}.json")), &payload)?;
                shards_meta.insert(p3, count);
            }
        } else {
            let count = bucket.len();
            let payload: Vec<serde_json::Value> = bucket.iter().map(&val_fn).collect();
            write_json_compact(&dir.join(format!("{p2}.json")), &payload)?;
            shards_meta.insert(p2, count);
        }
    }

    Ok(ShardManifest {
        threshold: SUBSHARD_THRESHOLD,
        shards: shards_meta,
        subsharded_2char_prefixes: subsharded,
    })
}

/// Emit all sharded search indexes (`qru`, `ru`, `uk`, `pl`, `en`) AND entry detail shards.
pub fn emit_search_and_entry_shards(
    site_data_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let mut qru_rows: Vec<SearchIndexRow> = Vec::with_capacity(lexicon.entries.len());
    let mut rev_rows: BTreeMap<&'static str, Vec<SearchIndexRow>> = BTreeMap::new();
    for lang in ["ru", "uk", "pl", "en"] {
        rev_rows.insert(lang, Vec::new());
    }

    for entry in lexicon.entries.values() {
        let gloss = truncate_chars(&entry.first_gloss(), 96);
        let ltag = short_layer_code(entry.provenance.layer).to_owned();
        qru_rows.push(SearchIndexRow {
            q: entry.word.clone(),
            w: entry.word.clone(),
            p: entry.pos.clone(),
            l: ltag.clone(),
            g: gloss.clone(),
        });

        for &lang in &["ru", "uk", "pl", "en"] {
            if let Some(src_words) = entry.provenance.attested_sources.get(lang)
                && let Some(dest) = rev_rows.get_mut(lang)
            {
                for sw in src_words {
                    let norm_q = normalize_lookup_key(lang, sw);
                    if !norm_q.is_empty() {
                        dest.push(SearchIndexRow {
                            q: norm_q,
                            w: entry.word.clone(),
                            p: entry.pos.clone(),
                            l: ltag.clone(),
                            g: gloss.clone(),
                        });
                    }
                }
            }
        }
    }

    // Sort deterministically before sharding
    qru_rows.sort_by(|a, b| (&a.q, &a.w, &a.p).cmp(&(&b.q, &b.w, &b.p)));
    for rows in rev_rows.values_mut() {
        rows.sort_by(|a, b| (&a.q, &a.w, &a.p).cmp(&(&b.q, &b.w, &b.p)));
        rows.dedup_by(|a, b| a.q == b.q && a.w == b.w && a.p == b.p);
    }

    let search_dir = site_data_dir.join("search");
    let mut lang_manifests: BTreeMap<String, ShardManifest> = BTreeMap::new();

    let qru_manifest = write_sharded_bucket(
        &search_dir.join("qru"),
        qru_rows,
        true,
        |r| r.q.as_str(),
        |r| serde_json::to_value(r).unwrap_or(serde_json::Value::Null),
    )?;
    lang_manifests.insert("qru".to_owned(), qru_manifest);

    for (lang, rows) in rev_rows {
        let ascii_only = matches!(lang, "en");
        let manifest = write_sharded_bucket(
            &search_dir.join(lang),
            rows,
            ascii_only,
            |r| r.q.as_str(),
            |r| serde_json::to_value(r).unwrap_or(serde_json::Value::Null),
        )?;
        lang_manifests.insert(lang.to_owned(), manifest);
    }

    write_json_pretty(
        &search_dir.join("manifest.json"),
        &SearchManifest {
            languages: lang_manifests,
        },
    )?;

    // Emit Entry Detail Shards (`site-data/entries/<prefix>.json`)
    let entries_dir = site_data_dir.join("entries");
    let all_entries: Vec<&CompiledEntry> = lexicon.entries.values().collect();
    let entries_manifest = write_sharded_bucket(
        &entries_dir,
        all_entries,
        true,
        |e| e.word.as_str(),
        |e| {
            let detail = EntryDetailOut {
                word: &e.word,
                pos: &e.pos,
                ipa_broad: &e.ipa_broad,
                ipa_narrow: &e.ipa_narrow,
                syllables: &e.syllables,
                prost_slovo: &e.prost_slovo,
                provenance: &e.provenance,
                senses: &e.senses,
                synonyms: &e.synonyms,
                word_family_root: e.word_family_root.as_deref(),
                derived_words: e.derived_words.iter().map(String::as_str).collect(),
            };
            serde_json::to_value(detail).unwrap_or(serde_json::Value::Null)
        },
    )?;
    write_json_pretty(&entries_dir.join("manifest.json"), &entries_manifest)?;

    Ok(())
}
