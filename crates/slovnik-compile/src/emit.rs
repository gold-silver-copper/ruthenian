//! Deterministic output emitters:
//! - Standard Wiktextract JSONL dump (`slovnik-qru.jsonl`)
//! - Pure-Ruthenian `site-data/colophon.json`
//! - Headword and reverse search indexes (`site-data/search/{qru,rev}/<prefix>.json`)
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

use crate::CompileError;
use crate::compiler::CompiledLexicon;
use crate::model::{CompiledEntry, Layer, Provenance, WiktextractForm};
use crate::qru_site::{
    SiteProvenanceOut, SiteSenseOut, catalog, failure_category_to_ruthenian,
    lang_name_to_ruthenian, layer_to_ruthenian, pos_to_ruthenian, sanitize_etymon_ascii,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    origin: Option<crate::families::SiteOrigin>,
    /// Ponjatija jadra, v ktoryh stoit slovo: jih nomjera v `core.json`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    core: Vec<usize>,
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

fn write_json<T: Serialize>(path: &Path, value: &T, pretty: bool) -> Result<(), CompileError> {
    let io = |p: &Path, source| CompileError::Io {
        path: p.display().to_string(),
        source,
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
    }
    let file = File::create(path).map_err(|e| io(path, e))?;
    let mut writer = BufWriter::with_capacity(64 * 1024, file);
    let ser = if pretty {
        serde_json::to_writer_pretty(&mut writer, value)
    } else {
        serde_json::to_writer(&mut writer, value)
    };
    ser.map_err(|e| CompileError::Serialize {
        path: path.display().to_string(),
        source: e,
    })?;
    writer.write_all(b"\n").map_err(|e| io(path, e))?;
    writer.flush().map_err(|e| io(path, e))
}

pub(crate) fn write_json_pretty<T: Serialize>(path: &Path, value: &T) -> Result<(), CompileError> {
    write_json(path, value, true)
}

pub(crate) fn write_json_compact<T: Serialize>(path: &Path, value: &T) -> Result<(), CompileError> {
    write_json(path, value, false)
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
            lang: &catalog().lang,
            lang_code: catalog().lang_code,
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
            "Layer3LearnedLoan" => layer_to_ruthenian(Layer::Layer3LearnedLoan.as_str()),
            "Layer4IpaLoan" => layer_to_ruthenian(Layer::Layer4ModernIpaLoan.as_str()),
            "Layer4SpellingLoan" => layer_to_ruthenian(Layer::Layer4ModernSpellingLoan.as_str()),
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
        lang: &catalog().lang,
        lang_code: catalog().lang_code,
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
    max_depth: usize,
    key_fn: FKey,
    val_fn: FVal,
) -> Result<ShardManifest, CompileError>
where
    FKey: Fn(&T, usize) -> String,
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
            let prefix = key_fn(&item, depth);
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

#[derive(Serialize)]
struct ReverseRow<'a> {
    q: String,
    s: &'static str,
    w: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<usize>,
    l: &'static str,
}

pub(crate) fn normalize_source(raw: &str) -> String {
    raw.trim().replace('\u{0301}', "").to_lowercase()
}

// Mirror site/js/data.js: every Unicode scalar of the normalized query counts,
// even punctuation. Collisions share a shard; prefix matching uses the real q.
fn rev_shard_key(query: &str) -> String {
    let folded: String = query
        .chars()
        .take(2)
        .map(|c| char::from(b'a' + (u32::from(c) % 26) as u8))
        .collect();
    shard_prefix(&folded, 2, true)
}

