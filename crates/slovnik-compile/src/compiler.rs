//! Orchestrator for the 5-layer deterministic Ruthenian Wiktionary compiler.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

use rayon::prelude::*;
use slovnik_ling::{EnQruLexicon, ParadigmTable, compound, segment_slavic_word};
use slovnik_phonology::{adapt_greek, adapt_latin, adapt_modern_ipa, adapt_sanskrit, syllabify};

use crate::CompileError;
use crate::etym::{
    AffixEtymon, ClassicalLang, extract_affix_etymon, extract_classical_etymon, extract_psl_etymon,
};
use crate::layer0::{Layer0Index, load_layer0};
use crate::layer1::{CognateRow, CommutingSquareReport, Layer1Output, merge_senses, run_layer1};
use crate::manifest::{ManifestReport, verify_manifest};
use crate::model::{
    CompiledEntry, CompiledSense, Confidence, EnglishOrigin, Layer, Provenance, RankedSynonym,
    SourceTier, SupersetAudit,
};
use crate::ortho::{
    apply_section_2_1_citation_form, cognate_aligned_fallback, consonants, long_adjective_citation,
    normalize_lookup_key, same_consonants, sanitize_to_ruthenian_ascii, slavic_ortho_to_ruthenian,
};
use crate::paradigm::{extract_wiktionary_noun_pcfp, generate_forms};
use crate::raw::{
    GrammaticalHints, RawEntry, canonical_pos, extract_best_ipa, extract_grammatical_hints,
    extract_sense_glosses, is_inflectional_form_of_entry, is_sense_inflectional_form_of,
};

/// Compiler invocation options.
#[derive(Debug, Clone)]
pub struct CompileConfig {
    pub dumps_dir: std::path::PathBuf,
    pub bibles_dir: std::path::PathBuf,
    pub out_dir: std::path::PathBuf,
    pub verify_manifest: bool,
    pub max_entries_per_lang: Option<usize>,
}

/// Complete in-memory compiled dictionary & auxiliary analytics datasets.
#[derive(Debug)]
pub struct CompiledLexicon {
    pub manifest: ManifestReport,
    pub entries: BTreeMap<(String, String), CompiledEntry>,
    pub audit: SupersetAudit,
    pub commuting_report: CommutingSquareReport,
    pub cognate_rows: Vec<CognateRow>,
    pub layer0: Layer0Index,
    /// Real Wiktionary 12-cell noun paradigms extracted per language (`ru`, `uk`, `pl`) for PCFP.
    pub wiktionary_pcfp: BTreeMap<String, Vec<ParadigmTable>>,
    /// Concept -> Ruthenian entries sharing that English concept (for colexification & §12.4 showcase).
    pub concept_map: BTreeMap<String, BTreeSet<(String, String)>>,
    /// Derivational root -> set of derived `(word, pos)` for `word_families.json`.
    pub word_families: BTreeMap<String, BTreeSet<(String, String)>>,
    /// Full §12.4-ranked `en -> qru` lexicon built from the compiled dictionary for
    /// procedural Ruthenian translation of all definitions, concepts, and UI strings.
    pub en_qru_lexicon: EnQruLexicon,
    /// `(English word, part of speech)` to the headword of its leading sense,
    /// from the translation evidence (see `equivalents`).
    pub english_headwords: BTreeMap<(String, String), String>,
}

/// Deferred Slavic entry awaiting English translation alignment before Layer 5 fallback.
#[derive(Debug, Clone)]
struct PendingLayer5 {
    lang: String,
    raw_word: String,
    pos: String,
    senses: Vec<CompiledSense>,
    raw_sense_count: usize,
    hints: GrammaticalHints,
}

const SLAVIC_DUMPS: &[(&str, &str)] = &[
    ("ru", "Russian.jsonl"),
    ("uk", "Ukrainian.jsonl"),
    ("be", "Belarusian.jsonl"),
    ("pl", "Polish.jsonl"),
    ("cu", "OldChurchSlavonic.jsonl"),
    ("orv", "OldEastSlavic.jsonl"),
    ("cs", "Czech.jsonl"),
    ("sh", "SerboCroatian.jsonl"),
    ("bg", "Bulgarian.jsonl"),
];

const PCFP_MAX_PER_LANG: usize = 350;

/// Map common Russian/Ukrainian/Polish derivational prefixes to Ruthenian §8.5 prefixes.
fn map_slavic_prefix_to_qru(lang: &str, raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('-');
    let norm = normalize_lookup_key(lang, trimmed);
    match norm.as_str() {
        "пере" | "prze" => "pjerje".to_owned(),
        "без" | "бес" => "bjez".to_owned(),
        "не" | "nie" => "nje".to_owned(),
        "при" | "przy" => "pri".to_owned(),
        "пред" | "перед" | "przed" => "pjerjed".to_owned(),
        "раз" | "рас" | "роз" | "рос" => "raz".to_owned(),
        "из" | "ис" | "з" => "iz".to_owned(),
        "под" | "під" => "pod".to_owned(),
        "над" => "nad".to_owned(),
        "от" | "од" | "від" => "ot".to_owned(),
        "вы" | "ви" | "wy" => "vy".to_owned(),
        "со" | "с" | "су" | "współ" => "so".to_owned(),
        "пра" | "pra" => "pra".to_owned(),
        "наи" | "най" | "naj" => "naj".to_owned(),
        _ => slavic_ortho_to_ruthenian(lang, trimmed),
    }
}

/// Map common Slavic derivational suffixes to Ruthenian §8.1–§8.4 suffixes.
fn map_slavic_suffix_to_qru(lang: &str, raw: &str) -> String {
    let trimmed = raw.trim().trim_start_matches('-');
    let norm = normalize_lookup_key(lang, trimmed);
    match norm.as_str() {
        "ость" | "ість" | "ość" => "ostj".to_owned(),
        "тель" | "ciel" => "tjelj".to_owned(),
        "ние" | "ение" | "ание" | "ння" | "anie" | "enie" => "nije".to_owned(),
        "ство" | "цтво" | "stwo" => "stvo".to_owned(),
        "ник" | "нік" => "nik".to_owned(),
        "ица" | "иця" | "ica" => "ica".to_owned(),
        "ка" | "ka" => "ka".to_owned(),
        "ец" | "ець" | "ec" | "iec" => "jec".to_owned(),
        "ище" | "isko" | "iszcze" => "iszcze".to_owned(),
        "ок" | "ек" | "ek" => "ok".to_owned(),
        "ный" | "ний" | "ny" => "nyj".to_owned(),
        "ский" | "ський" | "ski" => "skyj".to_owned(),
        "овать" | "увати" | "ować" => "ovatj".to_owned(),
        "ить" | "ити" | "ić" => "itj".to_owned(),
        "ать" | "ати" | "ać" => "atj".to_owned(),
        "нуть" | "нути" | "nąć" => "nutj".to_owned(),
        "ывать" | "ивать" => "yvatj".to_owned(),
        _ => slavic_ortho_to_ruthenian(lang, trimmed),
    }
}

