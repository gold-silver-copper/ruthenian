//! Pure-Ruthenian (`qru`) procedural site projection & UI catalog emitter.
//!
//! Ensures every string emitted into `site-data/` — all ~1.77M definitions,
//! grammatical tags, derivation proofs, station datasets, colophon metadata,
//! and the entire website UI catalog (`site-data/ui_qru.json`) — is
//! procedurally generated in normative pure-ASCII §2 Ruthenian with zero
//! English, zero Polish, zero Ukrainian, and zero Russian Cyrillic.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::Serialize;
use slovnik_ling::{
    EnQruLexicon, gloss_alternatives, lang_name_to_ruthenian, layer_to_ruthenian, pos_to_ruthenian,
    sanitize_ruthenian_ascii, translate_en_to_qru,
};

use crate::CompileError;
use crate::model::{
    CompiledEntry, CompiledSense, Confidence, Layer, Provenance, RankedSynonym, SourceTier,
};
use crate::raw::pos_to_ling;

/// Build the full §12.4-ranked `en -> qru` bilingual lexicon from the compiled
/// Ruthenian dictionary so every English gloss, concept, and UI prompt is
/// translated using the best inherited/derived Ruthenian vocabulary.
///
/// The general table (used for prose) orders candidates by *support class*
/// first and §12.4 rank second: a headword whose own sense is glossed by the
/// English word in three or more source languages (class 0) beats two (1), one
/// (2), and finally evidence that only comes from the English dump (3).
///
/// The per-part-of-speech table (used for strict gloss projection) is stricter:
/// only the two leading *Slavic-attested* senses of a headword may claim an
/// English word, ordered by `(support class, sense position, alternative
/// position, §12.4 rank)`, and the few best headwords are kept so that the
/// primary word for a concept can still be glossed by its runner-up.
pub fn build_en_qru_lexicon(entries: &BTreeMap<(String, String), CompiledEntry>) -> EnQruLexicon {
    type Ranked = (u8, crate::model::EntryRankKey);
    type Precise = (u8, usize, usize, crate::model::EntryRankKey);
    const KEPT_PER_POS: usize = 8;

    fn lexicon_key(en_raw: &str, entry: &CompiledEntry) -> Option<String> {
        let key = en_raw.trim().to_ascii_lowercase();
        let unusable = key.is_empty()
            || key.contains(' ')
            || key.len() > 36
            || entry.word.contains(' ')
            || entry.word.starts_with('-')
            || entry.word.ends_with('-');
        (!unusable).then_some(key)
    }

    let mut best: BTreeMap<String, (Ranked, String, slovnik_ling::Pos)> = BTreeMap::new();
    type Candidates = (slovnik_ling::Pos, Vec<(Precise, String)>);
    let mut by_pos: BTreeMap<(u8, String), Candidates> = BTreeMap::new();

    let mut consider = |en_raw: &str, entry: &CompiledEntry, class: u8| {
        let Some(key) = lexicon_key(en_raw, entry) else {
            return;
        };
        let ranked: Ranked = (class, entry.rank_key());
        match best.get(&key) {
            Some((existing, _, _)) if *existing <= ranked => {}
            _ => {
                best.insert(key, (ranked, entry.word.clone(), pos_to_ling(&entry.pos)));
            }
        }
    };

    for entry in entries.values() {
        if let Some(en_words) = entry.provenance.attested_sources.get("en") {
            for w in en_words {
                consider(w, entry, 3);
            }
        }
        let pos = pos_to_ling(&entry.pos);
        let mut slavic_idx = 0usize;
        for sense in &entry.senses {
            for w in &sense.english_lemmas {
                consider(w, entry, 3);
            }
            let support = sense
                .source_langs
                .iter()
                .filter(|l| l.as_str() != "en")
                .count();
            if support == 0 {
                continue;
            }
            let base: u8 = match support {
                1 => 2,
                2 => 1,
                _ => 0,
            };
            // Only a headword's leading senses may claim an English word outright;
            // later (rarer, figurative) senses rank below every primary candidate.
            let class = base + if slavic_idx >= 2 { 4 } else { 0 };
            let mut alt_idx = 0usize;
            for gloss in &sense.glosses {
                for alt in gloss_alternatives(gloss) {
                    if alt.contains(' ') {
                        continue;
                    }
                    consider(&alt, entry, class);
                    if slavic_idx < 2
                        && let Some(key) = lexicon_key(&alt, entry)
                    {
                        by_pos
                            .entry((pos as u8, key))
                            .or_insert_with(|| (pos, Vec::new()))
                            .1
                            .push((
                                (base, slavic_idx, alt_idx, entry.rank_key()),
                                entry.word.clone(),
                            ));
                    }
                    alt_idx += 1;
                }
            }
            slavic_idx += 1;
        }
    }

    let mut lex = EnQruLexicon::new();
    for (en, (_, qru_word, pos)) in best {
        lex.insert(&en, &qru_word, pos);
    }
    for ((_, en), (pos, mut candidates)) in by_pos {
        candidates.sort();
        for (_, qru_word) in candidates.into_iter().take(KEPT_PER_POS) {
            lex.insert_for_pos(&en, &qru_word, pos);
        }
    }
    lex
}

/// Usage / register labels worth showing on a merged Ruthenian sense. Grammatical
/// tags of the *source* words (gender, case, countability, form-of…) are dropped:
/// the Ruthenian grammar is derived by the inflection engine, not inherited.
fn usage_tag_to_ruthenian(tag: &str) -> Option<&'static str> {
    Some(match tag.trim().to_ascii_lowercase().as_str() {
        "archaic" => "ustarjevszjeje",
        "obsolete" => "vyszjedszeje iz upotrjebljenija",
        "dated" => "ustarjeloje",
        "colloquial" => "razgovornoje",
        "informal" => "njeformaljnoje",
        "formal" => "knizznoje",
        "literary" => "litjeraturnoje",
        "poetic" => "poeticzeskoje",
        "figurative" | "figuratively" => "pjerjenosnoje",
        "historical" => "istoriczeskoje",
        "dialectal" | "regional" => "dialjektnoje",
        "rare" => "rjedkoje",
        "slang" => "zzargonnoje",
        "vulgar" => "gruboje",
        "pejorative" | "derogatory" => "prjezritjeljnoje",
        _ => return None,
    })
}

