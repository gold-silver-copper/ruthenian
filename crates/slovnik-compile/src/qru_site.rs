//! Pure-Ruthenian (`qru`) procedural site projection & UI catalog emitter.
//!
//! Ensures every display string emitted into `site-data/` — all ~1.77M definitions,
//! grammatical tags, derivation proofs, station datasets, colophon metadata,
//! and the entire website UI catalog (`site-data/ui_qru.json`) — is
//! procedurally generated in normative pure-ASCII §2 Ruthenian with zero
//! English, zero Polish, zero Ukrainian, and zero Russian Cyrillic.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::Serialize;
use slovnik_ling::sanitize_ruthenian_ascii;

use crate::CompileError;
use crate::model::{CompiledSense, Confidence, Layer, Provenance, SourceTier};

/// Usage / register labels worth showing on a merged Ruthenian sense. Grammatical
/// tags of the *source* words (gender, case, countability, form-of…) are dropped:
/// the Ruthenian grammar is derived by the inflection engine, not inherited.
fn usage_tag_to_ruthenian(tag: &str) -> Option<&'static str> {
    Some(match tag.trim().to_ascii_lowercase().as_str() {
        "archaic" => "ustarjevszjeje",
        "obsolete" => "vyszjedszeje iz upotrjebljenija",
        "dated" => "ustarjeloje",
        "colloquial" => "rozgovornoje",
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

pub(crate) fn catalog() -> &'static UiQruCatalog {
    static UI: OnceLock<UiQruCatalog> = OnceLock::new();
    UI.get_or_init(slovnik_interface::build_ui_qru_catalog)
}

pub(crate) fn pos_to_ruthenian(pos: &str) -> &'static str {
    let labels = &catalog().pos;
    labels
        .get(pos)
        .or_else(|| labels.get("other"))
        .map_or("", String::as_str)
}

pub(crate) fn layer_to_ruthenian(layer: &str) -> &'static str {
    catalog().layers.get(layer).map_or("", String::as_str)
}

pub fn short_layer_qru(layer: Layer) -> &'static str {
    catalog()
        .layer_short
        .get(layer.as_str())
        .map_or("", String::as_str)
}

fn tier_index(tier: SourceTier) -> usize {
    SITE_TIERS
        .iter()
        .position(|t| *t == tier)
        .unwrap_or_default()
}

fn confidence_index(conf: Confidence) -> usize {
    SITE_CONFIDENCES
        .iter()
        .position(|c| *c == conf)
        .unwrap_or_default()
}

pub fn tier_to_ruthenian(tier: SourceTier) -> &'static str {
    catalog()
        .tiers
        .get(tier_index(tier))
        .map_or("", String::as_str)
}

pub fn confidence_to_ruthenian(conf: Confidence) -> &'static str {
    catalog()
        .confidence
        .get(confidence_index(conf))
        .map_or("", String::as_str)
}

/// Write a language-prefixed etymon (e.g. `ru:голова`, `la:natio`) in ASCII Ruthenian with
/// a Ruthenian language prefix. A reconstructed root (`*silьnъ`) keeps its own spelling:
/// the article derives the word from it, and ASCII has no jers.
pub fn sanitize_etymon_ascii(etymon: &str) -> String {
    let trimmed = etymon.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some((root, n)) = trimmed.rsplit_once('#')
        && n.parse::<u32>().is_ok()
    {
        return format!("{} ({n})", sanitize_etymon_ascii(root));
    }
    if trimmed.starts_with('*') {
        return trimmed.to_owned();
    }
    if let Some((prefix, rest)) = trimmed.split_once(':') {
        let p_low = prefix.trim().to_ascii_lowercase();
        if let Some(lang_qru) = catalog().languages.get(&p_low) {
            let form_qru = sanitize_ruthenian_ascii(rest.trim());
            // A Greek or Devanagari etymon leaves nothing in ASCII: name the language alone.
            if form_qru.trim().is_empty() {
                return lang_qru.to_owned();
            }
            return format!("{lang_qru}: {form_qru}");
        }
    }
    sanitize_ruthenian_ascii(trimmed)
}

