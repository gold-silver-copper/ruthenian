//! Precomputed datasets the appendix pages read (`out/site-data/stations/`):
//! `bible_parallel.json`, `corpus_stats.json`, `dialectometry.json`,
//! `colexification.json`, `pcfp_comparison.json`, `pie_roots.json`,
//! `typology.json`, `featured_entries.json`; and analyses no page reads
//! (`out/analysis/`): `commuting_square.json`, `word_families.json`,
//! `phoneme_census.json`.
//!
//! The MT station also carries Russian and Ukrainian input keys.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use slovnik_ling::{
    CorpusStats, EastSlavicLang, FstComplexityReport, MdsPoint, NjTree, ParadigmTable, PcfpReport,
    Pos, TransducerLexicon, TypologyTable, analyze_corpus, analyze_morph_complexity, classical_mds,
    compute_pcfp, distance_matrix, generate_word_family, gloss_alternatives, is_morph_rule_source,
    neighbor_joining, sanitize_ruthenian_ascii, segment_slavic_word, transduce_east_slavic,
    translate_en_to_qru, typology_profile,
};
use slovnik_phonology::{
    PhonemeStats, derive_psl, is_valid_ruthenian_ascii, phoneme_stats, project_trace_to_russian,
    project_trace_to_ukrainian,
};

use crate::CompileError;
use crate::compiler::CompiledLexicon;
use crate::layer1::CommutingSplitMetrics;
use crate::model::{CompiledEntry, Layer};
use crate::ortho::slavic_ortho_to_ruthenian;
use crate::paradigm::{ruthenian_noun_pcfp_12, ruthenian_noun_pcfp_24};
use crate::qru_site::{
    PureProvenanceOut, failure_category_to_ruthenian, lang_name_to_ruthenian, layer_to_ruthenian,
    pos_to_ruthenian, pure_provenance, sanitize_etymon_ascii, short_layer_qru, translate_cell_name,
    translate_derivation_step,
};
use crate::raw::pos_to_ling;

/// The Ruthenian words for an English gloss: for each one-word alternative, the
/// headword of its leading sense as a verb, noun, adjective or adverb. A word
/// with no East Slavic rendering is left out rather than spelled over.
fn gloss_in_ruthenian(gloss: &str, lexicon: &CompiledLexicon) -> String {
    let mut out: Vec<&str> = Vec::new();
    for alt in gloss_alternatives(gloss) {
        for pos in ["verb", "noun", "adj", "adv"] {
            if let Some(word) = lexicon
                .english_headwords
                .get(&(alt.clone(), pos.to_owned()))
                && !out.contains(&word.as_str())
            {
                out.push(word);
                break;
            }
        }
    }
    out.truncate(4);
    out.join(", ")
}

fn write_station_json<T: Serialize>(
    stations_dir: &Path,
    filename: &str,
    value: &T,
) -> Result<(), CompileError> {
    let path = stations_dir.join(filename);
    if filename == MT_LEXICON {
        crate::emit::write_json_compact(&path, value)
    } else {
        crate::emit::write_json_pretty(&path, value)
    }
}

// ---------------------------------------------------------------------------
// 1. Commuting Square (Pure-Ruthenian Projection)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct PureCommutingFailureSample {
    psl: String,
    pos: String,
    pos_qru: &'static str,
    ruthenian: String,
    pred_qru: String,
    attested_qru: String,
    dist: usize,
    category_qru: String,
}

#[derive(Debug, Serialize)]
struct PureCommutingExample {
    psl: String,
    pos: String,
    pos_qru: &'static str,
    gloss: String,
    ruthenian: String,
    ocs_doublet: Option<String>,
    ru_dist: Option<usize>,
    uk_dist: Option<usize>,
    steps: Vec<String>,
}

#[derive(Debug, Serialize)]
struct PureCommutingSquareReport {
    total_entries: usize,
    valid_ruthenian_ascii_count: usize,
    ru_uk_pl_nodes_count: usize,
    ru_uk_pl_nonempty_count: usize,
    ocs_doublets_generated: usize,
    all_entries: CommutingSplitMetrics,
    ru_uk_pl_subset: CommutingSplitMetrics,
    failure_categories: BTreeMap<String, usize>,
    failure_samples: BTreeMap<String, Vec<PureCommutingFailureSample>>,
    sample_derivations: Vec<PureCommutingExample>,
}

fn emit_commuting_square(
    stations_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let c = &lexicon.commuting_report;
    let en_lex = &lexicon.en_qru_lexicon;

    let mut failure_categories: BTreeMap<String, usize> = BTreeMap::new();
    for (cat, &cnt) in &c.failure_categories {
        *failure_categories
            .entry(failure_category_to_ruthenian(cat))
            .or_default() += cnt;
    }

    let mut failure_samples: BTreeMap<String, Vec<PureCommutingFailureSample>> = BTreeMap::new();
    for (cat, samples) in &c.failure_samples {
        let cat_qru = failure_category_to_ruthenian(cat);
        let mapped: Vec<PureCommutingFailureSample> = samples
            .iter()
            .map(|s| PureCommutingFailureSample {
                psl: sanitize_ruthenian_ascii(&s.psl),
                pos: s.pos.clone(),
                pos_qru: pos_to_ruthenian(&s.pos),
                ruthenian: s.ruthenian.clone(),
                pred_qru: sanitize_ruthenian_ascii(&s.pred_ru),
                attested_qru: sanitize_ruthenian_ascii(&s.attested_ru),
                dist: s.dist,
                category_qru: cat_qru.clone(),
            })
            .collect();
        failure_samples.entry(cat_qru).or_default().extend(mapped);
    }

    let sample_derivations: Vec<PureCommutingExample> = c
        .sample_derivations
        .iter()
        .map(|ex| PureCommutingExample {
            psl: sanitize_ruthenian_ascii(&ex.psl),
            pos: ex.pos.clone(),
            pos_qru: pos_to_ruthenian(&ex.pos),
            gloss: gloss_in_ruthenian(&ex.gloss, lexicon),
            ruthenian: ex.ruthenian.clone(),
            ocs_doublet: ex.ocs_doublet.clone(),
            ru_dist: ex.ru_dist,
            uk_dist: ex.uk_dist,
            steps: ex
                .steps
                .iter()
                .map(|st| translate_derivation_step(st, en_lex))
                .filter(|st| !st.is_empty())
                .collect(),
        })
        .collect();

    let report = PureCommutingSquareReport {
        total_entries: c.total_entries,
        valid_ruthenian_ascii_count: c.valid_ruthenian_ascii_count,
        ru_uk_pl_nodes_count: c.ru_uk_pl_nodes_count,
        ru_uk_pl_nonempty_count: c.ru_uk_pl_nonempty_count,
        ocs_doublets_generated: c.ocs_doublets_generated,
        all_entries: c.all_entries.clone(),
        ru_uk_pl_subset: c.ru_uk_pl_subset.clone(),
        failure_categories,
        failure_samples,
        sample_derivations,
    };
    write_station_json(stations_dir, "commuting_square.json", &report)
}

// ---------------------------------------------------------------------------
// 2 & 3. Bible Parallel + Corpus Stats (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct ParallelVerse {
    verse: usize,
    ruthenian_from_ru: String,
    ruthenian_from_uk: String,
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

fn extract_ru_chapter(
    lines: &[&str],
    book_marker: &str,
    chapter: usize,
) -> BTreeMap<usize, String> {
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
        if in_chapter && let Some((vnum, text)) = parse_leading_verse_num(s) {
            out.insert(vnum, strip_footnotes_and_stress(text));
        }
    }
    out
}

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
            if s == "ПРИПОВІСТЕЙ" || (s.starts_with("КНИГА") && s.contains("ПРИПОВІСТЕЙ"))
            {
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
            out.insert(1, strip_footnotes_and_stress(s));
        }
    }
    out
}

const CORPUS_SHARD_DEPTH: usize = 2;
const CORPUS_MAX_POSTINGS_PER_WORD: usize = 6;

#[derive(Debug, Serialize)]
struct CorpusIndexManifest {
    max_depth: usize,
    verses: usize,
    words: usize,
    shards: BTreeMap<String, usize>,
}