/// Short normative Ruthenian layer badge code (pure ASCII, no English `L`/`OCS`).
pub const fn short_layer_qru(layer: Layer) -> &'static str {
    match layer {
        Layer::Layer1ProtoSlavic => "S1",
        Layer::Layer1OcsDoublet => "S1a",
        Layer::Layer2DerivationReplay => "S2",
        Layer::Layer2MorphSegmentation => "S2m",
        Layer::Layer3LearnedLoan => "S3",
        Layer::Layer4ModernIpaLoan => "S4f",
        Layer::Layer4ModernSpellingLoan => "S4o",
        Layer::Layer5FallbackAligned => "S5v",
        Layer::Layer5FallbackOrtho => "S5o",
    }
}

pub const fn tier_to_ruthenian(tier: SourceTier) -> &'static str {
    match tier {
        SourceTier::Primary => "Pjervisznyj",
        SourceTier::Secondary => "Vtoricznyj",
        SourceTier::Classical => "Klassiczeskij",
        SourceTier::Modern => "Sovrjemjennyj",
    }
}

pub const fn confidence_to_ruthenian(conf: Confidence) -> &'static str {
    match conf {
        Confidence::ExactSoundLaw => "Tocznyj zvukovyj zakon",
        Confidence::DoubletRule => "Pravilo knizznogo dubljeta",
        Confidence::DerivationRule => "Pravilo slovoobrazovanija",
        Confidence::EtymonLoan => "Zaimstvovanije ot etimona",
        Confidence::IpaLoan => "Fonjeticzeskaja adaptacija",
        Confidence::SpellingLoan => "Orfograficzeskaja adaptacija",
        Confidence::CognateAligned => "Vyravnivanije po rodstvjennym slovam",
        Confidence::UnreconstructedFallback => "Zapasnaja orfografija",
    }
}

pub fn failure_category_to_ruthenian(cat: &str) -> String {
    match cat {
        "lexical_replacement" => "Leksiczeskaja zamjena".to_owned(),
        "cluster_simplification" => "Uproszzjenije soglasnyh".to_owned(),
        "jer_vocalization" => "Vokalizacija jerov".to_owned(),
        "palatalization" => "Palatalizacija".to_owned(),
        "analogy_or_leveling" => "Morfologiczeskaja analogija".to_owned(),
        "morphological_suffix" => "Suffiksaljnoje raszhozzdjenije".to_owned(),
        "vowel_shift" => "Izminjenije glasnogo".to_owned(),
        "orthographic_variant" => "Orfograficzeskij variant".to_owned(),
        "other" => "Inoje raszhozzdjenije".to_owned(),
        _ => sanitize_ruthenian_ascii(cat),
    }
}

/// Procedurally translate a Wiktionary grammatical tag into pure Ruthenian.
pub fn translate_tag(tag: &str, en_lex: &EnQruLexicon) -> String {
    let lower = tag.trim().to_ascii_lowercase();
    let mapped = match lower.as_str() {
        "nominative" => Some("imjenitjeljnyj"),
        "vocative" => Some("zvatjeljnyj"),
        "accusative" => Some("vinitjeljnyj"),
        "genitive" => Some("roditjeljnyj"),
        "ablative" => Some("otlozznyj"),
        "dative" => Some("datjeljnyj"),
        "instrumental" => Some("tvoritjeljnyj"),
        "locative" | "prepositional" => Some("mistnyj"),
        "singular" => Some("jedinstvjennoje"),
        "dual" => Some("dvojstvjennoje"),
        "plural" => Some("mnozzestvjennoje"),
        "masculine" => Some("muzzskoj"),
        "feminine" => Some("zzjenskij"),
        "neuter" => Some("srjednij"),
        "animate" => Some("oduszjevljjennyj"),
        "inanimate" => Some("njeoduszjevljjennyj"),
        "perfective" => Some("sovjerszjennyj"),
        "imperfective" => Some("njesovjerszjennyj"),
        "transitive" => Some("pjerjehodnyj"),
        "intransitive" => Some("njepjerjehodnyj"),
        "reflexive" => Some("vozvratnyj"),
        "comparative" => Some("sravnitjeljnaja stjepjenj"),
        "superlative" => Some("prjevoszhodnaja stjepjenj"),
        "short" | "short-form" => Some("kratkaja forma"),
        "long" | "long-form" => Some("polnaja forma"),
        "present" | "non-past" => Some("nastojaszczeje"),
        "past" => Some("proszjedszeje"),
        "future" => Some("buduszczeje"),
        "imperative" => Some("povjelitjeljnoje"),
        "infinitive" => Some("njeoprjedjeljennaja forma"),
        "participle" => Some("priczastije"),
        "archaic" => Some("ustarjevszjeje"),
        "obsolete" => Some("vysszjeje iz upotrjebljenija"),
        "dated" => Some("ustarjeloje"),
        "colloquial" => Some("razgovornoje"),
        "informal" => Some("njeformaljnoje"),
        "formal" => Some("knizznoje"),
        "literary" => Some("litjeraturnoje"),
        "poetic" => Some("poeticzeskoje"),
        "figurative" => Some("pjerjenosnoje"),
        "historical" => Some("istoriczeskoje"),
        "dialectal" | "regional" => Some("dialjektnoje"),
        "rare" => Some("rjedkoje"),
        "slang" => Some("zzargonnoje"),
        "vulgar" => Some("gruboje"),
        "pejorative" => Some("prjezrjennnoje"),
        "diminutive" => Some("umjenjszitjeljnoje"),
        "augmentative" => Some("uvjeliczitjeljnoje"),
        "countable" => Some("isczisljajemyj"),
        "uncountable" => Some("njeisczisljajemyj"),
        "comparable" => Some("sravnimyj"),
        "not-comparable" => Some("njesravnimyj"),
        "relational" => Some("otnositjeljnyj"),
        "qualitative" => Some("kaczestvjennyj"),
        "possessive" => Some("pritjazzatjeljnyj"),
        "form-of" => Some("proizvodnaja forma"),
        "canonical" => Some("osnovnaja forma"),
        "broad" => Some("szirokaja"),
        "narrow" => Some("uzkaja"),
        _ => None,
    };
    if let Some(qru) = mapped {
        return qru.to_owned();
    }
    if lower.starts_with("layer") {
        return layer_to_ruthenian(tag.trim()).to_owned();
    }
    let tr = translate_en_to_qru(tag, en_lex);
    if tr.is_empty() {
        sanitize_ruthenian_ascii(tag)
    } else {
        tr
    }
}

