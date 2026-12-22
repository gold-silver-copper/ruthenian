//! Layer 1 — Proto-Slavic Roots (`ProtoSlavic.jsonl`), §2.6a Productive OCS
//! Learned Doublets, the Free Cognate Join Index, Commuting-Square Scoreboard,
//! and Comparative Slavic Cognate Rows for Dialectometry.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde::{Deserialize, Serialize};
use slovnik_phonology::{
    DerivationTrace, derive_psl, generate_ocs_doublet, is_valid_ruthenian_ascii, levenshtein_chars,
    normalize_cyrillic_for_compare, normalize_psl, project_to_polish_approx, project_to_russian,
    project_trace_to_russian, project_trace_to_ukrainian, ruthenian_to_be,
};

use crate::CompileError;
use crate::layer0::Layer0Index;
use crate::model::{
    CompiledEntry, CompiledSense, Confidence, EntryKey, Layer, Provenance, SourceTier,
};
use crate::ortho::{normalize_lookup_key, sanitize_to_ruthenian_ascii};
use crate::raw::{
    GrammaticalHints, RawDescendant, RawEntry, RawForm, canonical_pos, extract_grammatical_hints,
    extract_sense_glosses,
};

/// A link from an attested Slavic descendant `(lang, normalized_word)` to a
/// Layer 1 Ruthenian headword `(qru_word, pos)`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PslDescendantLink {
    pub qru_word: String,
    pub pos: String,
    pub via_ocs: bool,
    pub psl_etymon: String,
}

/// Metrics for either ALL Proto-Slavic entries or the RU+UK+PL commuting-square subset.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommutingSplitMetrics {
    pub entries: usize,
    pub ru_with_words: usize,
    pub ru_exact_strict: usize,
    pub ru_exact_pos_aware: usize,
    pub ru_ed1_pos_aware: usize,
    pub ru_plain_exact_pos_aware: usize,
    pub uk_with_words: usize,
    pub uk_exact_pos_aware: usize,
    pub uk_ed1_pos_aware: usize,
    pub pl_with_words: usize,
    pub pl_ed2_approx: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommutingFailureSample {
    pub psl: String,
    pub pos: String,
    pub ruthenian: String,
    pub pred_ru: String,
    pub attested_ru: String,
    pub dist: usize,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommutingExample {
    pub psl: String,
    pub pos: String,
    pub gloss: String,
    pub ruthenian: String,
    pub ocs_doublet: Option<String>,
    pub pred_ru: String,
    pub attested_ru: Vec<String>,
    pub pred_uk: String,
    pub attested_uk: Vec<String>,
    pub attested_pl: Vec<String>,
    pub ru_dist: Option<usize>,
    pub uk_dist: Option<usize>,
    pub steps: Vec<String>,
}

/// Complete commuting-square report serialized to `stations/commuting_square.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommutingSquareReport {
    pub total_entries: usize,
    pub valid_ruthenian_ascii_count: usize,
    pub ru_uk_pl_nodes_count: usize,
    pub ru_uk_pl_nonempty_count: usize,
    pub ocs_doublets_generated: usize,
    pub all_entries: CommutingSplitMetrics,
    pub ru_uk_pl_subset: CommutingSplitMetrics,
    pub failure_categories: BTreeMap<String, usize>,
    pub failure_samples: BTreeMap<String, Vec<CommutingFailureSample>>,
    pub sample_derivations: Vec<CommutingExample>,
}

/// One aligned cognate concept row for dialectometry across Slavic languages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognateRow {
    pub concept: String,
    pub psl: String,
    /// lang_code ("qru", "ru", "uk", "be", "pl", "cs", "sh", "bg", "cu") -> surface word
    pub forms: BTreeMap<String, String>,
}

/// Udarenije nje razliczajet etimony; nomjer etimologiji razliczajet.
pub fn psl_identity(raw: &str, number: Option<u32>) -> String {
    let base = normalize_psl(raw);
    let base = base
        .strip_suffix("(ъ)")
        .or_else(|| base.strip_suffix("(ь)"))
        .unwrap_or(&base);
    match number {
        Some(n) => format!("*{base}#{n}"),
        None => format!("*{base}"),
    }
}

/// Output of running Layer 1 over `ProtoSlavic.jsonl`.
#[derive(Debug, Default)]
pub struct Layer1Output {
    /// Statji pjervogo sloja i dublety.
    pub entries: BTreeMap<EntryKey, CompiledEntry>,
    /// Free cognate join: `(lang_code, normalized_descendant_word) -> Vec<PslDescendantLink>`
    pub descendant_index: BTreeMap<(String, String), Vec<PslDescendantLink>>,
    /// Vsje statji odnogo praslavjanskogo napisanija.
    pub psl_etymon_index: BTreeMap<String, Vec<EntryKey>>,
    /// Set of Layer 1 Ruthenian root stems for Layer 2 morphological segmentation.
    pub known_roots: BTreeSet<String>,
    /// Full commuting-square evaluation report.
    pub commuting_report: CommutingSquareReport,
    /// Multi-language Slavic cognate rows for dialectometry.
    pub cognate_rows: Vec<CognateRow>,
    /// `*-ťi` infinitives to their etymological `*-kti`/`*-gti` (see `velar_infinitive`).
    pub velar_infinitives: BTreeMap<String, String>,
    /// Rod i oduszevljennostj po etimonu.
    pub grammatical_hints: BTreeMap<EntryKey, GrammaticalHints>,
}

const SLAVIC_DESC_LANGS: &[&str] = &["ru", "uk", "be", "pl", "cu", "orv", "cs", "sh", "bg"];