fn format_bible_book_abbrev(raw: &str) -> String {
    let trimmed = raw.trim();
    let known = match trimmed {
        "Бытие" => Some("Byt."),
        "Исход" => Some("Ish."),
        "Левит" => Some("Ljev."),
        "Числа" => Some("Czis."),
        "Второзаконие" => Some("Vtor."),
        "Книга Иисуса Навина" => Some("Nav."),
        "Книга Судей израилевых" => Some("Sud."),
        "Книга Руфи" => Some("Rufj"),
        "Первая книга Царств" => Some("1 Car."),
        "Вторая книга Царств" => Some("2 Car."),
        "Третья книга Царств" => Some("3 Car."),
        "Четвертая книга Царств" => Some("4 Car."),
        "Первая книга Паралипоменон" => Some("1 Par."),
        "Вторая книга Паралипоменон" => Some("2 Par."),
        "Первая книга Ездры" => Some("1 Jezd."),
        "Книга Неемии" => Some("Njejem."),
        "Вторая книга Ездры" => Some("2 Jezd."),
        "Книга Товита" => Some("Tov."),
        "Книга Иудифи" => Some("Iudif."),
        "Книга Есфири" => Some("Jesf."),
        "Книга Иова" => Some("Iov"),
        "Псалтирь" => Some("Ps."),
        "Притчи Соломона" => Some("Prit."),
        "Книга Екклезиаста" => Some("Jekkl."),
        "Песнь песней Соломона" => Some("Pjesn."),
        "Книга Премудрости Соломона" => Some("Prjem."),
        "Книга Премудрости Иисуса, сына Сирахова" => Some("Sir."),
        "Книга пророка Исаии" => Some("Is."),
        "Книга пророка Иеремии" => Some("Ijer."),
        "Плач Иеремии" => Some("Placz"),
        "Послание Иеремии" => Some("Posl. Ijer."),
        "Книга пророка Варуха" => Some("Var."),
        "Книга пророка Иезекииля" => Some("Ijez."),
        "Книга пророка Даниила" => Some("Dan."),
        "Книга пророка Осии" => Some("Os."),
        "Книга пророка Иоиля" => Some("Ioil."),
        "Книга пророка Амоса" => Some("Am."),
        "Книга пророка Авдия" => Some("Avd."),
        "Книга пророка Ионы" => Some("Ion."),
        "Книга пророка Михея" => Some("Mih."),
        "Книга пророка Наума" => Some("Naum"),
        "Книга пророка Аввакума" => Some("Avv."),
        "Книга пророка Софонии" => Some("Sof."),
        "Книга пророка Аггея" => Some("Agg."),
        "Книга пророка Захарии" => Some("Zah."),
        "Книга пророка Малахии" => Some("Mal."),
        "Первая книга Маккавейская" => Some("1 Makk."),
        "Вторая книга Маккавейская" => Some("2 Makk."),
        "Третья книга Маккавейская" => Some("3 Makk."),
        "Третья книга Ездры" => Some("3 Jezd."),
        "От Матфея святое благовествование" | "От Матфея" => {
            Some("Mf.")
        }
        "От Марка святое благовествование" | "От Марка" => {
            Some("Mk.")
        }
        "От Луки святое благовествование" | "От Луки" => {
            Some("Lk.")
        }
        "От Иоанна святое благовествование" | "От Иоанна" => {
            Some("In.")
        }
        "Деяния святых апостолов" => Some("Djejan."),
        "Соборное послание святого апостола Иакова" => {
            Some("Iak.")
        }
        "Первое соборное послание святого апостола Петра" => {
            Some("1 Pjet.")
        }
        "Второе соборное послание святого апостола Петра" => {
            Some("2 Pjet.")
        }
        "Первое соборное послание святого апостола Иоанна" => {
            Some("1 In.")
        }
        "Второе соборное послание святого апостола Иоанна" => {
            Some("2 In.")
        }
        "Третье соборное послание святого апостола Иоанна" => {
            Some("3 In.")
        }
        "Соборное послание святого апостола Иуды" => {
            Some("Iud.")
        }
        "Послание к Римлянам святого апостола Павла" => {
            Some("Rim.")
        }
        "Первое послание к Коринфянам святого апостола Павла" => {
            Some("1 Kor.")
        }
        "Второе послание к Коринфянам святого апостола Павла" => {
            Some("2 Kor.")
        }
        "Послание к Галатам святого апостола Павла" => {
            Some("Gal.")
        }
        "Послание к Ефесянам святого апостола Павла" => {
            Some("Jef.")
        }
        "Послание к Филиппийцам святого апостола Павла" => {
            Some("Flp.")
        }
        "Послание к Колоссянам святого апостола Павла" => {
            Some("Kol.")
        }
        "Первое послание к Фессалоникийцам (Солунянам) святого апостола Павла" => {
            Some("1 Fjes.")
        }
        "Второе послание к Фессалоникийцам (Солунянам) святого апостола Павла" => {
            Some("2 Fjes.")
        }
        "Первое послание к Тимофею святого апостола Павла" => {
            Some("1 Tim.")
        }
        "Второе послание к Тимофею святого апостола Павла" => {
            Some("2 Tim.")
        }
        "Послание к Титу святого апостола Павла" => Some("Tit."),
        "Послание к Филимону святого апостола Павла" => {
            Some("Flm.")
        }
        "Послание к Евреям святого апостола Павла" => {
            Some("Jevr.")
        }
        "Откровение святого Иоанна Богослова" => Some("Otkr."),
        _ => None,
    };
    if let Some(abbrev) = known {
        return abbrev.to_owned();
    }
    sanitize_ruthenian_ascii(trimmed)
}

fn format_bible_chapter(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.is_empty() && trimmed.chars().all(|c| c.is_ascii_digit()) {
        return trimmed.to_owned();
    }
    match trimmed {
        "Предисловие" => "Prjed.".to_owned(),
        "Примечания" => "Prim.".to_owned(),
        other => sanitize_ruthenian_ascii(other),
    }
}

fn format_bible_ref(book: &str, chapter: &str, verse: usize) -> String {
    match (book.is_empty(), chapter.is_empty()) {
        (false, false) => format!("{book} {chapter}:{verse}"),
        (false, true) => format!("{book} {verse}"),
        (true, false) => format!("Bibl. {chapter}:{verse}"),
        (true, true) => format!("Bibl. {verse}"),
    }
}

fn extract_corpus_tokens(verse: &str) -> BTreeSet<String> {
    let mut tokens = BTreeSet::new();
    let mut current = String::new();
    for ch in verse.chars() {
        if ch.is_ascii_alphabetic() {
            current.push(ch.to_ascii_lowercase());
        } else if ch == '\'' && !current.is_empty() {
            current.push('\'');
        } else if current.len() >= 2 {
            tokens.insert(std::mem::take(&mut current));
        } else {
            current.clear();
        }
    }
    if current.len() >= 2 {
        tokens.insert(current);
    }
    tokens
}

fn emit_corpus_index(
    site_data_dir: &Path,
    verses: usize,
    inverted_index: BTreeMap<String, Vec<[String; 2]>>,
) -> Result<(), CompileError> {
    let corpus_dir = site_data_dir.join("corpus");
    let idx_dir = corpus_dir.join("idx");
    fs::create_dir_all(&idx_dir).map_err(|e| CompileError::Io {
        path: idx_dir.display().to_string(),
        source: e,
    })?;

    let words = inverted_index.len();
    let mut shards: BTreeMap<String, BTreeMap<String, Vec<[String; 2]>>> = BTreeMap::new();
    for (word, postings) in inverted_index {
        let key = crate::emit::shard_prefix(&word, CORPUS_SHARD_DEPTH, true);
        shards.entry(key).or_default().insert(word, postings);
    }

    let mut shard_counts: BTreeMap<String, usize> = BTreeMap::new();
    for (key, bucket) in &shards {
        crate::emit::write_json_compact(&idx_dir.join(format!("{key}.json")), bucket)?;
        shard_counts.insert(key.clone(), bucket.len());
    }

    let manifest = CorpusIndexManifest {
        max_depth: CORPUS_SHARD_DEPTH,
        verses,
        words,
        shards: shard_counts,
    };
    write_station_json(&corpus_dir, "manifest.json", &manifest)
}

pub(crate) fn transduce_ru_sentence(ru: &str, mt_lex: &TransducerLexicon) -> String {
    let out = transduce_east_slavic(ru, EastSlavicLang::Ru, mt_lex).output;
    sanitize_ruthenian_ascii(&out)
}