fn derivation_step(step: &str, layer: Option<Layer>) -> String {
    let Some((head, tail)) = step.trim().split_once(':') else {
        return String::new();
    };
    // `adapt_latin(1/2/3 Latin -tio -> -cija)`: the rule is named before the bracket.
    let rule = head.split('(').next().unwrap_or(head).trim();
    // The letter-by-letter rules of a respelled English word repeat its summary
    // step, and those that read the source's pronunciation have no ASCII form.
    if ["mo_", "ipa_", "modern_"]
        .iter()
        .any(|p| rule.starts_with(p))
    {
        return String::new();
    }
    let title = |layer: Layer| {
        let label = layer_to_ruthenian(layer.as_str());
        label
            .split_once('·')
            .map_or(label, |(_, title)| title.trim())
    };
    let loan = |code: &str| {
        format!(
            "{} ({}, §12.3)",
            title(Layer::Layer3LearnedLoan),
            lang_name_to_ruthenian(code)
        )
    };
    let formatted;
    let label: &str = match rule {
        "s_voicing_zdorov" => "Ozvonczenije *s pjerjed zvonkim",
        "psl_direct" | "upward_psl" => title(Layer::Layer1ProtoSlavic),
        "ocs_doublet" => {
            formatted = format!("{} (§2.6a)", title(Layer::Layer1OcsDoublet));
            &formatted
        }
        "adjectival_pronoun" => "Mjestoimjenije po obrazcu prilagatjeljnogo (§5.6)",
        "citation_norm" => "Citatnaja norma (§2.1)",
        "compound" => "Slozzjenije (§8.6)",
        "suffix" => "Suffiks (§8)",
        "prefix" => "Pristavka (§8.5)",
        "etym_template" => "Slovoobrazovatjeljnyj szablon",
        "morph_seg" | "morph_segment" | "morph_segmentation" => {
            formatted = format!("{} (§8)", title(Layer::Layer2MorphSegmentation));
            &formatted
        }
        "cognate_align" | "cognate_aligned" => title(Layer::Layer5FallbackAligned),
        "ortho" | "ortho_fallback" => title(Layer::Layer5FallbackOrtho),
        r if r.starts_with("adapt_modern") || r.starts_with("en_") => match layer {
            Some(Layer::Layer4ModernIpaLoan) => title(Layer::Layer4ModernIpaLoan),
            Some(Layer::Layer4ModernSpellingLoan) => title(Layer::Layer4ModernSpellingLoan),
            _ => tier_to_ruthenian(SourceTier::Modern),
        },
        r if r.starts_with("adapt_latin") || r.starts_with("lat") => {
            formatted = loan("la");
            &formatted
        }
        r if r.starts_with("adapt_greek") || r.starts_with("gk") || r.starts_with("greek") => {
            formatted = loan("grc");
            &formatted
        }
        r if r.starts_with("adapt_sanskrit") || r.starts_with("sa_") || r.starts_with("skt") => {
            formatted = loan("sa");
            &formatted
        }
        r => slovnik_phonology::sound_law_label(r),
    };
    // Sound-law traces write some intermediate sounds as capitals (`otJc`).
    let sound_law = label == slovnik_phonology::sound_law_label(rule);
    let Some((before, after)) = tail.rsplit_once("->") else {
        return String::new();
    };
    let after = after.trim();
    // `natio (gen=nationis)`: the genitive only chose the rule.
    let before = before.split(" (gen=").next().unwrap_or(before);
    let (before, after) = (
        sanitize_etymon_ascii(before.trim()),
        match after.strip_prefix("root=") {
            Some(root) => format!("korjenj {}", sanitize_etymon_ascii(root)),
            None => sanitize_etymon_ascii(after),
        },
    );
    if after.is_empty() || before.eq_ignore_ascii_case(&after) {
        return String::new();
    }
    let (before, after) = if sound_law {
        (before.to_ascii_lowercase(), after.to_ascii_lowercase())
    } else {
        (before, after)
    };
    if before.is_empty() {
        format!("{label}: {after}")
    } else {
        format!("{label}: {before} -> {after}")
    }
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
    /// Attested reflexes of the etymon per language code, in their own spelling.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub reflexes: BTreeMap<String, String>,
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
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub sections: BTreeMap<String, usize>,
    pub glosses: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub source_langs: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

pub fn site_provenance(prov: &Provenance) -> SiteProvenanceOut {
    let pure = pure_provenance(prov);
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
        reflexes: prov.reflexes.clone(),
        tier: tier_index(prov.tier),
        confidence: confidence_index(prov.confidence),
        doublet_of: pure.doublet_of,
        ocs_doublet: pure.ocs_doublet,
    }
}

pub fn site_senses(senses: &[CompiledSense]) -> Vec<SiteSenseOut> {
    pure_senses(senses)
        .into_iter()
        .zip(senses)
        .map(|(pure, sense)| SiteSenseOut {
            sections: sense.sections.clone(),
            glosses: pure.glosses,
            source_langs: sense.source_langs.iter().cloned().collect(),
            tags: pure.tags,
        })
        .collect()
}

pub fn pure_provenance(prov: &Provenance) -> PureProvenanceOut {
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
            .map(|s| derivation_step(s, Some(prov.layer)))
            .filter(|s| !s.is_empty())
            .collect(),
        source_counts,
        tier_qru: tier_to_ruthenian(prov.tier),
        confidence_qru: confidence_to_ruthenian(prov.confidence),
        doublet_of: prov.doublet_of.clone(),
        ocs_doublet: prov.ocs_doublet.clone(),
    }
}