fn collect_descendants_recursive(
    nodes: &[RawDescendant],
    in_ocs_branch: bool,
    langs_present: &mut BTreeSet<String>,
    words_by_lang: &mut BTreeMap<String, Vec<(String, bool)>>,
) {
    for node in nodes {
        let is_ocs = in_ocs_branch
            || node.lang_code == "cu"
            || node.raw_tags.iter().chain(node.tags.iter()).any(|t| {
                let tl = t.to_ascii_lowercase();
                tl.contains("church slavonic") || tl.contains("borrowed")
            });
        if !node.lang_code.is_empty() {
            langs_present.insert(node.lang_code.clone());
            if let Some(ref w) = node.word {
                let norm = normalize_cyrillic_for_compare(w);
                if !norm.is_empty() {
                    let list = words_by_lang.entry(node.lang_code.clone()).or_default();
                    if !list.iter().any(|(existing, _)| existing == &norm) {
                        list.push((norm, is_ocs));
                    }
                }
            }
        }
        // Always descend past parent nodes even when `node.word` is Some!
        collect_descendants_recursive(&node.descendants, is_ocs, langs_present, words_by_lang);
    }
}

/// Sister languages shown beside an entry, in display order.
const REFLEX_LANGS: [&str; 7] = ["zle-ort", "orv", "ru", "uk", "be", "pl", "cu"];

/// The etymological velar infinitive of a page that cites the fused `*-ťi`.
///
/// Wiktionary writes `*peťi` and `*moťi` for `*pek-ti` and `*mog-ti`; the
/// l-participle on the same page (`*peklъ`, `*moglъ`) still shows the stem
/// consonant that the Ruthenian infinitive keeps (§7.3: `pjekti`, `mogti`).
fn velar_infinitive(raw: &RawEntry, psl_norm: &str) -> Option<String> {
    let participles = raw
        .forms
        .iter()
        .filter(|form| form.tags.iter().any(|t| t == "l-participle"))
        .map(|form| form.form.as_str());
    velar_stem(psl_norm, participles)
        .or_else(|| {
            let stem = psl_norm.strip_suffix("ťi")?;
            Some(format!("{stem}{}", ukrainian_velar(&raw.descendants)?))
        })
        .map(|stem| format!("{stem}ti"))
}

/// The velar stem an infinitive in `*-ťi` hides, read from its l-participle:
/// `*teťi`, `*teklъ` give `tek`.
pub(crate) fn velar_stem<'a>(
    infinitive: &str,
    participles: impl IntoIterator<Item = &'a str>,
) -> Option<String> {
    let stem = infinitive.strip_suffix("ťi")?;
    let velar = participles.into_iter().find_map(|form| {
        normalize_psl(form)
            .strip_suffix("lъ")?
            .chars()
            .last()
            .filter(|c| matches!(c, 'k' | 'g' | 'x'))
    })?;
    Some(format!("{stem}{velar}"))
}

/// Ukrainian alone keeps the velar before `-ти` (`прягти`, `пекти`), so its
/// descendant shows the consonant when the page has no participle.
fn ukrainian_velar(nodes: &[RawDescendant]) -> Option<char> {
    nodes.iter().find_map(|node| {
        let own = node.word.as_deref().filter(|_| node.lang_code == "uk");
        own.and_then(|word| {
            let plain: String = word.chars().filter(|c| *c != '\u{301}').collect();
            match plain.strip_suffix("ти")?.chars().last()? {
                'к' => Some('k'),
                'г' => Some('g'),
                _ => None,
            }
        })
        .or_else(|| ukrainian_velar(&node.descendants))
    })
}

/// The infinitive of a class 6 verb takes the full vowel of its present:
/// `*pьsati`, `*pišǫ` is read as `*pisati`; `*zьdati`, `*ziďǫ` as `*zidati`.
/// Only a present on a softened root does this: `*žьdati`, `*židǫ` keeps its jer.
pub(crate) fn levelled_infinitive<'a>(
    psl_norm: &str,
    forms: impl IntoIterator<Item = &'a RawForm>,
) -> Option<String> {
    const SOFT: [char; 9] = ['š', 'ž', 'č', 'ť', 'ď', 'ľ', 'ň', 'ř', 'ś'];
    let (onset, coda) = psl_norm.strip_suffix("ati")?.split_once('ь')?;
    let present = forms.into_iter().find(|f| {
        let has = |tag: &str| f.tags.iter().any(|t| t == tag);
        has("first-person") && has("singular") && has("present")
    })?;
    let present = normalize_psl(present.form.split([' ', ',']).next()?);
    let soft = present
        .strip_suffix('ǫ')?
        .strip_prefix(onset)?
        .strip_prefix('i')?;
    (soft.ends_with(SOFT) && !coda.contains(|c| "aeiouyěęǫъь".contains(c)))
        .then(|| format!("{onset}i{coda}ati"))
}

/// The nominative of an n-stem or a v-stem takes the stem of its accusative, as
/// in every living language: `*kory`, `*korenь` is `корень`, `*kry`, `*krъvь` is
/// `кровь`. Where most of them moved the v-stem to `-a` it is `*-ъva`: `буква`.
fn levelled_nominative(
    psl_norm: &str,
    forms: &[RawForm],
    reflexes: &BTreeMap<String, Vec<(String, bool)>>,
) -> Option<String> {
    let has = |form: &RawForm, tag: &str| form.tags.iter().any(|t| t == tag);
    let stem_class = |f: &RawForm| has(f, "class") && matches!(&*f.form, "n-stem" | "v-stem");
    psl_norm.strip_suffix('y')?;
    forms.iter().find(|f| stem_class(f))?;
    let accusative = forms
        .iter()
        .find(|f| has(f, "accusative") && has(f, "singular"))?;
    let accusative = normalize_psl(accusative.form.split([' ', ',']).next()?);
    let Some(stem) = accusative.strip_suffix("ъvь") else {
        return Some(accusative);
    };
    let living = ["ru", "uk", "be", "pl", "cs", "sh", "bg"];
    let direct = living.iter().filter_map(|l| reflexes.get(*l)?.first());
    let (in_a, all) = direct.fold((0, 0), |(a, n), (word, _)| {
        (a + usize::from(word.ends_with(['a', 'а'])), n + 1)
    });
    Some(if in_a * 2 > all {
        format!("{stem}ъva")
    } else {
        accusative
    })
}