fn transduce_uk_sentence(uk: &str, mt_lex: &TransducerLexicon) -> String {
    let clean = strip_footnotes_and_stress(uk);
    let out = transduce_east_slavic(&clean, EastSlavicLang::Uk, mt_lex).output;
    sanitize_ruthenian_ascii(&out)
}

fn build_passage(
    id: &str,
    title: &str,
    reference: &str,
    ru_verses: &BTreeMap<usize, String>,
    uk_verses: &BTreeMap<usize, String>,
    verse_range: std::ops::RangeInclusive<usize>,
    mt_lex: &TransducerLexicon,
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
            transduce_ru_sentence(&ru, mt_lex)
        };
        let qru_uk = if uk.is_empty() {
            String::new()
        } else {
            transduce_uk_sentence(&uk, mt_lex)
        };
        verses.push(ParallelVerse {
            verse: v,
            ruthenian_from_ru: qru_ru,
            ruthenian_from_uk: qru_uk,
        });
    }
    ParallelPassage {
        id: id.to_owned(),
        title: title.to_owned(),
        reference: reference.to_owned(),
        verses,
    }
}

/// Stihi russkoj Bibliji: glava, nomjer i tjekst.
pub(crate) fn bible_verses(text: &str) -> Vec<(String, usize, String)> {
    let mut out = Vec::new();
    let mut book = String::new();
    let mut chapter = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(ch) = trimmed
            .strip_prefix("=== ")
            .and_then(|r| r.strip_suffix(" ==="))
        {
            chapter = format_bible_chapter(ch);
        } else if let Some(name) = trimmed
            .strip_prefix("== ")
            .and_then(|r| r.strip_suffix(" =="))
        {
            book = format_bible_book_abbrev(name);
            chapter.clear();
        } else if let Some((n, body)) = parse_leading_verse_num(line) {
            let place = format!("{book} {chapter}").trim().to_owned();
            out.push((place, n, strip_footnotes_and_stress(body)));
        }
    }
    out
}

fn emit_bible_and_corpus_stations(
    bibles_dir: &Path,
    site_data_dir: &Path,
    stations_dir: &Path,
    mt_lex: &TransducerLexicon,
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

    let mut ru_verse_lines = 0usize;
    let mut indexed_verses = 0usize;
    let mut qru_corpus = String::with_capacity(ru_text.len());
    let mut kwic_verses: Vec<String> = Vec::new();
    let mut inverted_index: BTreeMap<String, Vec<[String; 2]>> = BTreeMap::new();
    let mut current_book = String::new();
    let mut current_chapter = String::new();
    for &line in &ru_lines {
        let trimmed = line.trim();
        if let Some(ch) = trimmed
            .strip_prefix("=== ")
            .and_then(|r| r.strip_suffix(" ==="))
        {
            current_chapter = format_bible_chapter(ch);
            continue;
        }
        if let Some(book) = trimmed
            .strip_prefix("== ")
            .and_then(|r| r.strip_suffix(" =="))
        {
            current_book = format_bible_book_abbrev(book);
            current_chapter.clear();
            continue;
        }
        if let Some((vnum, body)) = parse_leading_verse_num(line) {
            ru_verse_lines += 1;
            let clean = strip_footnotes_and_stress(body);
            let qru = transduce_ru_sentence(&clean, mt_lex);
            if !qru.is_empty() {
                indexed_verses += 1;
                let reference = format_bible_ref(&current_book, &current_chapter, vnum);
                for token in extract_corpus_tokens(&qru) {
                    let postings = inverted_index.entry(token).or_default();
                    if postings.len() < CORPUS_MAX_POSTINGS_PER_WORD
                        && !postings.iter().any(|[_, existing]| existing == &qru)
                    {
                        postings.push([reference.clone(), qru.clone()]);
                    }
                }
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
            let qru = transduce_uk_sentence(&clean, mt_lex);
            uk_qru_tokens += qru.split_whitespace().count();
        }
    }

    let gen1_ru = extract_ru_chapter(&ru_lines, "Бытие", 1);
    let gen1_uk = extract_uk_chapter(&uk_lines, "Буття", 1, 900);

    // The Ukrainian source has no Psalter text, so the second Old Testament
    // passage is taken from the Sermon on the Mount instead.
    let mat5_ru = extract_ru_chapter(&ru_lines, "От Матфея", 5);
    let mat5_uk = extract_uk_chapter(&uk_lines, "Матвія", 5, 48_000);

    let mat6_ru = extract_ru_chapter(&ru_lines, "От Матфея", 6);
    let mat6_uk = extract_uk_chapter(&uk_lines, "Матвія", 6, 48_000);

    let john1_ru = extract_ru_chapter(&ru_lines, "От Иоанна", 1);
    let john1_uk = extract_uk_chapter(&uk_lines, "Івана", 1, 55_000);

    let mut passages = vec![
        build_passage(
            "genesis-1",
            "Bytije 1 (Sotvorjenije mira)",
            "Byt. 1:1–10",
            &gen1_ru,
            &gen1_uk,
            1..=10,
            mt_lex,
        ),
        build_passage(
            "matthew-5",
            "Matfjej 5 (Blazzenstva)",
            "Mf. 5:3–12",
            &mat5_ru,
            &mat5_uk,
            3..=12,
            mt_lex,
        ),
        build_passage(
            "matthew-6",
            "Matfjej 6 (Molitva Gospodnja)",
            "Mf. 6:9–13",
            &mat6_ru,
            &mat6_uk,
            9..=13,
            mt_lex,
        ),
        build_passage(
            "john-1",
            "Ioann 1 (Slovo v naczali)",
            "In. 1:1–14",
            &john1_ru,
            &john1_uk,
            1..=14,
            mt_lex,
        ),
    ];

    // A parallel reading needs both columns.
    passages.retain(|p| {
        p.verses.iter().any(|v| !v.ruthenian_from_ru.is_empty())
            && p.verses.iter().any(|v| !v.ruthenian_from_uk.is_empty())
    });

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
        source: "Polnyj rusinskij korpus Bibliji (ASKII)".to_owned(),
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

    emit_corpus_index(site_data_dir, indexed_verses, inverted_index)?;

    Ok(())
}

// ---------------------------------------------------------------------------
// 4. Dialectometry (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct IsoglossFeature {
    feature: String,
    ruthenian_source: String,
    values: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
struct PureCognateRow {
    concept: String,
    psl: String,
    forms: BTreeMap<String, String>,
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
    sample_cognate_rows: Vec<PureCognateRow>,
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
    let lang_codes = ["qru", "ru", "uk", "be", "pl", "cs", "sh", "bg", "cu"];
    let langs_qru: Vec<String> = lang_codes
        .iter()
        .map(|code| lang_name_to_ruthenian(code).to_owned())
        .collect();

    let mut full_lists: Vec<Vec<String>> = vec![Vec::new(); lang_codes.len()];
    let mut swadesh_lists: Vec<Vec<String>> = vec![Vec::new(); lang_codes.len()];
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

        for (i, &code) in lang_codes.iter().enumerate() {
            let norm = row
                .forms
                .get(code)
                .map(|w| {
                    if code == "qru" {
                        w.clone()
                    } else {
                        slavic_ortho_to_ruthenian(code, w)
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

    let nj_full = neighbor_joining(&langs_qru, &full_dist);
    let nj_swadesh = neighbor_joining(&langs_qru, &swadesh_dist);
    let mds_full = classical_mds(&langs_qru, &full_dist);
    let mds_swadesh = classical_mds(&langs_qru, &swadesh_dist);

    let mk_vals = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(code, v)| {
                (
                    lang_name_to_ruthenian(code).to_owned(),
                    sanitize_ruthenian_ascii(v),
                )
            })
            .collect()
    };
    let isogloss_matrix = vec![
        IsoglossFeature {
            feature: "Polnoglasije (*TorT)".to_owned(),
            ruthenian_source: "Vostocznoslavjanskije jazyki + §2.6a knizznyj dubljet".to_owned(),
            values: mk_vals(&[
                ("qru", "golova / glava"),
                ("ru", "golova / glava"),
                ("uk", "golova"),
                ("be", "galava"),
                ("pl", "glova"),
                ("cs", "glava"),
                ("sh", "glava"),
                ("bg", "glava"),
                ("cu", "glava"),
            ]),
        },
        IsoglossFeature {
            feature: "Jatj (v korjenji)".to_owned(),
            ruthenian_source: "Russkij refljeks (je) v korjenji, ukrainskij (i) v okonczaniji"
                .to_owned(),
            values: mk_vals(&[
                ("qru", "ljes / v ljesi"),
                ("ru", "ljes (je)"),
                ("uk", "lis (i)"),
                ("be", "ljes (je)"),
                ("pl", "las (ia/ie)"),
                ("cs", "ljes (je)"),
                ("sh", "lijes / ljes"),
                ("bg", "ljas / ljes"),
                ("cu", "lis (jatj)"),
            ]),
        },
        IsoglossFeature {
            feature: "Vtoraja palatalizacija (*k/*g/*h -> c/z/s)".to_owned(),
            ruthenian_source: "Ukrainskij i Starocjerkovnoslavjanskij".to_owned(),
            values: mk_vals(&[
                ("qru", "druzi / ruci"),
                ("ru", "drugje / rukje (0%)"),
                ("uk", "druzi / ruci"),
                ("be", "ruce"),
                ("pl", "rence"),
                ("cs", "ruce"),
                ("sh", "ruci"),
                ("bg", "race"),
                ("cu", "druzi / ruci"),
            ]),
        },
        IsoglossFeature {
            feature: "Dvojstvjennoje czislo".to_owned(),
            ruthenian_source: "Starocjerkovnoslavjanskij (3 gruppy sinkrjetizma)".to_owned(),
            values: mk_vals(&[
                ("qru", "produktivnoje (doma/domu/domoma)"),
                ("ru", "utraczjeno"),
                ("uk", "utraczjeno"),
                ("be", "utraczjeno"),
                ("pl", "utraczjeno"),
                ("cs", "ostatki"),
                ("sh", "utraczjeno"),
                ("bg", "utraczjeno"),
                ("cu", "produktivnoje"),
            ]),
        },
        IsoglossFeature {
            feature: "Otlozznyj padjezz (*-od protiv *-osjo)".to_owned(),
            ruthenian_source: "Praindojevropjejskoje rozliczjenije (doma = otl, domogo = rod)"
                .to_owned(),
            values: mk_vals(&[
                ("qru", "otdjeljnyj muzzskoj i srjednij jed."),
                ("ru", "slilsja s roditjeljnym"),
                ("uk", "slilsja s roditjeljnym"),
                ("be", "slilsja s roditjeljnym"),
                ("pl", "slilsja s roditjeljnym"),
                ("cs", "slilsja s roditjeljnym"),
                ("sh", "slilsja s roditjeljnym"),
                ("bg", "analiticzeskij"),
                ("cu", "slilsja s roditjeljnym"),
            ]),
        },
        IsoglossFeature {
            feature: "Refljeks *tj / *dj".to_owned(),
            ruthenian_source: "Additivnyj rusinskij (tcz/dzz) + knizznyj (szcz/zzd)".to_owned(),
            values: mk_vals(&[
                ("qru", "svjetcza / mjedzza"),
                ("ru", "svjecza / mjezza"),
                ("uk", "svicza / mjezza"),
                ("be", "svjeczka / mjazza"),
                ("pl", "svjeca / mjedza"),
                ("cs", "svice / mjeze"),
                ("sh", "svijecza / mjedza"),
                ("bg", "svjeszcz / mjezzda"),
                ("cu", "sviszcza / mjezzda"),
            ]),
        },
    ];

    let en_lex = &lexicon.en_qru_lexicon;
    let sample_cognate_rows: Vec<PureCognateRow> = lexicon
        .cognate_rows
        .iter()
        .take(120)
        .map(|row| {
            let mut forms = BTreeMap::new();
            for &code in &lang_codes {
                if let Some(w) = row.forms.get(code) {
                    let adapted = if code == "qru" {
                        w.clone()
                    } else {
                        slavic_ortho_to_ruthenian(code, w)
                    };
                    if !adapted.is_empty() {
                        forms.insert(lang_name_to_ruthenian(code).to_owned(), adapted);
                    }
                }
            }
            PureCognateRow {
                concept: translate_en_to_qru(&row.concept, en_lex),
                psl: sanitize_ruthenian_ascii(&row.psl),
                forms,
            }
        })
        .collect();

    let report = DialectometryReport {
        languages: langs_qru,
        cognate_concept_count: lexicon.cognate_rows.len(),
        swadesh_concept_count: swadesh_seen.len(),
        full_distance_matrix: full_dist,
        swadesh_distance_matrix: swadesh_dist,
        neighbor_joining_full: nj_full,
        neighbor_joining_swadesh: nj_swadesh,
        mds_full,
        mds_swadesh,
        isogloss_matrix,
        sample_cognate_rows,
    };
    write_station_json(stations_dir, "dialectometry.json", &report)
}

// ---------------------------------------------------------------------------
// 5. Colexification & §12.4 Synonym Layer Showcase (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct ColexificationPair {
    concept_a: String,
    concept_b: String,
    shared_headwords: Vec<String>,
    weight: usize,
}

/// Slovo i nomjer rozdjela, kak v slovarji.
#[derive(Debug, Serialize, Eq, PartialEq, Ord, PartialOrd)]
struct LayerLink<'a> {
    word: &'a str,
    h: Option<usize>,
    layer: &'static str,
}

impl<'a> From<&'a CompiledEntry> for LayerLink<'a> {
    fn from(e: &'a CompiledEntry) -> Self {
        Self {
            word: &e.word,
            h: e.h,
            layer: short_layer_qru(e.provenance.layer),
        }
    }
}