/// Attempt deterministic Layer 2 derivation replay from a source `af`/`prefix`/`suffix`/`compound`
/// template when at least one base component resolves to a known Ruthenian root!
fn try_replay_derivation(
    lang: &str,
    pos: &str,
    attested: &str,
    affix: &AffixEtymon,
    slavic_to_qru: &BTreeMap<(String, String), Vec<(String, String)>>,
    known_roots: &BTreeSet<String>,
) -> Option<(String, String, Vec<String>)> {
    let mut prefixes = Vec::new();
    let mut suffixes = Vec::new();
    let mut stems: Vec<(String, String)> = Vec::new(); // (qru_root, raw_part)
    let mut first_stem_is_verb: Option<bool> = None;

    for part in &affix.parts {
        // `-о-`, `-е-`: the linking vowel of a compound, which `compound` supplies itself.
        if part.starts_with('-') && part.ends_with('-') {
            continue;
        }
        if part.ends_with('-') && !part.starts_with('-') {
            prefixes.push(map_slavic_prefix_to_qru(lang, part));
        } else if part.starts_with('-') && !part.ends_with('-') {
            suffixes.push(map_slavic_suffix_to_qru(lang, part));
        } else {
            let norm = normalize_lookup_key(lang, part);
            if let Some(targets) = slavic_to_qru.get(&(lang.to_owned(), norm))
                && let Some((qru_root, root_pos)) = targets.first()
            {
                first_stem_is_verb.get_or_insert(root_pos == "verb");
                stems.push((qru_root.clone(), part.clone()));
                continue;
            }
            let ortho_stem = slavic_ortho_to_ruthenian(lang, part);
            let bare = ortho_stem.trim_end_matches('\'');
            if known_roots.contains(bare) {
                first_stem_is_verb.get_or_insert(bare.ends_with("tj"));
                stems.push((bare.to_owned(), part.clone()));
            }
        }
    }

    if stems.is_empty() {
        return None;
    }

    let primary_root = stems.first()?.0.clone();
    let mut steps = vec![format!(
        "etym_template({}): {} -> root={primary_root}",
        affix.kind,
        affix.parts.join(" + ")
    )];

    let mut formed = if stems.len() >= 2 && matches!(affix.kind, "compound" | "af" | "ety_af") {
        let mut acc = stems.first()?.0.clone();
        for (rhs, _) in stems.iter().skip(1) {
            acc = compound(&acc, rhs);
        }
        steps.push(format!("compound(§8.6): -> {acc}"));
        acc
    } else {
        primary_root.clone()
    };

    // Strip inflectional ending from base before attaching a suffix
    if !suffixes.is_empty() {
        // Only a verb ends in an infinitive: `matj` + `-ka` is not `m` + `ka`.
        let verb_stem = if first_stem_is_verb == Some(true) {
            formed
                .strip_suffix("atj")
                .or_else(|| formed.strip_suffix("itj"))
                .or_else(|| formed.strip_suffix("jetj"))
                .or_else(|| formed.strip_suffix("tj"))
        } else {
            None
        };
        let base_stem = verb_stem
            .or_else(|| formed.strip_suffix("yj"))
            .or_else(|| formed.strip_suffix("ij"))
            .or_else(|| formed.strip_suffix("ja"))
            .or_else(|| formed.strip_suffix("je"))
            .or_else(|| formed.strip_suffix('a'))
            .or_else(|| formed.strip_suffix('o'))
            .or_else(|| formed.strip_suffix('j'))
            .unwrap_or(&formed)
            .to_owned();
        let mut s = base_stem;
        for suf in &suffixes {
            // Avoid double letters at trivial seam (e.g. `car` + `ica` -> `carica`, `vod` + `nyj` -> `vodnyj`)
            s.push_str(suf);
        }
        steps.push(format!("suffix(§8): +{} -> {s}", suffixes.join("+")));
        formed = s;
    }

    if !prefixes.is_empty() {
        let mut pfx = String::new();
        for p in &prefixes {
            pfx.push_str(p);
        }
        formed = format!("{pfx}{formed}");
        steps.push(format!("prefix(§8.5): {pfx}- -> {formed}"));
    }

    // Ensure verb infinitive ends in `-tj` when replaying a verb derivation
    if pos == "verb" && !formed.ends_with("tj") && !formed.ends_with("t'") {
        if let Some(stem) = formed.strip_suffix('t') {
            formed = format!("{stem}tj");
        }
    }

    let final_qru = sanitize_to_ruthenian_ascii(&formed);
    // A replay that could not resolve every stem (`voda` + ? for Russian `водолей`)
    // or that reproduces its own root has derived nothing: the word must not be
    // filed under the root's headword.
    let stem_parts = affix
        .parts
        .iter()
        .filter(|p| !p.starts_with('-') && !p.ends_with('-'))
        .count();
    if final_qru.is_empty()
        || stems.len() < stem_parts
        || final_qru
            .trim_end_matches('\'')
            .eq_ignore_ascii_case(primary_root.trim_end_matches('\''))
    {
        return None;
    }
    // The replay must have the consonants of the attested word, read with the
    // Ruthenian root in place of the source one (`carica` is `cisarica`): a
    // stacked suffix or a lost stem is a word nobody ever said.
    let mut expected = consonants(&slavic_ortho_to_ruthenian(lang, attested));
    for (qru_root, raw_part) in &stems {
        let source_root = consonants(&slavic_ortho_to_ruthenian(lang, raw_part));
        if !source_root.is_empty() {
            expected = expected.replacen(&source_root, &consonants(qru_root), 1);
        }
    }
    if consonants(&final_qru) != expected || (final_qru.contains('-') && !attested.contains('-')) {
        return None;
    }
    Some((final_qru, primary_root, steps))
}