/// Whether a living reflex has the ending of a full adjective.
fn adjectival_reflex(lang: &str, word: &str) -> bool {
    match lang {
        "ru" | "uk" => word.ends_with("ый") || word.ends_with("ий") || word.ends_with("ой"),
        "be" => word.ends_with(['ы', 'і']),
        "pl" => word.ends_with(['y', 'i']),
        "cs" => word.ends_with(['ý', 'í']),
        _ => false,
    }
}

/// A pronoun that the living languages decline as an adjective: `*kažьde` is in
/// Russian `каждый`, Polish `każdy`, Czech `každý`, so beside `kazzdje` stands
/// `*kažьdъjь`. Most reflexes must agree, in at least two of the languages.
fn adjectival_pronoun(
    psl_norm: &str,
    pos: &str,
    reflexes: &BTreeMap<String, Vec<(String, bool)>>,
) -> Option<String> {
    let stem = psl_norm
        .strip_suffix(['e', 'o'])
        .filter(|_| pos == "pron")?;
    let languages = reflexes.iter().filter(|(lang, words)| {
        let full = words.iter().filter(|(w, _)| adjectival_reflex(lang, w));
        full.count() * 2 > words.len()
    });
    (languages.count() >= 2).then(|| format!("{stem}ъjь"))
}

/// Derive a word that stands alone. When every vowel of it is a jer the last one
/// cannot fall, or nothing could be pronounced: `*nъ` gives `no`. A preposition
/// or an affix leans on its neighbour and loses the jer (`*vъ` gives `v`).
fn derive_free_word(proto: &str, pos: &str) -> DerivationTrace {
    let trace = derive_psl(proto);
    let voiced = |w: &str| w.contains(['a', 'e', 'i', 'o', 'u', 'y']);
    if voiced(&trace.output) || matches!(pos, "prep" | "other") || proto.contains('-') {
        return trace;
    }
    let bare = proto.trim_end();
    let full = match (bare.strip_suffix('ъ'), bare.strip_suffix('ь')) {
        (Some(stem), _) => format!("{stem}o"),
        (_, Some(stem)) => format!("{stem}e"),
        _ => return trace,
    };
    derive_psl(&full)
}

/// The same restoration for a prefixed verb cited without a page of its own:
/// `*zapeťi` follows `*peťi`, by the longest known base.
pub fn restore_cited_velar(psl_norm: &str, known: &BTreeMap<String, String>) -> Option<String> {
    psl_norm.char_indices().find_map(|(at, _)| {
        let base = known.get(&psl_norm[at..])?;
        Some(format!("{}{base}", &psl_norm[..at]))
    })
}

/// The attested reflex of one etymon in every sister language.
///
/// A page lists derivatives and Church Slavonic loans beside the direct
/// descendant (`*drugъ` lists Russian `другой` before `друг`). `projections`
/// holds the form the sound laws predict: the first listed word within one edit
/// of the closest one is the direct reflex. The page's order decides inside
/// that margin, because a prediction may favour a rare variant (Polish `les`
/// over `las`). Without a projection the first inherited word is taken.
fn attested_reflexes(
    nodes: &[RawDescendant],
    projections: &BTreeMap<&str, String>,
) -> BTreeMap<String, String> {
    fn collect<'a>(
        nodes: &'a [RawDescendant],
        in_ocs_branch: bool,
        out: &mut BTreeMap<&'a str, Vec<(bool, String)>>,
    ) {
        for node in nodes {
            let borrowed = in_ocs_branch
                || node.raw_tags.iter().chain(&node.tags).any(|t| {
                    let t = t.to_ascii_lowercase();
                    t.contains("church slavonic") || t.contains("borrowed")
                });
            if let Some(word) = &node.word {
                // Stress marks are dictionary notation, not spelling.
                let word: String = word
                    .trim()
                    .chars()
                    .filter(|c| !matches!(c, '\u{0300}' | '\u{0301}'))
                    .collect();
                let glagolitic = word.chars().any(|c| ('\u{2C00}'..='\u{2C5F}').contains(&c));
                let pre_reform =
                    matches!(node.lang_code.as_str(), "ru" | "uk" | "be") && word.ends_with('ъ');
                if !word.is_empty() && !word.starts_with(['*', '-']) && !glagolitic && !pre_reform {
                    out.entry(node.lang_code.as_str())
                        .or_default()
                        .push((borrowed, word));
                }
            }
            let ocs = borrowed || node.lang_code == "cu";
            collect(&node.descendants, ocs, out);
        }
    }
    let mut words = BTreeMap::new();
    collect(nodes, false, &mut words);
    REFLEX_LANGS
        .iter()
        .filter_map(|&lang| {
            let words = words.get(lang)?;
            let inherited = words.iter().any(|(borrowed, _)| !borrowed);
            let ranked: Vec<(usize, &String)> = words
                .iter()
                .filter(|(borrowed, _)| !(inherited && *borrowed))
                .map(|(_, word)| {
                    let distance = projections.get(lang).map_or(0, |predicted| {
                        levenshtein_chars(predicted, &normalize_cyrillic_for_compare(word))
                    });
                    (distance, word)
                })
                .collect();
            let closest = ranked.iter().map(|(distance, _)| *distance).min()?;
            let (_, word) = ranked
                .iter()
                .find(|(distance, _)| *distance <= closest + 1)?;
            Some((lang.to_owned(), (*word).clone()))
        })
        .collect()
}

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
    if (pred.ends_with('ь') && !att.ends_with('ь')) || (!pred.ends_with('ь') && att.ends_with('ь'))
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