/// Odin rjad na odino znaczenije. Omonimy nje djeljat sinonimov.
#[derive(Debug, Serialize, Eq, PartialEq, Ord, PartialOrd)]
struct SynonymLayerShowcase<'a> {
    head: LayerLink<'a>,
    candidates: Vec<LayerLink<'a>>,
}

/// Sinonimy iz togo zze oprjedjeljenijego, kak v statji, po slojam §12.4.
fn synonym_layers(lexicon: &CompiledLexicon) -> Vec<SynonymLayerShowcase<'_>> {
    let mut rows = Vec::new();
    for entry in lexicon.entries.values() {
        for sense in &entry.senses {
            let mut peers = sense
                .glosses
                .iter()
                .flat_map(|g| g.split(", "))
                .filter_map(|word| {
                    let section = sense.sections.get(word).copied();
                    lexicon
                        .entries
                        .range((word.to_owned(), String::new(), String::new())..)
                        .take_while(|((w, ..), _)| w == word)
                        .map(|(_, e)| e)
                        .find(|e| e.h == section && e.word != entry.word)
                })
                .collect::<Vec<_>>();
            if peers.is_empty() {
                continue;
            }
            peers.sort_by_cached_key(|e| e.rank_key());
            let candidates = peers.into_iter().map(LayerLink::from).collect::<Vec<_>>();
            let head = LayerLink::from(entry);
            let layers = candidates
                .iter()
                .chain([&head])
                .map(|e| e.layer)
                .collect::<BTreeSet<_>>();
            rows.push((
                Reverse((layers.len(), candidates.len())),
                SynonymLayerShowcase { head, candidates },
            ));
        }
    }
    rows.sort_unstable();
    rows.into_iter().take(80).map(|(_, row)| row).collect()
}

#[derive(Debug, Serialize)]
struct ColexificationReport<'a> {
    total_concepts: usize,
    polysemous_qru_headwords: usize,
    colexification_pairs: Vec<ColexificationPair>,
    synonym_layer_showcase: Vec<SynonymLayerShowcase<'a>>,
}