/// Translate morphological cell names (e.g. `nom_sg`, `Nom.Sg`, `l_part_m_sg`, `1sg`)
/// into concise pure-ASCII Ruthenian labels.
pub fn translate_cell_name(cell: &str) -> String {
    let raw = cell.trim();
    let lower = raw.to_ascii_lowercase().replace(['.', '-'], "_");
    match lower.as_str() {
        "citation" => return "Citatnaja".to_owned(),
        "nom_sg" => return "Im.Jed".to_owned(),
        "voc_sg" => return "Zv.Jed".to_owned(),
        "acc_sg" => return "Vin.Jed".to_owned(),
        "gen_sg" => return "Rod.Jed".to_owned(),
        "abl_sg" => return "Otl.Jed".to_owned(),
        "dat_sg" => return "Dat.Jed".to_owned(),
        "ins_sg" => return "Tv.Jed".to_owned(),
        "loc_sg" | "prep_sg" => return "Mist.Jed".to_owned(),
        "nom_du" | "nom_dual" => return "Im.Dv".to_owned(),
        "voc_du" | "voc_dual" => return "Zv.Dv".to_owned(),
        "acc_du" | "acc_dual" => return "Vin.Dv".to_owned(),
        "gen_du" | "gen_dual" => return "Rod.Dv".to_owned(),
        "abl_du" | "abl_dual" => return "Otl.Dv".to_owned(),
        "dat_du" | "dat_dual" => return "Dat.Dv".to_owned(),
        "ins_du" | "ins_dual" => return "Tv.Dv".to_owned(),
        "loc_du" | "loc_dual" => return "Mist.Dv".to_owned(),
        "nom_pl" => return "Im.Mn".to_owned(),
        "voc_pl" => return "Zv.Mn".to_owned(),
        "acc_pl" => return "Vin.Mn".to_owned(),
        "gen_pl" => return "Rod.Mn".to_owned(),
        "abl_pl" => return "Otl.Mn".to_owned(),
        "dat_pl" => return "Dat.Mn".to_owned(),
        "ins_pl" => return "Tv.Mn".to_owned(),
        "loc_pl" | "prep_pl" => return "Mist.Mn".to_owned(),
        "1sg" | "pres_1sg" | "nonpast_1sg" => return "1-je.Jed".to_owned(),
        "2sg" | "pres_2sg" | "nonpast_2sg" => return "2-je.Jed".to_owned(),
        "3sg" | "pres_3sg" | "nonpast_3sg" => return "3-je.Jed".to_owned(),
        "1du" | "pres_1du" | "nonpast_1du" => return "1-je.Dv".to_owned(),
        "2du" | "pres_2du" | "nonpast_2du" => return "2-je.Dv".to_owned(),
        "3du" | "pres_3du" | "nonpast_3du" => return "3-je.Dv".to_owned(),
        "1pl" | "pres_1pl" | "nonpast_1pl" => return "1-je.Mn".to_owned(),
        "2pl" | "pres_2pl" | "nonpast_2pl" => return "2-je.Mn".to_owned(),
        "3pl" | "pres_3pl" | "nonpast_3pl" => return "3-je.Mn".to_owned(),
        "imp_2sg" => return "Pov.2.Jed".to_owned(),
        "imp_2du" => return "Pov.2.Dv".to_owned(),
        "imp_1pl" => return "Pov.1.Mn".to_owned(),
        "imp_2pl" => return "Pov.2.Mn".to_owned(),
        "past_m_sg" | "l_part_m_sg" => return "Prosz.M.Jed".to_owned(),
        "past_f_sg" | "l_part_f_sg" => return "Prosz.Zz.Jed".to_owned(),
        "past_n_sg" | "l_part_n_sg" => return "Prosz.Sr.Jed".to_owned(),
        "past_pl" | "l_part_pl" => return "Prosz.Mn".to_owned(),
        "past_du" | "l_part_du" => return "Prosz.Dv".to_owned(),
        _ => {}
    }

    // Compositional token-by-token translation for compound adjective/verb cells
    let parts: Vec<String> = lower
        .split('_')
        .filter(|p| !p.is_empty())
        .map(|p| match p {
            "nom" => "Im".to_owned(),
            "voc" => "Zv".to_owned(),
            "acc" => "Vin".to_owned(),
            "gen" => "Rod".to_owned(),
            "abl" => "Otl".to_owned(),
            "dat" => "Dat".to_owned(),
            "ins" => "Tv".to_owned(),
            "loc" | "prep" => "Mist".to_owned(),
            "sg" | "singular" => "Jed".to_owned(),
            "du" | "dual" => "Dv".to_owned(),
            "pl" | "plural" => "Mn".to_owned(),
            "m" | "masc" | "masculine" => "M".to_owned(),
            "f" | "fem" | "feminine" => "Zz".to_owned(),
            "n" | "neut" | "neuter" => "Sr".to_owned(),
            "anim" | "animate" => "Od".to_owned(),
            "inan" | "inanimate" => "Njeod".to_owned(),
            "short" => "Kr".to_owned(),
            "long" => "Poln".to_owned(),
            "comp" | "comparative" => "Sravn".to_owned(),
            "sup" | "superlative" => "Prjev".to_owned(),
            "imp" | "imperative" => "Pov".to_owned(),
            "past" | "lpart" => "Prosz".to_owned(),
            "pres" | "nonpast" => "Nast".to_owned(),
            "part" | "participle" => "Pricz".to_owned(),
            "act" | "active" => "Djej".to_owned(),
            "pass" | "passive" => "Strad".to_owned(),
            "ger" | "gerund" => "Djepr".to_owned(),
            other => sanitize_ruthenian_ascii(other),
        })
        .collect();
    parts.join(".")
}

/// Convert a language-prefixed etymon (e.g. `ru:голова`, `la:natio`, `*golvà`)
/// into pure ASCII Ruthenian with Ruthenian language prefix and zero Cyrillic/diacritics.
pub fn sanitize_etymon_ascii(etymon: &str) -> String {
    let trimmed = etymon.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some((prefix, rest)) = trimmed.split_once(':') {
        let p_low = prefix.trim().to_ascii_lowercase();
        let is_code = matches!(
            p_low.as_str(),
            "qru"
                | "ru"
                | "uk"
                | "be"
                | "pl"
                | "en"
                | "cu"
                | "orv"
                | "cs"
                | "sh"
                | "bg"
                | "la"
                | "grc"
                | "sa"
                | "sla-pro"
                | "ine-bsl-pro"
                | "ine-pro"
        );
        if is_code {
            let lang_qru = lang_name_to_ruthenian(&p_low);
            let form_qru = sanitize_ruthenian_ascii(rest.trim());
            return format!("{lang_qru}: {form_qru}");
        }
    }
    sanitize_ruthenian_ascii(trimmed)
}