/// Extract clean `CompiledSense` list for a `RawEntry` along with the raw count of non-inflectional senses.
fn extract_entry_senses(lang: &str, entry: &RawEntry) -> (Vec<CompiledSense>, usize) {
    let mut senses = Vec::new();
    let mut raw_count = 0usize;

    for s in &entry.senses {
        if is_sense_inflectional_form_of(entry, s) {
            continue;
        }
        raw_count += 1;
        let glosses = extract_sense_glosses(s);
        let mut source_langs = BTreeSet::new();
        source_langs.insert(lang.to_owned());
        let mut english_lemmas = BTreeSet::new();
        if lang == "en" {
            english_lemmas.insert(entry.word.trim().to_owned());
        }
        if !glosses.is_empty() {
            senses.push(CompiledSense {
                glosses,
                source_langs,
                english_lemmas,
                tags: s.tags.iter().cloned().collect(),
            });
        }
    }

    // Guarantee every lemma has at least 1 sense count accounted for if `senses` was empty
    if raw_count == 0 {
        raw_count = entry.senses.len();
        for s in &entry.senses {
            let glosses = extract_sense_glosses(s);
            if !glosses.is_empty() {
                let mut source_langs = BTreeSet::new();
                source_langs.insert(lang.to_owned());
                let mut english_lemmas = BTreeSet::new();
                if lang == "en" {
                    english_lemmas.insert(entry.word.trim().to_owned());
                }
                senses.push(CompiledSense {
                    glosses,
                    source_langs,
                    english_lemmas,
                    tags: s.tags.iter().cloned().collect(),
                });
            }
        }
    }

    (senses, raw_count)
}

/// Adapt a Classical etymon (Latin / Ancient Greek / Sanskrit) via §12.3 using Layer 0 oblique stems.
fn adapt_classical_etymon(
    cl: ClassicalLang,
    etymon_word: &str,
    pos: &str,
    layer0: &Layer0Index,
) -> (String, String, Vec<String>) {
    let key = normalize_lookup_key(cl.prefix(), etymon_word);
    match cl {
        ClassicalLang::Latin => {
            let genitive = layer0.latin_genitives.get(&key).map(String::as_str);
            let adapted = adapt_latin(etymon_word, genitive, pos);
            let qru = sanitize_to_ruthenian_ascii(&adapted.ruthenian);
            let mut steps = vec![format!(
                "adapt_latin(§12.3 {}): {} (gen={}) -> {}",
                adapted.rule_applied,
                etymon_word,
                genitive.unwrap_or("none"),
                qru
            )];
            for s in adapted.steps {
                steps.push(format!("{}: {} -> {}", s.rule, s.before, s.after));
            }
            (qru, format!("la:{etymon_word}"), steps)
        }
        ClassicalLang::Greek => {
            let input = layer0
                .greek_romanizations
                .get(&key)
                .map(String::as_str)
                .unwrap_or(etymon_word);
            let adapted = adapt_greek(input, pos);
            let qru = sanitize_to_ruthenian_ascii(&adapted.ruthenian);
            let mut steps = vec![format!(
                "adapt_greek(§12.3 {}): {} -> {}",
                adapted.rule_applied, etymon_word, qru
            )];
            for s in adapted.steps {
                steps.push(format!("{}: {} -> {}", s.rule, s.before, s.after));
            }
            (qru, format!("grc:{etymon_word}"), steps)
        }
        ClassicalLang::Sanskrit => {
            let input = layer0
                .sanskrit_stems
                .get(&key)
                .map(String::as_str)
                .unwrap_or(etymon_word);
            let adapted = adapt_sanskrit(input, pos);
            let qru = sanitize_to_ruthenian_ascii(&adapted.ruthenian);
            let mut steps = vec![format!(
                "adapt_sanskrit(§12.3 {}): {} -> {}",
                adapted.rule_applied, etymon_word, qru
            )];
            for s in adapted.steps {
                steps.push(format!("{}: {} -> {}", s.rule, s.before, s.after));
            }
            (qru, format!("sa:{etymon_word}"), steps)
        }
    }
}

/// Insert or merge a compiled entry into `entries`, preserving higher-priority
/// layers when a lower-priority source merges onto an existing headword.
#[allow(clippy::too_many_arguments)]
fn upsert_entry(
    entries: &mut BTreeMap<(String, String), CompiledEntry>,
    qru: String,
    pos: String,
    layer: Layer,
    confidence: Confidence,
    source_etymon: Option<String>,
    derivation_steps: Vec<String>,
    lang: &str,
    raw_word: &str,
    senses: Vec<CompiledSense>,
    english_origin: Option<EnglishOrigin>,
    word_family_root: Option<String>,
) -> Layer {
    let key = (qru.clone(), pos.clone());
    let entry = entries.entry(key).or_insert_with(|| CompiledEntry {
        word: qru,
        pos,
        provenance: Provenance {
            layer,
            source_etymon: source_etymon.clone(),
            pie_root: None,
            pbs_etymon: None,
            derivation_steps: derivation_steps.clone(),
            attested_sources: BTreeMap::new(),
            tier: SourceTier::from_lang_code(lang),
            confidence,
            english_origin,
            doublet_of: None,
            ocs_doublet: None,
        },
        senses: Vec::new(),
        synonyms: Vec::new(),
        syllables: Vec::new(),
        forms: Vec::new(),
        word_family_root: word_family_root.clone(),
        derived_words: BTreeSet::new(),
    });

    // If a stronger layer is now supplying this headword (e.g. Layer 2 over Layer 5),
    // upgrade provenance; otherwise keep the existing higher-priority layer (e.g. §12.3
    // inherited Slavic wins over Sanskrit collision!).
    if layer < entry.provenance.layer {
        entry.provenance.layer = layer;
        entry.provenance.confidence = confidence;
        if source_etymon.is_some() {
            entry.provenance.source_etymon = source_etymon;
        }
        if !derivation_steps.is_empty() {
            entry.provenance.derivation_steps = derivation_steps;
        }
    }
    if entry.provenance.english_origin.is_none() && english_origin.is_some() {
        entry.provenance.english_origin = english_origin;
    }
    if entry.word_family_root.is_none() && word_family_root.is_some() {
        entry.word_family_root = word_family_root;
    }
    entry.provenance.add_source(lang, raw_word);
    merge_senses(&mut entry.senses, senses);
    entry.provenance.layer
}

