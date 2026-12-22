//! Deterministic core data model for the 5-layer Ruthenian Wiktionary compiler.
//!
//! All associative containers use `BTreeMap` and `BTreeSet` so iteration order
//! is 100% deterministic across runs, platforms, and architectures.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// The 5 compilation layers, ordered by §12.4 priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Layer {
    Layer1ProtoSlavic,
    Layer1OcsDoublet,
    Layer2DerivationReplay,
    Layer2MorphSegmentation,
    Layer3LearnedLoan,
    Layer4ModernIpaLoan,
    Layer4ModernSpellingLoan,
    Layer5FallbackAligned,
    Layer5FallbackOrtho,
}

impl Layer {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Layer1ProtoSlavic => "Layer1ProtoSlavic",
            Self::Layer1OcsDoublet => "Layer1OcsDoublet",
            Self::Layer2DerivationReplay => "Layer2DerivationReplay",
            Self::Layer2MorphSegmentation => "Layer2MorphSegmentation",
            Self::Layer3LearnedLoan => "Layer3LearnedLoan",
            Self::Layer4ModernIpaLoan => "Layer4ModernIpaLoan",
            Self::Layer4ModernSpellingLoan => "Layer4ModernSpellingLoan",
            Self::Layer5FallbackAligned => "Layer5FallbackAligned",
            Self::Layer5FallbackOrtho => "Layer5FallbackOrtho",
        }
    }

    /// §12.4 numeric layer rank (lower = higher priority).
    ///
    /// - 1: Inherited Slavic attested in ≥2 Slavic sources
    /// - 2: Inherited Slavic attested in ≤1 Slavic source
    /// - 3: Old Church Slavonic (learned doublet or lexical OCS)
    /// - 4: Native derivation from Ruthenian roots (§8)
    /// - 5: Graeco-Latin / Sanskrit learned borrowing (§12.3)
    /// - 6: Modern borrowing (IPA or spelling adaptation)
    /// - 7: Cognate-aligned fallback
    /// - 8: Unreconstructed orthographic fallback
    pub const fn section_12_4_rank(self, slavic_source_count: usize, is_lexical_ocs: bool) -> u8 {
        match self {
            Self::Layer1ProtoSlavic => {
                if slavic_source_count >= 2 {
                    1
                } else {
                    2
                }
            }
            Self::Layer1OcsDoublet => 3,
            Self::Layer2DerivationReplay | Self::Layer2MorphSegmentation => 4,
            Self::Layer3LearnedLoan => 5,
            Self::Layer4ModernIpaLoan | Self::Layer4ModernSpellingLoan => 6,
            Self::Layer5FallbackAligned => {
                if is_lexical_ocs {
                    3
                } else {
                    7
                }
            }
            Self::Layer5FallbackOrtho => {
                if is_lexical_ocs {
                    3
                } else {
                    8
                }
            }
        }
    }
}

/// Source tier per §12.1 and §12.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SourceTier {
    /// Russian, Ukrainian, Belarusian (East Slavic spine).
    Primary,
    /// Polish, Old Church Slavonic, Old East Slavic, Czech, Serbo-Croatian, Bulgarian.
    Secondary,
    /// Latin, Ancient Greek, Sanskrit, PIE, PBS.
    Classical,
    /// English and other modern sources.
    Modern,
}

impl SourceTier {
    pub fn from_lang_code(code: &str) -> Self {
        match code {
            "ru" | "uk" | "be" => Self::Primary,
            "pl" | "cu" | "orv" | "cs" | "sh" | "bg" | "sla-pro" => Self::Secondary,
            "la" | "grc" | "el" | "sa" | "ine-pro" | "ine-bsl-pro" => Self::Classical,
            _ => Self::Modern,
        }
    }

    pub const fn rank(self) -> u8 {
        match self {
            Self::Primary => 1,
            Self::Secondary => 2,
            Self::Classical => 3,
            Self::Modern => 4,
        }
    }
}

/// Explicit confidence / epistemic status of a derived Ruthenian headword.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Confidence {
    ExactSoundLaw,
    DoubletRule,
    DerivationRule,
    EtymonLoan,
    IpaLoan,
    SpellingLoan,
    CognateAligned,
    UnreconstructedFallback,
}

/// Explicit provenance classification for entries connected to English Wiktionary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EnglishOrigin {
    SlavicTranslationJoined,
    Layer3LearnedLoan,
    Layer4IpaLoan,
    Layer4SpellingLoan,
}