#[allow(clippy::too_many_arguments)]
fn update_split_metrics(
    m: &mut CommutingSplitMetrics,
    proto_word: &str,
    pos: &str,
    ru_plain: &str,
    ru_yat: &str,
    uk_yat: &str,
    pl_approx: &str,
    ru_words: &[String],
    uk_words: &[String],
    pl_words: &[String],
) -> (Option<usize>, Option<usize>, String, String) {
    m.entries += 1;
    let mut ru_dist_out = None;
    let mut uk_dist_out = None;
    let mut best_pred_ru = ru_yat.to_owned();
    let mut best_att_ru = String::new();

    if !ru_words.is_empty() {
        m.ru_with_words += 1;
        let (d_strict, _, _) = best_distance(&[ru_yat.to_owned()], ru_words);
        if d_strict == 0 {
            m.ru_exact_strict += 1;
        }
        let cands = russian_candidates(proto_word, ru_yat, pos);
        let (d_pos, bp, ba) = best_distance(&cands, ru_words);
        best_pred_ru = bp;
        best_att_ru = ba;
        ru_dist_out = Some(d_pos);
        if d_pos == 0 {
            m.ru_exact_pos_aware += 1;
        }
        if d_pos <= 1 {
            m.ru_ed1_pos_aware += 1;
        }
        let plain_cands = russian_candidates(proto_word, ru_plain, pos);
        let (d_plain, _, _) = best_distance(&plain_cands, ru_words);
        if d_plain == 0 {
            m.ru_plain_exact_pos_aware += 1;
        }
    }

    if !uk_words.is_empty() {
        m.uk_with_words += 1;
        let cands = ukrainian_candidates(proto_word, uk_yat, pos);
        let (d_pos, _, _) = best_distance(&cands, uk_words);
        uk_dist_out = Some(d_pos);
        if d_pos == 0 {
            m.uk_exact_pos_aware += 1;
        }
        if d_pos <= 1 {
            m.uk_ed1_pos_aware += 1;
        }
    }

    if !pl_words.is_empty() {
        m.pl_with_words += 1;
        let (d_pl, _, _) = best_distance(&[pl_approx.to_owned()], pl_words);
        if d_pl <= 2 {
            m.pl_ed2_approx += 1;
        }
    }

    (ru_dist_out, uk_dist_out, best_pred_ru, best_att_ru)
}

/// Extract root stems from a Ruthenian Layer 1 word for Layer 2 segmentation.
fn insert_known_stems(qru: &str, pos: &str, known_roots: &mut BTreeSet<String>) {
    let clean = qru.trim_end_matches('\'');
    if clean.len() < 2 || clean.contains(' ') {
        return;
    }
    known_roots.insert(clean.to_owned());
    let stripped = match pos {
        "noun" => clean
            .strip_suffix("ja")
            .or_else(|| clean.strip_suffix("je"))
            .or_else(|| clean.strip_suffix('a'))
            .or_else(|| clean.strip_suffix('o'))
            .or_else(|| clean.strip_suffix('j'))
            .unwrap_or(clean),
        "verb" => clean
            .strip_suffix("ovatj")
            .or_else(|| clean.strip_suffix("atj"))
            .or_else(|| clean.strip_suffix("itj"))
            .or_else(|| clean.strip_suffix("jetj"))
            .or_else(|| clean.strip_suffix("tj"))
            .unwrap_or(clean),
        "adj" => clean
            .strip_suffix("yj")
            .or_else(|| clean.strip_suffix("ij"))
            .unwrap_or(clean),
        _ => clean,
    };
    if stripped.len() >= 2 {
        known_roots.insert(stripped.to_owned());
    }
}

