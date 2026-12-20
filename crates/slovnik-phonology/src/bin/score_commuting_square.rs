//! Commuting-square evaluator over the full Wiktionary Proto-Slavic dump
//! (`~/.cache/slovnik-dumps/ProtoSlavic.jsonl`).
//!
//! Runs `slovnik_phonology::derive_psl` on every entry, projects the derived
//! Ruthenian form to Russian and Ukrainian, measures exact and edit-distance ≤ 1
//! agreement against attested descendants (both across all entries and on the
//! RU+UK+PL commuting-square subset), categorizes failure modes, and emits a
//! structured JSON + summary report.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use slovnik_phonology::{
    derive_psl, is_valid_ruthenian_ascii, levenshtein_chars, normalize_cyrillic_for_compare,
    project_to_polish_approx, project_to_russian, project_trace_to_russian,
    project_trace_to_ukrainian,
};

#[derive(Deserialize)]
struct Entry {
    word: String,
    #[serde(default)]
    pos: String,
    #[serde(default)]
    descendants: Vec<DescNode>,
}

#[derive(Deserialize)]
struct DescNode {
    #[serde(default)]
    lang_code: String,
    #[serde(default)]
    word: Option<String>,
    #[serde(default)]
    descendants: Vec<DescNode>,
}

fn collect_descendants(
    nodes: &[DescNode],
    langs_present: &mut BTreeSet<String>,
    words_by_lang: &mut BTreeMap<String, Vec<String>>,
) {
    for node in nodes {
        if !node.lang_code.is_empty() {
            langs_present.insert(node.lang_code.clone());
            if let Some(ref w) = node.word {
                let norm = normalize_cyrillic_for_compare(w);
                if !norm.is_empty() {
                    words_by_lang
                        .entry(node.lang_code.clone())
                        .or_default()
                        .push(norm);
                }
            }
        }
        collect_descendants(&node.descendants, langs_present, words_by_lang);
    }
}

/// Candidate Russian forms for POS-aware adjective citation comparison.
/// Proto-Slavic dictionaries cite the short indefinite form (`*soldъkъ`, `*zъlъ`),
/// while Russian dictionaries cite the definite long form (`*soldъkъjь` -> `солодкий`,
/// `*zъlъjь` -> `злой`), where Havlík's law drops the medial jer!
fn russian_candidates(proto_word: &str, base_ru: &str, pos: &str) -> Vec<String> {
    let mut cands = vec![base_ru.to_owned()];
    if pos == "adj" {
        if proto_word.ends_with('ъ') || proto_word.ends_with('ь') {
            let def_trace = derive_psl(&format!("{proto_word}jь"));
            let def_ru = project_trace_to_russian(&def_trace);
            if !def_ru.is_empty() {
                cands.push(def_ru.clone());
                if let Some(stem) = def_ru.strip_suffix("ый") {
                    cands.push(format!("{stem}ой"));
                    if stem.ends_with(['к', 'г', 'х', 'ч', 'ш', 'ж', 'щ']) {
                        cands.push(format!("{stem}ий"));
                    }
                }
            }
        }
        if let Some(stem) = base_ru.strip_suffix('ь') {
            cands.push(format!("{stem}ий"));
            cands.push(format!("{stem}ний"));
        } else if base_ru.ends_with(['к', 'г', 'х', 'ч', 'ш', 'ж', 'щ']) {
            cands.push(format!("{base_ru}ий"));
            cands.push(format!("{base_ru}ой"));
        } else {
            cands.push(format!("{base_ru}ый"));
            cands.push(format!("{base_ru}ой"));
            cands.push(format!("{base_ru}ий"));
        }
    }
    cands
}

fn ukrainian_candidates(proto_word: &str, base_uk: &str, pos: &str) -> Vec<String> {
    let mut cands = vec![base_uk.to_owned()];
    if pos == "adj" {
        if proto_word.ends_with('ъ') || proto_word.ends_with('ь') {
            let def_trace = derive_psl(&format!("{proto_word}jь"));
            let def_uk = project_trace_to_ukrainian(&def_trace, false);
            if !def_uk.is_empty() {
                cands.push(def_uk);
            }
        }
        if let Some(stem) = base_uk.strip_suffix('ь') {
            cands.push(format!("{stem}ій"));
            cands.push(format!("{stem}ий"));
        } else {
            cands.push(format!("{base_uk}ий"));
            cands.push(format!("{base_uk}ій"));
        }
    }
    cands
}