/// Derivation proof attached to every compiled `qru` headword entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub layer: Layer,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_etymon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pie_root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pbs_etymon: Option<String>,
    pub derivation_steps: Vec<String>,
    pub attested_sources: BTreeMap<String, Vec<String>>,
    /// The attested reflex of the Proto-Slavic etymon in each sister language,
    /// as the etymon's own descendant list spells it (Layer 1 only).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reflexes: BTreeMap<String, String>,
    pub tier: SourceTier,
    pub confidence: Confidence,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub english_origin: Option<EnglishOrigin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doublet_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocs_doublet: Option<String>,
}

impl Provenance {
    pub fn slavic_source_count(&self) -> usize {
        self.attested_sources
            .keys()
            .filter(|k| {
                matches!(
                    k.as_str(),
                    "ru" | "uk" | "be" | "pl" | "cu" | "orv" | "cs" | "sh" | "bg"
                )
            })
            .count()
    }

    pub fn total_attestation_count(&self) -> usize {
        self.attested_sources.values().map(Vec::len).sum()
    }

    pub fn is_pure_lexical_ocs(&self) -> bool {
        self.attested_sources.contains_key("cu")
            && !self.attested_sources.contains_key("ru")
            && !self.attested_sources.contains_key("uk")
            && !self.attested_sources.contains_key("be")
    }

    pub fn add_source(&mut self, lang: &str, word: &str) {
        if word.is_empty() {
            return;
        }
        let list = self.attested_sources.entry(lang.to_owned()).or_default();
        if !list.iter().any(|existing| existing == word) {
            list.push(word.to_owned());
            list.sort();
        }
        let candidate_tier = SourceTier::from_lang_code(lang);
        if candidate_tier.rank() < self.tier.rank() {
            self.tier = candidate_tier;
        }
    }
}

/// One merged sense on a compiled Ruthenian entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledSense {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sections: BTreeMap<String, usize>,
    pub glosses: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub source_langs: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub english_lemmas: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tags: BTreeSet<String>,
}

/// A §12.4-ranked synonym sharing a concept with another headword.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankedSynonym {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<usize>,
    pub word: String,
    pub pos: String,
    pub layer: Layer,
    pub tier: SourceTier,
    pub rank_score: u8,
    pub shared_concept: String,
}

/// A standard Wiktextract inflectional form object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WiktextractForm {
    pub form: String,
    pub tags: Vec<String>,
}

/// Slovo, czastj rjeczi i etimon. Novuju statju dajut raznyje praslavjanskije
/// etimony (i raznyje nomjera etimologiji), klassiczeskije etimony ili
/// zasvjedjetjeljstvovannyje zaimstvovanija iz njeslavjanskih jazykov.
/// Inoje napisanije, transliteracija ili povtornoje slovotvorjenije samo
/// po sjebje nje rozdjeljajet slova. Nomjer statji nje vhodit v kljucz.
pub type EntryKey = (String, String, String);

/// Complete compiled Ruthenian (`qru`) dictionary entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_stem: Option<char>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<usize>,
    pub word: String,
    pub pos: String,
    pub provenance: Provenance,
    pub senses: Vec<CompiledSense>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub synonyms: Vec<RankedSynonym>,
    pub syllables: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forms: Vec<WiktextractForm>,
    /// Korjenj i put; jih najdet `families`, kogda vsje statji uzze jesut.
    #[serde(skip)]
    pub origin: Option<crate::families::WordOrigin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word_family_root: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub derived_words: BTreeSet<String>,
}

/// Documented §12.4 total-order ranking key:
/// `(layer_rank, tier_rank, Reverse(attestation_count), lemma_ascii, pos)`.
pub type EntryRankKey = (u8, u8, Reverse<usize>, String, String);

impl CompiledEntry {
    // Evidence for disambiguating the source spelling of a translation.
    // Do not let a previous English join supply its own evidence.
    pub fn gloss_support(&self, english: &str) -> u8 {
        self.senses
            .iter()
            .filter(|s| s.source_langs.iter().any(|l| l != "en"))
            .filter(|s| {
                s.glosses
                    .iter()
                    .flat_map(|g| slovnik_ling::gloss_alternatives(g))
                    .any(|alt| alt.eq_ignore_ascii_case(english))
            })
            .map(|s| {
                if s.source_langs.contains("sla-pro") {
                    2
                } else {
                    1
                }
            })
            .max()
            .unwrap_or(0)
    }