/// Run Layer 1 over `ProtoSlavic.jsonl`, populating Layer 1 + §2.6a OCS doublet
/// entries, descendant links, commuting-square metrics, and PIE cross-links.
pub fn run_layer1(
    dumps_dir: &Path,
    layer0: &mut Layer0Index,
    max_entries_per_lang: Option<usize>,
) -> Result<Layer1Output, CompileError> {
    let mut out = Layer1Output::default();
    let path = dumps_dir.join("ProtoSlavic.jsonl");
    if !path.exists() {
        return Ok(out);
    }

    let file = File::open(&path).map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    let reader = BufReader::with_capacity(128 * 1024, file);

    let mut processed = 0usize;
    for line_res in reader.lines() {
        let line = line_res.map_err(|e| CompileError::Io {
            path: path.display().to_string(),
            source: e,
        })?;
        if line.trim().is_empty() {
            continue;
        }
        let Ok(raw) = serde_json::from_str::<RawEntry>(&line) else {
            continue;
        };
        if raw.word.trim().is_empty() {
            continue;
        }
        processed += 1;

        // A page explicitly identifying itself as an alternative reconstruction
        // is an alias. Its descendants belong to the named reconstruction.
        let psl_raw = raw
            .senses
            .first()
            .filter(|_| raw.senses.len() == 1)
            .and_then(|s| s.glosses.first())
            .and_then(|g| g.strip_prefix("alternative reconstruction of *"))
            .and_then(|rest| rest.split_whitespace().next())
            .unwrap_or(raw.word.trim());
        let psl_norm = normalize_psl(psl_raw);
        let psl_display = psl_identity(psl_raw, raw.etymology_number);
        let pos = canonical_pos(&raw.pos).to_owned();
        let is_verb = pos == "verb";

        // Collect all Slavic descendants recursively
        let mut langs_present = BTreeSet::new();
        let mut words_by_lang: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new();
        collect_descendants_recursive(
            &raw.descendants,
            false,
            &mut langs_present,
            &mut words_by_lang,
        );

        let trace = match velar_infinitive(&raw, &psl_norm) {
            Some(infinitive) => {
                let trace = derive_psl(&infinitive);
                out.velar_infinitives.insert(psl_norm.clone(), infinitive);
                trace
            }
            None => match levelled_infinitive(&psl_norm, &raw.forms)
                .or_else(|| levelled_nominative(&psl_norm, &raw.forms, &words_by_lang))
            {
                Some(form) => derive_psl(&form),
                None => derive_free_word(psl_raw, &pos),
            },
        };
        let qru_raw = trace.output.trim();
        let qru = if qru_raw.chars().any(|c| c.is_ascii_alphabetic())
            && is_valid_ruthenian_ascii(qru_raw)
        {
            out.commuting_report.valid_ruthenian_ascii_count += 1;
            qru_raw.to_owned()
        } else {
            sanitize_to_ruthenian_ascii(qru_raw)
        };
        out.commuting_report.total_entries += 1;
        let psl_hints = extract_grammatical_hints(&raw, 1);

        let ru_words: Vec<String> = words_by_lang
            .get("ru")
            .map(|v| v.iter().map(|(w, _)| w.clone()).collect())
            .unwrap_or_default();
        let uk_words: Vec<String> = words_by_lang
            .get("uk")
            .map(|v| v.iter().map(|(w, _)| w.clone()).collect())
            .unwrap_or_default();
        let pl_words: Vec<String> = words_by_lang
            .get("pl")
            .map(|v| v.iter().map(|(w, _)| w.clone()).collect())
            .unwrap_or_default();

        // Commuting-square projections & scoring
        let ru_plain = project_to_russian(&qru);
        let ru_yat = project_trace_to_russian(&trace);
        let uk_yat = project_trace_to_ukrainian(&trace, is_verb);
        let pl_approx = project_to_polish_approx(&qru);
        let reflexes = attested_reflexes(
            &raw.descendants,
            &BTreeMap::from([
                ("ru", ru_yat.clone()),
                ("uk", uk_yat.clone()),
                ("be", ruthenian_to_be(&qru)),
                ("pl", pl_approx.clone()),
            ]),
        );

        let (ru_dist, uk_dist, best_pred_ru, best_att_ru) = update_split_metrics(
            &mut out.commuting_report.all_entries,
            &trace.normalized,
            &pos,
            &ru_plain,
            &ru_yat,
            &uk_yat,
            &pl_approx,
            &ru_words,
            &uk_words,
            &pl_words,
        );

        let has_ru_uk_pl_nodes = langs_present.contains("ru")
            && langs_present.contains("uk")
            && langs_present.contains("pl");
        if has_ru_uk_pl_nodes {
            out.commuting_report.ru_uk_pl_nodes_count += 1;
        }
        let has_ru_uk_pl_words =
            !ru_words.is_empty() && !uk_words.is_empty() && !pl_words.is_empty();
        if has_ru_uk_pl_words {
            out.commuting_report.ru_uk_pl_nonempty_count += 1;
            update_split_metrics(
                &mut out.commuting_report.ru_uk_pl_subset,
                &trace.normalized,
                &pos,
                &ru_plain,
                &ru_yat,
                &uk_yat,
                &pl_approx,
                &ru_words,
                &uk_words,
                &pl_words,
            );
        }

        if let Some(d) = ru_dist
            && d > 0
            && !best_att_ru.is_empty()
        {
            let cat = classify_failure(&trace.normalized, &pos, &best_pred_ru, &best_att_ru, d);
            *out.commuting_report
                .failure_categories
                .entry(cat.to_owned())
                .or_default() += 1;
            let samples = out
                .commuting_report
                .failure_samples
                .entry(cat.to_owned())
                .or_default();
            if samples.len() < 12 {
                samples.push(CommutingFailureSample {
                    psl: psl_display.clone(),
                    pos: pos.clone(),
                    ruthenian: qru.clone(),
                    pred_ru: best_pred_ru.clone(),
                    attested_ru: best_att_ru,
                    dist: d,
                    category: cat.to_owned(),
                });
            }
        }

        let full_pronoun = adjectival_pronoun(&psl_norm, &pos, &words_by_lang)
            .map(|full| (derive_psl(&full), full));

        // Skip affix-only entries (`-ьje`, `bez-`) for headword lexicon? Wait: keep them too or
        // allow them cleanly so every PSl root is preserved!
        let mut attested_sources: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut best_tier = SourceTier::Secondary;
        for &lang in SLAVIC_DESC_LANGS {
            if let Some(list) = words_by_lang.get(lang) {
                let mut clean_words: Vec<String> = Vec::new();
                for (w, via_ocs) in list {
                    if !clean_words.iter().any(|x| x == w) {
                        clean_words.push(w.clone());
                    }
                    let lookup_key = normalize_lookup_key(lang, w);
                    if !lookup_key.is_empty() {
                        let links = out
                            .descendant_index
                            .entry((lang.to_owned(), lookup_key))
                            .or_default();
                        let link = PslDescendantLink {
                            qru_word: full_pronoun
                                .as_ref()
                                .filter(|_| adjectival_reflex(lang, w))
                                .map_or_else(|| qru.clone(), |(full, _)| full.output.clone()),
                            pos: pos.clone(),
                            via_ocs: *via_ocs,
                            psl_etymon: psl_display.clone(),
                        };
                        if !links.contains(&link) {
                            links.push(link);
                        }
                    }
                }
                clean_words.sort();
                if !clean_words.is_empty() {
                    let t = SourceTier::from_lang_code(lang);
                    if t.rank() < best_tier.rank() {
                        best_tier = t;
                    }
                    attested_sources.insert(lang.to_owned(), clean_words);
                }
            }
        }

        // PIE / PBS ancestry from Layer 0
        // Layer 0 descendant lists lack etymology numbers. Do not copy a
        // single spelling-based ancestry onto two separate reconstructions.
        let pie_anc = layer0
            .psl_to_pie
            .get(&psl_norm)
            .filter(|_| raw.etymology_number.is_none())
            .cloned();
        let pie_root = pie_anc
            .as_ref()
            .filter(|a| !a.pie_root.is_empty())
            .map(|a| a.pie_root.clone());
        let pbs_etymon = pie_anc.as_ref().and_then(|a| a.pbs_etymon.clone());
        if let Some(ref pr) = pie_root
            && let Some(rec) = layer0.pie_catalog.get_mut(pr)
        {
            rec.ruthenian_descendants.insert(qru.clone());
        }

        let mut derivation_steps: Vec<String> = trace
            .steps
            .iter()
            .map(|s| format!("{}: {} -> {}", s.rule, s.before, s.after))
            .collect();
        if derivation_steps.is_empty() {
            derivation_steps.push(format!("psl_direct: {psl_display} -> {qru}"));
        }

        // Extract PSl glosses
        let mut senses = Vec::new();
        let mut first_gloss = String::new();
        for s in &raw.senses {
            let glosses = extract_sense_glosses(s);
            if !glosses.is_empty() {
                if first_gloss.is_empty()
                    && let Some(g) = glosses.first()
                {
                    first_gloss = g.clone();
                }
                let mut source_langs = BTreeSet::new();
                source_langs.insert("sla-pro".to_owned());
                senses.push(CompiledSense {
                    sections: BTreeMap::new(),
                    glosses,
                    source_langs,
                    english_lemmas: BTreeSet::new(),
                    tags: s.tags.iter().cloned().collect(),
                });
            }
        }

        // §2.6a Productive OCS Learned Doublet
        let doublet = if !psl_raw.starts_with('-') && !psl_raw.ends_with('-') && !qru.contains(' ')
        {
            let d = generate_ocs_doublet(&qru);
            if d.eligible && !d.learned.is_empty() && d.learned != qru {
                Some(d)
            } else {
                None
            }
        } else {
            None
        };
        let ocs_doublet_word = doublet.as_ref().map(|d| d.learned.clone());

        // Record rich commuting-square example (up to 200 diverse examples, preferring RU+UK+PL)
        if has_ru_uk_pl_words && out.commuting_report.sample_derivations.len() < 200 {
            out.commuting_report
                .sample_derivations
                .push(CommutingExample {
                    psl: psl_display.clone(),
                    pos: pos.clone(),
                    gloss: first_gloss.clone(),
                    ruthenian: qru.clone(),
                    ocs_doublet: ocs_doublet_word.clone(),
                    pred_ru: best_pred_ru,
                    attested_ru: ru_words.iter().take(3).cloned().collect(),
                    pred_uk: uk_yat,
                    attested_uk: uk_words.iter().take(3).cloned().collect(),
                    attested_pl: pl_words.iter().take(3).cloned().collect(),
                    ru_dist,
                    uk_dist,
                    steps: derivation_steps.clone(),
                });
        }

        // Record cognate row for dialectometry (whenever ≥3 Slavic languages are attested)
        if attested_sources.len() >= 3 && !first_gloss.is_empty() && !qru.contains(' ') {
            let mut forms = BTreeMap::new();
            forms.insert("qru".to_owned(), qru.clone());
            for (lang, list) in &attested_sources {
                if let Some(first) = list.first() {
                    forms.insert(lang.clone(), first.clone());
                }
            }
            out.cognate_rows.push(CognateRow {
                concept: first_gloss.clone(),
                psl: psl_display.clone(),
                forms,
            });
        }

        // Register PSl etymon lookup & known root stems
        let key = (qru.clone(), pos.clone(), psl_display.clone());
        let keys = out.psl_etymon_index.entry(psl_norm).or_default();
        if !keys.contains(&key) {
            keys.push(key.clone());
        }
        insert_known_stems(&qru, &pos, &mut out.known_roots);

        out.grammatical_hints
            .entry(key.clone())
            .or_default()
            .merge(&psl_hints);
        let entry = out.entries.entry(key).or_insert_with(|| CompiledEntry {
            h: None,
            hidden_stem: crate::paradigm::hidden_stem(&raw, &qru),
            word: qru.clone(),
            pos: pos.clone(),
            provenance: Provenance {
                layer: Layer::Layer1ProtoSlavic,
                source_etymon: Some(psl_display.clone()),
                pie_root: pie_root.clone(),
                pbs_etymon: pbs_etymon.clone(),
                derivation_steps: derivation_steps.clone(),
                attested_sources: BTreeMap::new(),
                reflexes: reflexes.clone(),
                tier: best_tier,
                confidence: Confidence::ExactSoundLaw,
                english_origin: None,
                doublet_of: None,
                ocs_doublet: ocs_doublet_word.clone(),
            },
            senses: Vec::new(),
            synonyms: Vec::new(),
            syllables: Vec::new(),
            forms: Vec::new(),
            word_family_root: Some(qru.clone()),
            origin: None,
            derived_words: BTreeSet::new(),
        });

        for (lang, list) in &attested_sources {
            for w in list {
                entry.provenance.add_source(lang, w);
            }
        }
        for (lang, word) in reflexes {
            entry.provenance.reflexes.entry(lang).or_insert(word);
        }
        if entry.provenance.ocs_doublet.is_none() {
            entry.provenance.ocs_doublet = ocs_doublet_word.clone();
        }
        if entry.provenance.pie_root.is_none() {
            entry.provenance.pie_root = pie_root.clone();
        }
        if entry.provenance.pbs_etymon.is_none() {
            entry.provenance.pbs_etymon = pbs_etymon.clone();
        }
        merge_senses(&mut entry.senses, senses.clone());

        if let Some((full, etymon)) = full_pronoun {
            let mut variant = entry.clone();
            variant.word = full.output.clone();
            variant.word_family_root = Some(full.output.clone());
            variant.provenance.derivation_steps =
                vec![format!("adjectival_pronoun: {psl_display} -> *{etymon}")];
            variant.provenance.derivation_steps.extend(
                full.steps
                    .iter()
                    .map(|s| format!("{}: {} -> {}", s.rule, s.before, s.after)),
            );
            let key = (full.output, pos.clone(), psl_display.clone());
            out.grammatical_hints
                .entry(key.clone())
                .or_default()
                .merge(&psl_hints);
            out.entries.entry(key).or_insert(variant);
        }

        // Emit §2.6a OCS learned doublet entry if eligible
        if let Some(d) = doublet {
            out.commuting_report.ocs_doublets_generated += 1;
            let doublet_key = (d.learned.clone(), pos.clone(), psl_display.clone());
            out.grammatical_hints
                .entry(doublet_key.clone())
                .or_default()
                .merge(&psl_hints);
            let mut d_steps: Vec<String> = d
                .steps
                .iter()
                .map(|s| format!("ocs_doublet({}): {} -> {}", s.rule, s.before, s.after))
                .collect();
            if d_steps.is_empty() {
                d_steps.push(format!("ocs_doublet(§2.6a): {qru} -> {}", d.learned));
            }
            let d_entry = out
                .entries
                .entry(doublet_key)
                .or_insert_with(|| CompiledEntry {
                    h: None,
                    hidden_stem: crate::paradigm::hidden_stem(&raw, &qru),
                    word: d.learned.clone(),
                    pos: pos.clone(),
                    provenance: Provenance {
                        layer: Layer::Layer1OcsDoublet,
                        source_etymon: Some(psl_display.clone()),
                        pie_root: pie_root.clone(),
                        pbs_etymon: pbs_etymon.clone(),
                        derivation_steps: d_steps,
                        attested_sources: BTreeMap::new(),
                        reflexes: BTreeMap::new(),
                        tier: SourceTier::Secondary,
                        confidence: Confidence::DoubletRule,
                        english_origin: None,
                        doublet_of: Some(qru.clone()),
                        ocs_doublet: None,
                    },
                    senses: Vec::new(),
                    synonyms: Vec::new(),
                    syllables: Vec::new(),
                    forms: Vec::new(),
                    word_family_root: Some(qru.clone()),
                    origin: None,
                    derived_words: BTreeSet::new(),
                });
            if d_entry.provenance.doublet_of.is_none()
                && d_entry.provenance.layer == Layer::Layer1OcsDoublet
            {
                d_entry.provenance.doublet_of = Some(qru.clone());
            }
            if let Some(cu_list) = attested_sources.get("cu") {
                for w in cu_list {
                    d_entry.provenance.add_source("cu", w);
                }
            }
            // Share senses tagged as learned/elevated register
            let mut doublet_senses = senses;
            for s in &mut doublet_senses {
                s.tags.insert("learned-register".to_owned());
                s.tags.insert("ocs-doublet".to_owned());
            }
            merge_senses(&mut d_entry.senses, doublet_senses);

            // Also link OCS/Russian learned forms back to this doublet if attested!
            if let Some(cu_list) = attested_sources.get("cu") {
                for w in cu_list {
                    let lk = normalize_lookup_key("cu", w);
                    if !lk.is_empty() {
                        let links = out
                            .descendant_index
                            .entry(("cu".to_owned(), lk))
                            .or_default();
                        let link = PslDescendantLink {
                            qru_word: d.learned.clone(),
                            pos: pos.clone(),
                            via_ocs: true,
                            psl_etymon: psl_display.clone(),
                        };
                        if !links.contains(&link) {
                            links.push(link);
                        }
                    }
                }
            }
        }

        if let Some(limit) = max_entries_per_lang
            && processed >= limit
        {
            break;
        }
    }

    Ok(out)
}

