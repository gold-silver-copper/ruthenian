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

const INFLECTIONAL_TAGS_BESIDE_NOMINATIVE: &[&str] = &[
    "genitive",
    "dative",
    "accusative",
    "instrumental",
    "prepositional",
    "locative",
    "vocative",
    "plural",
    "comparative",
    "superlative",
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

/// Whether a gloss names a grammatical form or a spelling of another word: "locative/dative
/// singular of cyfra", "alternative spelling of бьёт".
fn points_at_a_word(gloss: &str) -> bool {
    gloss.match_indices(" of ").any(|(at, _)| {
        let head = gloss[..at].rsplit([' ', '/', '(']).next().unwrap_or("");
        INFLECTIONAL_TAGS.contains(&head)
            || [
                "form",
                "spelling",
                "degree",
                "singular",
                "indicative",
                "infinitive",
                "perfective",
                "imperfective",
            ]
            .contains(&head)
    })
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
        // An inflected form without a tag still says so twice: its page is among the "Ukrainian
        // verb forms", and its gloss points at another word ("... future indicative of ...").
        // A definition on such a page is a word of its own: `оранжев`, "orange (color)".
        let categories = || entry.categories.iter().chain(&sense.categories);
        let kinds = [
            "verb",
            "noun",
            "adjective",
            "pronoun",
            "numeral",
            "participle",
        ];
        let inflected = |c: &String| {
            kinds
                .iter()
                .any(|kind| c.ends_with(&format!(" {kind} forms")))
        };
        return sense
            .glosses
            .first()
            .is_some_and(|gloss| points_at_a_word(gloss))
            && categories().any(|c| c.ends_with(" non-lemma forms"))
            && categories().any(inflected)
            && !has_lemma_category(&entry.categories)
            && !has_lemma_category(&sense.categories);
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

/// The part of speech of a Proto-Slavic page. One in `-ti` that means "to …" is an infinitive,
/// whatever its heading says: `*gorěti`, "to burn", stands under a noun; `*mati` is one.
pub fn proto_pos(entry: &RawEntry) -> &'static str {
    let mut glosses = entry.senses.iter().flat_map(|sense| &sense.glosses);
    if entry.word.ends_with("ti") && glosses.next().is_some_and(|gloss| gloss.starts_with("to ")) {
        "verb"
    } else {
        canonical_pos(&entry.pos)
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
    /// The present drops the theme vowel after a soft sound (`писать`, `пишут`; `держать`,
    /// `держат`; `сеять`, `сеют`), or it does not.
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

/// Whether the last vowel of a short adjective is an old jer. The feminine shows it: Bulgarian
/// `силен`, `силна` but `зелен`, `зелена`. A page without a feminine follows most of its
/// language: Bulgarian `-ен` and Serbo-Croatian `-an` are `*-ьnъ`, `-ък` and `-ak` are `*-ъkъ`.
pub fn drops_last_vowel(lang: &str, entry: &RawEntry) -> bool {
    let plain = |word: &str| crate::ortho::normalize_lookup_key(lang, word);
    let word = plain(&entry.word);
    let usual = match lang {
        // No vowel can fall in `мислен`, `бедрен`: `мислна` has no such cluster.
        "bg" => {
            let cluster = |stem: &str| {
                let head = stem.strip_suffix(['л', 'р']);
                head.is_some_and(|h| !h.ends_with(['а', 'е', 'и', 'о', 'у', 'ъ', 'ю', 'я', 'й']))
            };
            word.ends_with("ък") || word.strip_suffix("ен").is_some_and(|stem| !cluster(stem))
        }
        "sh" => ["an", "ан", "ak", "ак"]
            .iter()
            .any(|end| word.ends_with(end)),
        _ => false,
    };
    if !["ен", "ан", "en", "an", "ък", "ak", "ак"]
        .iter()
        .any(|end| word.ends_with(end))
        || !matches!(lang, "bg" | "sh" | "ru" | "uk" | "be")
    {
        return false;
    }
    let mut feminine = entry
        .forms
        .iter()
        .filter(|f| {
            has_tag(&f.tags, &["feminine"])
                && !has_tag(&f.tags, INFLECTIONAL_TAGS_BESIDE_NOMINATIVE)
                && !has_tag(&f.tags, &["definite"])
        })
        .map(|f| plain(&f.form))
        .filter(|f| f.ends_with(['а', 'a']))
        .peekable();
    if feminine.peek().is_none() {
        return usual;
    }
    !feminine.any(|f| f.strip_suffix(['а', 'a']) == Some(word.as_str()))
}

/// The third person plural of the present or the simple future.
fn third_plural(entry: &RawEntry) -> Option<String> {
    let form = entry.forms.iter().find(|f| {
        let has = |tag: &str| f.tags.iter().any(|t| t == tag);
        has("third-person")
            && has("plural")
            && (has("present") || has("future"))
            && !f.form.contains(' ')
            && f.form.chars().count() > 2
    })?;
    Some(form.form.clone())
}

/// Whether the `i` of a Polish noun in `-ia` is a vowel: a loan has `-ii` in the genitive
/// (`fotografii`), and a word with a soft consonant has one `i` (`kuchni`).
pub fn has_vowel_before_a(entry: &RawEntry) -> bool {
    entry.lang_code == "pl"
        && entry.word.strip_suffix('a').is_some_and(|stem| {
            stem.ends_with('i')
                && entry.forms.iter().any(|f| {
                    f.tags.iter().any(|t| t == "genitive")
                        && f.tags.iter().any(|t| t == "singular")
                        && f.form.strip_suffix('i') == Some(stem)
                })
                && !entry.word.starts_with('-')
        })
}

/// Whether a Polish verb in a labial and `-iać` is a derived imperfective: `wyrabiać`, `wyrabia`,
/// but `wiać`, `wieje`.
pub fn is_labial_iterative(entry: &RawEntry) -> bool {
    entry.lang_code == "pl"
        && entry.word.strip_suffix('ć').is_some_and(|present| {
            ["bia", "pia", "wia", "mia", "fia"]
                .iter()
                .any(|end| present.ends_with(end))
                && entry
                    .forms
                    .iter()
                    .any(|f| f.form == present && f.tags.iter().any(|t| t == "third-person"))
        })
}

/// Whether the `у` of Ukrainian `-увати` belongs to the root: `забувати`, `забуває` from `бути`,
/// but `купувати`, `купує`.
pub fn keeps_uva(entry: &RawEntry) -> bool {
    let word = entry.word.strip_suffix("ся").unwrap_or(&entry.word);
    entry.lang_code == "uk"
        && word.strip_suffix("увати").is_some_and(|stem| {
            entry.forms.iter().any(|f| {
                f.tags.iter().any(|t| t == "third-person")
                    && f.form
                        .replace('\u{301}', "")
                        .strip_prefix(stem)
                        .is_some_and(|rest| rest.starts_with("уває") || rest.starts_with("увають"))
            })
        })
}

/// Whether the present of a verb in `-евать` has `-uj-` in place of `-ev-`: `воевать`, `воюют`;
/// `*pľьvati`, `*pľujetь`. `успевать`, `успевают` keeps it.
pub fn contracts_to_uj(entry: &RawEntry) -> bool {
    let word = entry.word.trim_start_matches('*');
    let word = word.strip_suffix("ся").unwrap_or(word);
    let Some(stem) = ["евать", "вати", "vati", "аваць", "яваць"]
        .iter()
        .find_map(|end| word.strip_suffix(end))
    else {
        return false;
    };
    let stem = stem.trim_end_matches(['e', 'ь', 'ъ', 'е']);
    entry.forms.iter().any(|f| {
        let has = |tag: &str| f.tags.iter().any(|t| t == tag);
        let present = f.form.replace('\u{301}', "");
        has("third-person")
            && (has("present") || has("future"))
            && present.strip_prefix(stem).is_some_and(|rest| {
                ["ую", "юю", "ује", "uje"]
                    .iter()
                    .any(|uj| rest.starts_with(uj))
            })
    })
}

/// A root with no vowel of its own (`брать`, `беру`; `wziąć`, `wezmę`; `začít`) loses the vowel
/// before `-tj` whenever its present shows neither that vowel nor the `d` of `дать`, `дадут`;
/// `знать`, `знают` keeps it.
fn bare_root_drops_vowel(entry: &RawEntry) -> Option<bool> {
    let spelled = crate::ortho::lemma_ortho(&entry.lang_code, &entry.word, "verb");
    let spelled = spelled.strip_suffix("sja").unwrap_or(&spelled);
    if !ruthenian_core::verb::has_bare_root(spelled) {
        return None;
    }
    let present = entry.forms.iter().find(|f| {
        let has = |tag: &str| f.tags.iter().any(|t| t == tag);
        has("third-person")
            && (has("present") || has("future"))
            && !f.form.contains(' ')
            && f.form.chars().count() > 2
    })?;
    // The two are compared as written: a prefix is spelled alike in both.
    let plain = |word: &str| {
        word.chars()
            .filter(|c| !matches!(c, '\u{0300}'..='\u{036f}'))
            .map(|c| match c {
                'á' | 'à' | 'ā' | 'â' | 'ȃ' | 'ȁ' => 'a',
                c => c,
            })
            .collect::<String>()
    };
    let infinitive = plain(&entry.word);
    let kept = ["ться", "тися", "цца", "ть", "ти", "ць", "ć", "ti", "t"]
        .iter()
        .find_map(|end| infinitive.strip_suffix(end))?;
    Some(!plain(&present.form).starts_with(kept))
}

/// Whether an East Slavic verb in `-ать` drops that vowel in the present and leaves a soft
/// sound: `писать`, `пишут`; `слышать`, `слышат`; `стоять`, `стоят`; but
/// `читать`, `читают`. These verbs are cited with the mark (§7.3).
fn drops_theme_vowel(entry: &RawEntry) -> Option<bool> {
    let plain = |word: &str| -> String {
        word.chars()
            .filter(|c| !matches!(c, '\u{0300}' | '\u{0301}'))
            .collect()
    };
    let own_verb = |word: &str| -> String {
        let word = plain(word);
        let bare = word.strip_suffix("ся").or_else(|| word.strip_suffix("сь"));
        bare.map_or(word.clone(), str::to_owned)
    };
    if entry.lang_code == "sla-pro" {
        return drops_inherited_vowel(entry);
    }
    if let Some(dropped) = bare_root_drops_vowel(entry) {
        return Some(dropped);
    }
    if entry.word.is_ascii()
        || entry
            .word
            .chars()
            .any(|c| ('\u{00e0}'..='\u{017f}').contains(&c))
    {
        return drops_vowel_in_latin_script(entry);
    }
    let infinitive = own_verb(&entry.word);
    // `краснеть`, `краснеют` keeps the vowel; `видеть`, `видят` drops it.
    if let Some(kept) = ["ть", "ти", "ць"]
        .iter()
        .find_map(|end| infinitive.strip_suffix(end))
        .filter(|stem| stem.ends_with(['е', 'і', 'ї', 'э']))
    {
        let present = own_verb(&third_plural(entry)?);
        let bare = present.trim_end_matches(['ь', 'ц', 'т']);
        return if present.starts_with(kept) && bare.ends_with('ю') {
            Some(false)
        } else if kept
            .strip_suffix("ере")
            .is_some_and(|root| bare == format!("{root}ру"))
        {
            // `тереть`, `трут`: the root is `*ter-`, and the vowel of pleophony drops.
            Some(true)
        } else {
            bare.ends_with(['я', 'а']).then_some(true)
        };
    }
    let after_a = ["ать", "ати", "аць"]
        .iter()
        .find_map(|end| infinitive.strip_suffix(end));
    let after_j = ["ять", "яти", "яць"]
        .iter()
        .find_map(|end| infinitive.strip_suffix(end))
        .filter(|stem| stem.ends_with(['а', 'е', 'є', 'и', 'і', 'о', 'у', 'я']));
    let stem = after_a.or(after_j)?;
    let is_soft = after_j.is_some() || stem.ends_with(['ж', 'ч', 'ш', 'щ', 'ј']);
    let present = own_verb(&third_plural(entry)?);
    if is_soft {
        let ending = present.strip_prefix(stem)?;
        return match ending.trim_end_matches(['ь', 'ц']).trim_end_matches('т') {
            "у" | "ю" | "а" | "я" | "е" => Some(true),
            kept if kept.starts_with(['а', 'я']) => Some(false),
            _ => None,
        };
    }
    let Some(own) = ["ут", "ют", "уть", "ють", "уць", "юць"]
        .iter()
        .find_map(|end| present.strip_suffix(end))
    else {
        // `гнать`, `гонят`: the present has another root vowel and says nothing.
        return None;
    };
    // `стонать`, `стонут`: a sonorant has no other soft form.
    if own == stem && stem.ends_with(['н', 'р']) {
        return Some(true);
    }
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
    let keeps = present.starts_with(infinitive.trim_end_matches(['ь', 'т', 'и', 'ц']));
    match softened {
        true => Some(true),
        // `розігнати`, `розженуть` shows neither: it follows its base.
        false => keeps.then_some(false),
    }
}

/// The same question to Polish, Czech and Serbo-Croatian Latin, only after a soft sound: Czech
/// and Polish moved many verbs like `czesać` to `-a-`, but `streszcza`, `leprša` keep an old one.
/// Serbo-Croatian `nj`, `lj` are single letters, not a stem in `j`.
fn drops_vowel_in_latin_script(entry: &RawEntry) -> Option<bool> {
    // Polish `widzieć`, `widzi` against `czerwienieć`, `czerwienieje`; Czech `vidět`, `vidí`
    // against `umět`, `umějí`. Serbo-Croatian has `crveni` too and says nothing.
    if entry.lang_code == "pl"
        && let Some(stem) = entry.word.strip_suffix("eć")
    {
        let present = entry.forms.iter().find(|f| {
            let has = |tag: &str| f.tags.iter().any(|t| t == tag);
            has("third-person") && has("singular") && (has("present") || has("future"))
        })?;
        return match present.form.strip_prefix(stem)? {
            // `trzeć`, `trze` from `*terti`, but `umieć`, `umie`.
            "e" if stem.ends_with("rz") => Some(true),
            "eje" | "e" => Some(false),
            "" | "i" | "y" => Some(true),
            _ => None,
        };
    }
    if entry.lang_code == "cs"
        && let Some(stem) = entry
            .word
            .strip_suffix("ět")
            .or(entry.word.strip_suffix("et"))
    {
        return match third_plural(entry)?.strip_prefix(stem)? {
            "ějí" | "ejí" => Some(false),
            "í" => Some(true),
            _ => None,
        };
    }
    let stem = match entry.lang_code.as_str() {
        "pl" => entry.word.strip_suffix("ać"),
        "cs" => entry.word.strip_suffix("at"),
        "sh" => entry.word.strip_suffix("ati"),
        _ => None,
    }?;
    if !["ż", "cz", "sz", "rz", "ž", "č", "š", "j"]
        .iter()
        .any(|soft| stem.ends_with(soft))
        || stem.ends_with("nj")
        || stem.ends_with("lj")
    {
        return None;
    }
    let present = entry.forms.iter().find(|f| {
        let has = |tag: &str| f.tags.iter().any(|t| t == tag);
        has("third-person") && has("singular") && (has("present") || has("future"))
    })?;
    match present.form.strip_prefix(stem)? {
        "a" | "á" => Some(false),
        "e" | "i" | "í" | "y" => Some(true),
        _ => None,
    }
}

/// The same question to a Proto-Slavic paradigm: `*běžati`, `*běžitь` and `*lajati`, `*lajetь`
/// drop the vowel, `*slušati`, `*slušajetь` keeps it.
fn drops_inherited_vowel(entry: &RawEntry) -> Option<bool> {
    let word = slovnik_phonology::normalize_psl(&entry.word);
    if let Some(stem) = word.trim_start_matches('*').strip_suffix("ěti") {
        let present = entry.forms.iter().find(|f| {
            let has = |tag: &str| f.tags.iter().any(|t| t == tag);
            has("third-person") && has("singular") && has("present")
        })?;
        let present = slovnik_phonology::normalize_psl(present.form.split([' ', ',']).next()?);
        if present.starts_with(&format!("{stem}ěje")) {
            return Some(false);
        }
        return present
            .trim_end_matches(['ь', 'ъ'])
            .ends_with("it")
            .then_some(true);
    }
    let stem = word
        .trim_start_matches('*')
        .strip_suffix("ati")
        .filter(|stem| stem.ends_with(['ž', 'č', 'š', 'j']))?;
    let present = entry.forms.iter().find(|f| {
        let has = |tag: &str| f.tags.iter().any(|t| t == tag);
        has("third-person") && has("singular") && has("present")
    })?;
    let present = slovnik_phonology::normalize_psl(present.form.split([' ', ',']).next()?);
    let ending = present.trim_start_matches('*').strip_prefix(stem)?;
    if ending.starts_with("aje") {
        return Some(false);
    }
    ending.starts_with(['i', 'e']).then_some(true)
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
        match drops_theme_vowel(entry) {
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

    // `nauczycielka` is a teacher: the first meaning is a person or an animal.
    let first = entry.senses.iter().flat_map(|sense| &sense.glosses).next();
    if first.is_some_and(|gloss| gloss.starts_with("female equivalent of ")) {
        saw_anim = true;
        saw_inan = false;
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
    fn a_form_points_at_its_word_and_a_word_defines_itself() {
        for (gloss, form) in [
            (
                "third-person singular synthetic future indicative of дивува́тися",
                true,
            ),
            ("locative/dative singular of cyfra", true),
            ("alternative spelling of бьёт (bʹjot)", true),
            ("orange (color)", false),
            ("kind of, (a) sort of, some kind of", false),
        ] {
            assert_eq!(super::points_at_a_word(gloss), form, "{gloss}");
        }
    }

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

#[cfg(test)]
mod theme_vowel_tests {
    use super::*;

    #[test]
    fn a_verb_that_drops_its_theme_vowel_after_a_soft_sound_is_marked() {
        for (code, infinitive, plural, marked) in [
            ("ru", "писа́ть", "пи́шут", Some(true)),
            ("ru", "держа́ть", "де́ржат", Some(true)),
            ("uk", "лежа́ти", "лежа́ть", Some(true)),
            ("ru", "боя́ться", "боя́тся", Some(true)),
            ("uk", "стоя́ти", "стоя́ть", Some(true)),
            ("ru", "се́ять", "се́ют", Some(true)),
            ("ru", "слу́шать", "слу́шают", Some(false)),
            ("ru", "влия́ть", "влия́ют", Some(false)),
            ("ru", "рвать", "рвут", Some(true)),
            ("ru", "жать", "жмут", Some(true)),
            ("ru", "знать", "зна́ют", Some(false)),
            ("sh", "причати", "причају", Some(false)),
            ("sh", "држати", "држе", Some(true)),
            ("sh", "стојати", "стоје", Some(true)),
            ("ru", "бежа́ть", "бегу́т", None),
            ("ru", "гуля́ть", "гуля́ют", None),
            ("ru", "горе́ть", "горя́т", Some(true)),
            ("uk", "горі́ти", "горя́ть", Some(true)),
            ("ru", "красне́ть", "красне́ют", Some(false)),
            ("uk", "черво́ніти", "черво́ніють", Some(false)),
            ("ru", "хоте́ть", "хотя́т", Some(true)),
            ("ru", "тере́ть", "трут", Some(true)),
            ("cs", "vidět", "vidí", Some(true)),
            ("cs", "umět", "umějí", Some(false)),
        ] {
            let entry: RawEntry = serde_json::from_value(serde_json::json!({
                "word": infinitive,
                "pos": "verb",
                "lang_code": code,
                "forms": [{ "form": plural, "tags": ["present", "third-person", "plural"] }],
            }))
            .unwrap();
            assert_eq!(drops_theme_vowel(&entry), marked, "{infinitive}");
        }
        for (code, infinitive, singular, marked) in [
            ("pl", "streszczać", "streszcza", Some(false)),
            ("pl", "obciążać", "obciąża", Some(false)),
            ("sh", "lajati", "laje", Some(true)),
            ("cs", "načesat", "načesá", None),
            ("sh", "napinjati", "napinje", None),
            ("pl", "widzieć", "widzi", Some(true)),
            ("pl", "czerwienieć", "czerwienieje", Some(false)),
        ] {
            let entry: RawEntry = serde_json::from_value(serde_json::json!({
                "word": infinitive,
                "pos": "verb",
                "lang_code": code,
                "forms": [{ "form": singular, "tags": ["present", "third-person", "singular"] }],
            }))
            .unwrap();
            assert_eq!(drops_theme_vowel(&entry), marked, "{infinitive}");
        }
    }

    #[test]
    fn the_present_shows_the_verbal_ova() {
        for (code, word, form, contracts) in [
            ("ru", "воева́ть", "вою́ют", true),
            ("ru", "ночева́ть", "ночу́ют", true),
            ("ru", "жева́ть", "жую́т", true),
            ("ru", "плева́ться", "плюю́тся", true),
            ("ru", "успева́ть", "успева́ют", false),
            ("sh", "vojevati", "vojuje", true),
            ("sla-pro", "pľьvati", "pľujetь", true),
            ("sla-pro", "pěvati", "pěvajetь", false),
        ] {
            let entry: RawEntry = serde_json::from_value(serde_json::json!({
                "word": word.replace('\u{301}', ""),
                "pos": "verb",
                "lang_code": code,
                "forms": [{ "form": form, "tags": ["present", "third-person", "plural"] }],
            }))
            .unwrap();
            assert_eq!(contracts_to_uj(&entry), contracts, "{word}");
        }
    }

    #[test]
    fn a_proto_slavic_page_that_means_to_do_is_a_verb() {
        for (word, gloss, pos) in [
            ("gorěti", "to burn", "verb"),
            ("mati", "mother", "noun"),
            ("gostь", "to be a guest", "noun"),
        ] {
            let entry: RawEntry = serde_json::from_value(serde_json::json!({
                "word": word,
                "pos": "noun",
                "lang_code": "sla-pro",
                "senses": [{ "glosses": [gloss] }],
            }))
            .unwrap();
            assert_eq!(proto_pos(&entry), pos, "{word}");
        }
    }

    #[test]
    fn the_forms_of_a_polish_word_show_its_i() {
        let entry = |word: &str, form: &str, tags: [&str; 2]| -> RawEntry {
            serde_json::from_value(serde_json::json!({
                "word": word, "pos": "noun", "lang_code": "pl",
                "forms": [{ "form": form, "tags": tags }],
            }))
            .unwrap()
        };
        let genitive = ["genitive", "singular"];
        assert!(has_vowel_before_a(&entry(
            "fotografia",
            "fotografii",
            genitive
        )));
        assert!(!has_vowel_before_a(&entry("kuchnia", "kuchni", genitive)));
        let present = ["third-person", "present"];
        assert!(is_labial_iterative(&entry("wyrabiać", "wyrabia", present)));
        assert!(!is_labial_iterative(&entry("wiać", "wieje", present)));
    }
}