fn best_distance(candidates: &[String], attested: &[String]) -> (usize, String, String) {
    let mut best = usize::MAX;
    let mut best_pred = candidates.first().cloned().unwrap_or_default();
    let mut best_att = attested.first().cloned().unwrap_or_default();

    for pred in candidates {
        for att in attested {
            let d = levenshtein_chars(pred, att);
            if d < best {
                best = d;
                best_pred = pred.clone();
                best_att = att.clone();
                if best == 0 {
                    return (0, best_pred, best_att);
                }
            }
        }
    }
    (best, best_pred, best_att)
}

fn classify_failure(psl: &str, pos: &str, pred: &str, att: &str, dist: usize) -> &'static str {
    if psl.starts_with('-') || psl.ends_with('-') || psl.contains(' ') || psl.contains('(') {
        return "affix_or_multiword";
    }
    if pos == "adj" && (att.ends_with("ый") || att.ends_with("ой") || att.ends_with("ий")) {
        return "adj_long_form_or_stem";
    }
    if pos == "verb" && (att.ends_with("ся") || att.ends_with("ти") || att.ends_with("ть")) {
        if att.ends_with("ся") {
            return "verb_reflexive_or_suffix";
        }
        return "verb_stem_or_infinitive";
    }
    if (psl.starts_with("or") || psl.starts_with("ol"))
        && (att.starts_with("ра") || att.starts_with("ла"))
    {
        return "init_or_ol_acute_ra_la";
    }
    if (pred.ends_with('ь') && !att.ends_with('ь'))
        || (!pred.ends_with('ь') && att.ends_with('ь'))
    {
        return "final_soft_sign_diff";
    }
    if pred.contains('ь') != att.contains('ь') {
        return "medial_soft_sign_diff";
    }
    if (psl.contains('ъ') || psl.contains('ь'))
        && pred.chars().count().abs_diff(att.chars().count()) >= 1
        && dist <= 2
    {
        return "jer_or_fleeting_vowel";
    }
    if psl.contains("or") || psl.contains("ol") || psl.contains("er") || psl.contains("el") {
        return "pleophony_or_ocs_doublet";
    }
    if dist >= 3 {
        return "morphological_replacement_or_suffixation";
    }
    "other_phonological_drift"
}

#[derive(Default, Serialize)]
struct SplitMetrics {
    entries: usize,
    ru_with_words: usize,
    ru_exact_strict: usize,
    ru_exact_pos_aware: usize,
    ru_ed1_pos_aware: usize,
    ru_plain_exact_pos_aware: usize,
    uk_with_words: usize,
    uk_exact_pos_aware: usize,
    uk_ed1_pos_aware: usize,
    pl_with_words: usize,
    pl_ed2_approx: usize,
}

#[derive(Serialize)]
struct FailureExample {
    psl: String,
    pos: String,
    ruthenian: String,
    pred_ru: String,
    attested_ru: String,
    dist: usize,
    category: String,
}

#[derive(Serialize)]
struct Report {
    dump_path: String,
    total_entries: usize,
    valid_ruthenian_ascii_count: usize,
    invalid_ruthenian_ascii_samples: Vec<(String, String)>,
    ru_uk_pl_nodes_count: usize,
    ru_uk_pl_nonempty_count: usize,
    all_entries: SplitMetrics,
    ru_uk_pl_subset: SplitMetrics,
    top_ru_failure_categories: BTreeMap<String, usize>,
    failure_samples_by_category: BTreeMap<String, Vec<FailureExample>>,
}

struct ProjectedEntry<'a> {
    proto_word: &'a str,
    pos: &'a str,
    ru_plain: &'a str,
    ru_yat: &'a str,
    uk_yat: &'a str,
    pl_approx: &'a str,
}

fn update_metrics(
    m: &mut SplitMetrics,
    proj: &ProjectedEntry<'_>,
    words_by_lang: &BTreeMap<String, Vec<String>>,
) {
    m.entries += 1;

    if let Some(ru_words) = words_by_lang.get("ru")
        && !ru_words.is_empty()
    {
        m.ru_with_words += 1;
        let (d_strict, _, _) = best_distance(&[proj.ru_yat.to_owned()], ru_words);
        if d_strict == 0 {
            m.ru_exact_strict += 1;
        }
        let cands = russian_candidates(proj.proto_word, proj.ru_yat, proj.pos);
        let (d_pos, _, _) = best_distance(&cands, ru_words);
        if d_pos == 0 {
            m.ru_exact_pos_aware += 1;
        }
        if d_pos <= 1 {
            m.ru_ed1_pos_aware += 1;
        }
        let plain_cands = russian_candidates(proj.proto_word, proj.ru_plain, proj.pos);
        let (d_plain, _, _) = best_distance(&plain_cands, ru_words);
        if d_plain == 0 {
            m.ru_plain_exact_pos_aware += 1;
        }
    }

    if let Some(uk_words) = words_by_lang.get("uk")
        && !uk_words.is_empty()
    {
        m.uk_with_words += 1;
        let cands = ukrainian_candidates(proj.proto_word, proj.uk_yat, proj.pos);
        let (d_uk, _, _) = best_distance(&cands, uk_words);
        if d_uk == 0 {
            m.uk_exact_pos_aware += 1;
        }
        if d_uk <= 1 {
            m.uk_ed1_pos_aware += 1;
        }
    }

    if let Some(pl_words) = words_by_lang.get("pl")
        && !pl_words.is_empty()
    {
        m.pl_with_words += 1;
        let (d_pl, _, _) = best_distance(&[proj.pl_approx.to_owned()], pl_words);
        if d_pl <= 2 {
            m.pl_ed2_approx += 1;
        }
    }
}

