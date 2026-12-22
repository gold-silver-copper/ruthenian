//! Ocenka kommutativnogo kvadratogo po polnoj vygruzci praslavjanskih zapisjev
//! slovarjego `Wiktionary` (`~/.cache/slovnik-dumps/ProtoSlavic.jsonl`).
//!
//! Programma vyzyvajet `slovnik_phonology::derive_psl` dlja kazzdoj zapisi,
//! projicirujet vyvjedjenuju rusinskuju formu v russkij, ukrainskij i poljskij
//! jazyk, izmjerjajet tocznoje sovpadjenije i sovpadjenije s rozstojanijem
//! redaktirovanijego `<= 1` protiv zasvjedjetjeljstvovanyh potomokov (po vsjem
//! zapisjam i po podmnogozestvu trojki `RU+UK+PL`), rozbirajet vidy rozhozzdenijev
//! i vydajet svodku i strukturirovanyj otczet `JSON`.

#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::missing_docs_in_private_items)]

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

/// Odina praslavjanskaja zapisj iz vygruzki `ProtoSlavic.jsonl`.
#[derive(Deserialize)]
struct Entry {
    /// Praslavjanskij etimon v zapisi vygruzki.
    word: String,
    /// Czastj rjeczi zapisi (`noun`, `adj`, `verb` i t. d.).
    #[serde(default)]
    pos: String,
    /// Djerjevo zasvjedjetjeljstvovanyh potomokov v drugih jazykah.
    #[serde(default)]
    descendants: Vec<DescNode>,
}

/// Uzjel djerjevogo potomokov v zapisi `Wiktionary`.
#[derive(Deserialize)]
struct DescNode {
    /// Kod jazykogo potomokogo (`ru`, `uk`, `pl` i t. d.).
    #[serde(default)]
    lang_code: String,
    /// Zasvjedjetjeljstvovana forma potomokogo, jesli ona jest ukazana.
    #[serde(default)]
    word: Option<String>,
    /// Vlozzenyje potomoki sjego uzlogo.
    #[serde(default)]
    descendants: Vec<DescNode>,
}

/// Obhodit djerjevo potomokov `nodes`, sobirajet prisutstvujuszczije kody jazykov
/// v `langs_present` i normalizovanyje kirilliczeskije ili latinskije formy po
/// jazykam v `words_by_lang`.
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

/// Stroit spisok russkih formov-kandidatov s uczetom czasti rjeczi `pos`.
/// Praslavjanskije slovarjy privodjat kratkuju njeoprjedjeljenu formu prilagatjeljnogo
/// (`*soldъkъ`, `*zъlъ`), a russkije slovarjy privodjat polnuju oprjedjeljenu formu
/// (`*soldъkъjь` → `солодкий`, `*zъlъjь` → `злой`), gdje zakon Gavlikogo ubirajet
/// vnutrjennyj jer.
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

/// Stroit spisok ukrainskih formov-kandidatov s uczetom czasti rjeczi `pos`,
/// dobavljaja polnyje formy prilagatjeljnyh iz kratkoj praslavjanskoj osnovy.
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

/// Nahodit naimenjszeje rozstojanije Ljevensztejna po simvolam mjezzdu kandidatami
/// `candidates` i zasvjedjetjeljstvovanymi formami `attested`; vozvraszczajet
/// rozstojanije, luczszego kandidata i luczszuju zasvjedjetjeljstvovanuju formu.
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

/// Opredjeljajet priczinu rozhozzdenijego mjezzdu prjedskazanoj russkoj formoj
/// `pred` i zasvjedjetjeljstvovanoj formoj `att` po praslavjanskomu etimonu `psl`,
/// czasti rjeczi `pos` i rozstojaniju `dist`.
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

