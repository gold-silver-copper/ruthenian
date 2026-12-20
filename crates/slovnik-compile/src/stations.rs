//! Precomputed Computational Linguistics Station datasets (`out/site-data/stations/`):
//! 1. `commuting_square.json`
//! 2. `bible_parallel.json`
//! 3. `corpus_stats.json`
//! 4. `dialectometry.json`
//! 5. `colexification.json`
//! 6. `pcfp_comparison.json`
//! 7. `word_families.json`
//! 8. `pie_roots.json`
//! 9. `phoneme_census.json`
//! 10. `typology.json`
//! 11. `featured_entries.json`

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::Serialize;
use slovnik_ling::{
    CorpusStats, FstComplexityReport, MdsPoint, NjTree, ParadigmTable, PcfpReport, TypologyTable,
    analyze_corpus, analyze_morph_complexity, classical_mds, compute_pcfp, distance_matrix,
    generate_word_family, neighbor_joining, transduce_to_prost, typology_profile,
};
use slovnik_phonology::{PhonemeStats, phoneme_stats, uk_to_ruthenian};

use crate::CompileError;
use crate::compiler::CompiledLexicon;
use crate::model::{CompiledEntry, Layer, Provenance, RankedSynonym};
use crate::ortho::ru_to_ruthenian;
use crate::paradigm::{ruthenian_noun_pcfp_12, ruthenian_noun_pcfp_24};
use crate::raw::pos_to_ling;