fn main() {
    let default_path = env::var("HOME")
        .map(|h| PathBuf::from(h).join(".cache/slovnik-dumps/ProtoSlavic.jsonl"))
        .unwrap_or_else(|_| PathBuf::from("ProtoSlavic.jsonl"));

    let path = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or(default_path);

    let file = match File::open(&path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("failed to open {}: {e}", path.display());
            std::process::exit(1);
        }
    };

    let reader = BufReader::new(file);
    let mut total_entries = 0usize;
    let mut valid_ruthenian_ascii_count = 0usize;
    let mut invalid_samples = Vec::new();
    let mut ru_uk_pl_nodes_count = 0usize;
    let mut ru_uk_pl_nonempty_count = 0usize;

    let mut all_metrics = SplitMetrics::default();
    let mut subset_metrics = SplitMetrics::default();
    let mut failure_cats: BTreeMap<String, usize> = BTreeMap::new();
    let mut failure_samples: BTreeMap<String, Vec<FailureExample>> = BTreeMap::new();

    for line_res in reader.lines() {
        let Ok(line) = line_res else { continue };
        let Ok(entry) = serde_json::from_str::<Entry>(&line) else {
            continue;
        };
        total_entries += 1;

        let trace = derive_psl(&entry.word);
        if is_valid_ruthenian_ascii(&trace.output) {
            valid_ruthenian_ascii_count += 1;
        } else if invalid_samples.len() < 10 {
            invalid_samples.push((entry.word.clone(), trace.output.clone()));
        }

        let mut langs_present = BTreeSet::new();
        let mut words_by_lang = BTreeMap::new();
        collect_descendants(&entry.descendants, &mut langs_present, &mut words_by_lang);

        let has_ru_uk_pl_nodes = langs_present.contains("ru")
            && langs_present.contains("uk")
            && langs_present.contains("pl");
        let has_ru_uk_pl_nonempty = words_by_lang.get("ru").is_some_and(|v| !v.is_empty())
            && words_by_lang.get("uk").is_some_and(|v| !v.is_empty())
            && words_by_lang.get("pl").is_some_and(|v| !v.is_empty());

        if has_ru_uk_pl_nodes {
            ru_uk_pl_nodes_count += 1;
        }
        if has_ru_uk_pl_nonempty {
            ru_uk_pl_nonempty_count += 1;
        }

        let ru_plain = project_to_russian(&trace.output);
        let ru_yat = project_trace_to_russian(&trace);
        let uk_yat = project_trace_to_ukrainian(&trace, entry.pos == "verb");
        let pl_approx = project_to_polish_approx(&trace.output);

        let proj = ProjectedEntry {
            proto_word: &entry.word,
            pos: &entry.pos,
            ru_plain: &ru_plain,
            ru_yat: &ru_yat,
            uk_yat: &uk_yat,
            pl_approx: &pl_approx,
        };
        update_metrics(&mut all_metrics, &proj, &words_by_lang);
        if has_ru_uk_pl_nonempty {
            update_metrics(&mut subset_metrics, &proj, &words_by_lang);
        }

        if let Some(ru_words) = words_by_lang.get("ru")
            && !ru_words.is_empty()
        {
            let cands = russian_candidates(&entry.word, &ru_yat, &entry.pos);
            let (dist, best_pred, best_att) = best_distance(&cands, ru_words);
            if dist > 0 {
                let cat = classify_failure(&trace.normalized, &entry.pos, &best_pred, &best_att, dist);
                *failure_cats.entry(cat.to_owned()).or_insert(0) += 1;
                let samples = failure_samples.entry(cat.to_owned()).or_default();
                if samples.len() < 8 {
                    samples.push(FailureExample {
                        psl: entry.word.clone(),
                        pos: entry.pos.clone(),
                        ruthenian: trace.output.clone(),
                        pred_ru: best_pred,
                        attested_ru: best_att,
                        dist,
                        category: cat.to_owned(),
                    });
                }
            }
        }
    }

    let report = Report {
        dump_path: path.display().to_string(),
        total_entries,
        valid_ruthenian_ascii_count,
        invalid_ruthenian_ascii_samples: invalid_samples,
        ru_uk_pl_nodes_count,
        ru_uk_pl_nonempty_count,
        all_entries: all_metrics,
        ru_uk_pl_subset: subset_metrics,
        top_ru_failure_categories: failure_cats,
        failure_samples_by_category: failure_samples,
    };

    let pct = |num: usize, den: usize| -> f64 {
        if den == 0 {
            0.0
        } else {
            (num as f64) * 100.0 / (den as f64)
        }
    };

    println!("=== Commuting-Square Summary ===");
    println!("Total PSl entries:            {}", report.total_entries);
    println!(
        "Valid Ruthenian ASCII:        {}/{} ({:.2}%)",
        report.valid_ruthenian_ascii_count,
        report.total_entries,
        pct(report.valid_ruthenian_ascii_count, report.total_entries)
    );
    println!(
        "RU+UK+PL descendant nodes:    {} (non-empty words in all 3: {})",
        report.ru_uk_pl_nodes_count, report.ru_uk_pl_nonempty_count
    );
    println!(
        "ALL entries -> RU (n={}):     strict exact={} ({:.1}%), POS-aware exact={} ({:.1}%), ED<=1={} ({:.1}%), plain-no-yat exact={} ({:.1}%)",
        report.all_entries.ru_with_words,
        report.all_entries.ru_exact_strict,
        pct(report.all_entries.ru_exact_strict, report.all_entries.ru_with_words),
        report.all_entries.ru_exact_pos_aware,
        pct(report.all_entries.ru_exact_pos_aware, report.all_entries.ru_with_words),
        report.all_entries.ru_ed1_pos_aware,
        pct(report.all_entries.ru_ed1_pos_aware, report.all_entries.ru_with_words),
        report.all_entries.ru_plain_exact_pos_aware,
        pct(report.all_entries.ru_plain_exact_pos_aware, report.all_entries.ru_with_words),
    );
    println!(
        "ALL entries -> UK (n={}):     POS-aware exact={} ({:.1}%), ED<=1={} ({:.1}%)",
        report.all_entries.uk_with_words,
        report.all_entries.uk_exact_pos_aware,
        pct(report.all_entries.uk_exact_pos_aware, report.all_entries.uk_with_words),
        report.all_entries.uk_ed1_pos_aware,
        pct(report.all_entries.uk_ed1_pos_aware, report.all_entries.uk_with_words),
    );
    println!(
        "RU+UK+PL subset -> RU (n={}): strict exact={} ({:.1}%), POS-aware exact={} ({:.1}%), ED<=1={} ({:.1}%)",
        report.ru_uk_pl_subset.ru_with_words,
        report.ru_uk_pl_subset.ru_exact_strict,
        pct(report.ru_uk_pl_subset.ru_exact_strict, report.ru_uk_pl_subset.ru_with_words),
        report.ru_uk_pl_subset.ru_exact_pos_aware,
        pct(report.ru_uk_pl_subset.ru_exact_pos_aware, report.ru_uk_pl_subset.ru_with_words),
        report.ru_uk_pl_subset.ru_ed1_pos_aware,
        pct(report.ru_uk_pl_subset.ru_ed1_pos_aware, report.ru_uk_pl_subset.ru_with_words),
    );
    println!(
        "RU+UK+PL subset -> UK (n={}): POS-aware exact={} ({:.1}%), ED<=1={} ({:.1}%)",
        report.ru_uk_pl_subset.uk_with_words,
        report.ru_uk_pl_subset.uk_exact_pos_aware,
        pct(report.ru_uk_pl_subset.uk_exact_pos_aware, report.ru_uk_pl_subset.uk_with_words),
        report.ru_uk_pl_subset.uk_ed1_pos_aware,
        pct(report.ru_uk_pl_subset.uk_ed1_pos_aware, report.ru_uk_pl_subset.uk_with_words),
    );
    println!(
        "RU+UK+PL subset -> PL (n={}): approx ED<=2={} ({:.1}%)",
        report.ru_uk_pl_subset.pl_with_words,
        report.ru_uk_pl_subset.pl_ed2_approx,
        pct(report.ru_uk_pl_subset.pl_ed2_approx, report.ru_uk_pl_subset.pl_with_words),
    );
    println!("\n=== Top RU Failure Categories ===");
    let mut sorted_cats: Vec<(&String, &usize)> = report.top_ru_failure_categories.iter().collect();
    sorted_cats.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    for (cat, cnt) in &sorted_cats {
        println!("  {cat:42} {cnt}");
    }
    println!("\n=== JSON Report ===");
    if let Ok(json) = serde_json::to_string_pretty(&report) {
        println!("{json}");
    }
}