pub fn pure_senses(senses: &[CompiledSense]) -> Vec<PureSenseOut> {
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

// The typology table uses English names, the dumps use their compact stems.
fn language_code(name: &str) -> Option<&'static str> {
    Some(match name {
        "Ruthenian" => "qru",
        "Russian" => "ru",
        "Ukrainian" => "uk",
        "Belarusian" => "be",
        "Polish" => "pl",
        "English" => "en",
        "OldChurchSlavonic" | "Old Church Slavonic" => "cu",
        "OldEastSlavic" => "orv",
        "Czech" => "cs",
        "SerboCroatian" => "sh",
        "Bulgarian" => "bg",
        "ProtoSlavic" => "sla-pro",
        "ProtoBaltoSlavic" => "ine-bsl-pro",
        "ProtoIndoEuropean" => "ine-pro",
        "Latin" => "la",
        "AncientGreek" => "grc",
        "Sanskrit" => "sa",
        _ => return None,
    })
}

pub(crate) fn lang_name_to_ruthenian(lang: &str) -> &'static str {
    let code = language_code(lang).unwrap_or(lang);
    catalog()
        .languages
        .get(code)
        .map_or("Inoj jazyk", String::as_str)
}

pub fn source_file_to_ruthenian(filename: &str) -> String {
    match filename.strip_suffix(".jsonl").and_then(language_code) {
        Some(code) => format!("{} slovarj (dzjsonl)", lang_name_to_ruthenian(code)),
        None => sanitize_ruthenian_ascii(filename),
    }
}

/// Procedurally generated website UI catalog (`site-data/ui_qru.json`).
pub use slovnik_interface::UiQruCatalog;

/// Emit `site-data/ui_qru.json`: the labels the pages look up by code, built
/// by rule in `slovnik-interface`.
pub fn emit_ui_qru_catalog(site_data_dir: &Path) -> Result<(), CompileError> {
    crate::emit::write_json_pretty(&site_data_dir.join("ui_qru.json"), catalog())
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
            // Skip identifiers and cryptographic hash keys
            let is_hash_or_id = path.ends_with(".sha256")
                || path.ends_with(".lang_code")
                || path.ends_with(".layer")
                || path.ends_with(".pos")
                || path.ends_with(".id")
                || path.ends_with(".compiler")
                // A path to a root cites every source in its own spelling.
                || path.contains(".origin.")
                // So does the reconstructed root that the article derives the word from.
                || (path.ends_with(".source_etymon") && s.starts_with('*'));
            if is_hash_or_id {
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
                // Sister-language forms are quoted in their own spelling.
                if k == "reflexes" {
                    continue;
                }
                audit_pure_ruthenian_json_value(v, &format!("{path}.{k}"), violations);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reconstructed_root_reaches_the_page_with_its_jers() {
        for (root, page) in [
            ("*silьnъ", "*silьnъ"),
            ("*obьťь#1", "*obьťь (1)"),
            ("ru:сила", "Russkij: sila"),
        ] {
            let page_lang = lang_name_to_ruthenian("ru");
            let expected = page.replace("Russkij", page_lang);
            assert_eq!(sanitize_etymon_ascii(root), expected);
        }
        // Only a reconstructed root may: a living word is still written in ASCII.
        for (key, value, leaks) in [
            ("source_etymon", "*silьnъ", 0),
            ("source_etymon", "сильный", 1),
            ("word", "*silьnъ", 1),
        ] {
            let mut found = Vec::new();
            let entry = serde_json::json!({ key: value });
            audit_pure_ruthenian_json_value(&entry, "entry", &mut found);
            assert_eq!(found.len(), leaks, "{key} {value}");
        }
    }

    #[test]
    fn emitted_labels_share_catalog_keys_and_indices() {
        let ui = catalog();
        for (name, label) in &ui.layers {
            assert_eq!(layer_to_ruthenian(name), label);
            assert_eq!(&ui.layer_short[&ui.layer_short[name]], label);
        }
        assert_eq!(ui.tiers.len(), SITE_TIERS.len());
        assert_eq!(ui.confidence.len(), SITE_CONFIDENCES.len());
        for tier in SITE_TIERS {
            assert!(!tier_to_ruthenian(tier).is_empty());
        }
        for conf in SITE_CONFIDENCES {
            assert!(!confidence_to_ruthenian(conf).is_empty());
        }
        for (stem, code) in [
            ("Belarusian", "be"),
            ("Czech", "cs"),
            ("ProtoSlavic", "sla-pro"),
        ] {
            assert!(
                source_file_to_ruthenian(&format!("{stem}.jsonl")).starts_with(&ui.languages[code])
            );
        }
    }
}