/// Run the full 5-layer deterministic compilation pipeline.
pub fn compile_lexicon(config: &CompileConfig) -> Result<CompiledLexicon, CompileError> {
    // 0. Manifest verification
    let manifest = verify_manifest(&config.dumps_dir, config.verify_manifest)?;

    // 1. Layer 0: PIE, PBS, Latin, Ancient Greek, Sanskrit ancestor indexes
    let mut layer0 = load_layer0(&config.dumps_dir, config.max_entries_per_lang)?;

    // 2. Layer 1: Proto-Slavic roots + §2.6a OCS doublets + commuting-square scoreboard
    let Layer1Output {
        mut entries,
        descendant_index,
        psl_etymon_index,
        mut known_roots,
        commuting_report,
        cognate_rows,
        mut grammatical_hints,
    } = run_layer1(&config.dumps_dir, &mut layer0, config.max_entries_per_lang)?;

    let mut audit = SupersetAudit::default();
    let mut wiktionary_pcfp: BTreeMap<String, Vec<ParadigmTable>> = BTreeMap::new();
    let mut word_families: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();

    // Seed Slavic -> Ruthenian index from Layer 1 descendants
    let mut slavic_to_qru: BTreeMap<(String, String), Vec<(String, String)>> = BTreeMap::new();
    for ((lang, norm_w), links) in &descendant_index {
        let targets = slavic_to_qru
            .entry((lang.clone(), norm_w.clone()))
            .or_default();
        for link in links {
            let pair = (link.qru_word.clone(), link.pos.clone());
            if !targets.contains(&pair) {
                targets.push(pair);
            }
        }
    }

    // Deferred pool for Slavic lemmas not covered by Layers 1–3
    let mut pending_layer5: Vec<PendingLayer5> = Vec::new();
    let mut pending_lookup: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();

    // 3. Stream all Slavic dumps in deterministic order (Layers 1 join, 2, 3, deferred 5)
    for &(lang, filename) in SLAVIC_DUMPS {
        let path = config.dumps_dir.join(filename);
        if !path.exists() {
            continue;
        }
        let file = File::open(&path).map_err(|e| CompileError::Io {
            path: path.display().to_string(),
            source: e,
        })?;
        let reader = BufReader::with_capacity(128 * 1024, file);
        let mut seen_lemmas = 0usize;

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

            if is_inflectional_form_of_entry(&raw) {
                *audit.form_of_skipped.entry(lang.to_owned()).or_default() += 1;
                continue;
            }

            // Collect real Wiktionary noun paradigms for PCFP station (RU/UK/PL)
            if matches!(lang, "ru" | "uk" | "pl") {
                let pcfp_list = wiktionary_pcfp.entry(lang.to_owned()).or_default();
                if pcfp_list.len() < PCFP_MAX_PER_LANG
                    && let Some(tbl) = extract_wiktionary_noun_pcfp(lang, &raw)
                {
                    pcfp_list.push(tbl);
                }
            }

            let raw_word = raw.word.trim().to_owned();
            let norm_word = normalize_lookup_key(lang, &raw_word);
            let pos = canonical_pos(&raw.pos).to_owned();
            let (senses, sense_count) = extract_entry_senses(lang, &raw);
            let tier_weight = if matches!(lang, "ru" | "uk" | "be") {
                2
            } else {
                1
            };
            let entry_hints = extract_grammatical_hints(&raw, tier_weight);

            // Step A: Layer 1 cognate join (descendant tree OR upward `sla-pro` / Polish Etymology tree)
            let mut matched_layer1: Option<(String, String, Option<String>)> = None;
            if let Some(links) = descendant_index.get(&(lang.to_owned(), norm_word.clone())) {
                // Prefer exact POS match, non-OCS link for East/West Slavic
                let chosen = links
                    .iter()
                    .find(|l| l.pos == pos && !l.via_ocs)
                    .or_else(|| links.iter().find(|l| l.pos == pos))
                    .or_else(|| links.first());
                if let Some(link) = chosen {
                    matched_layer1 = Some((link.qru_word.clone(), link.pos.clone(), None));
                }
            }
            if matched_layer1.is_none()
                && let Some(psl_norm) = extract_psl_etymon(&raw)
            {
                if let Some((qru_w, qru_p)) = psl_etymon_index.get(&psl_norm) {
                    // A word of another part of speech is derived from the etymon,
                    // not its reflex: Polish `pisarz` is no form of `pisatj`.
                    if qru_p == &pos {
                        matched_layer1 =
                            Some((qru_w.clone(), pos.clone(), Some(format!("*{psl_norm}"))));
                    }
                } else {
                    // Derive directly via §2.6 sound law if this PSl etymon wasn't in ProtoSlavic.jsonl
                    let trace = slovnik_phonology::derive_psl(&psl_norm);
                    let qru_w = sanitize_to_ruthenian_ascii(&trace.output);
                    if !qru_w.is_empty() {
                        matched_layer1 = Some((qru_w, pos.clone(), Some(format!("*{psl_norm}"))));
                    }
                }
            }

            // The descendant tree is trusted as is. The upward path is not: a word
            // merely *derived from* a Proto-Slavic etymon (Polish `głowić`, Czech
            // `hlavička` under `*golva`) is not its reflex and keeps its own headword
            // through the later layers instead of polluting the root's entry.
            // Proper names (Czech surname `Voda`) never join a common word's entry.
            let is_name = raw_word.chars().next().is_some_and(char::is_uppercase);
            let matched_layer1 = matched_layer1.filter(|(qru_w, _, upward)| {
                !is_name
                    && (upward.is_none()
                        || same_consonants(&slavic_ortho_to_ruthenian(lang, &raw_word), qru_w))
            });

            if let Some((qru_w, target_pos, extra_psl)) = matched_layer1 {
                let steps = extra_psl
                    .as_ref()
                    .map(|p| vec![format!("upward_psl({lang}): {raw_word} <- {p} -> {qru_w}")])
                    .unwrap_or_default();
                let effective_layer = upsert_entry(
                    &mut entries,
                    qru_w.clone(),
                    target_pos.clone(),
                    Layer::Layer1ProtoSlavic,
                    Confidence::ExactSoundLaw,
                    extra_psl,
                    steps,
                    lang,
                    &raw_word,
                    senses,
                    None,
                    Some(qru_w.clone()),
                );
                let pair = (qru_w, target_pos);
                grammatical_hints
                    .entry(pair.clone())
                    .or_default()
                    .merge(&entry_hints);
                let idx_list = slavic_to_qru
                    .entry((lang.to_owned(), norm_word))
                    .or_default();
                if !idx_list.contains(&pair) {
                    idx_list.push(pair);
                }
                audit.record_mapped(lang, sense_count, effective_layer, None);
                seen_lemmas += 1;
                if let Some(limit) = config.max_entries_per_lang
                    && seen_lemmas >= limit
                {
                    break;
                }
                continue;
            }

            // Step B: Layer 3 Learned Loan (§12.3 Latin / Ancient Greek / Sanskrit)
            if let Some(cl_etym) = extract_classical_etymon(&raw) {
                let (qru_w, etym_tag, steps) =
                    adapt_classical_etymon(cl_etym.lang, &cl_etym.word, &pos, &layer0);
                // Enforce §12.3 Sanskrit collision rule: if an inherited Slavic word already
                // occupies this `(qru_w, pos)`, inherited wins (`upsert_entry` keeps lower Layer!).
                let effective_layer = upsert_entry(
                    &mut entries,
                    qru_w.clone(),
                    pos.clone(),
                    Layer::Layer3LearnedLoan,
                    Confidence::EtymonLoan,
                    Some(etym_tag),
                    steps,
                    lang,
                    &raw_word,
                    senses,
                    None,
                    None,
                );
                let pair = (qru_w, pos);
                grammatical_hints
                    .entry(pair.clone())
                    .or_default()
                    .merge(&entry_hints);
                let idx_list = slavic_to_qru
                    .entry((lang.to_owned(), norm_word))
                    .or_default();
                if !idx_list.contains(&pair) {
                    idx_list.push(pair);
                }
                audit.record_mapped(lang, sense_count, effective_layer, None);
                seen_lemmas += 1;
                if let Some(limit) = config.max_entries_per_lang
                    && seen_lemmas >= limit
                {
                    break;
                }
                continue;
            }

            // Step C1: Layer 2 Derivation Replay from `af`/`prefix`/`suffix`/`compound`
            // A replay is kept only when it has the consonants of the attested
            // word: stacked suffixes (`bjezobraznik` + `-nica`), dropped stems and
            // half-resolved compounds otherwise yield words nobody ever said. A
            // rejected word keeps its attested shape through the steps below.
            if let Some(affix) = extract_affix_etymon(&raw)
                && let Some((qru_w, root, steps)) = try_replay_derivation(
                    lang,
                    &pos,
                    &raw_word,
                    &affix,
                    &slavic_to_qru,
                    &known_roots,
                )
            {
                let effective_layer = upsert_entry(
                    &mut entries,
                    qru_w.clone(),
                    pos.clone(),
                    Layer::Layer2DerivationReplay,
                    Confidence::DerivationRule,
                    Some(format!("{lang}:{} ({})", raw_word, affix.parts.join("+"))),
                    steps,
                    lang,
                    &raw_word,
                    senses,
                    None,
                    Some(root.clone()),
                );
                word_families
                    .entry(root.clone())
                    .or_default()
                    .insert((qru_w.clone(), pos.clone()));
                for root_pos in ["noun", "verb", "adj"] {
                    if let Some(root_entry) = entries.get_mut(&(root.clone(), root_pos.to_owned()))
                    {
                        root_entry.derived_words.insert(qru_w.clone());
                        break;
                    }
                }
                known_roots.insert(qru_w.clone());
                let pair = (qru_w, pos);
                grammatical_hints
                    .entry(pair.clone())
                    .or_default()
                    .merge(&entry_hints);
                let idx_list = slavic_to_qru
                    .entry((lang.to_owned(), norm_word))
                    .or_default();
                if !idx_list.contains(&pair) {
                    idx_list.push(pair);
                }
                audit.record_mapped(lang, sense_count, effective_layer, None);
                seen_lemmas += 1;
                if let Some(limit) = config.max_entries_per_lang
                    && seen_lemmas >= limit
                {
                    break;
                }
                continue;
            }

            // Step C2: Layer 2 Morphological Segmentation against known Layer 1 root inventory
            let ortho_candidate = slavic_ortho_to_ruthenian(lang, &raw_word);
            if !ortho_candidate.contains(' ')
                && ortho_candidate.len() >= 4
                && let Some(seg) = segment_slavic_word(&ortho_candidate, &known_roots)
                && (!seg.prefix.is_empty() || !seg.suffix.is_empty())
                // `brat` is not `br` + `at`: a root has at least three letters.
                && seg.root.len() >= 3
                && !seg.root.starts_with('-')
            {
                let steps = vec![format!(
                    "morph_segment({lang}): {raw_word} -> {}+{}+{}",
                    seg.prefix, seg.root, seg.suffix
                )];
                let effective_layer = upsert_entry(
                    &mut entries,
                    ortho_candidate.clone(),
                    pos.clone(),
                    Layer::Layer2MorphSegmentation,
                    Confidence::DerivationRule,
                    Some(format!("root:{}", seg.root)),
                    steps,
                    lang,
                    &raw_word,
                    senses,
                    None,
                    Some(seg.root.clone()),
                );
                word_families
                    .entry(seg.root.clone())
                    .or_default()
                    .insert((ortho_candidate.clone(), pos.clone()));
                for root_pos in ["noun", "verb", "adj"] {
                    if let Some(root_entry) =
                        entries.get_mut(&(seg.root.clone(), root_pos.to_owned()))
                    {
                        root_entry.derived_words.insert(ortho_candidate.clone());
                        break;
                    }
                }
                let pair = (ortho_candidate, pos);
                grammatical_hints
                    .entry(pair.clone())
                    .or_default()
                    .merge(&entry_hints);
                let idx_list = slavic_to_qru
                    .entry((lang.to_owned(), norm_word))
                    .or_default();
                if !idx_list.contains(&pair) {
                    idx_list.push(pair);
                }
                audit.record_mapped(lang, sense_count, effective_layer, None);
                seen_lemmas += 1;
                if let Some(limit) = config.max_entries_per_lang
                    && seen_lemmas >= limit
                {
                    break;
                }
                continue;
            }

            // Step D: Defer to Layer 5 pool until English translations supply cross-Slavic alignment
            let idx = pending_layer5.len();
            pending_lookup
                .entry((lang.to_owned(), norm_word.clone()))
                .or_default()
                .push(idx);
            pending_layer5.push(PendingLayer5 {
                lang: lang.to_owned(),
                raw_word,
                pos,
                senses,
                raw_sense_count: sense_count,
                hints: entry_hints,
            });

            seen_lemmas += 1;
            if let Some(limit) = config.max_entries_per_lang
                && seen_lemmas >= limit
            {
                break;
            }
        }
    }

    // 4. Stream `English.jsonl`: Translation Join + Layer 3/4 English Superset!
    // Also record cross-Slavic alignment hints for deferred Layer 5 entries AND
    // collect English concept -> Ruthenian headwords for §12.4 synonym ranking & colexification.
    let mut concept_map: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    let mut translation_evidence = crate::equivalents::TranslationEvidence::default();
    let mut pending_cognates: BTreeMap<usize, BTreeMap<String, Vec<String>>> = BTreeMap::new();
    let mut pending_en_attachments: BTreeMap<usize, Vec<(String, Vec<CompiledSense>)>> =
        BTreeMap::new();

    let en_path = config.dumps_dir.join("English.jsonl");
    if en_path.exists() {
        let file = File::open(&en_path).map_err(|e| CompileError::Io {
            path: en_path.display().to_string(),
            source: e,
        })?;
        let reader = BufReader::with_capacity(128 * 1024, file);
        let mut seen_en = 0usize;

        for line_res in reader.lines() {
            let line = line_res.map_err(|e| CompileError::Io {
                path: en_path.display().to_string(),
                source: e,
            })?;
            if line.trim().is_empty() {
                continue;
            }
            let Ok(raw) = serde_json::from_str::<RawEntry>(&line) else {
                continue;
            };

            if is_inflectional_form_of_entry(&raw) {
                *audit.form_of_skipped.entry("en".to_owned()).or_default() += 1;
                continue;
            }

            let raw_word = raw.word.trim().to_owned();
            let pos = canonical_pos(&raw.pos).to_owned();
            let (senses, sense_count) = extract_entry_senses("en", &raw);
            let concept_key = format!("{} ({pos})", raw_word.to_lowercase());

            // Collect all Slavic translations from top-level and sense-level `translations[]`
            // (stripping combining acute U+0301 and ё->е!).
            // Which Slavic word renders which sense: the evidence definitions rest on.
            let one_sense = raw.senses.len() == 1;
            let labelled =
                raw.translations
                    .iter()
                    .map(|tr| (tr, ""))
                    .chain(raw.senses.iter().flat_map(|sense| {
                        let label = sense.glosses.last().map_or("", String::as_str);
                        sense.translations.iter().map(move |tr| (tr, label))
                    }));
            for (tr, sense_label) in labelled {
                let label = tr
                    .sense
                    .as_deref()
                    .filter(|l| !l.trim().is_empty())
                    .unwrap_or(sense_label);
                if let (Some(code), Some(word)) = (tr.effective_lang_code(), tr.word.as_deref())
                    && (!label.trim().is_empty() || one_sense)
                {
                    translation_evidence.record(&raw_word, &pos, label, code, word);
                }
            }

            let mut slavic_targets: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for tr in raw
                .translations
                .iter()
                .chain(raw.senses.iter().flat_map(|s| s.translations.iter()))
            {
                let Some(code) = tr.effective_lang_code() else {
                    continue;
                };
                if !matches!(
                    code,
                    "ru" | "uk" | "be" | "pl" | "cu" | "orv" | "cs" | "sh" | "bg"
                ) {
                    continue;
                }
                let Some(ref tr_word) = tr.word else {
                    continue;
                };
                let norm_tr = normalize_lookup_key(code, tr_word);
                if norm_tr.is_empty() {
                    continue;
                }
                let list = slavic_targets.entry(code.to_owned()).or_default();
                if !list.contains(&norm_tr) {
                    list.push(norm_tr);
                }
            }

            // Join against already-compiled Slavic entries AND pending Layer 5 entries!
            let mut matched_qru_keys: BTreeSet<(String, String)> = BTreeSet::new();
            let mut matched_pending_indices: BTreeSet<usize> = BTreeSet::new();

            for (tr_lang, tr_words) in &slavic_targets {
                for tr_norm in tr_words {
                    if let Some(qru_list) = slavic_to_qru.get(&(tr_lang.clone(), tr_norm.clone())) {
                        // Prefer POS match if available, otherwise take all matched headwords
                        let pos_matched: Vec<_> = qru_list
                            .iter()
                            .filter(|(_, p)| p == &pos)
                            .cloned()
                            .collect();
                        let chosen = if !pos_matched.is_empty() {
                            pos_matched
                        } else {
                            qru_list.iter().take(2).cloned().collect()
                        };
                        for pair in chosen {
                            matched_qru_keys.insert(pair);
                        }
                    }
                    if let Some(p_idxs) = pending_lookup.get(&(tr_lang.clone(), tr_norm.clone())) {
                        for &idx in p_idxs {
                            matched_pending_indices.insert(idx);
                            // Feed cross-Slavic cognate hints to pending Layer 5 entries!
                            if slavic_targets.len() >= 2 {
                                let cog_map = pending_cognates.entry(idx).or_default();
                                for (other_lang, other_words) in &slavic_targets {
                                    if other_lang != tr_lang {
                                        let dest = cog_map.entry(other_lang.clone()).or_default();
                                        for ow in other_words {
                                            if !dest.contains(ow) {
                                                dest.push(ow.clone());
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if !matched_qru_keys.is_empty() || !matched_pending_indices.is_empty() {
                let mut best_layer = Layer::Layer5FallbackOrtho;
                for qru_key in &matched_qru_keys {
                    if let Some(entry) = entries.get_mut(qru_key) {
                        entry.provenance.add_source("en", &raw_word);
                        if entry.provenance.english_origin.is_none() {
                            entry.provenance.english_origin =
                                Some(EnglishOrigin::SlavicTranslationJoined);
                        }
                        merge_senses(&mut entry.senses, senses.clone());
                        if entry.provenance.layer < best_layer {
                            best_layer = entry.provenance.layer;
                        }
                    }
                    concept_map
                        .entry(concept_key.clone())
                        .or_default()
                        .insert(qru_key.clone());
                }
                for &p_idx in &matched_pending_indices {
                    pending_en_attachments
                        .entry(p_idx)
                        .or_default()
                        .push((raw_word.clone(), senses.clone()));
                }
                audit.record_mapped(
                    "en",
                    sense_count,
                    best_layer,
                    Some(EnglishOrigin::SlavicTranslationJoined),
                );
            } else if let Some(cl_etym) = extract_classical_etymon(&raw) {
                // English entry with no Slavic translation, but Latin/Greek/Sanskrit etymon -> Layer 3!
                let (qru_w, etym_tag, steps) =
                    adapt_classical_etymon(cl_etym.lang, &cl_etym.word, &pos, &layer0);
                let effective_layer = upsert_entry(
                    &mut entries,
                    qru_w.clone(),
                    pos.clone(),
                    Layer::Layer3LearnedLoan,
                    Confidence::EtymonLoan,
                    Some(etym_tag),
                    steps,
                    "en",
                    &raw_word,
                    senses,
                    Some(EnglishOrigin::Layer3LearnedLoan),
                    None,
                );
                concept_map
                    .entry(concept_key)
                    .or_default()
                    .insert((qru_w, pos));
                audit.record_mapped(
                    "en",
                    sense_count,
                    effective_layer,
                    Some(EnglishOrigin::Layer3LearnedLoan),
                );
            } else {
                // Layer 4 Modern Loan: IPA if present, else deterministic English spelling adaptation!
                let ipa_opt = extract_best_ipa(&raw.sounds);
                let (layer, conf, en_orig, ipa_input) = if let Some(ipa) = ipa_opt {
                    (
                        Layer::Layer4ModernIpaLoan,
                        Confidence::IpaLoan,
                        EnglishOrigin::Layer4IpaLoan,
                        ipa,
                    )
                } else {
                    (
                        Layer::Layer4ModernSpellingLoan,
                        Confidence::SpellingLoan,
                        EnglishOrigin::Layer4SpellingLoan,
                        "",
                    )
                };
                let adapted = adapt_modern_ipa(ipa_input, &raw_word, &pos);
                let qru_w = sanitize_to_ruthenian_ascii(&adapted.ruthenian);
                let mut steps = vec![format!(
                    "adapt_modern({}): en:{raw_word} -> {qru_w}",
                    adapted.rule_applied
                )];
                for s in adapted.steps {
                    steps.push(format!("{}: {} -> {}", s.rule, s.before, s.after));
                }
                let effective_layer = upsert_entry(
                    &mut entries,
                    qru_w.clone(),
                    pos.clone(),
                    layer,
                    conf,
                    Some(format!("en:{raw_word}")),
                    steps,
                    "en",
                    &raw_word,
                    senses,
                    Some(en_orig),
                    None,
                );
                concept_map
                    .entry(concept_key)
                    .or_default()
                    .insert((qru_w, pos));
                audit.record_mapped("en", sense_count, effective_layer, Some(en_orig));
            }

            seen_en += 1;
            if let Some(limit) = config.max_entries_per_lang
                && seen_en >= limit
            {
                break;
            }
        }
    }

    // 5. Finalize Layer 5: Resolve ALL remaining Slavic lemmas with cognate alignment or ortho fallback
    for (idx, item) in pending_layer5.into_iter().enumerate() {
        let aligned_map = pending_cognates.remove(&idx).unwrap_or_default();
        let (qru_w, was_aligned, steps) =
            cognate_aligned_fallback(&item.lang, &item.raw_word, &aligned_map);
        let (layer, conf) = if was_aligned {
            (Layer::Layer5FallbackAligned, Confidence::CognateAligned)
        } else {
            (
                Layer::Layer5FallbackOrtho,
                Confidence::UnreconstructedFallback,
            )
        };

        let effective_layer = upsert_entry(
            &mut entries,
            qru_w.clone(),
            item.pos.clone(),
            layer,
            conf,
            Some(format!("{}:{}", item.lang, item.raw_word)),
            steps,
            &item.lang,
            &item.raw_word,
            item.senses,
            None,
            None,
        );
        grammatical_hints
            .entry((qru_w.clone(), item.pos.clone()))
            .or_default()
            .merge(&item.hints);

        // Attach any English translations that pointed to this pending Slavic entry
        if let Some(en_list) = pending_en_attachments.remove(&idx) {
            let key = (qru_w.clone(), item.pos.clone());
            for (en_word, en_senses) in en_list {
                let concept_key = format!("{} ({})", en_word.to_lowercase(), item.pos);
                if let Some(entry) = entries.get_mut(&key) {
                    entry.provenance.add_source("en", &en_word);
                    if entry.provenance.english_origin.is_none() {
                        entry.provenance.english_origin =
                            Some(EnglishOrigin::SlavicTranslationJoined);
                    }
                    merge_senses(&mut entry.senses, en_senses);
                }
                concept_map
                    .entry(concept_key)
                    .or_default()
                    .insert(key.clone());
            }
        }

        audit.record_mapped(&item.lang, item.raw_sense_count, effective_layer, None);
    }

    // 5b. Apply §2.1 & §3.2–§3.7 noun citation-form normalization using Wiktionary
    //     gender & animacy hints (masculine hushing `-j` stripping, feminine i-stem
    //     `'` mark, animate noun capitalization) BEFORE synonym ranking & paradigms!
    let mut rename_map: BTreeMap<(String, String), String> = BTreeMap::new();
    let mut normalized_entries: BTreeMap<(String, String), CompiledEntry> = BTreeMap::new();
    for ((old_word, pos), mut entry) in entries {
        let new_word = if let Some(hints) = grammatical_hints.get(&(old_word.clone(), pos.clone()))
        {
            apply_section_2_1_citation_form(&old_word, &pos, hints)
        } else {
            old_word.clone()
        };
        let new_word = long_adjective_citation(&new_word, &pos, &entry.provenance);
        if new_word != old_word {
            rename_map.insert((old_word.clone(), pos.clone()), new_word.clone());
            entry
                .provenance
                .derivation_steps
                .push(format!("citation_norm(§2.1): {old_word} -> {new_word}"));
            entry.word = new_word.clone();
        }
        let new_key = (new_word, pos);
        if let Some(existing) = normalized_entries.get_mut(&new_key) {
            if entry.provenance.layer < existing.provenance.layer {
                existing.provenance.layer = entry.provenance.layer;
                existing.provenance.confidence = entry.provenance.confidence;
            }
            for (l, ws) in entry.provenance.attested_sources {
                for w in ws {
                    existing.provenance.add_source(&l, &w);
                }
            }
            merge_senses(&mut existing.senses, entry.senses);
            existing.derived_words.extend(entry.derived_words);
        } else {
            normalized_entries.insert(new_key, entry);
        }
    }
    let mut entries = normalized_entries;

    if !rename_map.is_empty() {
        let map_noun_name = |w: &str| -> String {
            rename_map
                .get(&(w.to_owned(), "noun".to_owned()))
                .cloned()
                .unwrap_or_else(|| w.to_owned())
        };
        for entry in entries.values_mut() {
            if let Some(ref d) = entry.provenance.doublet_of {
                entry.provenance.doublet_of = Some(map_noun_name(d));
            }
            if let Some(ref d) = entry.provenance.ocs_doublet {
                entry.provenance.ocs_doublet = Some(map_noun_name(d));
            }
            if let Some(ref r) = entry.word_family_root {
                entry.word_family_root = Some(map_noun_name(r));
            }
            if !entry.derived_words.is_empty() {
                entry.derived_words = entry
                    .derived_words
                    .iter()
                    .map(|w| map_noun_name(w))
                    .collect();
            }
        }
        for set in concept_map.values_mut() {
            let updated: BTreeSet<(String, String)> = set
                .iter()
                .map(|(w, p)| {
                    let nw = rename_map
                        .get(&(w.clone(), p.clone()))
                        .cloned()
                        .unwrap_or_else(|| w.clone());
                    (nw, p.clone())
                })
                .collect();
            *set = updated;
        }
        let mut updated_families: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
        for (root, kids) in word_families {
            let new_root = map_noun_name(&root);
            let dest = updated_families.entry(new_root).or_default();
            for (w, p) in kids {
                let nw = rename_map
                    .get(&(w.clone(), p.clone()))
                    .cloned()
                    .unwrap_or(w);
                dest.insert((nw, p));
            }
        }
        word_families = updated_families;
        for pie_rec in layer0.pie_catalog.values_mut() {
            if !pie_rec.ruthenian_descendants.is_empty() {
                pie_rec.ruthenian_descendants = pie_rec
                    .ruthenian_descendants
                    .iter()
                    .map(|w| map_noun_name(w))
                    .collect();
            }
        }
    }

    // 6. HARD CHECKED INVARIANT: 100.00% Superset Totality Audit!
    audit.total_qru_entries = entries.len();
    let unique_words: BTreeSet<&str> = entries.keys().map(|(w, _)| w.as_str()).collect();
    audit.total_qru_unique_headwords = unique_words.len();
    for entry in entries.values() {
        *audit
            .layer_counts
            .entry(entry.provenance.layer.as_str().to_owned())
            .or_default() += 1;
    }
    if let Err(msg) = audit.verify_totality() {
        return Err(CompileError::SupersetInvariantViolation(msg));
    }

    // 7. §12.4 Synonym Ranking across shared English concepts (NEVER delete losers!)
    let mut ranked_synonym_updates: BTreeMap<(String, String), Vec<RankedSynonym>> =
        BTreeMap::new();
    for (concept, candidates) in &concept_map {
        if candidates.len() < 2 {
            continue;
        }
        let mut ranked: Vec<(crate::model::EntryRankKey, &CompiledEntry)> = candidates
            .iter()
            .filter_map(|k| entries.get(k).map(|e| (e.rank_key(), e)))
            .collect();
        ranked.sort_by(|a, b| a.0.cmp(&b.0));

        // Attach ranked synonyms (up to top 12 peers) to every participant
        for (_, self_entry) in &ranked {
            let self_key = (self_entry.word.clone(), self_entry.pos.clone());
            let dest = ranked_synonym_updates.entry(self_key).or_default();
            for ((rank_score, _, _, _, _), peer) in ranked.iter().take(12) {
                if peer.word == self_entry.word && peer.pos == self_entry.pos {
                    continue;
                }
                if !dest
                    .iter()
                    .any(|s| s.word == peer.word && s.pos == peer.pos)
                {
                    dest.push(RankedSynonym {
                        word: peer.word.clone(),
                        pos: peer.pos.clone(),
                        layer: peer.provenance.layer,
                        tier: peer.provenance.tier,
                        rank_score: *rank_score,
                        shared_concept: concept.clone(),
                    });
                }
            }
        }
    }
    for (key, mut syns) in ranked_synonym_updates {
        syns.sort_by(|a, b| {
            (a.rank_score, a.tier.rank(), &a.word, &a.pos).cmp(&(
                b.rank_score,
                b.tier.rank(),
                &b.word,
                &b.pos,
            ))
        });
        syns.truncate(16);
        if let Some(entry) = entries.get_mut(&key) {
            entry.synonyms = syns;
        }
    }

    // 8. Build the §12.4-ranked `en -> qru` lexicon (for station and UI text)
    //    from the raw senses, then give every entry its syllables, paradigm and
    //    definitions. Each entry is enriched on its own, in parallel.
    let en_qru_lexicon = crate::qru_site::build_en_qru_lexicon(&entries);
    // A headword is defined by its translation equivalents (see `equivalents`).
    let definitions = translation_evidence.define_all(&entries);
    let mut enriched_vec: Vec<((String, String), CompiledEntry)> = entries.into_iter().collect();
    enriched_vec
        .par_iter_mut()
        .zip(definitions.senses)
        .for_each(|((_, entry), senses)| {
            entry.syllables = syllabify(&entry.word);
            let full_paradigm = entry.gets_full_paradigm();
            entry.forms = generate_forms(&entry.word, &entry.pos, full_paradigm);
            entry.senses = senses;
        });
    let entries: BTreeMap<(String, String), CompiledEntry> = enriched_vec.into_iter().collect();

    Ok(CompiledLexicon {
        manifest,
        entries,
        audit,
        commuting_report,
        cognate_rows,
        layer0,
        wiktionary_pcfp,
        concept_map,
        word_families,
        en_qru_lexicon,
        english_headwords: definitions.english,
    })
}