pub(crate) fn emit_colexification(
    stations_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let mut headword_concepts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (concept, qru_keys) in &lexicon.concept_map {
        // A concept is named by the headword of its leading sense.
        let Some((clean_concept, pos)) =
            concept.strip_suffix(')').and_then(|c| c.rsplit_once(" ("))
        else {
            continue;
        };
        if clean_concept.contains(' ') || clean_concept.len() < 2 {
            continue;
        }
        let Some(qru_concept) = lexicon
            .english_headwords
            .get(&(clean_concept.to_owned(), pos.to_owned()))
            .cloned()
        else {
            continue;
        };
        for (qru_w, _, _) in qru_keys {
            let list = headword_concepts.entry(qru_w.clone()).or_default();
            if list.len() < 12 && !list.iter().any(|c| c == &qru_concept) {
                list.push(qru_concept.clone());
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
                    if let (Some(a), Some(b)) = (concepts.get(i), concepts.get(j))
                        && a != b
                    {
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
        (Reverse(x.weight), &x.concept_a, &x.concept_b).cmp(&(
            Reverse(y.weight),
            &y.concept_a,
            &y.concept_b,
        ))
    });
    pairs.truncate(150);

    let report = ColexificationReport {
        total_concepts: lexicon.concept_map.len(),
        polysemous_qru_headwords: polysemous_count,
        colexification_pairs: pairs,
        synonym_layer_showcase: synonym_layers(lexicon),
    };
    write_station_json(stations_dir, "colexification.json", &report)
}

// ---------------------------------------------------------------------------
// 6. PCFP Comparison (Pure-Ruthenian Cell Labels)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct PcfpComparisonReport {
    ruthenian_12cell: PcfpReport,
    ruthenian_24cell: PcfpReport,
    russian_wiktionary_12cell: Option<PcfpReport>,
    ukrainian_wiktionary_12cell: Option<PcfpReport>,
    polish_wiktionary_12cell: Option<PcfpReport>,
}

fn ruthenianize_pcfp(mut rep: PcfpReport) -> PcfpReport {
    rep.cells = rep.cells.iter().map(|c| translate_cell_name(c)).collect();
    rep.principal_parts = rep
        .principal_parts
        .iter()
        .map(|c| translate_cell_name(c))
        .collect();
    rep.optimal_principal_parts = rep
        .optimal_principal_parts
        .map(|v| v.iter().map(|c| translate_cell_name(c)).collect());
    rep
}

fn emit_pcfp_comparison(
    stations_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let mut qru_nouns: Vec<&str> = lexicon
        .entries
        .values()
        .filter(|e| {
            e.pos == "noun"
                && !e.word.contains(' ')
                && !e.word.starts_with('-')
                && matches!(
                    e.provenance.layer,
                    Layer::Layer1ProtoSlavic
                        | Layer::Layer2DerivationReplay
                        | Layer::Layer3LearnedLoan
                )
        })
        .map(|e| e.word.as_str())
        .take(350)
        .collect();
    if qru_nouns.is_empty() {
        qru_nouns = vec![
            "dom", "konj", "drug", "okno", "polje", "zzena", "kniga", "zjemlja", "nacija",
            "noczj'", "golova", "gorod", "voda", "ljes", "slovo",
        ];
    }

    let tables_12: Vec<ParadigmTable> = qru_nouns
        .iter()
        .map(|w| ruthenian_noun_pcfp_12(w))
        .collect();
    let tables_24: Vec<ParadigmTable> = qru_nouns
        .iter()
        .map(|w| ruthenian_noun_pcfp_24(w))
        .collect();

    let run_lang = |code: &str| -> Option<PcfpReport> {
        lexicon
            .wiktionary_pcfp
            .get(code)
            .filter(|v| !v.is_empty())
            .map(|v| ruthenianize_pcfp(compute_pcfp(v)))
    };

    let report = PcfpComparisonReport {
        ruthenian_12cell: ruthenianize_pcfp(compute_pcfp(&tables_12)),
        ruthenian_24cell: ruthenianize_pcfp(compute_pcfp(&tables_24)),
        russian_wiktionary_12cell: run_lang("ru"),
        ukrainian_wiktionary_12cell: run_lang("uk"),
        polish_wiktionary_12cell: run_lang("pl"),
    };
    write_station_json(stations_dir, "pcfp_comparison.json", &report)
}

// ---------------------------------------------------------------------------
// 7. Word Families (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct WordFamilyEdge {
    derived: String,
    pos: String,
    pos_qru: &'static str,
    layer: String,
    layer_qru: &'static str,
    gloss: String,
}

#[derive(Debug, Serialize)]
struct PureDerivedWord {
    word: String,
    pos_qru: &'static str,
    gloss: String,
    rule: String,
    step: usize,
    source: String,
}

#[derive(Debug, Serialize)]
struct WordFamilyGraph {
    root: String,
    root_pos: String,
    root_pos_qru: &'static str,
    root_gloss: String,
    psl_etymon: Option<String>,
    attested_derived: Vec<WordFamilyEdge>,
    productive_section8_sample: Vec<PureDerivedWord>,
}

fn emit_word_families(stations_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    let en_lex = &lexicon.en_qru_lexicon;
    let mut ranked_roots: Vec<_> = lexicon
        .word_families
        .iter()
        .map(|(root, kids)| (kids.len(), root, kids))
        .collect();
    ranked_roots.sort_by(|a, b| (Reverse(a.0), a.1).cmp(&(Reverse(b.0), b.1)));

    let mut families = Vec::new();
    for (_, root, kids) in ranked_roots.into_iter().take(100) {
        let root_entry = lexicon
            .first(root, "noun")
            .or_else(|| lexicon.first(root, "verb"))
            .or_else(|| lexicon.first(root, "adj"));
        let root_pos = root_entry.map_or("noun", |e| e.pos.as_str()).to_owned();
        let root_gloss = root_entry
            .map(CompiledEntry::first_gloss)
            .unwrap_or_default();
        let psl_etymon = root_entry
            .and_then(|e| e.provenance.source_etymon.as_deref())
            .map(sanitize_etymon_ascii);

        let attested_derived: Vec<WordFamilyEdge> = kids
            .iter()
            .take(40)
            .filter_map(|k| {
                lexicon.entries.get(k).map(|e| WordFamilyEdge {
                    derived: e.word.clone(),
                    pos: e.pos.clone(),
                    pos_qru: pos_to_ruthenian(&e.pos),
                    layer: e.provenance.layer.as_str().to_owned(),
                    layer_qru: layer_to_ruthenian(e.provenance.layer.as_str()),
                    gloss: e.first_gloss(),
                })
            })
            .collect();

        let productive: Vec<PureDerivedWord> = generate_word_family(root, pos_to_ling(&root_pos))
            .into_iter()
            .take(12)
            .map(|d| {
                let p_str = format!("{:?}", d.pos).to_ascii_lowercase();
                PureDerivedWord {
                    gloss: gloss_in_ruthenian(&d.gloss, lexicon),
                    word: d.word,
                    pos_qru: pos_to_ruthenian(&p_str),
                    rule: translate_en_to_qru(&d.rule, en_lex),
                    step: d.step,
                    source: d.source,
                }
            })
            .collect();

        families.push(WordFamilyGraph {
            root: root.clone(),
            root_pos: root_pos.clone(),
            root_pos_qru: pos_to_ruthenian(&root_pos),
            root_gloss,
            psl_etymon,
            attested_derived,
            productive_section8_sample: productive,
        });
    }

    write_station_json(stations_dir, "word_families.json", &families)
}