/// Svodnyje sczetcziki sovpadjenijego dlja odinogo srezogo korpusogo (vjesj korpus
/// ili podmnogozestvo `RU+UK+PL`).
#[derive(Default, Serialize)]
struct SplitMetrics {
    /// Obszczeje czislo zapisjev v srezi.
    entries: usize,
    /// Czislo zapisjev s njepustym russkim potomokom.
    ru_with_words: usize,
    /// Czislo strogih tocznych sovpadjenijev s russkim potomokom (bjez rozszyrjenijego po `pos`).
    ru_exact_strict: usize,
    /// Czislo tocznych sovpadjenijev s russkim potomokom s uczetom czasti rjeczi `pos`.
    ru_exact_pos_aware: usize,
    /// Czislo russkih sovpadjenijev s rozstojanijem redaktirovanijego `<= 1`.
    ru_ed1_pos_aware: usize,
    /// Czislo tocznych russkih sovpadjenijev po prostoj projekcijy bjez vjetvi jatjego.
    ru_plain_exact_pos_aware: usize,
    /// Czislo zapisjev s njepustym ukrainskim potomokom.
    uk_with_words: usize,
    /// Czislo tocznych sovpadjenijev s ukrainskim potomokom s uczetom czasti rjeczi `pos`.
    uk_exact_pos_aware: usize,
    /// Czislo ukrainskih sovpadjenijev s rozstojanijem redaktirovanijego `<= 1`.
    uk_ed1_pos_aware: usize,
    /// Czislo zapisjev s njepustym poljskim potomokom.
    pl_with_words: usize,
    /// Czislo priblizzenyh poljskih sovpadjenijev s rozstojanijem `<= 2`.
    pl_ed2_approx: usize,
}

/// Primjer rozhozzdenijego mjezzdu vyvodom i zasvjedjetjeljstvovanoj russkoj formoj.
#[derive(Serialize)]
struct FailureExample {
    /// Praslavjanskij etimon.
    psl: String,
    /// Czastj rjeczi zapisi.
    pos: String,
    /// Vyvjedjenaja rusinskaja forma.
    ruthenian: String,
    /// Prjedskazanaja russkaja forma.
    pred_ru: String,
    /// Blizajzsza zasvjedjetjeljstvovana russkaja forma.
    attested_ru: String,
    /// Rozstojanije Ljevensztejna mjezzdu `pred_ru` i `attested_ru`.
    dist: usize,
    /// Nazvanije kategorijy rozhozzdenijego.
    category: String,
}

/// Itogovyj otczet ocenki kommutativnogo kvadratogo, vyvodimyj v formati `JSON`.
#[derive(Serialize)]
struct Report {
    /// Putj k proczitanomu fajlu `ProtoSlavic.jsonl`.
    dump_path: String,
    /// Obszczeje czislo proczitanyh praslavjanskih zapisjev.
    total_entries: usize,
    /// Czislo zapisjev, kotoryh rusinskij vyvod jest praviljnaja zapisj `ASCII`.
    valid_ruthenian_ascii_count: usize,
    /// Pjervyje primjery zapisjev s njepraviljnoj rusinskoj zapisjju `ASCII`.
    invalid_ruthenian_ascii_samples: Vec<(String, String)>,
    /// Czislo zapisjev, imjejuszczih uzly potomokov `ru`, `uk` i `pl`.
    ru_uk_pl_nodes_count: usize,
    /// Czislo zapisjev s njepustymi slovami potomokov v kazzdom jazyci trojki `ru`, `uk`, `pl`.
    ru_uk_pl_nonempty_count: usize,
    /// Svodnyje sczetcziki po vsjem zapisjam vygruzki.
    all_entries: SplitMetrics,
    /// Svodnyje sczetcziki po podmnogozestvu trojki `RU+UK+PL`.
    ru_uk_pl_subset: SplitMetrics,
    /// Czislo russkih rozhozzdenijev po kazzdoj kategorijy.
    top_ru_failure_categories: BTreeMap<String, usize>,
    /// Primjery russkih rozhozzdenijev po kategorijam (do pjati na kategoriju).
    failure_samples_by_category: BTreeMap<String, Vec<FailureExample>>,
}

