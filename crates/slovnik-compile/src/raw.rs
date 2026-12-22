//! Lightweight streaming Serde models for Kaikki Wiktextract JSONL dumps
//! and inflectional `form-of` filtering.

use std::collections::BTreeMap;

use serde::Deserialize;
use slovnik_ling::Pos;

// Wiktextract dumps encode the page-local number as a decimal string.
pub(crate) fn etymology_number<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<u32>, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    Ok(value
        .as_str()
        .and_then(|s| s.parse().ok())
        .or_else(|| value.as_u64().and_then(|n| u32::try_from(n).ok())))
}

/// Minimal deserialization of one Kaikki Wiktextract JSONL record.
/// Deliberately omits unused large fields (`head_templates`, `examples`, etc.)
/// to keep streaming over 7.3 GB of dumps fast and low-memory.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawEntry {
    #[serde(default)]
    pub word: String,
    #[serde(default)]
    pub pos: String,
    #[serde(default)]
    pub lang_code: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default, deserialize_with = "etymology_number")]
    pub etymology_number: Option<u32>,
    #[serde(default)]
    pub etymology_text: Option<String>,
    #[serde(default)]
    pub etymology_templates: Vec<RawEtymTemplate>,
    #[serde(default)]
    pub senses: Vec<RawSense>,
    #[serde(default)]
    pub forms: Vec<RawForm>,
    #[serde(default)]
    pub sounds: Vec<RawSound>,
    #[serde(default)]
    pub translations: Vec<RawTranslation>,
    #[serde(default)]
    pub descendants: Vec<RawDescendant>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawEtymTemplate {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub args: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub expansion: Option<String>,
}