fn reverse_rows(lexicon: &CompiledLexicon) -> Vec<ReverseRow<'_>> {
    let mut rows = Vec::new();
    for ((english, pos), word) in &lexicon.english_headwords {
        if let Some(entry) = lexicon.first(word, pos) {
            rows.push(ReverseRow {
                q: normalize_source(english),
                s: "en",
                w: &entry.word,
                h: entry.h,
                l: short_layer_qru(entry.provenance.layer),
            });
        }
    }

    let mut ranked: Vec<_> = lexicon
        .entries
        .values()
        .filter(|e| e.provenance.layer <= Layer::Layer3LearnedLoan && !e.word.contains(' '))
        .collect();
    ranked.sort_by_cached_key(|e| e.rank_key());
    let mut counts = BTreeMap::new();
    for entry in ranked {
        for s in ["ru", "uk", "be", "pl"] {
            let Some(sources) = entry.provenance.attested_sources.get(s) else {
                continue;
            };
            for source in sources {
                let q = normalize_source(source);
                if q.chars().nth(1).is_none() || q.contains(char::is_whitespace) {
                    continue;
                }
                let targets: &mut Vec<_> = counts.entry((q.clone(), s)).or_default();
                let target = (entry.word.as_str(), entry.h);
                if targets.len() == 2 || targets.contains(&target) {
                    continue;
                }
                targets.push(target);
                rows.push(ReverseRow {
                    q,
                    s,
                    w: &entry.word,
                    h: entry.h,
                    l: short_layer_qru(entry.provenance.layer),
                });
            }
        }
    }
    // Stable: preserve rank order within a source word and language.
    rows.sort_by(|a, b| (&a.q, a.s).cmp(&(&b.q, b.s)));
    rows
}

/// Emit headword and reverse search indexes and Ruthenian entry detail shards.
pub fn emit_search_and_entry_shards(
    site_data_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let mut qru_rows: Vec<SearchIndexRow> = Vec::with_capacity(lexicon.entries.len());

    let mut entries: Vec<_> = lexicon.entries.values().collect();
    entries.sort_by_key(|e| (&e.word, e.provenance.layer, &e.pos));
    for entry in entries {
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

    let search_dir = site_data_dir.join("search");
    let mut lang_manifests: BTreeMap<String, ShardManifest> = BTreeMap::new();

    let qru_manifest = write_sharded_bucket(
        &search_dir.join("qru"),
        qru_rows,
        SEARCH_SHARD_DEPTH,
        |r, depth| shard_prefix(&r.w, depth, true),
        |r| serde_json::to_value(r).unwrap_or(serde_json::Value::Null),
    )?;
    lang_manifests.insert("qru".to_owned(), qru_manifest);
    let rev_manifest = write_sharded_bucket(
        &search_dir.join("rev"),
        reverse_rows(lexicon),
        2,
        |row, _| rev_shard_key(&row.q),
        |row| serde_json::to_value(row).unwrap_or(serde_json::Value::Null),
    )?;
    lang_manifests.insert("rev".to_owned(), rev_manifest);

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
    let families = crate::families::Families::new(&all_entries);
    let mut core_of: BTreeMap<(&str, Option<usize>, &str), Vec<usize>> = BTreeMap::new();
    for (i, concept) in lexicon.core.concepts.iter().enumerate() {
        for (key, _) in &concept.words {
            if let Some(e) = lexicon.entries.get(key) {
                core_of.entry((&e.word, e.h, &e.pos)).or_default().push(i);
            }
        }
    }
    let entries_manifest = write_sharded_bucket(
        &entries_dir,
        all_entries,
        ENTRY_SHARD_DEPTH,
        |e, depth| shard_prefix(&e.word, depth, true),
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
                origin: e.origin.as_ref().map(|o| families.site_origin(o)),
                core: core_of
                    .get(&(e.word.as_str(), e.h, e.pos.as_str()))
                    .cloned()
                    .unwrap_or_default(),
                derived_words: e.derived_words.iter().map(String::as_str).collect(),
            };
            serde_json::to_value(detail).unwrap_or(serde_json::Value::Null)
        },
    )?;
    write_json_pretty(&entries_dir.join("manifest.json"), &entries_manifest)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_buckets_preserve_unicode_prefixes_and_are_ascii_safe() {
        for word in ["Се́рдце", "Місто", "Głowa", "head", "Я"] {
            let q = normalize_source(word);
            let key = rev_shard_key(&q);
            assert_eq!(key.len(), 2);
            assert!(key.chars().all(|c| c.is_ascii_lowercase() || c == '_'));
            assert_eq!(key, rev_shard_key(&q.chars().take(2).collect::<String>()));
        }
        assert_eq!(normalize_source(" Се́рдце "), normalize_source("сердце"));
    }
}
