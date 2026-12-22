//! Layer 1 — Proto-Slavic Roots (`ProtoSlavic.jsonl`), §2.6a Productive OCS
//! Learned Doublets, the Free Cognate Join Index, Commuting-Square Scoreboard,
//! and Comparative Slavic Cognate Rows for Dialectometry.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use slovnik_phonology::{
    DerivationTrace, derive_adjective, derive_psl, generate_ocs_doublet, is_valid_ruthenian_ascii,
    levenshtein_chars, normalize_cyrillic_for_compare, normalize_psl, project_to_polish_approx,
    project_trace_to_russian, project_trace_to_ukrainian, ruthenian_to_be,
};

use crate::CompileError;
use crate::layer0::Layer0Index;
use crate::model::{
    CompiledEntry, CompiledSense, Confidence, EntryKey, Layer, Provenance, SourceTier,
};
use crate::ortho::{normalize_lookup_key, sanitize_to_ruthenian_ascii, verbal_ova};
use crate::raw::{
    GrammaticalHints, RawDescendant, RawEntry, RawForm, canonical_pos, contracts_to_uj,
    extract_grammatical_hints, extract_sense_glosses, proto_pos,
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
    /// `*-ťi` infinitives to their etymological `*-kti`/`*-gti` (see `velar_infinitive`).
    pub velar_infinitives: BTreeMap<String, String>,
    /// The root consonants the infinitives in `*-sti` show.
    pub roots: crate::paradigm::Roots,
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

/// `*ě` i `*a` po `j` jesut odin zvuk, i rekonstrukcija jih nje rozliczajet. Jesli vsji vostocznyje
/// slova imjut `я`, slovo jest na `*ja`: `*ěsnъ` → `jasn`, no `*ěsti` → `jesti`.
fn initial_ja(psl: &str, words: &BTreeMap<String, Vec<(String, bool)>>) -> Option<String> {
    let rest = psl.trim_start_matches('*').strip_prefix('ě')?;
    let mut east = ["ru", "uk", "be"]
        .iter()
        .filter_map(|lang| words.get(*lang))
        .flatten()
        .peekable();
    east.peek()?;
    east.all(|(word, _)| word.to_lowercase().starts_with('я'))
        .then(|| format!("ja{rest}"))
}

/// The form a noun is cited in is its inherited accusative (§3.9): `*korenь`, `*materь`,
/// `*krъvь`, `*pustyňǫ` are `корень`, `матерь`, `кровь`, `пустыня`. In most nouns it is the
/// nominative itself, or the nominative in `-a`. Where most living languages moved a v-stem to
/// `-a` it is `*-ъva`: `буква`. A neuter in `*-ę` has no ending of its own in either case, so it
/// takes the stem of its genitive: `*imene`, `*telęte` give `*imeno`, `*telęto`. Every noun has
/// three numbers, so a neuter known only in the plural `-a` is cited in `-o`.
fn cited_accusative(
    psl_norm: &str,
    forms: &[RawForm],
    reflexes: &BTreeMap<String, Vec<(String, bool)>>,
    hints: &GrammaticalHints,
) -> Option<String> {
    let singular = |case: &str| {
        let form = forms.iter().find(|f| {
            let has = |tag: &str| f.tags.iter().any(|t| t == tag);
            has(case) && has("singular")
        })?;
        Some(normalize_psl(form.form.split([' ', ',']).next()?))
    };
    if psl_norm.ends_with('ę') {
        let stem = singular("genitive")
            .and_then(|g| g.strip_suffix('e').map(str::to_owned))
            .unwrap_or_else(|| {
                let cited = slovnik_phonology::cited_neuter(psl_norm);
                cited.trim_end_matches('o').to_owned()
            });
        let ending = if hints.is_masculine() { 'ь' } else { 'o' };
        return Some(format!("{stem}{ending}"));
    }
    if hints.is_neuter() {
        return psl_norm.strip_suffix('a').map(|stem| format!("{stem}o"));
    }
    if !psl_norm.ends_with(['y', 'i']) {
        return None;
    }
    let accusative = singular("accusative").filter(|a| !a.is_empty() && a != psl_norm)?;
    if let Some(stem) = accusative.strip_suffix('ǫ') {
        return Some(format!("{stem}a"));
    }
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
    if pos == "adj" && proto.trim_end().ends_with('ъ') && !proto.contains('-') {
        return derive_adjective(proto);
    }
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

    let open = || {
        File::open(&path).map_err(|e| CompileError::Io {
            path: path.display().to_string(),
            source: e,
        })
    };
    // A base may stand after its prefixed verb, so the roots are read first.
    let mut pages = Vec::new();
    for line in BufReader::new(open()?).lines().map_while(Result::ok) {
        let Ok(raw) = serde_json::from_str::<RawEntry>(&line) else {
            continue;
        };
        if let Some(last) = crate::paradigm::root_consonant(&raw) {
            let word = normalize_psl(&raw.word);
            if word.ends_with("sti") {
                let meaning = crate::paradigm::first_meaning(&raw);
                out.roots.entry(word).or_default().insert(last, meaning);
            }
        }
        pages.push(raw);
    }
    let mut nouns = BTreeMap::new();
    for raw in pages {
        let word = normalize_psl(&raw.word);
        let own = crate::paradigm::rooted_noun(&raw, &word, &out.roots, &BTreeMap::new());
        if let Some(own) = own.filter(|_| raw.pos == "noun") {
            nouns.insert(word, own);
        }
    }
    let file = open()?;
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
        let Ok(mut raw) = serde_json::from_str::<RawEntry>(&line) else {
            continue;
        };
        raw.pos = proto_pos(&raw).to_owned();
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

        let psl_hints = extract_grammatical_hints(&raw, 1);
        let trace = match velar_infinitive(&raw, &psl_norm) {
            Some(infinitive) => {
                let trace = derive_psl(&infinitive);
                out.velar_infinitives.insert(psl_norm.clone(), infinitive);
                trace
            }
            None => match levelled_infinitive(&psl_norm, &raw.forms)
                .or_else(|| {
                    let noun = pos == "noun";
                    noun.then(|| crate::paradigm::rooted_noun(&raw, &psl_norm, &out.roots, &nouns))?
                })
                .or_else(|| crate::paradigm::rooted_derivative(&psl_norm, &out.roots, &nouns))
                .or_else(|| {
                    let noun = pos == "noun";
                    noun.then(|| {
                        cited_accusative(&psl_norm, &raw.forms, &words_by_lang, &psl_hints)
                    })?
                })
                .or_else(|| initial_ja(&psl_norm, &words_by_lang))
            {
                Some(form) => derive_free_word(&form, &pos),
                None => derive_free_word(psl_raw, &pos),
            },
        };
        let qru_raw = if is_verb && contracts_to_uj(&raw) {
            verbal_ova(trace.output.trim())
        } else {
            trace.output.trim().to_owned()
        };
        let qru_raw = qru_raw.as_str();
        let qru = if qru_raw.chars().any(|c| c.is_ascii_alphabetic())
            && is_valid_ruthenian_ascii(qru_raw)
        {
            qru_raw.to_owned()
        } else {
            sanitize_to_ruthenian_ascii(qru_raw)
        };
        let qru = if is_verb {
            crate::paradigm::rooted_infinitive(
                &raw.word,
                crate::paradigm::root_consonant(&raw),
                qru,
                &out.roots,
            )
        } else {
            qru
        };

        // What each living language should show, to pick its direct reflex.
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
                ocs_doublet: doublet.as_ref().map(|d| d.learned.clone()),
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
            entry.provenance.ocs_doublet = doublet.as_ref().map(|d| d.learned.clone());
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
        let hints = |nominative: &str| GrammaticalHints {
            neuter: u32::from(nominative.ends_with(['ę', 'a'])),
            ..GrammaticalHints::default()
        };
        let level = |nominative: &str, class: &str, accusative: &str, words: &[(&str, &str)]| {
            cited_accusative(
                nominative,
                &page(class, accusative),
                &living(words),
                &hints(nominative),
            )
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
        // The accusative in `*-ǫ` is `-a`; a neuter in `*-ę` shows its stem in the genitive.
        assert_eq!(
            level("pustyni", "", "pustyňǫ", &[]).as_deref(),
            Some("pustyňa")
        );
        assert_eq!(level("mati", "", "materь", &[]).as_deref(), Some("materь"));
        assert_eq!(level("jьmę", "", "jьmę", &[]).as_deref(), Some("jьmeno"));
        assert_eq!(level("telę", "", "telę", &[]).as_deref(), Some("telęto"));
        assert_eq!(level("vorta", "", "vorta", &[]).as_deref(), Some("vorto"));
        assert_eq!(level("slovo", "", "slovo", &[]), None);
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