impl RawEtymTemplate {
    pub fn arg_str(&self, key: &str) -> Option<&str> {
        self.args.get(key).and_then(|v| v.as_str())
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawFormOf {
    #[serde(default)]
    pub word: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawSense {
    #[serde(default)]
    pub glosses: Vec<String>,
    #[serde(default)]
    pub raw_glosses: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub form_of: Vec<RawFormOf>,
    #[serde(default)]
    pub alt_of: Vec<RawFormOf>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub translations: Vec<RawTranslation>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawForm {
    #[serde(default)]
    pub form: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawSound {
    #[serde(default)]
    pub ipa: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawTranslation {
    #[serde(default)]
    pub lang_code: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub word: Option<String>,
    #[serde(default)]
    pub sense: Option<String>,
}

impl RawTranslation {
    pub fn effective_lang_code(&self) -> Option<&str> {
        self.lang_code
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| self.code.as_deref().filter(|s| !s.is_empty()))
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawDescendant {
    #[serde(default)]
    pub lang_code: String,
    #[serde(default)]
    pub lang: String,
    #[serde(default)]
    pub word: Option<String>,
    #[serde(default)]
    pub raw_tags: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub descendants: Vec<RawDescendant>,
}

const DERIVATIONAL_TAGS: &[&str] = &[
    "female-equivalent",
    "diminutive",
    "augmentative",
    "abstract-noun",
    "verbal-noun",
    "agent-noun",
    "pejorative",
    "endearing",
    "relational",
    "possessive",
    "collective",
    "singulative",
];

const INFLECTIONAL_TAGS: &[&str] = &[
    "inflection-of",
    "genitive",
    "dative",
    "accusative",
    "instrumental",
    "prepositional",
    "locative",
    "vocative",
    "nominative",
    "ablative",
    "plural",
    "dual",
    "first-person",
    "second-person",
    "third-person",
    "past",
    "present",
    "future",
    "imperative",
    "participle",
    "gerund",
    "comparative",
    "superlative",
    "short-form",
    "adverbial",
    "oblique",
    "aorist",
    "imperfect",
    "subjunctive",
    "optative",
    "conditional",
    "passive",
    "active",
];

fn has_tag(tags: &[String], needle: &[&str]) -> bool {
    tags.iter().any(|t| needle.iter().any(|&n| t == n))
}

fn has_lemma_category(cats: &[String]) -> bool {
    cats.iter().any(|c| c.ends_with(" lemmas"))
}

fn has_non_lemma_category(cats: &[String]) -> bool {
    cats.iter().any(|c| c.ends_with(" non-lemma forms"))
}

fn has_bulgarian_participle_category(categories: &[String]) -> bool {
    categories.iter().any(|c| c == "Bulgarian participle forms")
}

/// Returns `true` if a single sense is a purely inflectional `form-of` entry.
/// Preserves derivational lemmas such as Russian `царица` (`female-equivalent`
/// or `feminine` + `Russian lemmas` category without inflectional case/tense tags).
pub fn is_sense_inflectional_form_of(entry: &RawEntry, sense: &RawSense) -> bool {
    // Definite participles may lack both a form_of target and a form-of tag.
    // Prefer sense-level evidence on mixed lemma/non-lemma pages.
    let participle_form = has_bulgarian_participle_category(&sense.categories)
        || (has_bulgarian_participle_category(&entry.categories)
            && !has_lemma_category(&sense.categories)
            && !has_lemma_category(&entry.categories))
        || ((entry.lang_code == "bg" || (entry.lang_code.is_empty() && entry.pos == "verb"))
            && has_tag(&sense.tags, &["participle"])
            && has_tag(&sense.tags, &["definite"]));
    let is_form_of = participle_form
        || !sense.form_of.is_empty()
        || sense
            .tags
            .iter()
            .any(|t| t == "form-of" || t == "inflection-of");
    if !is_form_of {
        return false;
    }

    // Explicitly derivational tags are ALWAYS true lemmas.
    if has_tag(&sense.tags, DERIVATIONAL_TAGS) {
        return false;
    }

    let entry_is_lemma =
        has_lemma_category(&entry.categories) || has_lemma_category(&sense.categories);
    let entry_is_non_lemma =
        has_non_lemma_category(&entry.categories) || has_non_lemma_category(&sense.categories);

    let has_inflection_tag = participle_form || has_tag(&sense.tags, INFLECTIONAL_TAGS);

    // If explicitly marked as a lemma and NOT a non-lemma form, and lacks
    // inflectional case/person/tense tags (like `царица` with `["feminine", "form-of"]`
    // and category `"Russian lemmas"`), KEEP it as a derivational lemma!
    if entry_is_lemma && !entry_is_non_lemma && !has_inflection_tag {
        return false;
    }

    // Also keep if it's a noun with `"feminine"` + `"form-of"` and NO inflectional tags
    // (covers minimal fixtures that may omit categories).
    if entry.pos == "noun"
        && sense
            .tags
            .iter()
            .any(|t| t == "feminine" || t == "masculine")
        && !has_inflection_tag
        && !entry_is_non_lemma
    {
        return false;
    }

    // Otherwise, if it has inflectional tags OR lacks any `" lemmas"` category,
    // treat it as a purely inflectional form-of row.
    has_inflection_tag || !entry_is_lemma || entry_is_non_lemma
}

/// Returns `true` when an entire Wiktextract record is purely inflectional
/// `form-of` and should be excluded from the lemma inventory.
pub fn is_inflectional_form_of_entry(entry: &RawEntry) -> bool {
    if entry.word.trim().is_empty() {
        return true;
    }
    if entry.senses.is_empty() {
        return (has_non_lemma_category(&entry.categories)
            || has_bulgarian_participle_category(&entry.categories))
            && !has_lemma_category(&entry.categories);
    }
    entry
        .senses
        .iter()
        .all(|s| is_sense_inflectional_form_of(entry, s))
}

/// Canonicalize a Wiktextract POS string into our small closed inventory.
pub fn canonical_pos(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "noun" | "name" | "proper noun" => "noun",
        "verb" => "verb",
        "adj" | "adjective" | "det" | "determiner" => "adj",
        "adv" | "adverb" => "adv",
        "pron" | "pronoun" => "pron",
        "num" | "numeral" => "num",
        "prep" | "preposition" | "postp" => "prep",
        "conj" | "conjunction" => "conj",
        "particle" | "intj" | "interjection" => "particle",
        _ => "other",
    }
}

/// Convert canonical POS string to `slovnik_ling::Pos`.
pub fn pos_to_ling(pos: &str) -> Pos {
    match pos {
        "noun" => Pos::Noun,
        "verb" => Pos::Verb,
        "adj" => Pos::Adjective,
        "adv" => Pos::Adverb,
        "pron" => Pos::Pronoun,
        "num" => Pos::Numeral,
        "prep" => Pos::Preposition,
        "conj" => Pos::Conjunction,
        "particle" => Pos::Particle,
        _ => Pos::Other,
    }
}

/// Grammatical gender and animacy evidence accumulated from Wiktionary
/// `forms` (canonical tags), `senses[*].tags`, and `categories`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GrammaticalHints {
    pub masculine: u32,
    pub feminine: u32,
    pub neuter: u32,
    pub animate: u32,
    pub inanimate: u32,
    /// The noun has no singular in its own language: `ножницы`, `ворота`.
    pub plural_only: u32,
    /// The Ruthenian spelling of the stem that the genitive of a neuter in `-я` shows:
    /// `имени`, `теляти` give `imjen`, `tjeljat`.
    pub stem: Option<String>,
    /// The present softens the root (`писать`, `пишут`), or it does not.
    pub softened: u32,
    pub unsoftened: u32,
}

impl GrammaticalHints {
    pub fn merge(&mut self, other: &Self) {
        self.masculine = self.masculine.saturating_add(other.masculine);
        self.feminine = self.feminine.saturating_add(other.feminine);
        self.neuter = self.neuter.saturating_add(other.neuter);
        self.animate = self.animate.saturating_add(other.animate);
        self.inanimate = self.inanimate.saturating_add(other.inanimate);
        self.plural_only = self.plural_only.saturating_add(other.plural_only);
        self.stem = self.stem.take().or_else(|| other.stem.clone());
        self.softened = self.softened.saturating_add(other.softened);
        self.unsoftened = self.unsoftened.saturating_add(other.unsoftened);
    }

    /// The same evidence with the gender left out.
    pub fn without_gender(self) -> Self {
        Self {
            masculine: 0,
            feminine: 0,
            neuter: 0,
            ..self
        }
    }

    pub fn is_masculine(&self) -> bool {
        self.masculine > 0 && self.masculine > self.feminine && self.masculine >= self.neuter
    }

    pub fn is_feminine(&self) -> bool {
        self.feminine > 0 && self.feminine > self.masculine && self.feminine >= self.neuter
    }

    pub fn is_neuter(&self) -> bool {
        self.neuter > self.masculine && self.neuter > self.feminine
    }

    pub fn is_animate(&self) -> bool {
        self.animate > 0 && self.animate > self.inanimate
    }
}

/// Whether an East Slavic verb in `-ать` builds its present on a softened root:
/// `писать`, `пишут`, but `рвать`, `рвут`, `слышать`, `слышат`, `читать`,
/// `читают`. Class 6 (§7.3) is exactly the first kind.
fn softens_in_present(entry: &RawEntry) -> Option<bool> {
    let plain = |word: &str| -> String {
        word.chars()
            .filter(|c| !matches!(c, '\u{0300}' | '\u{0301}'))
            .collect()
    };
    let infinitive = plain(&entry.word);
    let stem = ["ать", "ати", "аць"]
        .iter()
        .find_map(|end| infinitive.strip_suffix(end))?;
    let present = entry.forms.iter().find(|f| {
        let has = |tag: &str| f.tags.iter().any(|t| t == tag);
        has("third-person")
            && has("plural")
            && (has("present") || has("future"))
            && !f.form.contains(' ')
            && f.form.chars().count() > 2
    })?;
    let present = plain(&present.form);
    let Some(own) = ["ут", "ют", "уть", "ють", "уць", "юць"]
        .iter()
        .find_map(|end| present.strip_suffix(end))
    else {
        return Some(false);
    };
    let softened = [
        ("ск", "щ"),
        ("ст", "щ"),
        ("с", "ш"),
        ("х", "ш"),
        ("з", "ж"),
        ("г", "ж"),
        ("д", "ж"),
        ("д", "дж"),
        ("к", "ч"),
        ("т", "ч"),
        ("т", "щ"),
        ("ц", "ч"),
        ("б", "бл"),
        ("п", "пл"),
        ("в", "вл"),
        ("м", "мл"),
    ]
    .iter()
    .any(|(hard, soft)| {
        stem.strip_suffix(hard)
            .is_some_and(|rest| own == format!("{rest}{soft}"))
    });
    Some(softened)
}

/// The stem behind a neuter in `*-ę`: `имя`, `имени`; `теля`, `теляти`; Polish `cielę`, `imię`.
fn neuter_stem(entry: &RawEntry) -> Option<String> {
    let spell = |form: &str| crate::ortho::slavic_ortho_to_ruthenian(&entry.lang_code, form);
    let word = spell(&entry.word);
    if entry.word.ends_with('ę') {
        return Some(match word.strip_suffix("mja") {
            Some(bare) => format!("{bare}mjen"),
            None => format!("{word}t"),
        });
    }
    let bare = word.strip_suffix('a')?;
    let genitive = entry.forms.iter().find(|f| {
        let has = |tag: &str| f.tags.iter().any(|t| t == tag);
        has("genitive") && !has("plural")
    })?;
    let genitive = spell(genitive.form.split([' ', ',']).next()?);
    let stem = genitive.strip_suffix('i')?;
    let bare = bare.strip_suffix('j').unwrap_or(bare);
    (stem.len() > bare.len() + 1 && stem.starts_with(bare) && stem.ends_with(['n', 't']))
        .then(|| stem.to_owned())
}

/// Extract gender and animacy votes from a Wiktextract entry, weighted by source tier.
pub fn extract_grammatical_hints(entry: &RawEntry, weight: u32) -> GrammaticalHints {
    let mut hints = GrammaticalHints::default();
    if canonical_pos(&entry.pos) == "verb" {
        match softens_in_present(entry) {
            Some(true) => hints.softened = weight,
            Some(false) => hints.unsoftened = weight,
            None => {}
        }
    }
    if canonical_pos(&entry.pos) != "noun" {
        return hints;
    }

    let mut saw_masc = false;
    let mut saw_fem = false;
    let mut saw_neut = false;
    let mut saw_anim = false;
    let mut saw_inan = false;

    for f in &entry.forms {
        if f.tags.iter().any(|t| t == "canonical") {
            for t in &f.tags {
                match t.as_str() {
                    "masculine" => saw_masc = true,
                    "feminine" => saw_fem = true,
                    "neuter" => saw_neut = true,
                    "animate" | "animal-not-person" | "person" => saw_anim = true,
                    "inanimate" => saw_inan = true,
                    _ => {}
                }
            }
        }
    }

    for s in &entry.senses {
        for t in &s.tags {
            match t.as_str() {
                "masculine" => saw_masc = true,
                "feminine" => saw_fem = true,
                "neuter" => saw_neut = true,
                "animate" | "animal-not-person" | "person" => saw_anim = true,
                "inanimate" => saw_inan = true,
                _ => {}
            }
        }
    }

    for c in entry
        .categories
        .iter()
        .chain(entry.senses.iter().flat_map(|s| s.categories.iter()))
    {
        let cl = c.to_ascii_lowercase();
        if cl.contains("masculine nouns") || cl.contains("masculine o-stem") {
            saw_masc = true;
        }
        if cl.contains("feminine nouns") || cl.contains("feminine i-stem") {
            saw_fem = true;
        }
        if cl.contains("neuter nouns") {
            saw_neut = true;
        }
        if cl.contains("inanimate nouns") {
            saw_inan = true;
        } else if cl.contains("animate nouns") {
            saw_anim = true;
        }
    }

    if saw_masc {
        hints.masculine = weight;
    }
    if saw_fem {
        hints.feminine = weight;
    }
    if saw_neut {
        hints.neuter = weight;
        hints.stem = neuter_stem(entry);
    }
    if entry
        .categories
        .iter()
        .any(|c| c.ends_with("pluralia tantum"))
        || entry
            .senses
            .iter()
            .any(|s| s.tags.iter().any(|t| t == "plural-only"))
    {
        hints.plural_only = weight;
    }
    if saw_anim {
        hints.animate = weight;
    }
    if saw_inan {
        hints.inanimate = weight;
    }
    hints
}

/// Extract clean gloss strings from a `RawSense`.
pub fn extract_sense_glosses(sense: &RawSense) -> Vec<String> {
    let mut out = Vec::new();
    let src = if !sense.glosses.is_empty() {
        &sense.glosses
    } else {
        &sense.raw_glosses
    };
    for g in src {
        let trimmed = g.trim();
        if !trimmed.is_empty() && !out.iter().any(|x| x == trimmed) {
            out.push(trimmed.to_owned());
        }
    }
    out
}

/// Extract the best IPA string from an entry's `sounds` array (preferring
/// Received Pronunciation / General American / unmarked phonemic IPA).
pub fn extract_best_ipa(sounds: &[RawSound]) -> Option<&str> {
    let mut fallback: Option<&str> = None;
    for s in sounds {
        if let Some(ref ipa) = s.ipa {
            let trimmed = ipa.trim();
            if trimmed.is_empty() {
                continue;
            }
            if s.tags.iter().any(|t| {
                t == "General-American" || t == "Received-Pronunciation" || t == "US" || t == "UK"
            }) {
                return Some(trimmed);
            }
            if fallback.is_none() {
                fallback = Some(trimmed);
            }
        }
    }
    fallback
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulgarian_participle_forms_need_no_explicit_target() {
        let mut entry = RawEntry {
            word: "absorbiranija".into(),
            lang_code: "bg".into(),
            pos: "verb".into(),
            ..RawEntry::default()
        };
        for tag in ["definite", "form-of", "inflection-of"] {
            entry.senses = vec![RawSense {
                tags: vec!["participle".into(), tag.into()],
                ..RawSense::default()
            }];
            assert!(is_inflectional_form_of_entry(&entry));
        }
        entry.senses = vec![RawSense {
            categories: vec!["Bulgarian participle forms".into()],
            ..RawSense::default()
        }];
        assert!(is_inflectional_form_of_entry(&entry));
        entry.senses.push(RawSense {
            categories: vec!["Bulgarian lemmas".into()],
            tags: vec!["participle".into()],
            ..RawSense::default()
        });
        assert!(!is_inflectional_form_of_entry(&entry));

        entry.categories = vec!["Bulgarian participle forms".into()];
        entry.senses = vec![RawSense::default()];
        assert!(is_inflectional_form_of_entry(&entry));
        entry.senses.clear();
        assert!(is_inflectional_form_of_entry(&entry));
    }
}