fn write_station_json<T: Serialize>(
    stations_dir: &Path,
    filename: &str,
    value: &T,
) -> Result<(), CompileError> {
    fs::create_dir_all(stations_dir).map_err(|e| CompileError::Io {
        path: stations_dir.display().to_string(),
        source: e,
    })?;
    let path = stations_dir.join(filename);
    let file = File::create(&path).map_err(|e| CompileError::Io {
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

// ---------------------------------------------------------------------------
// 2 & 3. Bible Parallel + Corpus Stats
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct ParallelVerse {
    verse: usize,
    russian: String,
    ukrainian: String,
    ruthenian_from_ru: String,
    ruthenian_from_uk: String,
    prost_slovo: String,
}

#[derive(Debug, Serialize)]
struct ParallelPassage {
    id: String,
    title: String,
    reference: String,
    verses: Vec<ParallelVerse>,
}

#[derive(Debug, Serialize)]
struct BibleFullStats {
    ru_total_lines: usize,
    ru_verse_lines: usize,
    ru_ruthenian_tokens: usize,
    uk_total_lines: usize,
    uk_verse_lines: usize,
    uk_ruthenian_tokens: usize,
}

#[derive(Debug, Serialize)]
struct BibleParallelReport {
    stats: BibleFullStats,
    passages: Vec<ParallelPassage>,
}

#[derive(Debug, Serialize)]
struct CorpusStatsReport {
    source: String,
    total_tokens: usize,
    total_types: usize,
    zipf_alpha: f64,
    zipf_r2: f64,
    heaps_k: f64,
    heaps_beta: f64,
    heaps_r2: f64,
    ttr: f64,
    hapax_count: usize,
    hapax_ratio: f64,
    top_500_frequencies: Vec<slovnik_ling::Frequency>,
    zipf_curve: Vec<(usize, usize)>,
    growth: Vec<slovnik_ling::GrowthPoint>,
    kwic_corpus_verses: Vec<String>,
}

fn strip_footnotes_and_stress(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_bracket = false;
    for ch in s.chars() {
        if matches!(ch as u32, 0x0300..=0x0302) {
            continue;
        }
        if ch == '[' {
            in_bracket = true;
            continue;
        }
        if ch == ']' {
            in_bracket = false;
            continue;
        }
        if !in_bracket && ch != '_' {
            out.push(ch);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_leading_verse_num(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim();
    let mut digits_end = 0;
    for (idx, c) in trimmed.char_indices() {
        if c.is_ascii_digit() {
            digits_end = idx + c.len_utf8();
        } else {
            break;
        }
    }
    if digits_end == 0 {
        return None;
    }
    let num: usize = trimmed.get(..digits_end)?.parse().ok()?;
    let rest = trimmed.get(digits_end..)?.trim();
    if rest.is_empty() {
        return None;
    }
    Some((num, rest))
}

/// Extract numbered verses from a Russian Synodal Bible book & chapter.
fn extract_ru_chapter(lines: &[&str], book_marker: &str, chapter: usize) -> BTreeMap<usize, String> {
    let mut out = BTreeMap::new();
    let chapter_header = format!("=== {chapter} ===");
    let mut in_book = false;
    let mut in_chapter = false;

    for &raw in lines {
        let s = raw.trim();
        if s.starts_with("== ") && s.ends_with(" ==") {
            if in_book {
                break;
            }
            if s.contains(book_marker) {
                in_book = true;
            }
            continue;
        }
        if !in_book {
            continue;
        }
        if s.starts_with("=== ") && s.ends_with(" ===") {
            if in_chapter {
                break;
            }
            if s == chapter_header {
                in_chapter = true;
            }
            continue;
        }
        if in_chapter
            && let Some((vnum, text)) = parse_leading_verse_num(s)
        {
            out.insert(vnum, strip_footnotes_and_stress(text));
        }
    }
    out
}

/// Extract numbered verses from Ukrainian Ohienko Bible (`biblija_ukr.txt`).
fn extract_uk_chapter(
    lines: &[&str],
    book_title: &str,
    chapter: usize,
    min_line: usize,
) -> BTreeMap<usize, String> {
    let mut out = BTreeMap::new();
    let chapter_str = chapter.to_string();
    let next_chapter_str = (chapter + 1).to_string();
    let mut in_book = false;
    let mut in_chapter = false;

    for (idx, &raw) in lines.iter().enumerate() {
        if idx < min_line {
            continue;
        }
        let s = raw.trim();
        if s.is_empty() {
            continue;
        }
        if !in_book {
            if s == book_title {
                in_book = true;
            }
            continue;
        }
        if !in_chapter {
            if s == "ПРИПОВІСТЕЙ" || (s.starts_with("КНИГА") && s.contains("ПРИПОВІСТЕЙ")) {
                break;
            }
            if s == chapter_str {
                in_chapter = true;
            }
            continue;
        }
        if s == next_chapter_str {
            break;
        }
        if let Some((vnum, text)) = parse_leading_verse_num(s) {
            out.insert(vnum, strip_footnotes_and_stress(text));
        } else if out.is_empty() && s.len() > 25 {
            // In Ohienko's Bible, verse 1 immediately follows the chapter number without a leading "1"
            out.insert(1, strip_footnotes_and_stress(s));
        }
    }
    out
}

fn transduce_ru_sentence(ru: &str) -> String {
    let mut out = String::with_capacity(ru.len() * 2);
    for token in ru.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        let (lead, body, trail) = split_punct(token);
        out.push_str(lead);
        if !body.is_empty() {
            out.push_str(&ru_to_ruthenian(body));
        }
        out.push_str(trail);
    }
    out
}

fn transduce_uk_sentence(uk: &str) -> String {
    let clean = strip_footnotes_and_stress(uk);
    uk_to_ruthenian(&clean)
}

fn split_punct(tok: &str) -> (&str, &str, &str) {
    let start = tok
        .char_indices()
        .find(|(_, c)| c.is_alphabetic())
        .map_or(tok.len(), |(i, _)| i);
    let end = tok
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_alphabetic())
        .map_or(start, |(i, c)| i + c.len_utf8());
    let lead = tok.get(..start).unwrap_or("");
    let body = tok.get(start..end).unwrap_or("");
    let trail = tok.get(end..).unwrap_or("");
    (lead, body, trail)
}

fn build_passage(
    id: &str,
    title: &str,
    reference: &str,
    ru_verses: &BTreeMap<usize, String>,
    uk_verses: &BTreeMap<usize, String>,
    verse_range: std::ops::RangeInclusive<usize>,
) -> ParallelPassage {
    let mut verses = Vec::new();
    for v in verse_range {
        let ru = ru_verses.get(&v).cloned().unwrap_or_default();
        let uk = uk_verses.get(&v).cloned().unwrap_or_default();
        if ru.is_empty() && uk.is_empty() {
            continue;
        }
        let qru_ru = if ru.is_empty() {
            String::new()
        } else {
            transduce_ru_sentence(&ru)
        };
        let qru_uk = if uk.is_empty() {
            String::new()
        } else {
            transduce_uk_sentence(&uk)
        };
        let prost_src = if !qru_ru.is_empty() { &qru_ru } else { &qru_uk };
        let prost = transduce_to_prost(prost_src).output;
        verses.push(ParallelVerse {
            verse: v,
            russian: ru,
            ukrainian: uk,
            ruthenian_from_ru: qru_ru,
            ruthenian_from_uk: qru_uk,
            prost_slovo: prost,
        });
    }
    ParallelPassage {
        id: id.to_owned(),
        title: title.to_owned(),
        reference: reference.to_owned(),
        verses,
    }
}

fn emit_bible_and_corpus_stations(
    bibles_dir: &Path,
    stations_dir: &Path,
) -> Result<(), CompileError> {
    let ru_path = bibles_dir.join("biblija_ru.txt");
    let uk_path = bibles_dir.join("biblija_ukr.txt");

    let ru_text = if ru_path.exists() {
        fs::read_to_string(&ru_path).map_err(|e| CompileError::Io {
            path: ru_path.display().to_string(),
            source: e,
        })?
    } else {
        String::new()
    };
    let uk_text = if uk_path.exists() {
        fs::read_to_string(&uk_path).map_err(|e| CompileError::Io {
            path: uk_path.display().to_string(),
            source: e,
        })?
    } else {
        String::new()
    };

    let ru_lines: Vec<&str> = ru_text.lines().collect();
    let uk_lines: Vec<&str> = uk_text.lines().collect();

    // Full-Bible Ruthenian transduction for corpus stats & KWIC concordancer
    let mut ru_verse_lines = 0usize;
    let mut qru_corpus = String::with_capacity(ru_text.len());
    let mut kwic_verses: Vec<String> = Vec::new();
    for &line in &ru_lines {
        if let Some((_, body)) = parse_leading_verse_num(line) {
            ru_verse_lines += 1;
            let clean = strip_footnotes_and_stress(body);
            let qru = transduce_ru_sentence(&clean);
            if !qru.is_empty() {
                qru_corpus.push_str(&qru);
                qru_corpus.push('\n');
                if kwic_verses.len() < 2_000 {
                    kwic_verses.push(qru);
                }
            }
        }
    }

    let mut uk_verse_lines = 0usize;
    let mut uk_qru_tokens = 0usize;
    for &line in &uk_lines {
        if let Some((_, body)) = parse_leading_verse_num(line) {
            uk_verse_lines += 1;
            let clean = strip_footnotes_and_stress(body);
            let qru = uk_to_ruthenian(&clean);
            uk_qru_tokens += qru.split_whitespace().count();
        }
    }

    // Parallel passages: Genesis 1, Psalm 23 (RU Psalm 22), Matthew 6:9-13 (Lord's Prayer), John 1:1-14
    let gen1_ru = extract_ru_chapter(&ru_lines, "Бытие", 1);
    let gen1_uk = extract_uk_chapter(&uk_lines, "Буття", 1, 900);

    let ps23_ru = extract_ru_chapter(&ru_lines, "Псалтирь", 22);
    let mut ps23_uk = extract_uk_chapter(&uk_lines, "Псалми", 23, 25_000);
    if ps23_uk.is_empty() {
        ps23_uk = extract_uk_chapter(&uk_lines, "Псалми", 22, 25_000);
    }

    let mat6_ru = extract_ru_chapter(&ru_lines, "От Матфея", 6);
    let mat6_uk = extract_uk_chapter(&uk_lines, "Матвія", 6, 48_000);

    let john1_ru = extract_ru_chapter(&ru_lines, "От Иоанна", 1);
    let john1_uk = extract_uk_chapter(&uk_lines, "Івана", 1, 55_000);

    let passages = vec![
        build_passage(
            "genesis-1",
            "Genesis 1 (Creation)",
            "Gen 1:1–10",
            &gen1_ru,
            &gen1_uk,
            1..=10,
        ),
        build_passage(
            "psalm-23",
            "Psalm 23 (Synodal Ps 22)",
            "Ps 23:1–6",
            &ps23_ru,
            &ps23_uk,
            1..=6,
        ),
        build_passage(
            "matthew-6",
            "Matthew 6 (The Lord's Prayer)",
            "Matt 6:9–13",
            &mat6_ru,
            &mat6_uk,
            9..=13,
        ),
        build_passage(
            "john-1",
            "John 1 (The Logos Prologue)",
            "John 1:1–14",
            &john1_ru,
            &john1_uk,
            1..=14,
        ),
    ];

    let stats_obj: CorpusStats = analyze_corpus(&qru_corpus);

    let bible_report = BibleParallelReport {
        stats: BibleFullStats {
            ru_total_lines: ru_lines.len(),
            ru_verse_lines,
            ru_ruthenian_tokens: stats_obj.tokens,
            uk_total_lines: uk_lines.len(),
            uk_verse_lines,
            uk_ruthenian_tokens: uk_qru_tokens,
        },
        passages,
    };
    write_station_json(stations_dir, "bible_parallel.json", &bible_report)?;

    let zipf_curve: Vec<(usize, usize)> = stats_obj
        .frequencies
        .iter()
        .enumerate()
        .filter(|(i, _)| *i < 50 || (i + 1) % 10 == 0)
        .take(250)
        .map(|(i, f)| (i + 1, f.count))
        .collect();

    let corpus_report = CorpusStatsReport {
        source: "biblija_ru.txt -> Ruthenian ASCII".to_owned(),
        total_tokens: stats_obj.tokens,
        total_types: stats_obj.types,
        zipf_alpha: stats_obj.zipf_alpha,
        zipf_r2: stats_obj.zipf_r2,
        heaps_k: stats_obj.heaps_k,
        heaps_beta: stats_obj.heaps_beta,
        heaps_r2: stats_obj.heaps_r2,
        ttr: stats_obj.ttr,
        hapax_count: stats_obj.hapax_count,
        hapax_ratio: stats_obj.hapax_ratio,
        top_500_frequencies: stats_obj.frequencies.into_iter().take(500).collect(),
        zipf_curve,
        growth: stats_obj.growth,
        kwic_corpus_verses: kwic_verses,
    };
    write_station_json(stations_dir, "corpus_stats.json", &corpus_report)?;

    Ok(())
}

// ---------------------------------------------------------------------------
// 4. Dialectometry
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct IsoglossFeature {
    feature: String,
    ruthenian_source: String,
    values: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
struct DialectometryReport {
    languages: Vec<String>,
    cognate_concept_count: usize,
    swadesh_concept_count: usize,
    full_distance_matrix: Vec<Vec<f64>>,
    swadesh_distance_matrix: Vec<Vec<f64>>,
    neighbor_joining_full: NjTree,
    neighbor_joining_swadesh: NjTree,
    mds_full: Vec<MdsPoint>,
    mds_swadesh: Vec<MdsPoint>,
    isogloss_matrix: Vec<IsoglossFeature>,
    sample_cognate_rows: Vec<crate::layer1::CognateRow>,
}

const SWADESH_KEYWORDS: &[&str] = &[
    "water", "fire", "sun", "moon", "star", "earth", "hand", "head", "eye", "ear", "nose", "mouth",
    "tooth", "tongue", "heart", "blood", "bone", "night", "day", "year", "name", "man", "woman",
    "child", "mother", "father", "brother", "sister", "house", "tree", "forest", "stone", "snow",
    "rain", "wind", "sea", "river", "mountain", "road", "dog", "wolf", "fish", "bird", "horse",
    "milk", "bread", "salt", "honey", "meat", "good", "new", "old", "white", "black", "red",
    "green", "cold", "warm", "long", "short", "big", "small", "one", "two", "three", "four",
    "five", "give", "know", "see", "hear", "eat", "drink", "sleep", "die", "live", "come", "go",
    "say", "speak", "write", "read", "love", "sit", "stand", "lie", "walk", "run", "fly", "swim",
    "burn", "cut", "dig", "hold", "pull", "push", "wash", "play", "sing", "laugh",
];

fn emit_dialectometry(stations_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    let langs: Vec<String> = ["qru", "ru", "uk", "be", "pl", "cs", "sh", "bg", "cu"]
        .into_iter()
        .map(str::to_owned)
        .collect();

    // Normalize all Slavic forms into a shared comparable ASCII-like phonemic string
    // using our deterministic ortho converters so Cyrillic vs Latin scripts don't artificially inflate distance!
    let mut full_lists: Vec<Vec<String>> = vec![Vec::new(); langs.len()];
    let mut swadesh_lists: Vec<Vec<String>> = vec![Vec::new(); langs.len()];
    let mut swadesh_seen = BTreeSet::new();

    for row in &lexicon.cognate_rows {
        let lower_concept = row.concept.to_lowercase();
        let swadesh_hit = SWADESH_KEYWORDS
            .iter()
            .find(|&&kw| {
                lower_concept == kw
                    || lower_concept.starts_with(&format!("{kw},"))
                    || lower_concept.starts_with(&format!("to {kw}"))
            })
            .copied();

        for (i, lang) in langs.iter().enumerate() {
            let norm = row
                .forms
                .get(lang)
                .map(|w| {
                    if lang == "qru" {
                        w.clone()
                    } else {
                        crate::ortho::slavic_ortho_to_ruthenian(lang, w)
                    }
                })
                .unwrap_or_default();
            if let Some(col) = full_lists.get_mut(i) {
                col.push(norm.clone());
            }
            if let Some(kw) = swadesh_hit
                && !swadesh_seen.contains(kw)
                && let Some(scol) = swadesh_lists.get_mut(i)
            {
                scol.push(norm);
            }
        }
        if let Some(kw) = swadesh_hit {
            swadesh_seen.insert(kw);
        }
    }

    let full_dist = distance_matrix(&full_lists);
    let swadesh_dist = if swadesh_seen.len() >= 3 {
        distance_matrix(&swadesh_lists)
    } else {
        full_dist.clone()
    };

    let nj_full = neighbor_joining(&langs, &full_dist);
    let nj_swadesh = neighbor_joining(&langs, &swadesh_dist);
    let mds_full = classical_mds(&langs, &full_dist);
    let mds_swadesh = classical_mds(&langs, &swadesh_dist);

    let mk_vals = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    };
    let isogloss_matrix = vec![
        IsoglossFeature {
            feature: "Pleophony (*TorT)".to_owned(),
            ruthenian_source: "East Slavic (RU/UK/BE) + §2.6a OCS doublet".to_owned(),
            values: mk_vals(&[
                ("qru", "golova / glava"),
                ("ru", "голова / глава"),
                ("uk", "голова"),
                ("be", "галава"),
                ("pl", "głowa"),
                ("cs", "hlava"),
                ("sh", "glava"),
                ("bg", "глава"),
                ("cu", "глава"),
            ]),
        },
        IsoglossFeature {
            feature: "Yat (*ě reflex)".to_owned(),
            ruthenian_source: "Ukrainian (i) — preserves locative vs vocative".to_owned(),
            values: mk_vals(&[
                ("qru", "lis (i)"),
                ("ru", "лес (e)"),
                ("uk", "ліс (i)"),
                ("be", "лес (e)"),
                ("pl", "las (ia/ie)"),
                ("cs", "les (e/ě)"),
                ("sh", "lijes/les"),
                ("bg", "ляс/лес"),
                ("cu", "лѣсъ (ě)"),
            ]),
        },
        IsoglossFeature {
            feature: "Second Palatalization (*k/*g/*x -> c/z/s)".to_owned(),
            ruthenian_source: "Ukrainian & OCS (99% / 66%)".to_owned(),
            values: mk_vals(&[
                ("qru", "druzi / ruci"),
                ("ru", "друге / руке (0%)"),
                ("uk", "друзі / руці"),
                ("be", "руцэ"),
                ("pl", "ręce"),
                ("cs", "ruce"),
                ("sh", "ruci"),
                ("bg", "ръце"),
                ("cu", "дроузѣ / рѫцѣ"),
            ]),
        },
        IsoglossFeature {
            feature: "Dual Number".to_owned(),
            ruthenian_source: "Old Church Slavonic (3-group syncretism)".to_owned(),
            values: mk_vals(&[
                ("qru", "productive (doma/domu/domoma)"),
                ("ru", "lost"),
                ("uk", "lost"),
                ("be", "lost"),
                ("pl", "lost"),
                ("cs", "relic"),
                ("sh", "lost"),
                ("bg", "lost"),
                ("cu", "productive"),
            ]),
        },
        IsoglossFeature {
            feature: "Ablative Case (*-ōd vs *-osyo)".to_owned(),
            ruthenian_source: "PIE restored (doma = abl, domogo = gen)".to_owned(),
            values: mk_vals(&[
                ("qru", "distinct masc/neut sg"),
                ("ru", "merged into gen"),
                ("uk", "merged into gen"),
                ("be", "merged into gen"),
                ("pl", "merged into gen"),
                ("cs", "merged into gen"),
                ("sh", "merged into gen"),
                ("bg", "analytic"),
                ("cu", "merged into gen"),
            ]),
        },
        IsoglossFeature {
            feature: "*tj / *dj Reflex".to_owned(),
            ruthenian_source: "Additive Ruthenian (tcz/dzz) + OCS (szcz/zzd)".to_owned(),
            values: mk_vals(&[
                ("qru", "svjetcza / mjedzza"),
                ("ru", "свеча / межа"),
                ("uk", "свіча / межа"),
                ("be", "свечка / мяжа"),
                ("pl", "świeca / miedza"),
                ("cs", "svíce / meze"),
                ("sh", "svijeća / međa"),
                ("bg", "свещ / межда"),
                ("cu", "свѣща / межда"),
            ]),
        },
    ];

    let report = DialectometryReport {
        languages: langs,
        cognate_concept_count: lexicon.cognate_rows.len(),
        swadesh_concept_count: swadesh_seen.len(),
        full_distance_matrix: full_dist,
        swadesh_distance_matrix: swadesh_dist,
        neighbor_joining_full: nj_full,
        neighbor_joining_swadesh: nj_swadesh,
        mds_full,
        mds_swadesh,
        isogloss_matrix,
        sample_cognate_rows: lexicon.cognate_rows.iter().take(120).cloned().collect(),
    };
    write_station_json(stations_dir, "dialectometry.json", &report)
}

// ---------------------------------------------------------------------------
// 5. Colexification & §12.4 Synonym Layer Showcase
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct ColexificationPair {
    concept_a: String,
    concept_b: String,
    shared_headwords: Vec<String>,
    weight: usize,
}

#[derive(Debug, Serialize)]
struct SynonymLayerShowcase {
    concept: String,
    candidates: Vec<RankedSynonym>,
}

#[derive(Debug, Serialize)]
struct ColexificationReport {
    total_english_concepts: usize,
    polysemous_qru_headwords: usize,
    colexification_pairs: Vec<ColexificationPair>,
    synonym_layer_showcase: Vec<SynonymLayerShowcase>,
}

fn emit_colexification(stations_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    // Map each Ruthenian headword -> set of English concepts it translates
    let mut headword_concepts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (concept, qru_keys) in &lexicon.concept_map {
        // Keep concise single-word English concepts for clean CLICS colexification graph
        let clean_concept = concept.split(" (").next().unwrap_or(concept);
        if clean_concept.contains(' ') || clean_concept.len() < 2 {
            continue;
        }
        for (qru_w, _) in qru_keys {
            let list = headword_concepts.entry(qru_w.clone()).or_default();
            if list.len() < 12 && !list.iter().any(|c| c == clean_concept) {
                list.push(clean_concept.to_owned());
            }
        }
    }

    let mut polysemous_count = 0usize;
    let mut pair_weights: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for (qru_w, concepts) in &headword_concepts {
        if concepts.len() >= 2 {
            polysemous_count += 1;
            for i in 0..concepts.len() {
                for j in (i + 1)..concepts.len() {
                    if let (Some(a), Some(b)) = (concepts.get(i), concepts.get(j)) {
                        let key = if a <= b {
                            (a.clone(), b.clone())
                        } else {
                            (b.clone(), a.clone())
                        };
                        pair_weights.entry(key).or_default().insert(qru_w.clone());
                    }
                }
            }
        }
    }

    let mut pairs: Vec<ColexificationPair> = pair_weights
        .into_iter()
        .map(|((a, b), words)| ColexificationPair {
            concept_a: a,
            concept_b: b,
            weight: words.len(),
            shared_headwords: words.into_iter().take(8).collect(),
        })
        .collect();
    pairs.sort_by(|x, y| {
        (Reverse(x.weight), &x.concept_a, &x.concept_b)
            .cmp(&(Reverse(y.weight), &y.concept_a, &y.concept_b))
    });
    pairs.truncate(150);

    // §12.4 Synonym-layer showcase: English concepts with diverse competing layers!
    let mut showcase: Vec<(usize, SynonymLayerShowcase)> = Vec::new();
    for (concept, qru_keys) in &lexicon.concept_map {
        if qru_keys.len() < 2 {
            continue;
        }
        let mut cands: Vec<(crate::model::EntryRankKey, &CompiledEntry)> = qru_keys
            .iter()
            .filter_map(|k| lexicon.entries.get(k).map(|e| (e.rank_key(), e)))
            .collect();
        cands.sort_by(|a, b| a.0.cmp(&b.0));
        let distinct_layers: BTreeSet<Layer> =
            cands.iter().map(|(_, e)| e.provenance.layer).collect();
        if distinct_layers.len() >= 2 || cands.len() >= 3 {
            let ranked: Vec<RankedSynonym> = cands
                .into_iter()
                .take(8)
                .map(|((score, _, _, _, _), e)| RankedSynonym {
                    word: e.word.clone(),
                    pos: e.pos.clone(),
                    layer: e.provenance.layer,
                    tier: e.provenance.tier,
                    rank_score: score,
                    shared_concept: concept.clone(),
                })
                .collect();
            showcase.push((
                distinct_layers.len() * 10 + ranked.len(),
                SynonymLayerShowcase {
                    concept: concept.clone(),
                    candidates: ranked,
                },
            ));
        }
    }
    showcase.sort_by(|a, b| (Reverse(a.0), &a.1.concept).cmp(&(Reverse(b.0), &b.1.concept)));
    let synonym_layer_showcase = showcase.into_iter().take(80).map(|(_, s)| s).collect();

    let report = ColexificationReport {
        total_english_concepts: lexicon.concept_map.len(),
        polysemous_qru_headwords: polysemous_count,
        colexification_pairs: pairs,
        synonym_layer_showcase,
    };
    write_station_json(stations_dir, "colexification.json", &report)
}

// ---------------------------------------------------------------------------
// 6. PCFP Comparison
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct PcfpComparisonReport {
    ruthenian_12cell: PcfpReport,
    ruthenian_24cell: PcfpReport,
    russian_wiktionary_12cell: Option<PcfpReport>,
    ukrainian_wiktionary_12cell: Option<PcfpReport>,
    polish_wiktionary_12cell: Option<PcfpReport>,
}

fn emit_pcfp_comparison(stations_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    // Select up to 350 diverse Layer 1–3 Ruthenian nouns (covering hard/soft/velar/fem/neut/III)
    let mut qru_nouns: Vec<&str> = lexicon
        .entries
        .values()
        .filter(|e| {
            e.pos == "noun"
                && !e.word.contains(' ')
                && !e.word.starts_with('-')
                && matches!(
                    e.provenance.layer,
                    Layer::Layer1ProtoSlavic | Layer::Layer2DerivationReplay | Layer::Layer3LearnedLoan
                )
        })
        .map(|e| e.word.as_str())
        .take(350)
        .collect();
    if qru_nouns.is_empty() {
        qru_nouns = vec![
            "dom", "konj", "drug", "okno", "polje", "zzena", "kniga", "zjemlja", "nacija",
            "noczj'", "golova", "gorod", "voda", "lis", "slovo",
        ];
    }

    let tables_12: Vec<ParadigmTable> = qru_nouns.iter().map(|w| ruthenian_noun_pcfp_12(w)).collect();
    let tables_24: Vec<ParadigmTable> = qru_nouns.iter().map(|w| ruthenian_noun_pcfp_24(w)).collect();

    let run_lang = |code: &str| -> Option<PcfpReport> {
        lexicon
            .wiktionary_pcfp
            .get(code)
            .filter(|v| !v.is_empty())
            .map(|v| compute_pcfp(v))
    };

    let report = PcfpComparisonReport {
        ruthenian_12cell: compute_pcfp(&tables_12),
        ruthenian_24cell: compute_pcfp(&tables_24),
        russian_wiktionary_12cell: run_lang("ru"),
        ukrainian_wiktionary_12cell: run_lang("uk"),
        polish_wiktionary_12cell: run_lang("pl"),
    };
    write_station_json(stations_dir, "pcfp_comparison.json", &report)
}

// ---------------------------------------------------------------------------
// 7. Word Families
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct WordFamilyEdge {
    derived: String,
    pos: String,
    layer: String,
    gloss: String,
}

#[derive(Debug, Serialize)]
struct WordFamilyGraph {
    root: String,
    root_pos: String,
    root_gloss: String,
    psl_etymon: Option<String>,
    attested_derived: Vec<WordFamilyEdge>,
    productive_section8_sample: Vec<slovnik_ling::DerivedWord>,
}

fn emit_word_families(stations_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    let mut ranked_roots: Vec<_> = lexicon
        .word_families
        .iter()
        .map(|(root, kids)| (kids.len(), root, kids))
        .collect();
    ranked_roots.sort_by(|a, b| (Reverse(a.0), a.1).cmp(&(Reverse(b.0), b.1)));

    let mut families = Vec::new();
    for (_, root, kids) in ranked_roots.into_iter().take(100) {
        let root_entry = lexicon
            .entries
            .get(&(root.clone(), "noun".to_owned()))
            .or_else(|| lexicon.entries.get(&(root.clone(), "verb".to_owned())))
            .or_else(|| lexicon.entries.get(&(root.clone(), "adj".to_owned())));
        let root_pos = root_entry.map_or("noun", |e| e.pos.as_str()).to_owned();
        let root_gloss = root_entry.map(CompiledEntry::first_gloss).unwrap_or_default();
        let psl_etymon = root_entry.and_then(|e| e.provenance.source_etymon.clone());

        let attested_derived: Vec<WordFamilyEdge> = kids
            .iter()
            .take(40)
            .filter_map(|k| {
                lexicon.entries.get(k).map(|e| WordFamilyEdge {
                    derived: e.word.clone(),
                    pos: e.pos.clone(),
                    layer: e.provenance.layer.as_str().to_owned(),
                    gloss: e.first_gloss(),
                })
            })
            .collect();

        let productive = generate_word_family(root, pos_to_ling(&root_pos))
            .into_iter()
            .take(12)
            .collect();

        families.push(WordFamilyGraph {
            root: root.clone(),
            root_pos,
            root_gloss,
            psl_etymon,
            attested_derived,
            productive_section8_sample: productive,
        });
    }

    write_station_json(stations_dir, "word_families.json", &families)
}

// ---------------------------------------------------------------------------
// 8. PIE Roots
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct PieRootShowcase {
    pie_root: String,
    gloss: String,
    pbs_forms: Vec<String>,
    psl_forms: Vec<String>,
    ruthenian_descendants: Vec<String>,
    sanskrit_cognates: Vec<String>,
    latin_cognates: Vec<String>,
    greek_cognates: Vec<String>,
}

fn emit_pie_roots(stations_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    let mut ranked: Vec<(usize, &crate::layer0::PieRootRecord)> = lexicon
        .layer0
        .pie_catalog
        .values()
        .filter(|r| !r.ruthenian_descendants.is_empty() || !r.psl_forms.is_empty())
        .map(|r| {
            let richness = r.ruthenian_descendants.len() * 4
                + r.psl_forms.len() * 2
                + usize::from(!r.sanskrit_cognates.is_empty()) * 3
                + usize::from(!r.latin_cognates.is_empty()) * 3
                + usize::from(!r.greek_cognates.is_empty()) * 3;
            (richness, r)
        })
        .collect();
    ranked.sort_by(|a, b| (Reverse(a.0), &a.1.pie_root).cmp(&(Reverse(b.0), &b.1.pie_root)));

    let out: Vec<PieRootShowcase> = ranked
        .into_iter()
        .take(150)
        .map(|(_, r)| PieRootShowcase {
            pie_root: r.pie_root.clone(),
            gloss: r.gloss.clone(),
            pbs_forms: r.pbs_forms.iter().cloned().collect(),
            psl_forms: r.psl_forms.iter().cloned().collect(),
            ruthenian_descendants: r.ruthenian_descendants.iter().cloned().collect(),
            sanskrit_cognates: r.sanskrit_cognates.iter().cloned().collect(),
            latin_cognates: r.latin_cognates.iter().cloned().collect(),
            greek_cognates: r.greek_cognates.iter().cloned().collect(),
        })
        .collect();

    write_station_json(stations_dir, "pie_roots.json", &out)
}

// ---------------------------------------------------------------------------
// 9. Phoneme Census
// ---------------------------------------------------------------------------

fn emit_phoneme_census(stations_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    let words: Vec<&str> = lexicon
        .entries
        .values()
        .filter(|e| {
            !e.word.contains(' ')
                && matches!(
                    e.provenance.layer,
                    Layer::Layer1ProtoSlavic
                        | Layer::Layer1OcsDoublet
                        | Layer::Layer2DerivationReplay
                        | Layer::Layer2MorphSegmentation
                        | Layer::Layer3LearnedLoan
                )
        })
        .map(|e| e.word.as_str())
        .collect();

    let stats: PhonemeStats = phoneme_stats(&words);
    write_station_json(stations_dir, "phoneme_census.json", &stats)
}

// ---------------------------------------------------------------------------
// 10. Typology & FST Complexity
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct TypologyStationReport {
    typology: TypologyTable,
    fst_complexity: FstComplexityReport,
}

fn emit_typology(stations_dir: &Path) -> Result<(), CompileError> {
    let report = TypologyStationReport {
        typology: typology_profile(),
        fst_complexity: analyze_morph_complexity(),
    };
    write_station_json(stations_dir, "typology.json", &report)
}

// ---------------------------------------------------------------------------
// 11. Featured Entries Showcase (40 iconic words across all 5 layers)
// ---------------------------------------------------------------------------

const FEATURED_HEADWORDS: &[&str] = &[
    "golova",
    "glava",
    "gorod",
    "grad",
    "dom",
    "voda",
    "svjetcza",
    "svjeszcza",
    "mjedzza",
    "mjezzda",
    "lis",
    "noczj'",
    "noczj",
    "drug",
    "otjec",
    "nacija",
    "universitet",
    "museum",
    "filosofija",
    "demokratija",
    "doktor",
    "forma",
    "kompjutjer",
    "mjetro",
    "moloko",
    "mljeko",
    "bjerjeg",
    "brjeg",
    "djerjevo",
    "drjevo",
    "ruka",
    "pjatj",
    "mylo",
    "odin",
    "jedinyj",
    "oljenj",
    "zzena",
    "kniga",
    "okno",
    "polje",
    "carica",
    "czitatjelj",
    "dobrostj",
    "vodoprovod",
    "slovo",
    "svjet",
];

#[derive(Debug, Serialize)]
struct FeaturedEntryOut<'a> {
    word: &'a str,
    pos: &'a str,
    ipa_broad: &'a str,
    ipa_narrow: &'a str,
    syllables: &'a [String],
    prost_slovo: &'a str,
    gloss: String,
    provenance: &'a Provenance,
    synonyms: &'a [RankedSynonym],
}

fn emit_featured_entries(stations_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    let mut selected: Vec<&CompiledEntry> = Vec::new();
    let mut seen_words: BTreeSet<&str> = BTreeSet::new();

    for &target in FEATURED_HEADWORDS {
        if selected.len() >= 40 {
            break;
        }
        // Prefer exact match, then case-insensitive noun > verb > adj > any pos
        let found = lexicon
            .entries
            .get(&(target.to_owned(), "noun".to_owned()))
            .or_else(|| lexicon.entries.get(&(target.to_owned(), "verb".to_owned())))
            .or_else(|| lexicon.entries.get(&(target.to_owned(), "adj".to_owned())))
            .or_else(|| {
                lexicon
                    .entries
                    .values()
                    .find(|e| e.pos == "noun" && e.word.eq_ignore_ascii_case(target))
            })
            .or_else(|| {
                lexicon
                    .entries
                    .values()
                    .find(|e| e.word.eq_ignore_ascii_case(target))
            });
        if let Some(entry) = found
            && seen_words.insert(entry.word.as_str())
        {
            selected.push(entry);
        }
    }

    // Backfill across layers if running on a small synthetic fixture so every present layer is represented
    if selected.len() < 40 {
        for layer in [
            Layer::Layer1ProtoSlavic,
            Layer::Layer1OcsDoublet,
            Layer::Layer2DerivationReplay,
            Layer::Layer2MorphSegmentation,
            Layer::Layer3LearnedLoan,
            Layer::Layer4ModernIpaLoan,
            Layer::Layer4ModernSpellingLoan,
            Layer::Layer5FallbackAligned,
            Layer::Layer5FallbackOrtho,
        ] {
            let mut added_for_layer = 0usize;
            for entry in lexicon.entries.values() {
                if selected.len() >= 40 || added_for_layer >= 4 {
                    break;
                }
                if entry.provenance.layer == layer && !seen_words.contains(entry.word.as_str()) {
                    seen_words.insert(entry.word.as_str());
                    selected.push(entry);
                    added_for_layer += 1;
                }
            }
        }
    }

    let out: Vec<FeaturedEntryOut<'_>> = selected
        .into_iter()
        .map(|e| FeaturedEntryOut {
            word: &e.word,
            pos: &e.pos,
            ipa_broad: &e.ipa_broad,
            ipa_narrow: &e.ipa_narrow,
            syllables: &e.syllables,
            prost_slovo: &e.prost_slovo,
            gloss: e.first_gloss(),
            provenance: &e.provenance,
            synonyms: &e.synonyms,
        })
        .collect();

    write_station_json(stations_dir, "featured_entries.json", &out)
}

/// Emit all 11 computational linguistics station datasets under `site-data/stations/`.
pub fn emit_all_stations(
    site_data_dir: &Path,
    bibles_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let stations_dir = site_data_dir.join("stations");
    write_station_json(
        &stations_dir,
        "commuting_square.json",
        &lexicon.commuting_report,
    )?;
    emit_bible_and_corpus_stations(bibles_dir, &stations_dir)?;
    emit_dialectometry(&stations_dir, lexicon)?;
    emit_colexification(&stations_dir, lexicon)?;
    emit_pcfp_comparison(&stations_dir, lexicon)?;
    emit_word_families(&stations_dir, lexicon)?;
    emit_pie_roots(&stations_dir, lexicon)?;
    emit_phoneme_census(&stations_dir, lexicon)?;
    emit_typology(&stations_dir)?;
    emit_featured_entries(&stations_dir, lexicon)?;
    Ok(())
}