/// Projekcijy odinoj praslavjanskoj zapisi v russkij, ukrainskij i poljskij jazyk.
struct ProjectedEntry<'a> {
    /// Ishodnyj praslavjanskij etimon.
    proto_word: &'a str,
    /// Czastj rjeczi zapisi.
    pos: &'a str,
    /// Prostaja russkaja projekcija rusinskoj formy (bjez vjetvi jatjego).
    ru_plain: &'a str,
    /// Russkaja projekcija s uczetom vjetvi jatjego iz sljeda vyvodogo.
    ru_yat: &'a str,
    /// Ukrainskaja projekcija s uczetom vjetvi jatjego i infinitivogo.
    uk_yat: &'a str,
    /// Priblizzenaja poljskaja projekcija.
    pl_approx: &'a str,
}

/// Obnovljajet sczetcziki `m` po projekcijam odinoj zapisi `proj` i potomokam
/// `words_by_lang`.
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

/// Toczka vhodogo: otkryvajet `ProtoSlavic.jsonl` (po pjervomu argumjentu ili po
/// puti `~/.cache/slovnik-dumps/ProtoSlavic.jsonl`), vyczisljajet mjetriki
/// kommutativnogo kvadratogo i peczatajet svodku i otczet `JSON`.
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
                let cat =
                    classify_failure(&trace.normalized, &entry.pos, &best_pred, &best_att, dist);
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
        pct(
            report.all_entries.ru_exact_strict,
            report.all_entries.ru_with_words
        ),
        report.all_entries.ru_exact_pos_aware,
        pct(
            report.all_entries.ru_exact_pos_aware,
            report.all_entries.ru_with_words
        ),
        report.all_entries.ru_ed1_pos_aware,
        pct(
            report.all_entries.ru_ed1_pos_aware,
            report.all_entries.ru_with_words
        ),
        report.all_entries.ru_plain_exact_pos_aware,
        pct(
            report.all_entries.ru_plain_exact_pos_aware,
            report.all_entries.ru_with_words
        ),
    );
    println!(
        "ALL entries -> UK (n={}):     POS-aware exact={} ({:.1}%), ED<=1={} ({:.1}%)",
        report.all_entries.uk_with_words,
        report.all_entries.uk_exact_pos_aware,
        pct(
            report.all_entries.uk_exact_pos_aware,
            report.all_entries.uk_with_words
        ),
        report.all_entries.uk_ed1_pos_aware,
        pct(
            report.all_entries.uk_ed1_pos_aware,
            report.all_entries.uk_with_words
        ),
    );
    println!(
        "RU+UK+PL subset -> RU (n={}): strict exact={} ({:.1}%), POS-aware exact={} ({:.1}%), ED<=1={} ({:.1}%)",
        report.ru_uk_pl_subset.ru_with_words,
        report.ru_uk_pl_subset.ru_exact_strict,
        pct(
            report.ru_uk_pl_subset.ru_exact_strict,
            report.ru_uk_pl_subset.ru_with_words
        ),
        report.ru_uk_pl_subset.ru_exact_pos_aware,
        pct(
            report.ru_uk_pl_subset.ru_exact_pos_aware,
            report.ru_uk_pl_subset.ru_with_words
        ),
        report.ru_uk_pl_subset.ru_ed1_pos_aware,
        pct(
            report.ru_uk_pl_subset.ru_ed1_pos_aware,
            report.ru_uk_pl_subset.ru_with_words
        ),
    );
    println!(
        "RU+UK+PL subset -> UK (n={}): POS-aware exact={} ({:.1}%), ED<=1={} ({:.1}%)",
        report.ru_uk_pl_subset.uk_with_words,
        report.ru_uk_pl_subset.uk_exact_pos_aware,
        pct(
            report.ru_uk_pl_subset.uk_exact_pos_aware,
            report.ru_uk_pl_subset.uk_with_words
        ),
        report.ru_uk_pl_subset.uk_ed1_pos_aware,
        pct(
            report.ru_uk_pl_subset.uk_ed1_pos_aware,
            report.ru_uk_pl_subset.uk_with_words
        ),
    );
    println!(
        "RU+UK+PL subset -> PL (n={}): approx ED<=2={} ({:.1}%)",
        report.ru_uk_pl_subset.pl_with_words,
        report.ru_uk_pl_subset.pl_ed2_approx,
        pct(
            report.ru_uk_pl_subset.pl_ed2_approx,
            report.ru_uk_pl_subset.pl_with_words
        ),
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