// ---------------------------------------------------------------------------
// 8. PIE Roots (100% Pure Ruthenian ASCII)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct PieRootShowcase {
    pie_root: String,
    gloss: String,
    pbs_forms: Vec<String>,
    psl_forms: Vec<String>,
    ruthenian_descendants: Vec<String>,
    classical_branch_counts: BTreeMap<String, usize>,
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
        .map(|(_, r)| {
            let mut classical_branch_counts = BTreeMap::new();
            if !r.sanskrit_cognates.is_empty() {
                classical_branch_counts.insert("Sanskrit".to_owned(), r.sanskrit_cognates.len());
            }
            if !r.latin_cognates.is_empty() {
                classical_branch_counts.insert("Latinskij".to_owned(), r.latin_cognates.len());
            }
            if !r.greek_cognates.is_empty() {
                classical_branch_counts
                    .insert("Drjevnjegrjeczeskij".to_owned(), r.greek_cognates.len());
            }
            PieRootShowcase {
                pie_root: sanitize_ruthenian_ascii(&r.pie_root),
                gloss: gloss_in_ruthenian(&r.gloss, lexicon),
                pbs_forms: r
                    .pbs_forms
                    .iter()
                    .map(|s| sanitize_ruthenian_ascii(s))
                    .filter(|s| !s.is_empty())
                    .collect(),
                psl_forms: r
                    .psl_forms
                    .iter()
                    .map(|s| sanitize_ruthenian_ascii(s))
                    .filter(|s| !s.is_empty())
                    .collect(),
                ruthenian_descendants: r.ruthenian_descendants.iter().cloned().collect(),
                classical_branch_counts,
            }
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
// 10. Typology & FST Complexity (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct TypologyStationReport {
    typology: TypologyTable,
    fst_complexity: FstComplexityReport,
}

fn translate_stress_qru(stress: &str) -> String {
    match stress.to_ascii_lowercase().as_str() {
        "fixed" => "fiksirovannoje".to_owned(),
        "mobile" => "podvizznoje".to_owned(),
        "predominantly penultimate" => "prjeimuszczestvjenno prjedposljednjeje".to_owned(),
        "variable" => "pjerjemjennoje".to_owned(),
        "unspecified" => "njeukazano".to_owned(),
        other => sanitize_ruthenian_ascii(other),
    }
}

fn emit_typology(stations_dir: &Path, lexicon: &CompiledLexicon) -> Result<(), CompileError> {
    let mut typology = typology_profile();
    for lang in &mut typology.languages {
        lang.language = lang_name_to_ruthenian(&lang.language).to_owned();
        lang.stress = translate_stress_qru(&lang.stress);
    }

    let mut fst_complexity = analyze_morph_complexity();
    fst_complexity.scope = translate_en_to_qru(&fst_complexity.scope, &lexicon.en_qru_lexicon);

    let report = TypologyStationReport {
        typology,
        fst_complexity,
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
    "ljes",
    "noczj'",
    "noczj",
    "drug",
    "otjec",
    "nacija",
    "universitet",
    "muzeum",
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
    pos_qru: &'static str,
    syllables: &'a [String],
    gloss: String,
    provenance: PureProvenanceOut,
}

fn emit_featured_entries(
    stations_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let mut selected: Vec<&CompiledEntry> = Vec::new();
    let mut seen_words: BTreeSet<&str> = BTreeSet::new();

    for &target in FEATURED_HEADWORDS {
        if selected.len() >= 40 {
            break;
        }
        // Animate nouns are cited with a capital (`Drug`), so the noun is looked
        // up in both spellings before any other part of speech of the word.
        let capitalized: String = {
            let mut chars = target.chars();
            chars
                .next()
                .map(|c| c.to_ascii_uppercase().to_string() + chars.as_str())
                .unwrap_or_default()
        };
        let found = lexicon
            .first(target, "noun")
            .or_else(|| lexicon.first(&capitalized, "noun"))
            .or_else(|| lexicon.first(target, "verb"))
            .or_else(|| lexicon.first(target, "adj"))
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

    let en_lex = &lexicon.en_qru_lexicon;
    let out: Vec<FeaturedEntryOut<'_>> = selected
        .into_iter()
        .map(|e| FeaturedEntryOut {
            word: &e.word,
            pos: &e.pos,
            pos_qru: pos_to_ruthenian(&e.pos),
            syllables: &e.syllables,
            gloss: e.first_gloss(),
            provenance: pure_provenance(&e.provenance, en_lex),
        })
        .collect();

    write_station_json(stations_dir, "featured_entries.json", &out)
}

const MT_LEXICON: &str = "mt_lexicon.json";
const MT_LIMIT_PER_LANG: usize = 8_000;

fn mt_source(raw: &str, lang: EastSlavicLang, pos: Pos) -> Option<String> {
    let src = crate::emit::normalize_source(raw);
    if src.is_empty()
        || !src
            .chars()
            .all(|c| ('\u{0400}'..='\u{052f}').contains(&c) && c.is_alphabetic())
        || (src.chars().nth(1).is_none() && !matches!(pos, Pos::Particle | Pos::Conjunction))
        || is_morph_rule_source(lang, &src)
    {
        return None;
    }
    Some(src)
}

/// A source has exactly one winner across both lookup tables. In particular a
/// lower-ranked exact form must not shadow a higher-ranked inflectable lemma.
pub(crate) fn build_mt_lexicon(lexicon: &CompiledLexicon) -> TransducerLexicon {
    let mut ranked: Vec<_> = lexicon
        .entries
        .values()
        .filter(|e| {
            e.provenance.layer <= Layer::Layer3LearnedLoan
                && !e.word.contains(' ')
                && is_valid_ruthenian_ascii(&e.word)
        })
        .collect();
    ranked.sort_by_cached_key(|e| e.rank_key());
    let mut mt_lex = TransducerLexicon::default();
    let mut languages = [
        ("ru", EastSlavicLang::Ru, BTreeSet::new()),
        ("uk", EastSlavicLang::Uk, BTreeSet::new()),
    ];
    for entry in ranked {
        if languages
            .iter()
            .all(|(_, _, seen)| seen.len() >= MT_LIMIT_PER_LANG)
        {
            break;
        }
        let pos = match entry.pos.as_str() {
            "adjective" => Pos::Adjective,
            code => pos_to_ling(code),
        };
        let lemma = match pos {
            Pos::Noun | Pos::Verb | Pos::Adjective => true,
            Pos::Adverb | Pos::Conjunction | Pos::Particle | Pos::Preposition => false,
            Pos::Pronoun | Pos::Numeral | Pos::Other => continue,
        };
        let trace = entry
            .provenance
            .source_etymon
            .as_deref()
            .filter(|s| entry.provenance.layer == Layer::Layer1ProtoSlavic && s.starts_with('*'))
            .map(|s| derive_psl(s.split_once('#').map_or(s, |(proto, _)| proto)));
        for (code, lang, seen) in &mut languages {
            let projected = trace.as_ref().map(|trace| match lang {
                EastSlavicLang::Ru => project_trace_to_russian(trace),
                EastSlavicLang::Uk => project_trace_to_ukrainian(trace, pos == Pos::Verb),
            });
            let attested = entry
                .provenance
                .attested_sources
                .get(*code)
                .into_iter()
                .flatten();
            for raw in attested.chain(projected.iter()) {
                if seen.len() >= MT_LIMIT_PER_LANG {
                    break;
                }
                let Some(src) = mt_source(raw, *lang, pos) else {
                    continue;
                };
                if !seen.insert(src.clone()) {
                    continue;
                }
                if lemma {
                    mt_lex.insert_lemma(*lang, &src, &entry.word, pos);
                } else {
                    mt_lex.insert_form(*lang, &src, &entry.word);
                }
            }
        }
    }
    mt_lex
}

#[derive(Debug, Serialize)]
struct BasisCoveragePoint {
    top_roots: usize,
    entries_covered: usize,
    pct: f64,
}

#[derive(Debug, Serialize)]
struct EmpiricalRootSummary {
    root: String,
    pos: String,
    pos_qru: &'static str,
    layer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_etymon: Option<String>,
    family_size: usize,
    attested_sample: Vec<String>,
    rule_sample: Vec<String>,
}

#[derive(Debug, Serialize)]
struct KornjeslovBasisReport {
    total_entries: usize,
    irreducible_roots: usize,
    derived_entries: usize,
    roots_by_layer: BTreeMap<String, usize>,
    coverage_curve: Vec<BasisCoveragePoint>,
    top_roots: Vec<EmpiricalRootSummary>,
}

struct BasisEntry {
    word: String,
    pos: String,
    layer: String,
    source_etymon: Option<String>,
    word_family_root: Option<String>,
    doublet_of: Option<String>,
    rank: (u8, usize),
}

fn layer_sort_rank(layer: &str) -> u8 {
    match layer {
        "S1" => 0,
        "S1a" => 1,
        "S2" => 2,
        "S2m" => 3,
        "S3" => 4,
        "S4f" => 5,
        "S4o" => 6,
        "S5v" => 7,
        _ => 8,
    }
}

fn pos_basis_rank(pos: &str) -> u8 {
    match pos {
        "noun" => 0,
        "verb" => 1,
        "adj" => 2,
        "adv" => 3,
        "num" => 4,
        "pron" => 5,
        _ => 6,
    }
}

fn pick_basis_rep<'a>(
    by_word_low: &BTreeMap<String, Vec<&'a BasisEntry>>,
    root_low: &str,
    members: &[&'a BasisEntry],
) -> Option<&'a BasisEntry> {
    let cmp_entries = |a: &&BasisEntry, b: &&BasisEntry| {
        let a_exact = !a.word.eq_ignore_ascii_case(root_low);
        let b_exact = !b.word.eq_ignore_ascii_case(root_low);
        let au = a.word.chars().next().is_some_and(char::is_uppercase);
        let bu = b.word.chars().next().is_some_and(char::is_uppercase);
        (a.rank.0, a_exact, pos_basis_rank(&a.pos), au, a.rank.1, a.word.as_str()).cmp(&(
            b.rank.0,
            b_exact,
            pos_basis_rank(&b.pos),
            bu,
            b.rank.1,
            b.word.as_str(),
        ))
    };
    let exact_best = by_word_low
        .get(root_low)
        .and_then(|list| list.iter().copied().min_by(cmp_entries));
    let member_best = members.iter().copied().min_by(cmp_entries);
    match (exact_best, member_best) {
        (Some(a), Some(b)) => Some(if cmp_entries(&a, &b).is_le() { a } else { b }),
        (a, b) => a.or(b),
    }
}

fn build_kornjeslov_basis_report(entries: &[BasisEntry]) -> KornjeslovBasisReport {
    // Collect S1 Proto-Slavic root inventory (4+ letters) for conservative
    // morphological segmentation fallback on unlinked Slavic entries.
    let known_s1_roots: BTreeSet<String> = entries
        .iter()
        .filter(|e| e.layer == "S1")
        .map(|e| e.word.trim_end_matches('\'').to_ascii_lowercase())
        .filter(|w| w.len() >= 4 && !w.contains(' ') && !w.contains('-'))
        .collect();

    // Map lowercase headword -> parent root pointer (word_family_root, doublet_of,
    // or morphological segmentation onto a known S1 root).
    let mut parent_of: BTreeMap<String, String> = BTreeMap::new();
    for entry in entries {
        let low = entry.word.to_ascii_lowercase();
        let parent = entry
            .word_family_root
            .as_deref()
            .or(entry.doublet_of.as_deref())
            .map(str::to_ascii_lowercase)
            .filter(|p| !p.is_empty() && p != &low && !p.ends_with('-') && !p.starts_with('-'));
        if let Some(p) = parent {
            parent_of.entry(low).or_insert(p);
        }
    }
    for entry in entries {
        let low = entry.word.to_ascii_lowercase();
        let bare = low.trim_end_matches('\'');
        let is_slavic_unlinked = matches!(entry.layer.as_str(), "S2" | "S2m" | "S5v" | "S5o");
        if !is_slavic_unlinked
            || parent_of.contains_key(&low)
            || known_s1_roots.contains(bare)
            || bare.len() < 5
            || bare.contains(' ')
            || bare.contains('-')
        {
            continue;
        }
        if let Some(seg) = segment_slavic_word(bare, &known_s1_roots)
            && (!seg.prefix.is_empty() || !seg.suffix.is_empty())
            && seg.root.len() >= 4
            && seg.root != bare
        {
            parent_of.entry(low).or_insert(seg.root);
        }
    }

    let resolve_root = |word: &str| -> String {
        let mut cur = word.to_ascii_lowercase();
        let mut seen = BTreeSet::new();
        while seen.insert(cur.clone()) {
            if let Some(next) = parent_of.get(&cur) {
                cur = next.clone();
            } else {
                break;
            }
        }
        cur
    };

    // Index representative entries by lowercase headword for deterministic lookup.
    let mut by_word_low: BTreeMap<String, Vec<&BasisEntry>> = BTreeMap::new();
    for entry in entries {
        by_word_low
            .entry(entry.word.to_ascii_lowercase())
            .or_default()
            .push(entry);
    }

    let mut groups: BTreeMap<String, Vec<&BasisEntry>> = BTreeMap::new();
    for entry in entries {
        let root = resolve_root(&entry.word);
        groups.entry(root).or_default().push(entry);
    }

    let total_entries = entries.len();
    let irreducible_roots = groups.len();
    let derived_entries = total_entries.saturating_sub(irreducible_roots);

    let mut roots_by_layer: BTreeMap<String, usize> = BTreeMap::new();
    let mut ranked: Vec<(usize, String, Vec<&BasisEntry>)> = Vec::with_capacity(groups.len());
    for (root, members) in groups {
        if let Some(r) = pick_basis_rep(&by_word_low, &root, &members) {
            *roots_by_layer.entry(r.layer.clone()).or_default() += 1;
        }
        ranked.push((members.len(), root, members));
    }
    ranked.sort_by(|a, b| (Reverse(a.0), &a.1).cmp(&(Reverse(b.0), &b.1)));

    let mut coverage_curve = Vec::new();
    for limit in [100usize, 500, 2_000] {
        let covered: usize = ranked.iter().take(limit).map(|(n, _, _)| *n).sum();
        let pct = if total_entries == 0 {
            0.0
        } else {
            ((covered as f64 / total_entries as f64) * 10_000.0).round() / 100.0
        };
        coverage_curve.push(BasisCoveragePoint {
            top_roots: limit.min(irreducible_roots),
            entries_covered: covered,
            pct,
        });
    }

    let mut top_roots = Vec::new();
    for (family_size, root_low, members) in ranked {
        if root_low.starts_with('-') || root_low.ends_with('-') || root_low.len() < 2 {
            continue;
        }
        let rep = pick_basis_rep(&by_word_low, &root_low, &members);
        let display_root = rep.map_or(root_low.as_str(), |e| e.word.as_str()).to_owned();
        if display_root.starts_with('-') || display_root.ends_with('-') {
            continue;
        }
        let pos = rep.map_or("noun", |e| e.pos.as_str()).to_owned();
        let layer = rep.map_or_else(|| "S5o".to_owned(), |e| e.layer.clone());
        let source_etymon = rep
            .and_then(|e| e.source_etymon.as_deref())
            .map(sanitize_etymon_ascii)
            .filter(|s| !s.is_empty());

        let mut attested_sample = Vec::new();
        let mut seen_w = BTreeSet::new();
        let mut sorted_members = members;
        sorted_members.sort_by(|a, b| (a.rank, &a.word).cmp(&(b.rank, &b.word)));
        for e in sorted_members {
            if e.word.eq_ignore_ascii_case(&display_root) {
                continue;
            }
            if seen_w.insert(e.word.clone()) {
                attested_sample.push(e.word.clone());
                if attested_sample.len() >= 12 {
                    break;
                }
            }
        }
        if attested_sample.is_empty() {
            continue;
        }
        let rule_sample: Vec<String> = generate_word_family(&display_root, pos_to_ling(&pos))
            .into_iter()
            .take(8)
            .map(|d| d.word)
            .collect();

        top_roots.push(EmpiricalRootSummary {
            root: display_root,
            pos_qru: pos_to_ruthenian(&pos),
            pos,
            layer,
            source_etymon,
            family_size,
            attested_sample,
            rule_sample,
        });
        if top_roots.len() >= 100 {
            break;
        }
    }

    KornjeslovBasisReport {
        total_entries,
        irreducible_roots,
        derived_entries,
        roots_by_layer,
        coverage_curve,
        top_roots,
    }
}

fn emit_kornjeslov_basis(
    stations_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let basis_entries: Vec<BasisEntry> = lexicon
        .entries
        .values()
        .map(|e| {
            let layer = short_layer_qru(e.provenance.layer).to_owned();
            BasisEntry {
                word: e.word.clone(),
                pos: e.pos.clone(),
                rank: (layer_sort_rank(&layer), e.word.len()),
                layer,
                source_etymon: e.provenance.source_etymon.clone(),
                word_family_root: e.word_family_root.clone(),
                doublet_of: e.provenance.doublet_of.clone(),
            }
        })
        .collect();
    let report = build_kornjeslov_basis_report(&basis_entries);
    write_station_json(stations_dir, "kornjeslov_basis.json", &report)
}

#[derive(Deserialize)]
struct EmittedProvenanceSlim {
    #[serde(default)]
    layer: String,
    #[serde(default)]
    source_etymon: Option<String>,
    #[serde(default)]
    doublet_of: Option<String>,
}

#[derive(Deserialize)]
struct EmittedEntrySlim {
    word: String,
    pos: String,
    #[serde(default)]
    word_family_root: Option<String>,
    provenance: EmittedProvenanceSlim,
}

/// Recompute `stations/kornjeslov_basis.json` directly from already-emitted
/// `site-data/entries/*.json` shards without re-parsing multi-GB raw dumps.
pub fn emit_kornjeslov_basis_from_site_data(site_data_dir: &Path) -> Result<usize, CompileError> {
    let entries_dir = site_data_dir.join("entries");
    let mut shard_paths = Vec::new();
    let rd = fs::read_dir(&entries_dir).map_err(|source| CompileError::Io {
        path: entries_dir.display().to_string(),
        source,
    })?;
    for item in rd {
        let item = item.map_err(|source| CompileError::Io {
            path: entries_dir.display().to_string(),
            source,
        })?;
        let p = item.path();
        if p.extension().and_then(|s| s.to_str()) == Some("json")
            && p.file_name().and_then(|s| s.to_str()) != Some("manifest.json")
        {
            shard_paths.push(p);
        }
    }
    shard_paths.sort();

    let mut basis_entries = Vec::new();
    for path in shard_paths {
        let raw = fs::read_to_string(&path).map_err(|source| CompileError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let rows: Vec<EmittedEntrySlim> =
            serde_json::from_str(&raw).map_err(|source| CompileError::Serialize {
                path: path.display().to_string(),
                source,
            })?;
        for r in rows {
            let layer = if r.provenance.layer.is_empty() {
                "S5o".to_owned()
            } else {
                r.provenance.layer
            };
            basis_entries.push(BasisEntry {
                rank: (layer_sort_rank(&layer), r.word.len()),
                word: r.word,
                pos: r.pos,
                layer,
                source_etymon: r.provenance.source_etymon,
                word_family_root: r.word_family_root,
                doublet_of: r.provenance.doublet_of,
            });
        }
    }

    let report = build_kornjeslov_basis_report(&basis_entries);
    let roots = report.irreducible_roots;
    write_station_json(
        &site_data_dir.join("stations"),
        "kornjeslov_basis.json",
        &report,
    )?;
    Ok(roots)
}

/// Emit station datasets and offline analyses.
pub fn emit_all_stations(
    site_data_dir: &Path,
    bibles_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let stations_dir = site_data_dir.join("stations");
    let mt_lex = build_mt_lexicon(lexicon);
    write_station_json(&stations_dir, MT_LEXICON, &mt_lex)?;
    emit_bible_and_corpus_stations(bibles_dir, site_data_dir, &stations_dir, &mt_lex)?;
    emit_dialectometry(&stations_dir, lexicon)?;
    emit_colexification(&stations_dir, lexicon)?;
    emit_pcfp_comparison(&stations_dir, lexicon)?;
    emit_pie_roots(&stations_dir, lexicon)?;
    emit_typology(&stations_dir, lexicon)?;
    emit_featured_entries(&stations_dir, lexicon)?;
    emit_kornjeslov_basis(&stations_dir, lexicon)?;

    // Analyses no page reads are kept beside the site data, not shipped in it.
    let analysis_dir = site_data_dir
        .parent()
        .unwrap_or(site_data_dir)
        .join("analysis");
    emit_commuting_square(&analysis_dir, lexicon)?;
    emit_word_families(&analysis_dir, lexicon)?;
    emit_phoneme_census(&analysis_dir, lexicon)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mt_normalizes_before_protecting_grammar_even_for_conflicting_pos() {
        use EastSlavicLang::{Ru, Uk};
        for (lang, src) in [(Ru, "Е́СТЬ"), (Uk, "вони"), (Ru, "него"), (Uk, "для")]
        {
            assert_eq!(mt_source(src, lang, Pos::Noun), None);
        }
        assert_eq!(
            mt_source(" Се́рдце ", Ru, Pos::Noun).as_deref(),
            Some("сердце")
        );
        assert_eq!(mt_source("і", Uk, Pos::Conjunction).as_deref(), Some("і"));
        for bad in ["", "і", "дві мови", "miсто"] {
            assert_eq!(mt_source(bad, Uk, Pos::Noun), None);
        }
    }

    #[test]
    fn bible_corpus_index_is_deterministic_capped_and_pure_ruthenian() {
        let base =
            std::env::temp_dir().join(format!("slovnik_corpus_idx_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let bibles_dir = base.join("bibles");
        let empty_bibles = base.join("empty_bibles");
        let out_a = base.join("site_a");
        let out_b = base.join("site_b");
        let out_empty = base.join("site_empty");
        fs::create_dir_all(&bibles_dir).unwrap();
        fs::create_dir_all(&empty_bibles).unwrap();

        fs::write(
            bibles_dir.join("biblija_ru.txt"),
            concat!(
                "== Бытие ==\n",
                "=== 1 ===\n",
                "1 В начале сотворил Бог небо и землю.\n",
                "2 Свет и лес над водою.\n",
                "3 Свет воссиял первый раз.\n",
                "4 Свет второй раз.\n",
                "5 Свет третий раз.\n",
                "6 Свет четвертый раз.\n",
                "7 Свет пятый раз.\n",
                "8 Свет шестой раз.\n",
                "9 Свет седьмой раз.\n",
                "== Псалтирь ==\n",
                "=== 22 ===\n",
                "1 Господь — Пастырь мой.\n",
                "== От Матфея святое благовествование ==\n",
                "=== 5 ===\n",
                "3 Блаженны нищие духом.\n",
                "== От Иоанна святое благовествование ==\n",
                "=== 1 ===\n",
                "1 В начале было Слово.\n",
            ),
        )
        .unwrap();

        let mut mt_lex = TransducerLexicon::default();
        mt_lex.insert_lemma(EastSlavicLang::Ru, "бог", "Bog", Pos::Noun);
        mt_lex.insert_lemma(EastSlavicLang::Ru, "лес", "ljes", Pos::Noun);
        mt_lex.insert_lemma(EastSlavicLang::Ru, "слово", "slovo", Pos::Noun);

        emit_bible_and_corpus_stations(&bibles_dir, &out_a, &out_a.join("stations"), &mt_lex)
            .unwrap();
        emit_bible_and_corpus_stations(&bibles_dir, &out_b, &out_b.join("stations"), &mt_lex)
            .unwrap();

        let manifest_a = fs::read(out_a.join("corpus/manifest.json")).unwrap();
        let manifest_b = fs::read(out_b.join("corpus/manifest.json")).unwrap();
        assert_eq!(manifest_a, manifest_b);

        let manifest: serde_json::Value = serde_json::from_slice(&manifest_a).unwrap();
        assert_eq!(manifest["max_depth"], 2);
        assert_eq!(manifest["verses"], 12);
        let shards = manifest["shards"].as_object().unwrap();
        let total_shard_words: usize = shards
            .values()
            .map(|v| usize::try_from(v.as_u64().unwrap()).unwrap())
            .sum();
        assert_eq!(
            manifest["words"].as_u64().unwrap(),
            total_shard_words as u64
        );

        let mut violations = Vec::new();
        crate::qru_site::audit_pure_ruthenian_json_value(
            &manifest,
            "corpus/manifest.json",
            &mut violations,
        );
        for key in shards.keys() {
            let rel = format!("corpus/idx/{key}.json");
            let bytes_a = fs::read(out_a.join(&rel)).unwrap();
            let bytes_b = fs::read(out_b.join(&rel)).unwrap();
            assert_eq!(bytes_a, bytes_b, "non-deterministic shard {rel}");
            let shard_val: serde_json::Value = serde_json::from_slice(&bytes_a).unwrap();
            crate::qru_site::audit_pure_ruthenian_json_value(&shard_val, &rel, &mut violations);
        }
        assert!(
            violations.is_empty(),
            "purity violations in corpus index: {violations:?}"
        );

        let bo: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/bo.json")).unwrap()).unwrap();
        assert_eq!(bo["bog"][0][0], "Byt. 1:1");

        let lj: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/lj.json")).unwrap()).unwrap();
        assert_eq!(lj["ljes"][0][0], "Byt. 1:2");

        let pa: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/pa.json")).unwrap()).unwrap();
        assert_eq!(pa["pastyrj"][0][0], "Ps. 22:1");

        let du: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/du.json")).unwrap()).unwrap();
        assert_eq!(du["duhom"][0][0], "Mf. 5:3");

        let sl: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/sl.json")).unwrap()).unwrap();
        assert_eq!(sl["slovo"][0][0], "In. 1:1");

        let sv: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/sv.json")).unwrap()).unwrap();
        assert_eq!(sv["svjet"].as_array().unwrap().len(), 6);

        // Missing biblija_ru.txt must still emit a valid empty manifest.
        emit_bible_and_corpus_stations(
            &empty_bibles,
            &out_empty,
            &out_empty.join("stations"),
            &mt_lex,
        )
        .unwrap();
        let empty_manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(out_empty.join("corpus/manifest.json")).unwrap())
                .unwrap();
        assert_eq!(empty_manifest["max_depth"], 2);
        assert_eq!(empty_manifest["verses"], 0);
        assert_eq!(empty_manifest["words"], 0);
        assert!(empty_manifest["shards"].as_object().unwrap().is_empty());

        let _ = fs::remove_dir_all(&base);
    }
}