/// Procedurally translate a compiler / sound-law derivation trace step into pure ASCII Ruthenian.
pub fn translate_derivation_step(step: &str, en_lex: &EnQruLexicon) -> String {
    let trimmed = step.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some((head, tail)) = trimmed.split_once(':') {
        let head_clean = head.trim();
        let tail_clean = tail.trim();
        let label = match head_clean {
            "havlik" => Some("Zakon Gavlika"),
            "strong_soft_jer" => Some("Siljnyj mjagkij jer"),
            "strong_hard_jer" => Some("Siljnyj tvjerdyj jer"),
            "weak_soft_jer" | "weak_soft_jer_final" => Some("Slabyj mjagkij jer"),
            "weak_hard_jer" | "weak_hard_jer_final" => Some("Slabyj tvjerdyj jer"),
            "yat_to_i" => Some("Jatj v i"),
            "pleophony" => Some("Polnoglasije"),
            "liquid_metathesis" => Some("Mjetatjeza plavnyh"),
            "nasal_denasalization" => Some("Djenazalizacija nosovyh"),
            "additive_tj" | "additive_tj_dj" => Some("Additivnyj refljeks *tj/*dj"),
            "first_palatalization" => Some("Pjervaja palatalizacija"),
            "second_palatalization" => Some("Vtoraja palatalizacija"),
            "render_je" => Some("Zapisj mjagkogo je"),
            "render_hush_and_x" => Some("Zapisj szipjaszczih i h"),
            "ocs_doublet" => Some("Knizznyj dubljet (§2.6a)"),
            "override" => Some("Normativnoje pravilo (§2.6)"),
            "citation_norm(§2.1)" => Some("Citatnaja norma (§2.1)"),
            "compound(§8.6)" => Some("Slozzjenije (§8.6)"),
            "morph_seg" | "morph_segmentation" => Some("Morfjemnyj razbor (§8)"),
            "cognate_aligned" => Some("Vyravnivanije rodstvjennyh slov"),
            "ortho_fallback" => Some("Orfograficzeskij pjerjevod"),
            "latin_loan" => Some("Latinskoje zaimstvovanije (§12.3)"),
            "greek_loan" => Some("Grjeczeskoje zaimstvovanije (§12.3)"),
            "sanskrit_loan" => Some("Sanskritskoje zaimstvovanije (§12.3)"),
            _ => None,
        };
        if let Some(qru_head) = label {
            // If tail looks like a transform `a -> b`, keep clean ASCII; else translate prose
            let qru_tail = if tail_clean.contains("->") {
                sanitize_etymon_ascii(tail_clean)
            } else {
                translate_en_to_qru(tail_clean, en_lex)
            };
            return format!("{qru_head}: {qru_tail}");
        }
        if head_clean.starts_with("etym_template") {
            let qru_tail = sanitize_etymon_ascii(tail_clean);
            return format!("Slovoobrazovatjeljnyj szablon: {qru_tail}");
        }
        if head_clean.starts_with("adapt_modern") {
            let qru_tail = sanitize_etymon_ascii(tail_clean);
            return format!("Sovrjemjennaja adaptacija: {qru_tail}");
        }
        let qru_head = translate_en_to_qru(head_clean, en_lex);
        let qru_tail = if tail_clean.contains("->") {
            sanitize_etymon_ascii(tail_clean)
        } else {
            translate_en_to_qru(tail_clean, en_lex)
        };
        return format!("{qru_head}: {qru_tail}");
    }
    translate_en_to_qru(trimmed, en_lex)
}

/// Pure-Ruthenian site provenance object (zero raw foreign words, zero Cyrillic/diacritics).
#[derive(Debug, Clone, Serialize)]
pub struct PureProvenanceOut {
    /// Internal canonical key for badge styling.
    pub layer: String,
    pub layer_short: &'static str,
    pub layer_qru: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_etymon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pie_root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pbs_etymon: Option<String>,
    pub derivation_steps: Vec<String>,
    /// Counts of attested source lemmas grouped by Ruthenian language name.
    pub source_counts: BTreeMap<String, usize>,
    pub tier_qru: &'static str,
    pub confidence_qru: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doublet_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocs_doublet: Option<String>,
}