    /// Documented deterministic total-order ranking key per §12.4:
    /// `(layer_rank, tier_rank, Reverse(attestation_count), lemma_ascii, pos)`.
    pub fn rank_key(&self) -> EntryRankKey {
        let layer_rank = self.provenance.layer.section_12_4_rank(
            self.provenance.slavic_source_count(),
            self.provenance.is_pure_lexical_ocs(),
        );
        (
            layer_rank,
            self.provenance.tier.rank(),
            Reverse(self.provenance.total_attestation_count()),
            self.word.clone(),
            self.pos.clone(),
        )
    }

    /// True if this entry belongs to the core Slavic + Layers 1–3 + IPA-attested set
    /// that receives full 24-cell / full-verb / full-adj paradigms in `slovnik-qru.jsonl`.
    pub fn gets_full_paradigm(&self) -> bool {
        !matches!(self.provenance.layer, Layer::Layer4ModernSpellingLoan)
            || self.provenance.slavic_source_count() > 0
    }

    pub fn first_gloss(&self) -> String {
        self.senses
            .iter()
            .flat_map(|s| s.glosses.iter())
            .find(|g| !g.is_empty())
            .cloned()
            .unwrap_or_default()
    }
}

/// Checked superset totality audit invariant.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupersetAudit {
    pub source_lemmas_total: BTreeMap<String, usize>,
    pub source_lemmas_mapped: BTreeMap<String, usize>,
    pub source_senses_total: BTreeMap<String, usize>,
    pub source_senses_mapped: BTreeMap<String, usize>,
    pub form_of_skipped: BTreeMap<String, usize>,
    pub layer_counts: BTreeMap<String, usize>,
    pub source_by_layer: BTreeMap<String, BTreeMap<String, usize>>,
    pub english_origin_counts: BTreeMap<String, usize>,
    /// Slova, zapisanyje za korjenjem bjez svojej statji.
    #[serde(default)]
    pub withheld: BTreeMap<String, usize>,
    pub total_qru_entries: usize,
    pub total_qru_unique_headwords: usize,
    pub totality_verified: bool,
}

impl SupersetAudit {
    pub fn record_mapped(
        &mut self,
        lang: &str,
        sense_count: usize,
        layer: Layer,
        english_origin: Option<EnglishOrigin>,
    ) {
        *self.source_lemmas_total.entry(lang.to_owned()).or_default() += 1;
        *self
            .source_lemmas_mapped
            .entry(lang.to_owned())
            .or_default() += 1;
        *self.source_senses_total.entry(lang.to_owned()).or_default() += sense_count;
        *self
            .source_senses_mapped
            .entry(lang.to_owned())
            .or_default() += sense_count;
        *self
            .source_by_layer
            .entry(lang.to_owned())
            .or_default()
            .entry(layer.as_str().to_owned())
            .or_default() += 1;
        if let Some(origin) = english_origin {
            let label = match origin {
                EnglishOrigin::SlavicTranslationJoined => "SlavicTranslationJoined",
                EnglishOrigin::Layer3LearnedLoan => "Layer3LearnedLoan",
                EnglishOrigin::Layer4IpaLoan => "Layer4IpaLoan",
                EnglishOrigin::Layer4SpellingLoan => "Layer4SpellingLoan",
            };
            *self
                .english_origin_counts
                .entry(label.to_owned())
                .or_default() += 1;
        }
    }

    /// Slovo zaczteno za svojim korjenjem i nje imjet svojej statji.
    pub fn record_withheld(&mut self, lang: &str, sense_count: usize) {
        for (map, n) in [
            (&mut self.source_lemmas_total, 1),
            (&mut self.source_lemmas_mapped, 1),
            (&mut self.source_senses_total, sense_count),
            (&mut self.source_senses_mapped, sense_count),
            (&mut self.withheld, 1),
        ] {
            *map.entry(lang.to_owned()).or_default() += n;
        }
    }

    pub fn verify_totality(&mut self) -> Result<(), String> {
        for (lang, &total) in &self.source_lemmas_total {
            let mapped = self.source_lemmas_mapped.get(lang).copied().unwrap_or(0);
            if mapped != total {
                self.totality_verified = false;
                return Err(format!(
                    "superset lemma invariant failed for {lang}: mapped {mapped} != total {total}"
                ));
            }
        }
        for (lang, &total) in &self.source_senses_total {
            let mapped = self.source_senses_mapped.get(lang).copied().unwrap_or(0);
            if mapped != total {
                self.totality_verified = false;
                return Err(format!(
                    "superset sense invariant failed for {lang}: mapped {mapped} != total {total}"
                ));
            }
        }
        self.totality_verified = true;
        Ok(())
    }
}