/// Deterministically merge `incoming` senses into `target`, deduplicating by exact glosses.
pub fn merge_senses(target: &mut Vec<CompiledSense>, incoming: Vec<CompiledSense>) {
    for inc in incoming {
        if inc.glosses.is_empty() {
            continue;
        }
        if let Some(existing) = target.iter_mut().find(|s| s.glosses == inc.glosses) {
            existing.source_langs.extend(inc.source_langs);
            existing.english_lemmas.extend(inc.english_lemmas);
            existing.tags.extend(inc.tags);
        } else {
            target.push(inc);
        }
    }
}

#[cfg(test)]
mod reflex_tests {
    use super::*;

    fn raw(json: &str) -> RawEntry {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn a_word_that_stands_alone_keeps_its_last_jer() {
        assert_eq!(super::derive_free_word("*nъ", "conj").output, "no");
        assert_eq!(super::derive_free_word("*tъ", "pron").output, "to");
        assert_eq!(super::derive_free_word("*vъ", "prep").output, "v");
        assert_eq!(super::derive_free_word("*domъ", "noun").output, "dom");
    }

    #[test]
    fn a_pronoun_follows_its_reflexes_into_the_adjectives() {
        let reflexes = |list: &[(&str, &str)]| {
            let mut map: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new();
            for (lang, word) in list {
                let words = map.entry((*lang).to_owned()).or_default();
                words.push(((*word).to_owned(), false));
            }
            map
        };
        let each = reflexes(&[("ru", "каждый"), ("pl", "każdy"), ("cu", "кажде")]);
        let full = adjectival_pronoun("kažьde", "pron", &each).unwrap();
        assert_eq!(derive_psl(&full).output, "kazzdyj");
        // One language is not a pattern, and `*čьto` keeps its own shape.
        let one = reflexes(&[("ru", "каждый"), ("cu", "кажде")]);
        assert_eq!(adjectival_pronoun("kažьde", "pron", &one), None);
        let what = reflexes(&[("ru", "что"), ("pl", "co"), ("cs", "co")]);
        assert_eq!(adjectival_pronoun("čьto", "pron", &what), None);
    }

    #[test]
    fn a_nominative_in_y_takes_the_stem_of_the_accusative() {
        let form = |form: &str, tags: &[&str]| RawForm {
            form: form.to_owned(),
            tags: tags.iter().map(|t| (*t).to_owned()).collect(),
            ..RawForm::default()
        };
        let page = |class: &str, accusative: &str| {
            [
                form(class, &["class"]),
                form(accusative, &["accusative", "singular"]),
            ]
        };
        let living = |words: &[(&str, &str)]| {
            words
                .iter()
                .map(|(l, w)| ((*l).to_owned(), vec![((*w).to_owned(), false)]))
                .collect::<BTreeMap<_, _>>()
        };
        let level = |nominative: &str, class: &str, accusative: &str, words: &[(&str, &str)]| {
            levelled_nominative(nominative, &page(class, accusative), &living(words))
        };
        assert_eq!(
            level("kory", "n-stem", "kȍrenь", &[]).as_deref(),
            Some("korenь")
        );
        let blood = [("ru", "кровь"), ("pl", "krew"), ("uk", "кров")];
        assert_eq!(
            level("kry", "v-stem", "krъ̏vь", &blood).as_deref(),
            Some("krъvь")
        );
        let letter = [("ru", "буква"), ("uk", "буква"), ("pl", "bukiew")];
        assert_eq!(
            level("buky", "v-stem", "bùkъvь", &letter).as_deref(),
            Some("bukъva")
        );
        // A plural in `-y` is no such stem.
        assert_eq!(level("nъťьvy", "a-stem", "", &[]), None);
    }

    #[test]
    fn velar_infinitives_recover_the_stem_consonant() {
        let page = |word: &str, participle: &str| {
            raw(&format!(
                r#"{{"word":"{word}","pos":"verb","forms":[{{"form":"{participle}","tags":["l-participle"]}}]}}"#
            ))
        };
        for (word, participle, expected) in [
            ("peťi", "peklъ", "pjekti"),
            ("moťi", "moglъ", "mogti"),
            ("berťi", "berglъ", "bjerjegti"),
            ("vьrťi", "vьrxlъ", "vjerhti"),
        ] {
            let restored = velar_infinitive(&page(word, participle), word).unwrap();
            assert_eq!(derive_psl(&restored).output, expected);
        }
        let ukrainian = raw(
            r#"{"word":"pręťi","pos":"verb","descendants":[{"lang_code":"uk","word":"прягти́"}]}"#,
        );
        assert_eq!(
            velar_infinitive(&ukrainian, "pręťi").as_deref(),
            Some("pręgti")
        );
        let known = BTreeMap::from([("peťi".to_owned(), "pekti".to_owned())]);
        let cited = restore_cited_velar("zapeťi", &known).unwrap();
        assert_eq!(derive_psl(&cited).output, "zapjekti");
        assert_eq!(restore_cited_velar("dъťi", &known), None);

        assert_eq!(velar_infinitive(&page("pasti", "paslъ"), "pasti"), None);
    }

    #[test]
    fn attested_reflexes_skip_derivatives_loans_and_old_spellings() {
        let page = raw(r#"{"word":"*drugъ","pos":"noun","descendants":[
            {"lang_code":"ru","word":"друго́й"},{"lang_code":"ru","word":"другъ"},{"lang_code":"ru","word":"друг"},
            {"lang_code":"pl","word":"las"},{"lang_code":"pl","word":"les"},
            {"lang_code":"cu","word":"ⰴⱃⱆⰳⱏ"},{"lang_code":"cu","word":"дроугъ"},
            {"lang_code":"uk","word":"град","tags":["borrowed"]},{"lang_code":"uk","word":"го́род"}]}"#);
        let projections = BTreeMap::from([
            ("ru", "друг".to_owned()),
            ("pl", "les".to_owned()),
            ("uk", "град".to_owned()),
        ]);
        let found = attested_reflexes(&page.descendants, &projections);
        for (lang, form) in [
            ("ru", "друг"),
            ("pl", "las"),
            ("cu", "дроугъ"),
            ("uk", "город"),
        ] {
            assert_eq!(found[lang], form, "{lang}");
        }
    }
}