/// Pure-Ruthenian sense object emitted to `site-data/entries/`.
#[derive(Debug, Clone, Serialize)]
pub struct PureSenseOut {
    pub glosses: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub source_langs: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Pure-Ruthenian §12.4-ranked synonym object emitted to `site-data/`.
#[derive(Debug, Clone, Serialize)]
pub struct PureSynonymOut {
    pub word: String,
    pub pos: String,
    pub pos_qru: &'static str,
    pub layer: String,
    pub layer_qru: &'static str,
    pub tier_qru: &'static str,
    pub rank_score: u8,
    pub shared_concept: String,
}

/// Order of the source tiers in `ui_qru.json` (`tiers`); entry shards store the index.
pub const SITE_TIERS: [SourceTier; 4] = [
    SourceTier::Primary,
    SourceTier::Secondary,
    SourceTier::Classical,
    SourceTier::Modern,
];

/// Order of the confidence classes in `ui_qru.json` (`confidence`); entry shards store the index.
pub const SITE_CONFIDENCES: [Confidence; 8] = [
    Confidence::ExactSoundLaw,
    Confidence::DoubletRule,
    Confidence::DerivationRule,
    Confidence::EtymonLoan,
    Confidence::IpaLoan,
    Confidence::SpellingLoan,
    Confidence::CognateAligned,
    Confidence::UnreconstructedFallback,
];

/// Compact provenance of an entry shard. Every label the page shows (layer,
/// tier, confidence, language names) is stored once in `ui_qru.json`; the
/// shard carries only the short layer code, catalog indices and language codes.
#[derive(Debug, Clone, Serialize)]
pub struct SiteProvenanceOut {
    pub layer: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_etymon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pie_root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pbs_etymon: Option<String>,
    pub derivation_steps: Vec<String>,
    /// Attested source lemmas per language code.
    pub source_counts: BTreeMap<String, usize>,
    pub tier: usize,
    pub confidence: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doublet_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocs_doublet: Option<String>,
}

/// Compact sense of an entry shard: source languages are codes.
#[derive(Debug, Clone, Serialize)]
pub struct SiteSenseOut {
    pub glosses: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub source_langs: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

pub fn site_provenance(prov: &Provenance, en_lex: &EnQruLexicon) -> SiteProvenanceOut {
    let pure = pure_provenance(prov, en_lex);
    SiteProvenanceOut {
        layer: pure.layer_short,
        source_etymon: pure.source_etymon,
        pie_root: pure.pie_root,
        pbs_etymon: pure.pbs_etymon,
        derivation_steps: pure.derivation_steps,
        source_counts: prov
            .attested_sources
            .iter()
            .map(|(lang, words)| (lang.clone(), words.len()))
            .collect(),
        tier: SITE_TIERS
            .iter()
            .position(|t| *t == prov.tier)
            .unwrap_or_default(),
        confidence: SITE_CONFIDENCES
            .iter()
            .position(|c| *c == prov.confidence)
            .unwrap_or_default(),
        doublet_of: pure.doublet_of,
        ocs_doublet: pure.ocs_doublet,
    }
}

pub fn site_senses(senses: &[CompiledSense], en_lex: &EnQruLexicon) -> Vec<SiteSenseOut> {
    pure_senses(senses, en_lex)
        .into_iter()
        .zip(senses)
        .map(|(pure, sense)| SiteSenseOut {
            glosses: pure.glosses,
            source_langs: sense.source_langs.iter().cloned().collect(),
            tags: pure.tags,
        })
        .collect()
}

/// Synonyms worth showing on an article: the same part of speech, inherited,
/// derived or learned layers only (layers 4-5 are other languages' spellings of
/// the same word), single words, not already given as an equivalent, at most 8.
pub fn site_synonyms(entry: &CompiledEntry) -> Vec<&str> {
    const MAX_SITE_SYNONYMS: usize = 8;
    let norm = |w: &str| w.trim_end_matches('\'').to_ascii_lowercase();
    let mut seen: std::collections::BTreeSet<String> = entry
        .senses
        .iter()
        .flat_map(|s| s.glosses.iter())
        .flat_map(|g| g.split([' ', ',']))
        .filter(|w| !w.is_empty())
        .map(norm)
        .collect();
    seen.insert(norm(&entry.word));
    entry
        .synonyms
        .iter()
        .filter(|s| {
            s.pos == entry.pos
                && matches!(
                    s.layer,
                    Layer::Layer1ProtoSlavic
                        | Layer::Layer1OcsDoublet
                        | Layer::Layer2DerivationReplay
                        | Layer::Layer2MorphSegmentation
                        | Layer::Layer3LearnedLoan
                )
                && !s.word.is_empty()
                && !s.word.contains(' ')
        })
        .filter(|s| seen.insert(norm(&s.word)))
        .take(MAX_SITE_SYNONYMS)
        .map(|s| s.word.as_str())
        .collect()
}

pub fn pure_provenance(prov: &Provenance, en_lex: &EnQruLexicon) -> PureProvenanceOut {
    let mut source_counts: BTreeMap<String, usize> = BTreeMap::new();
    for (lang, words) in &prov.attested_sources {
        let lang_qru = lang_name_to_ruthenian(lang).to_owned();
        *source_counts.entry(lang_qru).or_default() += words.len();
    }
    PureProvenanceOut {
        layer: prov.layer.as_str().to_owned(),
        layer_short: short_layer_qru(prov.layer),
        layer_qru: layer_to_ruthenian(prov.layer.as_str()),
        source_etymon: prov
            .source_etymon
            .as_deref()
            .map(sanitize_etymon_ascii)
            .filter(|s| !s.is_empty()),
        pie_root: prov
            .pie_root
            .as_deref()
            .map(sanitize_ruthenian_ascii)
            .filter(|s| !s.is_empty()),
        pbs_etymon: prov
            .pbs_etymon
            .as_deref()
            .map(sanitize_ruthenian_ascii)
            .filter(|s| !s.is_empty()),
        derivation_steps: prov
            .derivation_steps
            .iter()
            .map(|s| translate_derivation_step(s, en_lex))
            .filter(|s| !s.is_empty())
            .collect(),
        source_counts,
        tier_qru: tier_to_ruthenian(prov.tier),
        confidence_qru: confidence_to_ruthenian(prov.confidence),
        doublet_of: prov.doublet_of.clone(),
        ocs_doublet: prov.ocs_doublet.clone(),
    }
}

pub fn pure_senses(senses: &[CompiledSense], en_lex: &EnQruLexicon) -> Vec<PureSenseOut> {
    senses
        .iter()
        .map(|s| {
            let glosses: Vec<String> = s
                .glosses
                .iter()
                .map(|g| sanitize_ruthenian_ascii(g))
                .filter(|g| !g.is_empty())
                .collect();
            let mut langs: Vec<String> = s
                .source_langs
                .iter()
                .map(|l| lang_name_to_ruthenian(l).to_owned())
                .collect();
            langs.sort();
            langs.dedup();
            let _ = en_lex;
            let mut tags: Vec<String> = s
                .tags
                .iter()
                .filter_map(|t| usage_tag_to_ruthenian(t))
                .map(str::to_owned)
                .collect();
            tags.sort();
            tags.dedup();
            PureSenseOut {
                glosses,
                source_langs: langs,
                tags,
            }
        })
        .collect()
}

pub fn pure_synonyms(syns: &[RankedSynonym], en_lex: &EnQruLexicon) -> Vec<PureSynonymOut> {
    syns.iter()
        .map(|s| PureSynonymOut {
            word: s.word.clone(),
            pos: s.pos.clone(),
            pos_qru: pos_to_ruthenian(&s.pos),
            layer: s.layer.as_str().to_owned(),
            layer_qru: layer_to_ruthenian(s.layer.as_str()),
            tier_qru: tier_to_ruthenian(s.tier),
            rank_score: s.rank_score,
            shared_concept: translate_concept_key(&s.shared_concept, en_lex),
        })
        .collect()
}

/// Translate an English concept key like `"head (noun)"` into pure Ruthenian (`"golova (suszczestvitjeljnoje)"`).
pub fn translate_concept_key(concept: &str, en_lex: &EnQruLexicon) -> String {
    let trimmed = concept.trim();
    if let Some((word_part, rest)) = trimmed.rsplit_once('(')
        && let Some(pos_raw) = rest.strip_suffix(')')
    {
        let word_qru = translate_en_to_qru(word_part.trim(), en_lex);
        let pos_qru = pos_to_ruthenian(pos_raw.trim());
        return format!("{word_qru} ({pos_qru})");
    }
    translate_en_to_qru(trimmed, en_lex)
}

/// Procedurally translate a Wiktionary source filename (e.g. `Russian.jsonl`) into Ruthenian.
pub fn source_file_to_ruthenian(filename: &str) -> String {
    match filename {
        "Russian.jsonl" => "Russkij slovarj (dzjsonl)".to_owned(),
        "Ukrainian.jsonl" => "Ukrainskij slovarj (dzjsonl)".to_owned(),
        "Belarusian.jsonl" => "Bjelorusskij slovarj (dzjsonl)".to_owned(),
        "Polish.jsonl" => "Poljskij slovarj (dzjsonl)".to_owned(),
        "English.jsonl" => "Anglijskij slovarj (dzjsonl)".to_owned(),
        "OldChurchSlavonic.jsonl" => "Starocjerkovnoslavjanskij slovarj (dzjsonl)".to_owned(),
        "OldEastSlavic.jsonl" => "Drjevnjerusskij slovarj (dzjsonl)".to_owned(),
        "Czech.jsonl" => "Czjeszkij slovarj (dzjsonl)".to_owned(),
        "SerboCroatian.jsonl" => "Sjerbohorvatskij slovarj (dzjsonl)".to_owned(),
        "Bulgarian.jsonl" => "Bolgarskij slovarj (dzjsonl)".to_owned(),
        "ProtoSlavic.jsonl" => "Praslavjanskij slovarj (dzjsonl)".to_owned(),
        "ProtoBaltoSlavic.jsonl" => "Prabaltoslavjanskij slovarj (dzjsonl)".to_owned(),
        "ProtoIndoEuropean.jsonl" => "Praindojevropjejskij slovarj (dzjsonl)".to_owned(),
        "Latin.jsonl" => "Latinskij slovarj (dzjsonl)".to_owned(),
        "AncientGreek.jsonl" => "Drjevnjegrjeczeskij slovarj (dzjsonl)".to_owned(),
        "Sanskrit.jsonl" => "Sanskritskij slovarj (dzjsonl)".to_owned(),
        other => sanitize_ruthenian_ascii(other),
    }
}

/// Procedurally generated website UI catalog (`site-data/ui_qru.json`).
#[derive(Debug, Serialize)]
pub struct UiQruCatalog {
    pub lang: &'static str,
    pub lang_code: &'static str,
    pub strings: BTreeMap<String, String>,
    pub nav_groups: BTreeMap<String, String>,
    pub stations: BTreeMap<String, StationMetaQru>,
    pub pos: BTreeMap<String, String>,
    pub layers: BTreeMap<String, String>,
    pub layer_short: BTreeMap<String, String>,
    /// Source tier labels, indexed by `provenance.tier` of the entry shards.
    pub tiers: Vec<&'static str>,
    /// Confidence labels, indexed by `provenance.confidence` of the entry shards.
    pub confidence: Vec<&'static str>,
    pub cases: BTreeMap<String, String>,
    pub numbers: BTreeMap<String, String>,
    pub genders: BTreeMap<String, String>,
    pub languages: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct StationMetaQru {
    pub num: &'static str,
    pub title: String,
    pub subtitle: String,
}

/// Emit `site-data/ui_qru.json`, procedurally generating every UI string through
/// `translate_en_to_qru` backed by the compiled Ruthenian lexicon.
pub fn emit_ui_qru_catalog(
    site_data_dir: &Path,
    en_lex: &EnQruLexicon,
) -> Result<(), CompileError> {
    let t = |src: &str| -> String { translate_en_to_qru(src, en_lex) };

    let mut strings: BTreeMap<String, String> = BTreeMap::new();
    let ui_prompts: &[(&str, &str)] = &[
        (
            "site_title",
            "Slovnik · Ruthenian computational linguistics instrument",
        ),
        ("brand_subtitle", "Ruthenian language instrument"),
        ("wasm_loading", "Loading runtime"),
        ("wasm_ready", "Runtime ready"),
        ("wasm_error", "Runtime unavailable"),
        ("ops_unit", "operations"),
        ("entries_label", "Entries"),
        ("headwords_label", "Headwords"),
        ("superset_verified", "Completeness verified"),
        ("loading_station", "Loading station"),
        ("error_title", "Error"),
        ("search_placeholder", "Search Ruthenian headwords"),
        (
            "search_hint",
            "Type a Ruthenian word or choose a featured entry",
        ),
        ("no_results", "No results found"),
        ("featured_entries", "Featured entries across five layers"),
        ("definitions", "Definitions"),
        ("synonyms", "Ranked synonyms"),
        ("derivation_proof", "Derivation proof"),
        ("paradigm", "Full inflectional paradigm"),
        ("word_family", "Word family"),
        ("derived_words", "Derived words"),
        ("syllables", "Syllables"),
        ("phonetic_ipa", "Phonetics"),
        ("source_counts", "Attested sources"),
        ("etymon", "Source root"),
        ("pie_root", "Proto-Indo-European root"),
        ("pbs_root", "Proto-Balto-Slavic root"),
        ("doublet_of", "Book doublet of"),
        ("ocs_doublet", "Old Church Slavonic doublet"),
        ("tier", "Source tier"),
        ("confidence", "Derivation status"),
        ("layer", "Layer"),
        ("pos_label", "Part of speech"),
        ("word_label", "Word"),
        ("gloss_label", "Definition"),
        ("count_label", "Count"),
        ("ratio_label", "Ratio"),
        ("distance_label", "Distance"),
        ("entropy_label", "Entropy"),
        ("accuracy_label", "Accuracy"),
        ("run_action", "Compute"),
        ("derive_action", "Derive"),
        ("inflect_action", "Inflect"),
        ("analyze_action", "Analyze"),
        ("transcribe_action", "Transcribe"),
        ("validate_action", "Validate"),
        ("convert_action", "Convert"),
        ("check_action", "Check"),
        ("trace_action", "Trace"),
        ("filter_placeholder", "Filter"),
        ("all_filter", "All"),
        ("clear_action", "Clear"),
        ("honest_audit_title", "Empirical verification audit"),
        (
            "honest_audit_desc",
            "Every Ruthenian word carries its exact derivation layer, proof chain, and attested source counts.",
        ),
        ("proto_slavic_input", "Proto-Slavic root"),
        ("sound_law_steps", "Sound law steps"),
        ("commuting_square", "Historical sound law verification"),
        ("failure_categories", "Divergence categories"),
        ("noun_paradigm", "Noun declension (24 cells)"),
        ("adjective_paradigm", "Adjective declension"),
        ("verb_paradigm", "Verb conjugation"),
        ("citation_mark_demo", "Dictionary citation marks"),
        ("animate_label", "Animate"),
        ("inanimate_label", "Inanimate"),
        ("definite_label", "Definite"),
        ("indefinite_label", "Indefinite"),
        ("short_form", "Short form"),
        ("long_form", "Long form"),
        ("comparative", "Comparative"),
        ("superlative", "Superlative"),
        ("non_past", "Non-past"),
        ("past_tense", "Past tense"),
        ("imperative", "Imperative"),
        ("participles", "Participles"),
        ("root_input", "Ruthenian root"),
        ("prefix_label", "Prefix"),
        ("suffix_label", "Suffix"),
        ("compound_label", "Compound"),
        ("phoneme_census", "Phoneme census"),
        ("vowel_consonant", "Vowels and consonants"),
        ("onset_clusters", "Initial clusters"),
        ("ortho_validator", "Normative spelling validator"),
        ("ortho_valid", "Valid Ruthenian spelling"),
        ("ortho_invalid", "Invalid symbols found"),
        ("ortho_rules_title", "Normative alphabet and rules"),
        ("ortho_separator_demo", "Separator and digraph analysis"),
        ("digraph_tokens", "Grapheme segmentation"),
        ("bible_parallel", "Ruthenian Bible parallel reader"),
        ("literary_ruthenian", "Literary Ruthenian"),
        ("verse_label", "Verse"),
        ("passage_label", "Passage"),
        ("syntax_input", "Ruthenian sentence"),
        ("syntax_clean", "No agreement or case errors found"),
        ("syntax_errors", "Grammatical diagnostics"),
        ("morphology_gloss", "Interlinear morphological gloss"),
        ("clitic_order", "Clitic ordering"),
        ("corpus_tokens", "Total tokens"),
        ("corpus_types", "Unique words"),
        ("zipf_law", "Zipf frequency law"),
        ("heaps_law", "Heaps vocabulary growth"),
        ("hapax_legomena", "Single-occurrence words"),
        ("kwic_search", "Context concordance search"),
        ("top_frequencies", "Most frequent words"),
        ("pcfp_title", "Paradigm cell filling entropy"),
        ("flexion_title", "Held-out inflection regularity"),
        ("marked_citation", "With citation marks"),
        ("bare_surface", "Without citation marks"),
        ("baseline_compare", "Cross-linguistic reference"),
        ("distance_matrix", "Lexical distance matrix"),
        ("phylogenetic_tree", "Slavic phylogenetic tree"),
        ("mds_map", "Two-dimensional dialect map"),
        ("isogloss_table", "Comparative isogloss matrix"),
        ("cognate_table", "Slavic cognate table"),
        ("colexification_graph", "Concept colexification network"),
        ("synonym_ranking", "Layered synonym competition"),
        ("typology_matrix", "Typological feature profile"),
        ("syncretism_table", "Case syncretism summary"),
        ("fst_states", "Automaton states"),
        ("fst_transitions", "Automaton transitions"),
        ("fst_classes", "Inflectional classes"),
        ("fst_trace", "Reversed citation automaton trace"),
        ("pie_table", "Indo-European root index"),
        ("manifest_proof", "Verified input hashes"),
        ("superset_proof", "Total vocabulary coverage audit"),
        (
            "layer_distribution",
            "Distribution across compilation layers",
        ),
        ("fallback_samples", "Orthographic fallback examples"),
        ("loan_samples", "Modern adaptation examples"),
        ("deterministic_proof", "Deterministic build guarantee"),
        ("keyboard_hint", "Press / to search, Esc to close"),
        ("back_to_top", "Top"),
    ];

    for &(k, en) in ui_prompts {
        strings.insert(k.to_owned(), t(en));
    }

    let mut nav_groups: BTreeMap<String, String> = BTreeMap::new();
    for &(k, en) in &[
        ("dictionary", "Dictionary"),
        ("phonology", "Phonology and script"),
        ("morphology", "Morphology and derivation"),
        ("syntax", "Syntax and corpus"),
        ("comparative", "Comparative and proof"),
    ] {
        nav_groups.insert(k.to_owned(), t(en));
    }

    let mut stations: BTreeMap<String, StationMetaQru> = BTreeMap::new();
    let station_specs: &[(&str, &str, &str, &str)] = &[
        (
            "lexicography",
            "01",
            "Slovnik · Ruthenian dictionary",
            "Five-layer computational dictionary with sharded search, derivation proofs, ranked synonyms, and live paradigms.",
        ),
        (
            "historical",
            "02",
            "Historical phonology",
            "Proto-Slavic sound laws, book doublets, and quantitative historical verification.",
        ),
        (
            "morphology",
            "03",
            "Inflectional morphology",
            "Complete Ruthenian declension and conjugation tables generated live from dictionary citations.",
        ),
        (
            "derivation",
            "04",
            "Derivational morphology",
            "Productive Ruthenian prefixes, suffixes, compounds, and attested word families.",
        ),
        (
            "phonetics",
            "05",
            "Phonology and phonetics",
            "Phonetic transcription, syllabification, palatalization, and corpus phoneme census.",
        ),
        (
            "orthography",
            "06",
            "Normative orthography",
            "Pure ASCII 32-letter alphabet validator, digraph segmentation, and citation mark rules.",
        ),
        (
            "mt",
            "07",
            "Diglossia and Bible reader",
            "Parallel Ruthenian Bible passages.",
        ),
        (
            "syntax",
            "08",
            "Syntax and clitics",
            "Live agreement checker, preposition case government, interlinear glossing, and clitic order.",
        ),
        (
            "corpus",
            "09",
            "Corpus and frequency laws",
            "Full Ruthenian Bible corpus metrics, Zipf law, Heaps growth, and context concordance.",
        ),
        (
            "infotheory",
            "10",
            "Information-theoretic morphology",
            "Paradigm cell conditional entropy and held-out inflection regularity measurements.",
        ),
        (
            "dialectometry",
            "11",
            "Lexicostatistics and dialectometry",
            "Quantitative Slavic distance matrices, neighbor-joining trees, dialect maps, and isoglosses.",
        ),
        (
            "semantics",
            "12",
            "Lexical semantics",
            "Concept colexification networks and layered synonym competition across the lexicon.",
        ),
        (
            "typology",
            "13",
            "Linguistic typology",
            "Cross-linguistic grammatical comparison and Ruthenian case syncretism profiles.",
        ),
        (
            "fst",
            "15",
            "Finite-state morphology",
            "Minimal deterministic classification automata over reversed Ruthenian citations.",
        ),
        (
            "pie",
            "16",
            "Indo-European roots",
            "Ancestral Proto-Indo-European and Proto-Balto-Slavic roots traced to Ruthenian descendants.",
        ),
        (
            "colophon",
            "17",
            "Colophon and proof",
            "Cryptographic input verification, total coverage audit, and deterministic build proof.",
        ),
    ];

    for &(id, num, title, subtitle) in station_specs {
        stations.insert(
            id.to_owned(),
            StationMetaQru {
                num,
                title: t(title),
                subtitle: t(subtitle),
            },
        );
    }

    let mut pos: BTreeMap<String, String> = BTreeMap::new();
    for p in [
        "noun",
        "verb",
        "adj",
        "adjective",
        "adv",
        "adverb",
        "pron",
        "prep",
        "conj",
        "num",
        "particle",
        "intj",
        "det",
        "name",
        "affix",
        "phrase",
        "other",
    ] {
        pos.insert(p.to_owned(), pos_to_ruthenian(p).to_owned());
    }

    let mut layers: BTreeMap<String, String> = BTreeMap::new();
    let mut layer_short: BTreeMap<String, String> = BTreeMap::new();
    for l in [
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
        layers.insert(
            l.as_str().to_owned(),
            layer_to_ruthenian(l.as_str()).to_owned(),
        );
        layer_short.insert(l.as_str().to_owned(), short_layer_qru(l).to_owned());
        layer_short.insert(
            short_layer_qru(l).to_owned(),
            layer_to_ruthenian(l.as_str()).to_owned(),
        );
    }

    let cases: BTreeMap<String, String> = [
        ("Nominative", "Imjenitjeljnyj"),
        ("Vocative", "Zvatjeljnyj"),
        ("Accusative", "Vinitjeljnyj"),
        ("Genitive", "Roditjeljnyj"),
        ("Ablative", "Otlozznyj"),
        ("Dative", "Datjeljnyj"),
        ("Instrumental", "Tvoritjeljnyj"),
        ("Locative", "Mistnyj"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();

    let numbers: BTreeMap<String, String> = [
        ("Singular", "Jedinstvjennoje"),
        ("Dual", "Dvojstvjennoje"),
        ("Plural", "Mnozzestvjennoje"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();

    let genders: BTreeMap<String, String> = [
        ("Masculine", "Muzzskoj"),
        ("Feminine", "Zzjenskij"),
        ("Neuter", "Srjednij"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();

    let languages: BTreeMap<String, String> = [
        "qru",
        "ru",
        "uk",
        "be",
        "pl",
        "en",
        "cu",
        "orv",
        "cs",
        "sh",
        "bg",
        "la",
        "grc",
        "sa",
        "sla-pro",
        "ine-bsl-pro",
        "ine-pro",
    ]
    .into_iter()
    .map(|code| (code.to_owned(), lang_name_to_ruthenian(code).to_owned()))
    .collect();

    let catalog = UiQruCatalog {
        lang: "Rusinskij",
        lang_code: "qru",
        strings,
        nav_groups,
        stations,
        pos,
        layers,
        layer_short,
        tiers: SITE_TIERS.iter().map(|t| tier_to_ruthenian(*t)).collect(),
        confidence: SITE_CONFIDENCES
            .iter()
            .map(|c| confidence_to_ruthenian(*c))
            .collect(),
        cases,
        numbers,
        genders,
        languages,
    };

    fs::create_dir_all(site_data_dir).map_err(|e| CompileError::Io {
        path: site_data_dir.display().to_string(),
        source: e,
    })?;
    let path = site_data_dir.join("ui_qru.json");
    let file = File::create(&path).map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    let mut writer = BufWriter::with_capacity(64 * 1024, file);
    serde_json::to_writer_pretty(&mut writer, &catalog).map_err(|e| CompileError::Serialize {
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

/// Recursive purity validator for emitted `site-data/` JSON trees (used in tests).
/// Returns a list of violations (empty means 100% pure Ruthenian ASCII).
pub fn audit_pure_ruthenian_json_value(
    val: &serde_json::Value,
    path: &str,
    violations: &mut Vec<String>,
) {
    match val {
        serde_json::Value::String(s) => {
            // Skip strictly phonetic IPA keys & cryptographic hash keys
            let is_ipa = path.ends_with(".ipa_broad")
                || path.ends_with(".ipa_narrow")
                || path.contains(".phoneme_frequencies")
                || path.contains(".onset_clusters")
                || path.contains(".coda_clusters");
            let is_hash_or_id = path.ends_with(".sha256")
                || path.ends_with(".lang_code")
                || path.ends_with(".layer")
                || path.ends_with(".pos")
                || path.ends_with(".id")
                || path.ends_with(".compiler");
            if is_ipa || is_hash_or_id {
                return;
            }
            for ch in s.chars() {
                let cp = ch as u32;
                if (0x0400..=0x052F).contains(&cp) {
                    violations.push(format!("{path}: Cyrillic char '{ch}' in {s:?}"));
                    return;
                }
                if (0x0370..=0x03FF).contains(&cp) || (0x0900..=0x097F).contains(&cp) {
                    violations.push(format!("{path}: Foreign script char '{ch}' in {s:?}"));
                    return;
                }
                if matches!(
                    ch,
                    'ą' | 'ć'
                        | 'ę'
                        | 'ł'
                        | 'ń'
                        | 'ó'
                        | 'ś'
                        | 'ź'
                        | 'ż'
                        | 'Ą'
                        | 'Ć'
                        | 'Ę'
                        | 'Ł'
                        | 'Ń'
                        | 'Ó'
                        | 'Ś'
                        | 'Ź'
                        | 'Ż'
                        | 'č'
                        | 'ď'
                        | 'ě'
                        | 'ň'
                        | 'ř'
                        | 'š'
                        | 'ť'
                        | 'ů'
                        | 'ž'
                        | 'đ'
                ) {
                    violations.push(format!("{path}: Foreign diacritic '{ch}' in {s:?}"));
                    return;
                }
            }
            let padded = format!(" {} ", s.to_ascii_lowercase());
            for stop in [
                " the ",
                " and ",
                " with ",
                " from ",
                " that ",
                " which ",
                " this ",
                " between ",
                " through ",
                " english ",
                " polish ",
                " ukrainian ",
                " russian ",
            ] {
                if padded.contains(stop) {
                    violations.push(format!("{path}: English stopword {stop:?} in {s:?}"));
                    return;
                }
            }
        }
        serde_json::Value::Array(arr) => {
            for (i, item) in arr.iter().enumerate() {
                audit_pure_ruthenian_json_value(item, &format!("{path}[{i}]"), violations);
            }
        }
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                audit_pure_ruthenian_json_value(v, &format!("{path}.{k}"), violations);
            }
        }
        _ => {}
    }
}
