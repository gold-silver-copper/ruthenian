//! Orchestrator for the 5-layer deterministic Ruthenian Wiktionary compiler.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

use rayon::prelude::*;
use ruthenian_core::spelling::join;
use slovnik_ling::{attach_prefix, compound, segment_slavic_word};
use slovnik_phonology::{adapt_modern_ipa, adopt, syllabify};

use crate::CompileError;
use crate::etym::{
    AffixEtymon, ClassicalLang, extract_affix_etymon, extract_classical_etymon, extract_psl_etymon,
};
use crate::layer0::{Layer0Index, load_layer0};
use crate::layer1::{Layer1Output, merge_senses, run_layer1};
use crate::manifest::{ManifestReport, verify_manifest};
use crate::model::{
    CompiledEntry, CompiledSense, Confidence, EnglishOrigin, EntryKey, Layer, Provenance,
    RankedSynonym, SourceTier, SupersetAudit,
};
use crate::ortho::{
    apply_section_2_1_citation_form, cognate_aligned_fallback, consonants, east_slavic_l,
    lawful_spelling, lemma_ortho, loan_shape, long_adjective_citation, long_stem,
    normalize_lookup_key, participle_with_one_n, restore_velar_infinitive, same_consonants,
    same_loan_consonants, sanitize_to_ruthenian_ascii, slavic_ortho_to_ruthenian,
};
use crate::paradigm::generate_entry_forms;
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
    pub entries: BTreeMap<EntryKey, CompiledEntry>,
    pub audit: SupersetAudit,
    pub layer0: Layer0Index,
    /// Concept -> Ruthenian entries sharing that English concept (for colexification & §12.4 showcase).
    pub concept_map: BTreeMap<String, BTreeSet<EntryKey>>,
    /// Derivational root -> set of derived `(word, pos)` for `word_families.json`.
    pub word_families: BTreeMap<String, BTreeSet<EntryKey>>,
    /// `(English word, part of speech)` to the headword of its leading sense,
    /// from the translation evidence (see `equivalents`).
    pub english_headwords: BTreeMap<(String, String), String>,
    /// Czuzzije slova, ktoryje ustupili mjesto svojemu korjenju.
    pub withheld: Vec<crate::families::WithheldWord>,
    /// Ponjatija jadra so slovami.
    pub core: crate::core::Core,
    /// `*moťi` -> `mogti`: infinitivy, ktoryje skryvajut velarnyj soglasnyj.
    pub velar_infinitives: BTreeMap<String, String>,
    /// The root consonants the inherited infinitives in `*-sti` show.
    pub roots: crate::paradigm::Roots,
    /// Istoczniki etimologijev, iz ktoryh vzjaty korni.
    pub graph: std::sync::Arc<crate::origin::Graph>,
}

/// Deferred Slavic entry awaiting English translation alignment before Layer 5 fallback.
#[derive(Debug, Clone)]
struct PendingLayer5 {
    lang: String,
    raw_word: String,
    /// The word's own Ruthenian spelling.
    ortho: String,
    pos: String,
    senses: Vec<CompiledSense>,
    raw_sense_count: usize,
    hints: GrammaticalHints,
    loan: Option<String>,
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

/// Every spelling of a verb prefix in the source languages, with its one
/// Ruthenian form (§8.5): `(languages, spellings, prefix)`. Each language has
/// voicing, vowel and dialect variants (`od-`, `від-`, `ад-`, `ode-`) of one
/// prefix; without this table each of them would found its own headword.
///
/// Ukrainian, Belarusian and West Slavic `з-`/`z-` continue `*sъ-` with voicing,
/// so they are `s-`. Russian and Church Slavonic `пре-` is the learned doublet
/// of `пере-` and stays apart.
const VERB_PREFIX_SPELLINGS: &[(&str, &str, &str)] = &[
    ("ru uk", "пере", "pjerje"),
    ("be", "пера", "pjerje"),
    ("pl", "prze", "pjerje"),
    ("cs", "pře", "pjerje"),
    ("sh bg", "pre пре", "pjerje"),
    ("ru cu", "пре прѣ", "prje"),
    ("ru cu", "превоз превос", "prjevoz"),
    ("ru uk be bg cu sh", "пред предо перед перад", "pjerjed"),
    ("pl cs sh", "przed przede před pred", "pjerjed"),
    ("ru uk bg cu sh orv", "при", "pri"),
    ("be", "пры", "pri"),
    ("pl cs sh", "przy při pri", "pri"),
    (
        "ru uk be bg cu sh orv",
        "раз рас разо роз рос розі розо",
        "roz",
    ),
    ("pl cs sh", "roz roze raz ras", "roz"),
    ("ru uk bg cu sh orv", "под подо підо під піді", "pod"),
    ("be", "пад пада", "pod"),
    ("pl cs sh", "pod pode", "pod"),
    ("ru uk be bg cu sh orv", "над надо наді нада", "nad"),
    ("pl cs sh", "nad nade", "nad"),
    ("ru bg cu orv", "от ото отъ ѿ", "ot"),
    ("uk", "від віді одо", "ot"),
    ("be", "ад ада", "ot"),
    ("sh", "од", "ot"),
    ("pl cs sh", "od ode", "ot"),
    ("ru bg cu sh orv", "из ис изо", "iz"),
    ("sh", "iz is", "iz"),
    ("ru bg cu sh orv", "с со съ", "s"),
    ("uk be", "з зі зо с са", "s"),
    ("pl cs sh", "z ze s se ś", "s"),
    ("ru uk bg cu orv", "вз вс взо", "vz"),
    ("be sh", "уз ус", "vz"),
    ("pl cs", "wz ws wez vz vze", "vz"),
    ("sh", "uz us", "vz"),
    ("ru bg cu", "воз вос возо въз въс", "voz"),
    ("ru uk bg cu orv", "в во", "v"),
    ("pl cs", "w we v ve", "v"),
    ("ru uk be bg cu sh orv", "у", "u"),
    ("pl cs sh", "u", "u"),
    ("ru uk bg cu sh orv", "об обо обі", "ob"),
    ("be", "аб аба", "ob"),
    ("pl cs sh", "ob obe", "ob"),
    ("ru uk bg cu sh orv", "о", "o"),
    ("be", "а", "o"),
    ("pl cs sh", "o", "o"),
    ("ru uk bg cu sh orv", "по", "po"),
    ("be", "па", "po"),
    ("pl cs sh", "po", "po"),
    ("ru uk be bg cu sh orv", "на", "na"),
    ("pl cs sh", "na", "na"),
    ("ru uk be bg cu sh orv", "за", "za"),
    ("pl cs sh", "za", "za"),
    ("ru uk bg cu sh orv", "до", "do"),
    ("uk", "ді", "do"),
    ("be", "да", "do"),
    ("pl cs sh", "do", "do"),
    ("ru be orv", "вы", "vy"),
    ("uk", "ви", "vy"),
    ("pl cs", "wy vy", "vy"),
    ("ru uk bg cu sh orv", "про", "pro"),
    ("be", "пра", "pro"),
    ("pl cs sh", "pro", "pro"),
    ("ru bg cu", "низ нис", "niz"),
];

/// Prefixes that make no verbs, in the same form: `беспорядок`, `предлог`.
const NOUN_PREFIX_SPELLINGS: &[(&str, &str, &str)] = &[
    ("ru uk bg cu sh orv", "без бес", "bjez"),
    ("be", "без бес бяз бяс", "bjez"),
    ("pl cs sh", "bez bes", "bjez"),
    ("ru uk bg cu sh orv", "пред перед", "pjerjed"),
    ("be", "прад перад", "pjerjed"),
    ("cs sh", "pred před", "pjerjed"),
    ("pl", "przed", "pjerjed"),
    ("ru bg", "обез обес", "objez"),
];

/// The verb prefixes of one language, `(spelling, Ruthenian prefix)`, longest first.
fn verb_prefixes(lang: &str) -> Vec<(&'static str, &'static str)> {
    let mut out: Vec<_> = VERB_PREFIX_SPELLINGS
        .iter()
        .filter(|(langs, _, _)| langs.split(' ').any(|l| l == lang))
        .flat_map(|&(_, spellings, qru)| spellings.split(' ').map(move |sp| (sp, qru)))
        .collect();
    out.sort_by_key(|(sp, _)| std::cmp::Reverse(sp.chars().count()));
    out
}

/// `raz-` as a prefix, written as the law `*orz-` -> `roz-` has it (§2.6). South
/// Slavic, Church Slavonic, Russian and Belarusian spell it `раз-`, `рас-`;
/// Ukrainian and West Slavic have `roz-` themselves, so their `raz` is a word.
/// `ortho` is the word's own Ruthenian spelling; `is_tail` tells whether what
/// follows is a word. Without that evidence the spelling decides
/// ([`shows_orz_prefix`]).
fn restore_orz_prefix(lang: &str, ortho: &str, is_tail: impl Fn(&str) -> bool) -> Option<String> {
    if !matches!(lang, "ru" | "be" | "bg" | "cu" | "sh" | "orv") {
        return None;
    }
    if let Some(tail) = ortho.strip_prefix("raz") {
        return (is_tail(tail) || shows_orz_prefix(lang, ortho)).then(|| format!("roz{tail}"));
    }
    let tail = ortho.strip_prefix("ras")?;
    // `ras-` is `raz-` before a voiceless consonant.
    if tail.starts_with(['c', 'f', 'h', 'k', 'p', 's', 't'])
        && (is_tail(tail) || shows_orz_prefix(lang, ortho))
    {
        return Some(format!("roz{tail}"));
    }
    // Serbo-Croatian and Belarusian write `raz-` + `s` with one `s`: `rasipati`.
    let full = format!("s{tail}");
    is_tail(&full).then(|| format!("roz{full}"))
}

/// The nearest built relatives of `source` in its own language: the Ruthenian words of those that
/// share the most first letters with it: more than `letters`, or a whole word (`исход-ный`).
fn relatives<'a>(
    lang: &str,
    source: &str,
    letters: usize,
    built: &'a BTreeMap<(String, String), Vec<EntryKey>>,
    of_kind: impl Fn(&EntryKey) -> bool,
) -> Vec<&'a str> {
    let head: String = source.chars().take(letters).collect();
    if head.chars().count() < letters {
        return Vec::new();
    }
    let shared = |word: &str| {
        let pairs = word.chars().zip(source.chars());
        pairs.take_while(|(a, b)| a == b).count()
    };
    let mut nearest = (letters, Vec::new());
    for ((l, word), keys) in built.range((lang.to_owned(), head.clone())..) {
        if l != lang || !word.starts_with(&head) {
            break;
        }
        let mut found = keys.iter().filter(|key| of_kind(key)).peekable();
        let near = shared(word);
        let related = near > letters || near == word.chars().count();
        if word == source || !related || near < nearest.0 || found.peek().is_none() {
            continue;
        }
        if near > nearest.0 {
            nearest = (near, Vec::new());
        }
        nearest.1.extend(found.map(|(word, ..)| word.as_str()));
    }
    nearest.1
}

/// A respelled word written as if it had been built: `исчерпывать` is `iz` + `czerpyvatj`.
///
/// The language itself shows the prefix. Its nearest built relative has it (`исчерпать` is
/// `izczerpatj`) or does not (`искра` against `искринка`). Without a relative, what follows the
/// prefix must be a built word: `беспорядок` is `bjez` + `porjadok`, but `вступать` is `в` +
/// `ступать`, for the longest rest decides. A prefix in a vowel keeps the vowel (`обогреть`), and
/// a prefix of one letter shows too little.
fn lawful_prefix(
    lang: &str,
    source: &str,
    spelled: &str,
    built: &BTreeMap<(String, String), Vec<EntryKey>>,
) -> Option<String> {
    if source.contains([' ', '-']) {
        return None;
    }
    let key = |rest: &str| (lang.to_owned(), rest.to_owned());
    let is_word = |rest: &str| built.contains_key(&key(rest));
    let nominal = NOUN_PREFIX_SPELLINGS
        .iter()
        .filter(|(langs, ..)| langs.split(' ').any(|l| l == lang))
        .flat_map(|&(_, spellings, qru)| spellings.split(' ').map(move |sp| (sp, qru)));
    let mut prefixes = verb_prefixes(lang);
    prefixes.extend(nominal);
    prefixes.retain(|(spelling, _)| source.starts_with(spelling));
    prefixes.sort_by_key(|(spelling, _)| spelling.chars().count());
    let own = |spelling: &str| slavic_ortho_to_ruthenian(lang, spelling).to_lowercase();
    let split = prefixes.iter().find(|(spelling, _)| {
        let rest = source.strip_prefix(spelling).unwrap_or("");
        rest.chars().count() >= 4 && is_word(rest)
    });
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
    prefixes.iter().rev().find_map(|(spelling, qru)| {
        let (length, own) = (spelling.chars().count(), own(spelling));
        // Polish and Ukrainian `z-` before a voiced sound is `s-` too: `zgadywać`, `zgadnąć`.
        let voiced = own == "z" && *qru == "s";
        if length < 2 && !voiced || own == *qru || own.ends_with(vowels) {
            return None;
        }
        // `z` is written `s` only before a voiceless sound: `расовый` has no prefix.
        let rest = spelled.strip_prefix(&own)?;
        let before_j = own == "od" && source.starts_with("odj");
        let voiceless = ['c', 'f', 'h', 'k', 'p', 's', 't'];
        if own.ends_with('s') && qru.ends_with('z') && !rest.starts_with(voiceless) {
            return None;
        }
        if voiced && rest.starts_with(['a', 'e', 'i', 'o', 'u', 'y', 'j', 'z']) {
            return None;
        }
        let near = relatives(lang, source, length + 3, built, |_| true);
        let has = |words: &[&str]| {
            words
                .iter()
                .any(|word| word.to_lowercase().starts_with(qru))
        };
        let shown = if near.is_empty() {
            // `кринка` is a word by chance: `искра` speaks for `искринка`.
            let far = relatives(lang, source, length + 1, built, |_| true);
            let tail = source.strip_prefix(spelling).unwrap_or("");
            let word_after =
                split.is_some_and(|(found, _)| found == spelling) && built.contains_key(&key(tail));
            // A prefix of four letters shows itself: `предварительный`. A loan has a vowel of its
            // own after the same letters: `предикат`, `предатор`.
            // So does `od-`, `від-` before a consonant: no root begins so.
            let itself = length >= 4 && tail.chars().count() >= 4 && !rest.starts_with(['a', 'i'])
                || ["od", "vid"].contains(&own.as_str())
                    && tail.chars().count() >= 3
                    && (before_j || !rest.starts_with(['a', 'e', 'i', 'o', 'u', 'y', 'j']));
            (far.is_empty() || has(&far)) && (word_after || itself)
        } else if voiced {
            near.iter().all(|word| word.to_lowercase().starts_with(qru))
        } else {
            has(&near)
        };
        if !shown {
            return None;
        }
        Some(format!("{qru}{rest}"))
    })
}

/// `*orT-`, `*olT-` at the start of a root: the law gives `ro`, `lo`, and Russian, Belarusian and
/// South Slavic often write `ra`, `la`. The nearest inherited relative decides: `работа` is
/// `robota`, so `обработка` is `obrobotka`.
fn lawful_orz_root(
    lang: &str,
    source: &str,
    spelled: &str,
    built: &BTreeMap<(String, String), Vec<EntryKey>>,
) -> Option<String> {
    let mut prefixes = verb_prefixes(lang);
    prefixes.push(("", ""));
    let low = spelled.to_lowercase();
    let own = |word: &str| slavic_ortho_to_ruthenian(lang, word).to_lowercase();
    prefixes.iter().find_map(|(spelling, qru)| {
        let root = source.strip_prefix(spelling)?;
        let tail = own(root);
        let head = tail.get(..2).filter(|head| matches!(*head, "ra" | "la"))?;
        // The infinitive shows more of its root than the source: `расти`, `roststi`.
        let at = low.find(tail.get(..5)?).or_else(|| {
            let bare = tail
                .trim_end_matches("sja")
                .trim_end_matches("sj")
                .strip_suffix("sti")?;
            low.rfind(bare)
        })?;
        // The prefix itself is spelled lawfully: Belarusian `а-` in `арабскі` is none.
        if !low.get(..at)?.is_empty() && low.get(..at)? != *qru {
            return None;
        }
        let begins = |words: &[&str], start: &str| {
            words
                .iter()
                .any(|word| word.to_lowercase().starts_with(start))
        };
        let inherited = |(_, _, etymon): &EntryKey| etymon.starts_with('*');
        let near = relatives(lang, root, 4, built, inherited);
        // Five letters in common: `работ-`, `разум`; `рамо` says nothing about `рамочка`.
        let long: Vec<&str> = near
            .into_iter()
            .filter(|word| {
                let pairs = word.to_lowercase();
                let same = pairs.chars().zip(tail.chars()).skip(2);
                same.take_while(|(a, b)| a == b).count() >= 3
            })
            .collect();
        let lawful = head.replace('a', "o");
        if !begins(&long, &lawful) {
            return None;
        }
        let (before, tail) = (spelled.get(..at)?, spelled.get(at..)?);
        Some(format!("{before}{}o{}", tail.get(..1)?, tail.get(2..)?))
    })
}

/// A word shows the root consonant its nearest inherited relative shows (§7.3): `числить` has the
/// root of `czitslo`, `известный` that of `vjedstj'`, `маслобойня` that of `mazslo`. Verbs say
/// nothing here: `вести` is no relative of `весть`. Where a verb has a root in `s` itself, the
/// letters do not tell the two roots apart: `пастырь` is from `pasti`, not from `padstj'`.
fn lawful_root(
    lang: &str,
    source: &str,
    spelled: &str,
    built: &BTreeMap<(String, String), Vec<EntryKey>>,
) -> Option<String> {
    if source.contains(' ') || source.starts_with(char::is_uppercase) {
        return None;
    }
    let mut prefixes = verb_prefixes(lang);
    prefixes.push(("", ""));
    let low = spelled.to_lowercase();
    let noun = |(_, pos, etymon): &EntryKey| pos == "noun" && etymon.starts_with('*');
    let own_s = |plain: &str| {
        built.values().flatten().any(|(word, pos, etymon)| {
            pos == "verb" && etymon.starts_with('*') && *word == format!("{plain}i")
        })
    };
    prefixes.iter().find_map(|(spelling, prefix)| {
        let root = source.strip_prefix(spelling)?;
        let shown: BTreeSet<(String, String)> = relatives(lang, root, 3, built, noun)
            .into_iter()
            .filter_map(|word| {
                let word = word.to_lowercase();
                // `stradst`: before `st`, `sl` stands the consonant the sources lost.
                let at = ["st", "sl"].iter().find_map(|seam| word.find(seam))?;
                let head = word.get(..at)?.strip_suffix(['d', 't', 'z'])?;
                Some((
                    format!("{head}{}", word.get(at..at + 2)?),
                    word.get(..at + 2)?.to_owned(),
                ))
            })
            .collect();
        let (plain, own) = shown.first().filter(|_| shown.len() == 1)?;
        let read = slavic_ortho_to_ruthenian(lang, root).to_lowercase();
        let at = low
            .rfind(plain.as_str())
            .filter(|_| read.starts_with(plain))?;
        if own_s(plain) {
            return None;
        }
        // The prefix is spelled one way too: `исчислять` is `izczitsljatj`.
        let before = spelled.get(..at)?;
        let read = slavic_ortho_to_ruthenian(lang, spelling);
        let before = match before.to_lowercase() == read && before.len() == prefix.len() {
            true => prefix,
            false => before,
        };
        Some(format!("{before}{own}{}", spelled.get(at + plain.len()..)?))
    })
}

/// `*TorT`, `*TolT`: Polish, Czech and South Slavic have `TroT`, `TraT`, and the law gives `ToroT`.
/// The nearest inherited relative at the start of the word or after a prefix decides: `powrót`
/// has the root of `wrota`, `vorota`. `is_east` tells whether an East Slavic word begins with
/// these letters: then the shape is not foreign (`главный`, `практика`, `откладывать`).
fn lawful_pleophony(
    lang: &str,
    source: &str,
    spelled: &str,
    built: &BTreeMap<(String, String), Vec<EntryKey>>,
    is_east: impl Fn(&str) -> bool,
) -> Option<String> {
    if !matches!(lang, "pl" | "cs" | "sh" | "bg") || source.contains(' ') {
        return None;
    }
    let native = |word: &str| {
        let head: String = word.chars().take(5).collect();
        is_east(&head)
    };
    // The first consonant, the liquid and the vowel after it: `vrot` is `v`, `r`, `o`.
    let cut = |word: &str| -> Option<(String, char, String)> {
        let hush = ["cz", "sz", "zz"].into_iter().find(|h| word.starts_with(h));
        let first = word.chars().next().filter(|c| !"aeiouyjrl".contains(*c))?;
        let onset = hush.map_or_else(|| first.to_string(), str::to_owned);
        let rest = word.strip_prefix(onset.as_str())?;
        let liquid = rest.chars().next().filter(|c| "rl".contains(*c))?;
        let rest = rest.strip_prefix(liquid)?;
        let rest = rest.strip_prefix('j').unwrap_or(rest);
        let rest = rest.strip_prefix(['a', 'e', 'o'])?;
        Some((onset, liquid, rest.to_owned()))
    };
    let low = spelled.to_lowercase();
    let mut prefixes = verb_prefixes(lang);
    prefixes.push(("", ""));
    prefixes.iter().find_map(|(spelling, qru)| {
        let root = source.strip_prefix(spelling)?;
        let tail = low.strip_prefix(qru)?;
        let (onset, liquid, rest) = cut(tail)?;
        if native(tail) || !qru.is_empty() && native(&low) {
            return None;
        }
        let inherited = |(_, _, etymon): &EntryKey| etymon.starts_with('*');
        let near = relatives(lang, root, 4, built, inherited);
        let full = ["o", "je"].into_iter().find(|vowel| {
            let shape = format!("{onset}{vowel}{liquid}{vowel}");
            !near.is_empty()
                && near
                    .iter()
                    .all(|word| word.to_lowercase().starts_with(&shape))
        })?;
        let word = format!("{qru}{onset}{full}{liquid}{full}{rest}");
        Some(if spelled.starts_with(char::is_uppercase) {
            let mut letters = word.chars();
            let first = letters.next()?.to_ascii_uppercase();
            format!("{first}{}", letters.as_str())
        } else {
            word
        })
    })
}

/// The `h` that East Slavic writes as `г` in a Greek or Latin word: `горизонтальный` stands
/// beside `горизонт`, which is `horizont`; `германий` stands beside `Германия`, which is not.
fn lawful_h(
    lang: &str,
    source: &str,
    spelled: &str,
    donor: Option<&str>,
    built: &BTreeMap<(String, String), Vec<EntryKey>>,
) -> Option<String> {
    let rest = spelled.strip_prefix('g')?;
    // The donor of the word itself speaks first: `габитус` from `habitus`.
    if let Some((from @ ("la" | "grc"), form)) = donor.and_then(|donor| donor.split_once(':'))
        && let Some(loan) = adopt(from, form, None, None, "noun")
    {
        let breathes = loan.ruthenian.to_lowercase().starts_with('h');
        return breathes.then(|| format!("h{rest}"));
    }
    let near = relatives(lang, source, 5, built, |_| true);
    let classical =
        |(_, _, etymon): &EntryKey| ["grc:", "la:"].iter().any(|donor| etymon.contains(donor));
    let donors = relatives(lang, source, 5, built, classical);
    let h = |words: &[&str]| {
        words
            .iter()
            .any(|word| word.to_lowercase().starts_with('h'))
    };
    (h(&near) && h(&donors)).then(|| format!("h{rest}"))
}

/// `ss` between vowels is a seam, and no seam is left in a word that was read whole.
fn single_s(word: String) -> String {
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y', 'A', 'E', 'I', 'O', 'U', 'Y'];
    let mut out = String::with_capacity(word.len());
    let mut rest = word.as_str();
    while let Some((head, tail)) = rest.split_once("ss") {
        let between =
            head.ends_with(vowels) && tail.starts_with(['a', 'e', 'i', 'o', 'u', 'y', 'j']);
        out.push_str(head);
        out.push_str(if between { "s" } else { "ss" });
        rest = tail;
    }
    out + rest
}

/// Can `raz…`, `ras…` be nothing but the prefix? The other words that begin so
/// are a closed set: the family of `*razъ` "once" (`razovyj`, `raznyj` and the
/// compounds in `razno-`), `*raziti`, words in `raž-`, those of growth
/// (`rastj-`, `*orst-`) and loans (`rasa`, `raspa`). None passes here.
fn shows_orz_prefix(lang: &str, ortho: &str) -> bool {
    let starts = |tail: &str, heads: &[&str]| heads.iter().any(|h| tail.starts_with(h));
    if let Some(tail) = ortho.strip_prefix("raz") {
        let tail = tail.trim_start_matches('\'');
        // `um` is the one root of two letters that takes the prefix: `rozum`.
        return (tail.len() >= 3 || tail == "um")
            && !starts(tail, &["ov", "e", "i", "y"])
            && (!tail.starts_with('a') || matches!(lang, "sh" | "be"))
            && (!tail.starts_with('z') || tail.starts_with("zz"))
            && (!tail.starts_with('n')
                || starts(tail, &["nes", "nje", "nez", "nositj", "nosil", "nuzd"]));
    }
    ortho.strip_prefix("ras").is_some_and(|tail| {
        tail.len() >= 3 && starts(tail, &["c", "f", "h", "k", "p", "s", "tjer", "to", "tv"])
    })
}

/// Is this a Ruthenian infinitive (§7.3)? A fused `-czj` is not.
fn is_infinitive(word: &str) -> bool {
    let bare = word
        .strip_suffix("sja")
        .unwrap_or(word)
        .trim_end_matches('\'');
    !word.contains(' ') && !bare.ends_with("czj") && (bare.ends_with("tj") || bare.ends_with("ti"))
}

/// Is a verb still written with the fused `-czj` that hides its root (§7.3)?
fn is_fused(word: &str) -> bool {
    word.strip_suffix("sja").unwrap_or(word).ends_with("czj")
}

/// The `l` of East Slavic `dostavljatj` is no consonant of the root: Polish `dostawiać` has none.
fn without_labial_l(word: &str) -> String {
    for (east, west) in [("ljatj", "jatj"), ("ljatjsja", "jatjsja")] {
        if let Some(stem) = word.strip_suffix(east)
            && stem.ends_with(['b', 'p', 'v', 'm', 'f'])
        {
            return format!("{stem}{west}");
        }
    }
    word.to_owned()
}

/// Can `qru` be the Ruthenian verb behind the source verb `raw`? An index hit
/// alone is not enough: Russian `обосновать` is not `ob` + `osnutj`, `ушибиться`
/// is not `u` + `szibatj`. Both must have the same consonants, vowels that
/// correspond regularly, and the same theme vowel.
fn verb_fits(lang: &str, raw: &str, qru: &str) -> bool {
    let plain = |w: &str| {
        w.trim_end_matches('\'')
            .strip_suffix("sja")
            .unwrap_or(w.trim_end_matches('\''))
            .to_owned()
    };
    let (mut own, qru) = (plain(&lemma_ortho(lang, raw, "verb")), plain(qru));
    // Ukrainian `у` is `ы` in the root of `забувати`, and its own in `відчувати`.
    if lang == "uk"
        && let Some(stem) = own.strip_suffix("ovatj")
        && let Some(end) = ["yvatj", "uvatj"]
            .into_iter()
            .find(|end| qru.ends_with(end))
    {
        own = format!("{stem}{end}");
    }
    // `ov` stands for the `ев` of `воевать` (`vojovatj`): the present, not the vowel, tells.
    if qru.ends_with("ovatj") {
        own = crate::ortho::verbal_ova(&own);
    }
    // `go` is suppletive in spelling everywhere, and Bulgarian has no infinitive.
    if qru == "idti" || !(is_infinitive(&own) || is_fused(&own)) {
        return true;
    }
    if !same_consonants(&own, &qru)
        && !(own.ends_with("jatj")
            && qru.ends_with("jatj")
            && same_consonants(&without_labial_l(&own), &without_labial_l(&qru)))
    {
        return false;
    }
    // Polish `zgarniać` is not `garnutj` + `atj`: a seam makes no new hiatus.
    let hiatus = |w: &str| {
        w.as_bytes()
            .windows(2)
            .filter(|pair| pair.iter().all(|b| b"aeiouy".contains(b)))
            .count()
    };
    if hiatus(&qru) > hiatus(&own) {
        return false;
    }
    // The ending is no part of the stem: `péct` and `pjekti` have one vowel each.
    let vowels = |w: &str| -> Vec<char> {
        ["czj", "tj", "ti"]
            .iter()
            .find_map(|ending| w.strip_suffix(ending))
            .unwrap_or(w)
            .replace("ou", "u")
            .replace("ie", "e")
            .chars()
            .filter(|c| "aeiouy".contains(*c))
            .collect()
    };
    let (a, b) = (vowels(&own), vowels(&qru));
    let regular = |x: char, y: char| {
        x == y
            || matches!((x, y), ('i', 'y') | ('y', 'i') | ('e', 'a') | ('a', 'e'))
            || (lang == "uk" && x == 'i' && matches!(y, 'e' | 'o'))
            || (lang == "be" && x == 'a' && y == 'o')
            || (lang == "sh" && x == 'i' && y == 'e')
    };
    let theme = match (a.last(), b.last()) {
        (Some(&x), Some(&y)) => regular(x, y) && !(x != y && (x == 'o' || y == 'o')),
        _ => false,
    };
    match lang {
        "ru" | "uk" | "be" | "orv" => {
            a.len() == b.len() && theme && a.iter().zip(&b).all(|(&x, &y)| regular(x, y))
        }
        // Pleophony gives Ruthenian more vowels than West and South Slavic.
        _ => a.len() <= b.len() && theme,
    }
}

/// The velar verb a fused spelling without any forms stands for: Serbo-Croatian
/// `vleći` beside `vljekti`.
fn velar_match(lang: &str, raw: &str, velar_verbs: &BTreeSet<String>) -> Option<String> {
    let own = lemma_ortho(lang, raw, "verb").replace("ie", "je");
    if !is_fused(&own) {
        return None;
    }
    let vowels = |w: &str| -> String { w.chars().filter(|c| "aeiouy".contains(*c)).collect() };
    let mut hits = velar_verbs.iter().filter(|verb| {
        let bare = verb.strip_suffix("ti").unwrap_or(verb);
        same_consonants(&own, verb)
            && vowels(own.strip_suffix("czj").unwrap_or(&own)) == vowels(bare)
    });
    // Two candidates (`k` and `g`) decide nothing.
    hits.next().filter(|_| hits.next().is_none()).cloned()
}

/// A prefixed verb read as a prefix and a verb its own language already has:
/// Czech `dopéct` is `do` + `péct`, so it is `do` + `pjekti`.
///
/// `base` names the Ruthenian verb of a source verb, and `own` is the word's own
/// spelling after its forms were read: `podići` that shows a `g` is not `pod` +
/// `idti`. The longest prefix wins.
/// Returns the headword, its base and the derivation steps.
fn join_prefixed_verb(
    lang: &str,
    norm: &str,
    own: &str,
    base: &dyn Fn(&str) -> Option<String>,
) -> Option<(String, String, Vec<String>)> {
    if norm.contains(' ') {
        return None;
    }
    let (qru_prefix, rest, verb, root) =
        verb_prefixes(lang).into_iter().find_map(|(sp, qru)| {
            let rest = norm.strip_prefix(sp)?;
            // `учить` is not `у` + `чить`, and a one-letter prefix needs more of a verb.
            if rest.chars().count() < if sp.chars().count() == 1 { 4 } else { 3 } {
                return None;
            }
            let velar = |w: &str| {
                let w = w.strip_suffix("sja").unwrap_or(w);
                w.ends_with("kti") || w.ends_with("gti")
            };
            let base = |rest: &str| {
                base(rest).filter(|v| verb_fits(lang, rest, v) && (!velar(own) || velar(v)))
            };
            let (verb, root) = base(rest).map(|verb| (verb.clone(), verb)).or_else(|| {
                // The prefix may bring the reflexive with it: `наесться`.
                let plain = match lang {
                    "ru" | "uk" => rest
                        .strip_suffix("ся")
                        .or_else(|| rest.strip_suffix("сь"))
                        .map(str::to_owned),
                    "be" => rest.strip_suffix("цца").map(|r| format!("{r}ць")),
                    _ => None,
                }?;
                base(&plain).map(|verb| (format!("{}sja", verb.trim_end_matches('\'')), verb))
            })?;
            Some((qru, rest, verb, root))
        })?;
    // Russian writes the sign before `j`: `вестись` is not `в` + `есться`.
    if lang == "ru"
        && attach_prefix(qru_prefix, &verb).starts_with(&format!("{qru_prefix}'"))
        && !norm.contains('ъ')
    {
        return None;
    }
    // Ukrainian `пробувати`, `пробую` is not `про` + `бувати`.
    if lang == "uk" && own.contains("ovatj") && !verb.contains("ovatj") {
        return None;
    }
    let mut word = attach_prefix(qru_prefix, &verb);
    if own.ends_with("sja") && !word.ends_with("sja") {
        word = format!("{}sja", word.trim_end_matches('\''));
    }
    let steps = vec![
        format!("etym_template(prefix): {norm} + {rest} -> root={root}"),
        format!("prefix(§8.5): {qru_prefix}- -> {word}"),
    ];
    Some((word, root, steps))
}

/// The Ruthenian verb a source verb already maps to.
fn known_verb(
    lang: &str,
    norm: &str,
    slavic_to_qru: &BTreeMap<(String, String), Vec<EntryKey>>,
) -> Option<String> {
    slavic_to_qru
        .get(&(lang.to_owned(), norm.to_owned()))?
        .iter()
        .find(|k| k.1 == "verb" && is_infinitive(&k.0))
        .map(|k| k.0.clone())
}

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
        "раз" | "рас" | "роз" | "рос" | "raz" | "ras" | "roz" => "roz".to_owned(),
        "из" | "ис" | "з" => "iz".to_owned(),
        "под" | "під" => "pod".to_owned(),
        "над" => "nad".to_owned(),
        "от" | "од" | "від" => "ot".to_owned(),
        "вы" | "ви" | "wy" => "vy".to_owned(),
        "со" | "с" | "су" | "współ" => "so".to_owned(),
        "пра" | "pra" => "pra".to_owned(),
        "наи" | "най" | "naj" => "naj".to_owned(),
        // A dictionary may mark the accent: Serbo-Croatian `ràz-`.
        _ => match slavic_ortho_to_ruthenian(lang, trimmed) {
            prefix if prefix == "raz" => "roz".to_owned(),
            prefix => prefix,
        },
    }
}

/// Map common Slavic derivational suffixes to Ruthenian §8.1–§8.4 suffixes.
fn map_slavic_suffix_to_qru(lang: &str, raw: &str) -> String {
    let trimmed = raw.trim().trim_start_matches('-');
    let norm = normalize_lookup_key(lang, trimmed);
    match norm.as_str() {
        "ость" | "ість" | "ość" => "ostj".to_owned(),
        "тель" | "ciel" => "tjelj".to_owned(),
        "ние" | "ння" => "nije".to_owned(),
        "ение" | "ення" | "enie" => "jenije".to_owned(),
        "ание" | "ання" | "anie" => "anije".to_owned(),
        "ство" | "цтво" | "stwo" => "stvo".to_owned(),
        "ник" | "нік" => "nik".to_owned(),
        "ица" | "иця" | "ica" => "ica".to_owned(),
        "ка" | "ka" => "ka".to_owned(),
        "ец" | "ець" | "ec" | "iec" => "jec".to_owned(),
        // Serbo-Croatian `a` is the jer of the same suffix: `novac`, `lovac`.
        "ac" | "ац" if lang == "sh" => "jec".to_owned(),
        "ище" | "isko" | "iszcze" => "iszcze".to_owned(),
        "ье" | "ьё" | "'я" | "'є" | "цце" | "ццё" => "ije".to_owned(),
        "ок" | "ек" | "ek" => "ok".to_owned(),
        "ный" | "ний" | "ny" => "nyj".to_owned(),
        "ский" | "ський" | "ski" => "skij".to_owned(),
        "овать" | "увати" | "ować" | "аваць" | "ovat" | "ovati" | "овати" => {
            "ovatj".to_owned()
        }
        "ить" | "ити" | "ić" | "yć" | "іць" | "ыць" | "it" | "iti" => {
            "itj".to_owned()
        }
        "ать" | "ати" | "ać" | "аць" | "at" | "ati" => "atj".to_owned(),
        "нуть" | "нути" | "nąć" | "нуць" | "nout" | "nuti" => "nutj".to_owned(),
        "ывать" => "yvatj".to_owned(),
        // One soft ending: `analogicznie` is `analogicznje`.
        "ie" if lang == "pl" => "je".to_owned(),
        _ => {
            let suffix = crate::ortho::with_ok(slavic_ortho_to_ruthenian(lang, trimmed));
            // Ukrainian, Belarusian and Polish write the `i` of these suffixes as `y`.
            match suffix.strip_prefix('y') {
                Some(rest) if ["cz", "k", "st", "zm"].iter().any(|s| rest.starts_with(s)) => {
                    format!("i{rest}")
                }
                _ => suffix,
            }
        }
    }
}

/// The class a bare spelling points to: only a verb ends in an infinitive.
fn cited_as(word: &str) -> &'static str {
    if is_infinitive(word) { "verb" } else { "noun" }
}

/// The stem of a noun in `-ija` as `suffix` meets it. An international suffix
/// in `i-` replaces the whole ending (`filosof-icznyj`, `avtonom-izm`), as `-ok` does
/// (`svin-ok`), and
/// `-on-`, `-log-`, `-metr` keep only its vowel (`informaci-onnyj`). A root that
/// has no other vowel keeps everything: `zmij-inyj`.
fn before_suffix<'a>(stem: &'a str, suffix: &str) -> &'a str {
    let Some(short) = stem
        .strip_suffix("ij")
        .filter(|short| short.contains(['a', 'e', 'i', 'o', 'u', 'y']))
    else {
        return stem;
    };
    if suffix.starts_with('i') || suffix == "ok" {
        short
    } else if ["on", "log", "metr"].iter().any(|s| suffix.starts_with(s)) {
        stem.strip_suffix('j').unwrap_or(stem)
    } else {
        stem
    }
}

/// Whether the attested word keeps the whole infinitive stem of its verb before
/// the suffix: `мечта-тель`, `дава-лка`, but `посыл-ьный` from `посылать`.
fn keeps_infinitive_stem(lang: &str, attested: &str, verb: &str, suffix: &str) -> bool {
    let plain = |word: &str| -> String {
        let key = normalize_lookup_key(lang, word.trim_matches('-'));
        // Czech lengthens the theme vowel: `bádat`, `bádání`.
        let short = |c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ů' => 'u',
            'ý' => 'y',
            c => c,
        };
        key.chars().map(short).collect()
    };
    let verb = plain(verb);
    // Before a vowel Polish `i` only marks softness: `podziwi-ać` keeps no `-i-`.
    let sign = |stem: &str| {
        lang == "pl"
            && stem.ends_with('i')
            && plain(suffix).starts_with(|c: char| "aeouóąę".contains(c))
    };
    ["ть", "ти", "ць", "ці", "ć", "ti", "t"]
        .iter()
        .find_map(|ending| verb.strip_suffix(ending))
        .is_some_and(|stem| {
            stem.ends_with(|c: char| "аеёиіоуыэюяaeěiouyęą".contains(c))
                && !sign(stem)
                && plain(attested).contains(&format!("{stem}{}", plain(suffix)))
        })
}

/// Whether the attested word shows that no jer stood between the last two consonants of its
/// stem: `рейнский` from `Рейн` has none, `деревенский` and `ядерный` have one. In Czech and
/// Serbo-Croatian `r` makes a syllable, so a cluster with it shows nothing.
fn never_had_jer(lang: &str, attested: &str, suffix: &str) -> bool {
    let Some(suffix) = ["sk", "stv", "n", "k", "c"]
        .into_iter()
        .find(|s| suffix.starts_with(s))
    else {
        return false;
    };
    let word = slavic_ortho_to_ruthenian(lang, attested);
    let Some((stem, _)) = word.rsplit_once(suffix) else {
        return false;
    };
    let stem = stem
        .strip_suffix("ij")
        .unwrap_or(stem)
        .trim_end_matches('j');
    let sonorants: &[char] = match lang {
        "cs" | "sh" | "mk" => &['l', 'm', 'n'],
        _ => &['l', 'r', 'm', 'n'],
    };
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
    let closed = |head: &str| !head.is_empty() && !head.ends_with(vowels);
    let soft_sign = || {
        let mut end = stem.chars().rev();
        end.next().is_some_and(|c| !vowels.contains(&c)) && end.next() == Some('j')
    };
    stem.strip_suffix(sonorants).is_some_and(closed) || soft_sign()
}

/// Whether an etymology `ru:word (base+-suffix)` adds the adjective suffix `-н-` to a base that is
/// no verb: `здоровый+-енный`, `намерение+-ный`.
fn adjective_of_a_noun(etymon: &str) -> bool {
    let Some((base, suffix)) = etymon
        .split_once('(')
        .and_then(|(_, parts)| parts.trim_end_matches(')').split_once("+-"))
    else {
        return false;
    };
    let accent = |c: &char| !matches!(c, '\u{0300}' | '\u{0301}');
    let plain: String = base.chars().filter(accent).collect();
    let verb = ["ть", "ти", "ться", "ць", "ć", "t", "ti"]
        .iter()
        .any(|end| plain.ends_with(end));
    !verb && suffix.contains(['н', 'n'])
}

/// Whether the attested word shows a glide right before the suffix: `партийный`, `соловейко`,
/// but `безлюдный`. Only the last such place counts: `hiszpański` has an `is` that is no seam.
fn shows_glide(lang: &str, attested: &str, suffix: &str) -> bool {
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
    let word = slavic_ortho_to_ruthenian(lang, attested).to_lowercase();
    let head = suffix.get(..2).unwrap_or(suffix);
    let seam = word
        .rfind(head)
        .or_else(|| word.rfind(head.get(..1).unwrap_or(head)));
    let before = seam.and_then(|at| word.get(..at)).unwrap_or("");
    let glide = before.strip_suffix('j');
    before.ends_with('i') || glide.is_some_and(|open| open.ends_with(vowels))
}

/// The stem of a noun in `-ija`, `-ije` before a consonant. The glide stays only where the
/// attested word has it: `партийный`, `австрийка`, but `безлюдный`, `эстонка`.
fn without_glide<'a>(lang: &str, attested: &str, stem: &'a str, suffix: &str) -> &'a str {
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
    let consonant = !suffix.starts_with(vowels) && !suffix.starts_with('j');
    match stem.strip_suffix("ij").filter(|s| s.contains(vowels)) {
        Some(short) if consonant && !shows_glide(lang, attested, suffix) => short,
        _ => stem,
    }
}

/// Whether the attested word is its base with the last vowel, and then the suffix.
fn keeps_final_vowel(lang: &str, attested: &str, base: &str, suffix: &str) -> bool {
    let key = |word: &str| normalize_lookup_key(lang, word.trim_matches('-'));
    let base = key(base);
    base.ends_with(|c: char| "аеёиіоуыэюяaeěiouyęą".contains(c))
        && key(attested).ends_with(&format!("{base}{}", key(suffix)))
}

/// Belarusian `-асць` is `-ostj'`, and an adverb in `-на`, `-ва`, `-ла`, `-ка` has `-o`.
fn without_akanje(raw: &str, pos: &str, word: String) -> String {
    let long = raw.chars().count() > 6;
    if long
        && pos == "noun"
        && raw.ends_with("асць")
        && let Some(stem) = word.strip_suffix("astj")
    {
        return format!("{stem}ostj");
    }
    let quality = ["на", "ва", "ла", "ка"]
        .iter()
        .any(|end| raw.ends_with(end));
    match word.strip_suffix('a') {
        Some(stem) if long && pos == "adv" && quality => format!("{stem}o"),
        _ => word,
    }
}

/// An adjective keeps the stem of its noun: Russian `революционный` is made from `rjevoljucija`, so
/// it is `rjevoljucijnyj`. The nouns of `milionnyj` and `fjermionnyj` end in `-on`.
fn with_ija_stem(word: String) -> String {
    ["c", "s", "z"].iter().fold(word, |word, last| {
        word.replace(&format!("{last}ionn"), &format!("{last}ijn"))
    })
}

/// `*-ьje` is `-ije` in every word: Russian `предплечье`, `безлюдье`, Belarusian `жыццё`, and a
/// Polish neuter: `podgórze`, `wyparcie`, `pogranicze`. Only `pole` and `morze` have another `-e`.
fn with_ije(lang: &str, raw: &str, pos: &str, is_neuter: bool, word: String) -> String {
    let ends = |ends: &[&str]| ends.iter().any(|end| raw.ends_with(end));
    let shown = match lang {
        "ru" => ends(&["ье", "ьё"]),
        "be" => ends(&["цце", "ццё", "лле", "ллё", "ддзе", "ддзё", "ссе", "ззе"]),
        "pl" => {
            is_neuter
                && ends(&["ie", "rze", "że", "cze", "sze", "le"])
                // An adjective: `Litewskie`.
                && !ends(&["szcze", "pole", "Pole", "morze", "kie", "gie"])
        }
        _ => false,
    };
    if !shown || pos != "noun" || word.ends_with("ije") {
        return word;
    }
    let stem = word
        .trim_end_matches(['e', 'o', '\''])
        .trim_end_matches(['j', '\'']);
    // Belarusian doubles the consonant: `жыццё` is `zzit-ije`.
    let single = [
        ("tc", "t"),
        ("ct", "t"),
        ("ll", "l"),
        ("dd", "d"),
        ("ss", "s"),
        ("zz", "z"),
    ]
    .into_iter()
    .filter(|_| lang == "be")
    .find_map(|(two, one)| Some(format!("{}{one}", stem.strip_suffix(two)?)));
    format!("{}ije", single.as_deref().unwrap_or(stem))
}

/// The suffix as it begins after a soft consonant, where the attested word has one before it:
/// `gorzel` is `gorj-elj`, `dogonić` makes `dogonj-atj`. There `o` is `e` (`konj-evyj`), but not
/// the jer of `-ok`, nor the `-ova-` of a verb, which shows its present (`-uj-`). A labial takes
/// `l` before `-atj` (`dostavljatj`).
fn after_soft(lang: &str, attested: &str, base: &str, stem: &str, suffix: &str) -> Option<String> {
    let last = stem
        .chars()
        .next_back()
        .filter(|c| !"aeiouyj'".contains(*c))?;
    let suffix = suffix.strip_prefix('j').unwrap_or(suffix);
    let head = suffix
        .get(..2)
        .filter(|head| head.starts_with(['a', 'e', 'o', 'u']))?;
    let word = slavic_ortho_to_ruthenian(lang, attested).to_lowercase();
    // The attested word can already show an `e`: `szczepionka` is read `szczepjenka`, `-iarka`
    // `-jerka`.
    let seam = word
        .rfind(head)
        .or_else(|| word.rfind(&head.replacen(['a', 'o'], "e", 1)))?;
    let before = word.get(..seam)?;
    let shows = |sign: &str| before.strip_suffix(sign).is_some_and(|w| w.ends_with(last));
    // Before a vowel Polish `i` only marks softness. Its `l` is soft where the base is: `stalowy`
    // from `stal`, but `opalowy` from `opal`.
    let soft_l = last == 'l'
        && ["litj", "lj", "lj'", "lja", "lje"]
            .iter()
            .any(|end| base.ends_with(end))
        && lang == "pl"
        && head.chars().next().is_some_and(|vowel| {
            let vowels = match vowel {
                'o' => ['o', 'ó'],
                'u' => ['u', 'ą'],
                vowel => [vowel, 'ę'],
            };
            let at = |l: char| vowels.iter().any(|v| attested.contains(&format!("{l}{v}")));
            at('l') && !at('ł')
        });
    if !shows("j") && !shows("lj") && !(lang == "pl" && shows("i")) && !soft_l {
        return None;
    }
    if let Some(rest) = suffix.strip_prefix('o')
        && !rest.starts_with('k')
        && !rest.starts_with("va")
    {
        return Some(format!("je{rest}"));
    }
    let labial = ['b', 'p', 'v', 'm', 'f'].contains(&last);
    let glide = if labial && suffix.starts_with("atj") {
        "lj"
    } else {
        "j"
    };
    Some(format!("{glide}{suffix}"))
}

/// The stem without its last vowel, where the suffix begins with one and the attested word has
/// none there: `skutkować` from `skutek`, `замковый` from `замок`.
fn without_jer(lang: &str, attested: &str, stem: &str, suffix: &str) -> Option<String> {
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
    let head = suffix.chars().next().filter(|c| vowels.contains(c))?;
    let last = stem
        .chars()
        .next_back()
        .filter(|c| *c != 'j' && !vowels.contains(c))?;
    let body = stem.strip_suffix(last)?;
    let onset = body
        .strip_suffix("je")
        .or_else(|| body.strip_suffix('o'))
        .filter(|onset| onset.contains(vowels))?;
    let before = onset.chars().next_back().filter(|c| !vowels.contains(c))?;
    let word = slavic_ortho_to_ruthenian(lang, attested).to_lowercase();
    // `высокоскоростной` has the whole stem, and its `ско` is of another root.
    if word.contains(stem) {
        return None;
    }
    let shows = |glide: &str| word.contains(&format!("{before}{last}{glide}{head}"));
    let soft = head == 'o' && word.contains(&format!("{before}{last}je"));
    (shows("") || shows("j") || soft).then(|| format!("{onset}{last}"))
}

/// The suffix that `suffix` stands for after the verb `base`. `-ova-` makes a
/// verb once; added to a verb that already has it, it marks the imperfective
/// and is `-yva-`: `obdarovatj`, `obdarovyvatj`.
fn after_verb<'a>(base: &str, suffix: &'a str) -> &'a str {
    if suffix == "ovatj" && base.ends_with("ovatj") {
        "yvatj"
    } else {
        suffix
    }
}

/// Whether a Ukrainian citation form stresses the suffix `-ува́ти`. The second,
/// imperfective suffix never bears the stress: `організо́вувати`.
fn has_stressed_uva(form: &str) -> bool {
    form.contains("овува\u{301}ти")
}

/// Give back the `-ova-` of a verb read as if its suffix were the second one.
fn first_ova(word: String) -> String {
    for (second, first) in [("ovyvatj", "ovovatj"), ("ovyvatjsja", "ovovatjsja")] {
        if let Some(stem) = word.strip_suffix(second) {
            return format!("{stem}{first}");
        }
    }
    word
}

/// Attempt deterministic Layer 2 derivation replay from a source `af`/`prefix`/`suffix`/`compound`
/// template when at least one base component resolves to a known Ruthenian root!
fn try_replay_derivation(
    lang: &str,
    pos: &str,
    attested: &str,
    affix: &AffixEtymon,
    slavic_to_qru: &BTreeMap<(String, String), Vec<EntryKey>>,
    known_roots: &BTreeSet<String>,
) -> Option<(String, String, Vec<String>)> {
    let mut prefixes: Vec<String> = Vec::new();
    let mut source_prefixes = String::new();
    let mut suffixes = Vec::new();
    let mut first_suffix: Option<&str> = None;
    let mut stems: Vec<(String, String)> = Vec::new(); // (qru_root, raw_part)
    let mut first_stem_is_verb: Option<bool> = None;
    let mut numeral_base: Option<String> = None;
    let mut numeral_link: Option<String> = None;

    let mut linked = false;
    // `попада(ть)`: the brackets show the ending that falls, and the base is the whole word. In
    // `сморч(о)к` they show a jer.
    let whole = |part: &String| match part.strip_suffix(')') {
        Some(open) if open.contains('(') => open.replacen('(', "", 1),
        _ => part.clone(),
    };
    let parts: Vec<String> = affix.parts.iter().map(whole).collect();
    for part in &parts {
        // `-о-`, `-е-`: the linking vowel of a compound, which `compound` supplies itself.
        if part.starts_with('-') && part.ends_with('-') {
            linked = true;
            continue;
        }
        // After it even a bound part is a stem: `край-є-знавство`, `зор-е-слав`.
        if std::mem::take(&mut linked)
            && !part.ends_with('-')
            && let Some(bound) = part.strip_prefix('-')
            && let Some((left, _)) = stems.last_mut()
        {
            let bound = slavic_ortho_to_ruthenian(lang, bound);
            // An international stem keeps its `i`: `anjestjezi-o-log`.
            if let Some(stem) = left.strip_suffix("ija") {
                *left = format!("{stem}io{bound}");
            } else {
                stems.push((bound, part.clone()));
            }
            continue;
        }
        if part.ends_with('-') && !part.starts_with('-') {
            let spelling = normalize_lookup_key(lang, part.trim_end_matches('-'));
            let verbal = verb_prefixes(lang).into_iter().find(|(sp, qru)| {
                // A noun shows it too, where the prefix ends in a consonant (`всполох`) or
                // Belarusian writes its `о` as `а` (`пагляд`). `пра-` is also a prefix of its own
                // (`прадзед`).
                let open = qru.ends_with(['a', 'e', 'i', 'o', 'u', 'y']);
                let long = sp.chars().count() >= 2
                    && !qru.ends_with(['s', 'v'])
                    && (!open || lang == "be" && *sp != "пра");
                *sp == spelling && (pos == "verb" || long)
            });
            prefixes.push(verbal.map_or_else(
                || map_slavic_prefix_to_qru(lang, part),
                |(_, qru)| qru.to_owned(),
            ));
            source_prefixes.push_str(&slavic_ortho_to_ruthenian(lang, &spelling));
        } else if part.starts_with('-') && !part.ends_with('-') {
            first_suffix.get_or_insert(part);
            suffixes.push(map_slavic_suffix_to_qru(lang, part));
        } else {
            let norm = normalize_lookup_key(lang, part);
            if let Some(targets) = slavic_to_qru.get(&(lang.to_owned(), norm))
                && let Some((qru_root, root_pos, _)) = targets.first()
            {
                first_stem_is_verb.get_or_insert(root_pos == "verb");
                // A numeral joins without its plural ending: `trije`, `trinadcatj`.
                // A verb needs another vowel grade: `troitj` is not from `tri`.
                if stems.is_empty() && root_pos == "num" {
                    numeral_base = qru_root
                        .strip_suffix("je")
                        .filter(|base| base.ends_with('i'))
                        .map(str::to_owned);
                    if pos == "verb" && numeral_base.is_some() {
                        return None;
                    }
                }
                // From five on a numeral joins in its genitive: `pjatiljetnij`.
                if stems.is_empty() && root_pos == "num" {
                    numeral_link = qru_root
                        .strip_suffix('j')
                        .filter(|base| base.ends_with(['t', 'm']))
                        .map(|base| format!("{base}i"));
                }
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

    // A base without the last consonant of its source is another word: `галас` is no `*galъ`. One
    // inside can fall by law: `křídlo` is `krilo`.
    let shorter = |(root, part): &(String, String)| {
        let own = consonants(&slavic_ortho_to_ruthenian(lang, part));
        let root = consonants(root);
        root.chars().count() < own.chars().count() && root.chars().last() != own.chars().last()
    };
    if stems.is_empty() || stems.iter().any(shorter) {
        return None;
    }

    let primary_root = stems.first()?.0.clone();
    let mut steps = vec![format!(
        "etym_template({}): {} -> root={primary_root}",
        affix.kind,
        affix.parts.join(" + ")
    )];

    let mut formed = if stems.len() >= 2 && matches!(affix.kind, "compound" | "af" | "ety_af") {
        // `орлосуп`: the jer of the first member falls before the linking vowel.
        let first = primary_root.trim_end_matches('\'').to_lowercase();
        let mut acc = without_jer(lang, attested, &first, "o").unwrap_or(primary_root.clone());
        for (idx, (rhs, _)) in stems.iter().enumerate().skip(1) {
            acc = match numeral_base.as_ref().or(numeral_link.as_ref()) {
                // `trizub`: no linking vowel after `tri`.
                Some(base) if idx == 1 => format!("{base}{}", rhs.to_lowercase()),
                _ => compound(&acc, rhs),
            };
        }
        steps.push(format!("compound(§8.6): -> {acc}"));
        acc
    } else {
        numeral_base.unwrap_or_else(|| primary_root.clone())
    };

    // Strip inflectional ending from base before attaching a suffix
    if !suffixes.is_empty() {
        // Only a verb ends in an infinitive: `matj` + `-ka` is not `m` + `ka`.
        // The only base with the first suffix, as the source spells them.
        let source = match stems.as_slice() {
            [(_, base)] => first_suffix.map(|suffix| (base, suffix)),
            _ => None,
        };
        let whole = source
            .is_some_and(|(base, suffix)| keeps_infinitive_stem(lang, attested, base, suffix))
            // Polish `przejęcie`: `-cie` is the participle in `-t-` and `*-ьje`.
            || first_suffix == Some("-cie");
        let verb_stem = if first_stem_is_verb == Some(true) {
            let infinitive = formed.trim_end_matches('\'');
            infinitive
                .strip_suffix("tj")
                .filter(|_| whole)
                .or_else(|| infinitive.strip_suffix("atj"))
                .or_else(|| infinitive.strip_suffix("itj"))
                .or_else(|| infinitive.strip_suffix("jetj"))
                .or_else(|| infinitive.strip_suffix("tj"))
        } else {
            None
        };
        // `вне-шний`: a word that keeps its last vowel before the suffix has no ending.
        let uninflected = first_stem_is_verb == Some(false)
            && source.is_some_and(|(base, suffix)| keeps_final_vowel(lang, attested, base, suffix));
        let base_stem = verb_stem
            .or_else(|| uninflected.then_some(formed.as_str()))
            .or_else(|| formed.strip_suffix("yj"))
            .or_else(|| {
                // `solovij` is no adjective: the word before `-ko` still shows its glide.
                let glide = suffixes.first().is_some_and(|suffix| {
                    !suffix.starts_with(['a', 'e', 'i', 'o', 'u', 'y'])
                        && shows_glide(lang, attested, suffix)
                });
                formed.strip_suffix("ij").filter(|_| !glide)
            })
            // After a vowel `j` is a consonant of the stem (`zmija`, `zmij-ka`);
            // after a consonant it only marks softness.
            .or_else(|| {
                formed.strip_suffix(['a', 'e']).filter(|stem| {
                    ["aj", "ej", "ij", "oj", "uj", "yj"]
                        .iter()
                        .any(|v| stem.ends_with(v))
                })
            })
            .or_else(|| formed.strip_suffix("ja"))
            .or_else(|| formed.strip_suffix("je"))
            .or_else(|| formed.strip_suffix('a'))
            .or_else(|| formed.strip_suffix('o'))
            // After a hush the neuter has `e`: `pljetcze`.
            .or_else(|| {
                let stem = formed.strip_suffix('e')?;
                let hush = ["cz", "sz", "zz"].iter().any(|hush| stem.ends_with(hush));
                hush.then_some(stem)
            })
            // `doj-ka` keeps its consonant `j`; `korablj` has only a soft `l`.
            .or_else(|| {
                let stem = formed.strip_suffix('j')?;
                (!stem.ends_with(['a', 'e', 'i', 'o', 'u', 'y'])).then_some(stem)
            })
            .unwrap_or(&formed)
            .to_owned();
        if first_stem_is_verb == Some(true)
            && let Some(first) = suffixes.first_mut()
        {
            *first = after_verb(&formed, first).to_owned();
        }
        let mut s = base_stem;
        // A jer before a full vowel falls: `skutok`, but `skutkovatj`; `orjel`, but `orljevicz`.
        if let Some(first) = suffixes.first()
            && let Some(short) = without_jer(lang, attested, &s, first)
        {
            s = short;
        }
        if let Some(first) = suffixes.first_mut()
            && let Some(soft) = after_soft(lang, attested, &formed, &s, first)
        {
            *first = soft;
        }
        for suf in &suffixes {
            // The spelling laws hold at this seam too: `stoj` + `janije` is `stojanije`.
            let stem = before_suffix(&s, suf);
            let stem = without_glide(lang, attested, stem, suf);
            let stem = match stem.strip_suffix("nu") {
                // `-nu-` marks the verb only: `nathnutj`, `nathnjenije`.
                Some(root) if suf.starts_with("jen") => format!("{root}n"),
                _ => stem.to_owned(),
            };
            let stem = stem.as_str();
            s = if never_had_jer(lang, attested, suf) {
                join(&ruthenian_orthography::before_front_jer(stem, suf), suf)
            } else {
                join(&ruthenian_orthography::before_jer(stem, suf), suf)
            };
        }
        steps.push(format!("suffix(§8): +{} -> {s}", suffixes.join("+")));
        formed = s;
    }

    if !prefixes.is_empty() {
        let mut pfx = String::new();
        for p in &prefixes {
            pfx.push_str(p);
        }
        formed = attach_prefix(&pfx, &formed);
        steps.push(format!("prefix(§8.5): {pfx}- -> {formed}"));
    }

    // Ensure verb infinitive ends in `-tj` when replaying a verb derivation
    if pos == "verb" && !formed.ends_with("tj") && !formed.ends_with("t'") {
        if let Some(stem) = formed.strip_suffix('t') {
            formed = format!("{stem}tj");
        }
    }

    // The word is long when it is attested long, however its head is cited: `prost`, but
    // `njeprostyj`. An inherited adjective gets its own citation later.
    let long = ["ый", "ий", "ій", "ой", "ы", "і", "y", "ý", "i", "í"];
    if pos == "adj"
        && suffixes.is_empty()
        && long.iter().any(|end| attested.ends_with(end))
        && !formed.ends_with(['a', 'e', 'i', 'o', 'u', 'y', 'j'])
    {
        formed = ruthenian_core::adjective(
            &formed,
            ruthenian_core::Case::Nominative,
            ruthenian_core::Number::Singular,
            ruthenian_core::Gender::Masculine,
            ruthenian_core::Animacy::Inanimate,
        );
    }

    // West and South Slavic and Belarusian suffixes end in `-y`: the long form is `-yj` (§5).
    if pos == "adj" && formed.ends_with(['y', 'i']) {
        formed.push('j');
    }

    let final_qru = sanitize_to_ruthenian_ascii(&formed);
    // One word is not built from a phrase: `ab originka` for Polish `aborygenka`.
    if final_qru.contains(' ') && !attested.trim().contains(' ') {
        return None;
    }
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
    let keeps_consonants = |read: &dyn Fn(&str) -> String| {
        let shape = |word: &str| consonants(&read(word));
        let source = |word: &str| shape(&slavic_ortho_to_ruthenian(lang, word));
        let mut expected = source(attested);
        if let Some(rest) = expected.strip_prefix(&consonants(&source_prefixes)) {
            expected = format!("{}{rest}", consonants(&prefixes.concat()));
        }
        for (qru_root, raw_part) in &stems {
            let source_root = source(raw_part);
            if !source_root.is_empty() {
                expected = expected.replacen(&source_root, &shape(qru_root), 1);
            }
        }
        shape(&final_qru) == expected
    };
    if !(keeps_consonants(&str::to_owned) || keeps_consonants(&without_labial_l))
        || (final_qru.contains('-') && !attested.contains('-'))
    {
        return None;
    }
    // Russian and Ukrainian show the grade of the root: `сапог` is not from `сопеть`.
    if matches!(lang, "ru" | "uk")
        && let [(_, base)] = stems.as_slice()
        && let Some((onset, rest)) = slavic_ortho_to_ruthenian(lang, base).split_once('o')
        && !onset.is_empty()
        && !onset.contains(['a', 'e', 'i', 'u', 'y'])
        && let Some(coda) = rest.get(..1).filter(|c| !"aeiouyj".contains(*c))
    {
        let word = slavic_ortho_to_ruthenian(lang, attested).to_lowercase();
        let onset = onset.to_lowercase();
        let shows = |vowel: char| word.contains(&format!("{onset}{vowel}{coda}"));
        if shows('a') && !shows('o') && !final_qru.contains(&format!("{onset}a{coda}")) {
            return None;
        }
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
                sections: BTreeMap::new(),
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
                    sections: BTreeMap::new(),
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
    let find = |index: &BTreeMap<String, String>| index.get(&key).cloned();
    let (law, input, genitive) = match cl {
        ClassicalLang::Latin => ("latin", None, find(&layer0.latin_genitives)),
        // Greek is read from its own letters: a romanization has lost `ϊ`.
        ClassicalLang::Greek => ("greek", None, None),
        ClassicalLang::Sanskrit => ("sanskrit", find(&layer0.sanskrit_stems), None),
    };
    let input = input.as_deref().unwrap_or(etymon_word);
    let adapted = adopt(cl.prefix(), input, genitive.as_deref(), None, pos);
    let word = adapted.as_ref().map_or("", |a| a.ruthenian.as_str());
    let qru = sanitize_to_ruthenian_ascii(word);
    let genitive = match (cl, genitive) {
        (ClassicalLang::Latin, form) => format!(" (gen={})", form.as_deref().unwrap_or("none")),
        _ => String::new(),
    };
    let rule = adapted.as_ref().map_or("", |a| a.rule_applied.as_str());
    let mut steps = vec![format!(
        "adapt_{law}(§12.3 {rule}): {etymon_word}{genitive} -> {qru}"
    )];
    for s in adapted.into_iter().flat_map(|a| a.steps) {
        steps.push(format!("{}: {} -> {}", s.rule, s.before, s.after));
    }
    (qru, format!("{}:{etymon_word}", cl.prefix()), steps)
}

impl CompiledLexicon {
    pub fn first(&self, word: &str, pos: &str) -> Option<&CompiledEntry> {
        self.entries
            .range((word.to_owned(), pos.to_owned(), String::new())..)
            .take_while(|((w, p, _), _)| w == word && p == pos)
            .map(|(_, e)| e)
            .min_by_key(|e| e.rank_key())
    }
}

fn link_derivative(entries: &mut BTreeMap<EntryKey, CompiledEntry>, root: &str, child: &str) {
    for pos in ["noun", "verb", "adj"] {
        let mut matches = entries
            .range_mut((root.to_owned(), pos.to_owned(), String::new())..)
            .take_while(|((w, p, _), _)| w == root && p == pos);
        if let Some((_, e)) = matches.next() {
            if matches.next().is_none() {
                e.derived_words.insert(child.to_owned());
            }
            break;
        }
    }
}

fn sense_support(entry: Option<&CompiledEntry>, senses: &[CompiledSense]) -> u8 {
    let Some(entry) = entry else { return 0 };
    senses
        .iter()
        .flat_map(|s| &s.glosses)
        .flat_map(|g| slovnik_ling::gloss_alternatives(g))
        .map(|alt| entry.gloss_support(&alt))
        .max()
        .unwrap_or(0)
}

// An explicit borrowing template identifies a donor. A modern spelling,
// even if numbered on its own page, does not identify the ancestor.
fn loan_source(raw: &RawEntry) -> Option<String> {
    raw.etymology_templates.iter().find_map(|t| {
        if !matches!(
            t.name.as_str(),
            "bor" | "bor+" | "lbor" | "ubor" | "learned borrowing"
        ) {
            return None;
        }
        let code = t.arg_str("2")?;
        let term = t.arg_str("3")?.split(['<', '#']).next()?.trim();
        if code.is_empty()
            || matches!(
                code,
                "ru" | "uk"
                    | "be"
                    | "orv"
                    | "cu"
                    | "pl"
                    | "cs"
                    | "bg"
                    | "sh"
                    | "sk"
                    | "sl"
                    | "mk"
                    | "sr"
                    | "hr"
                    | "sla-pro"
                    | "zle-ort"
                    | "szl"
                    | "csb"
                    | "hsb"
                    | "dsb"
            )
            || term.is_empty()
            || term == "-"
        {
            return None;
        }
        Some(format!("{code}:{term}"))
    })
}

fn etymon_key(layer: Layer, tag: &str, lang: &str) -> String {
    if matches!(layer, Layer::Layer1ProtoSlavic | Layer::Layer1OcsDoublet) {
        return tag.to_owned();
    }
    if let Some((donor, form)) = tag.split_once(':')
        && donor != lang
        && donor != "root"
    {
        let norm = normalize_lookup_key(donor, form);
        // Latin -io nouns are also cited in the accusative (-ionem).
        let norm = if donor == "la" && norm.ends_with("ionem") {
            norm.trim_end_matches("nem")
        } else {
            &norm
        };
        return format!("{donor}:{}", norm.replace(['-', ' ', '\''], ""));
    }
    String::new()
}

fn merge_entry(existing: &mut CompiledEntry, entry: CompiledEntry) {
    for (l, ws) in entry.provenance.attested_sources {
        for w in ws {
            existing.provenance.add_source(&l, &w);
        }
    }
    merge_senses(&mut existing.senses, entry.senses);
    existing.derived_words.extend(entry.derived_words);
}

/// One etymon gives one word. Entries of one donor word that differ only in the spelling habits of
/// the borrowing languages join, and the East Slavic form stays: `film` joins `filjm`.
fn join_one_etymon(
    entries: &mut BTreeMap<EntryKey, CompiledEntry>,
) -> BTreeMap<EntryKey, EntryKey> {
    let mut groups: BTreeMap<(String, String, String), Vec<EntryKey>> = BTreeMap::new();
    for key in entries.keys().filter(|key| key.2.contains(':')) {
        groups
            .entry((key.2.clone(), key.1.clone(), loan_shape(&key.0)))
            .or_default()
            .push(key.clone());
    }
    let mut aliases = BTreeMap::new();
    for keys in groups.into_values().filter(|keys| keys.len() > 1) {
        let east = |key: &EntryKey| {
            let sources = entries.get(key).map(|e| &e.provenance.attested_sources);
            ["ru", "uk", "be", "bg", "pl", "cs", "sh"]
                .iter()
                .position(|lang| sources.is_some_and(|s| s.contains_key(*lang)))
                .unwrap_or(usize::MAX)
        };
        let Some(target) = keys.iter().min_by_key(|key| east(key)).cloned() else {
            continue;
        };
        for key in keys.into_iter().filter(|key| *key != target) {
            if let Some(extra) = entries.remove(&key)
                && let Some(entry) = entries.get_mut(&target)
            {
                merge_entry(entry, extra);
                aliases.insert(key, target.clone());
            }
        }
    }
    aliases
}

/// A prefix does not change the class of a verb (§7.3). A verb in `-atj` or `-jetj` whose own sources show no
/// present follows the same verb where they do, or else its base: `napisatj` and `vykriczatj`
/// follow `pisatj'`, `kriczatj'`.
fn inherited_marks<'a>(
    keys: impl Iterator<Item = &'a EntryKey>,
    hints: &BTreeMap<EntryKey, GrammaticalHints>,
) -> BTreeSet<EntryKey> {
    // A borrowed homonym is another word: German `pissen` says nothing about `*pьsati`.
    let is_foreign = |id: &str| {
        id.split_once(':')
            .is_some_and(|(donor, _)| donor != "root" && !crate::origin::SLAVIC.contains(&donor))
    };
    let mut silent = Vec::new();
    let mut votes: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for key in keys.filter(|key| {
        key.1 == "verb"
            && ["atj", "etj"].iter().any(|end| key.0.ends_with(end))
            && !key.0.contains(' ')
    }) {
        let (yes, no) = hints
            .get(key)
            .map_or((0, 0), |h| (h.softened, h.unsoftened));
        if yes == no && !is_foreign(&key.2) {
            silent.push(key);
        }
        let sum = votes.entry(&key.0).or_default();
        *sum = (sum.0.saturating_add(yes), sum.1.saturating_add(no));
    }
    let prefixes: BTreeSet<&str> = VERB_PREFIX_SPELLINGS.iter().map(|row| row.2).collect();
    let shown = |word: &str| {
        votes
            .get(word)
            .filter(|(yes, no)| yes != no)
            .map(|(yes, no)| yes > no)
    };
    let follows = |word: &str| {
        let mut bases = vec![word];
        while let Some(base) = bases.pop() {
            if let Some(marked) = shown(base) {
                return marked;
            }
            // The shortest prefix is tried last, so the longest one is read first.
            let mut rests: Vec<&str> = prefixes
                .iter()
                .filter_map(|prefix| base.strip_prefix(prefix))
                .filter(|rest| votes.contains_key(rest))
                .collect();
            rests.sort_by_key(|rest| std::cmp::Reverse(rest.len()));
            bases.extend(rests);
        }
        false
    };
    silent
        .into_iter()
        .filter(|key| follows(&key.0))
        .cloned()
        .collect()
}

// An unknown origin never creates a homonym. Attach its attestations to the
// best-supported known origin after citation spelling (including case) is fixed.
fn resolve_unknown(
    entries: &mut BTreeMap<EntryKey, CompiledEntry>,
) -> BTreeMap<EntryKey, EntryKey> {
    let mut aliases = BTreeMap::new();
    let mut iter = entries.iter().peekable();
    while let Some((k, entry)) = iter.next() {
        if !k.2.is_empty()
            || iter
                .peek()
                .is_none_or(|(next, _)| next.0 != k.0 || next.1 != k.1)
        {
            continue;
        }
        let target = entries
            .range(k.clone()..)
            .skip(1)
            .take_while(|(next, _)| next.0 == k.0 && next.1 == k.1)
            .min_by_key(|(_, candidate)| {
                (
                    std::cmp::Reverse(sense_support(Some(candidate), &entry.senses)),
                    candidate.rank_key(),
                )
            });
        if let Some((to, _)) = target {
            aliases.insert(k.clone(), to.clone());
        }
    }
    for (from, to) in &aliases {
        if let Some(extra) = entries.remove(from)
            && let Some(target) = entries.get_mut(to)
        {
            merge_entry(target, extra);
        }
    }
    aliases
}

/// Insert or merge a compiled entry into `entries`, preserving higher-priority
/// layers when a lower-priority source merges onto an existing headword.
#[allow(clippy::too_many_arguments)]
fn upsert_entry(
    entries: &mut BTreeMap<EntryKey, CompiledEntry>,
    qru: String,
    pos: String,
    layer: Layer,
    confidence: Confidence,
    source_etymon: String,
    derivation_steps: Vec<String>,
    lang: &str,
    raw_word: &str,
    senses: Vec<CompiledSense>,
    english_origin: Option<EnglishOrigin>,
    word_family_root: Option<String>,
) -> (Layer, EntryKey) {
    let key = (
        qru.clone(),
        pos.clone(),
        etymon_key(layer, &source_etymon, lang),
    );
    let source_etymon = Some(source_etymon);
    let entry = entries.entry(key.clone()).or_insert_with(|| CompiledEntry {
        h: None,
        word: qru,
        pos,
        provenance: Provenance {
            layer,
            source_etymon: source_etymon.clone(),
            pie_root: None,
            pbs_etymon: None,
            derivation_steps: derivation_steps.clone(),
            attested_sources: BTreeMap::new(),
            reflexes: BTreeMap::new(),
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
        origin: None,
        derived_words: BTreeSet::new(),
    });

    // If a stronger layer is now supplying this headword (e.g. Layer 2 over Layer 5),
    // upgrade provenance; otherwise keep the existing higher-priority layer (e.g. §12.3
    // inherited Slavic wins over Sanskrit collision!).
    if layer < entry.provenance.layer {
        entry.provenance.layer = layer;
        entry.provenance.confidence = confidence;
        entry.provenance.source_etymon = source_etymon;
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
    (entry.provenance.layer, key)
}

/// Run the full 5-layer deterministic compilation pipeline.
pub fn compile_lexicon(config: &CompileConfig) -> Result<CompiledLexicon, CompileError> {
    // 0. Manifest verification
    let manifest = verify_manifest(&config.dumps_dir, config.verify_manifest)?;

    // 0b. Etimologijny graf: korjenj i put kazzdogo slovogo (`origin`, `guess`).
    let graph = std::sync::Arc::new(crate::origin::Graph::load(&config.dumps_dir)?);
    let etymology = crate::families::Etymology::new(&graph);
    let mut withheld: Vec<crate::families::WithheldWord> = Vec::new();

    // 1. Layer 0: PIE, PBS, Latin, Ancient Greek, Sanskrit ancestor indexes
    let mut layer0 = load_layer0(&config.dumps_dir, config.max_entries_per_lang)?;

    // 2. Layer 1: Proto-Slavic roots + §2.6a OCS doublets + commuting-square scoreboard
    let Layer1Output {
        mut entries,
        descendant_index,
        psl_etymon_index,
        velar_infinitives,
        roots,
        mut known_roots,
        mut grammatical_hints,
    } = run_layer1(&config.dumps_dir, &mut layer0, config.max_entries_per_lang)?;

    let mut audit = SupersetAudit::default();
    let mut word_families: BTreeMap<String, BTreeSet<EntryKey>> = BTreeMap::new();

    // One word has one citation: an inherited adjective is cited by its stem, also where a
    // language shows only the long form.
    let inherited_adjectives: BTreeSet<String> = entries
        .keys()
        .filter(|(_, pos, _)| pos == "adj")
        .map(|(word, ..)| word.clone())
        .collect();
    let cited_adjective = |word: String| -> String {
        let stem = word.strip_suffix("yj").or(word.strip_suffix("ij"));
        match stem.and_then(|stem| inherited_adjectives.get(stem)) {
            Some(stem) => stem.clone(),
            None => word,
        }
    };

    // The verbs with a present in `-uj-`: `vojovatj`, `vojujet`.
    let mut contracted_verbs: BTreeSet<String> = BTreeSet::new();

    // Two proto-verbs spelled alike can differ in the present: `*bolitь`, "hurts", and
    // `*bolějetь`, "is ill". A verb belongs to the one whose present it shares.
    let proto_presents: BTreeMap<EntryKey, bool> = grammatical_hints
        .iter()
        .filter(|(key, hints)| key.1 == "verb" && hints.softened != hints.unsoftened)
        .map(|(key, hints)| (key.clone(), hints.softened > hints.unsoftened))
        .collect();

    // Seed Slavic -> Ruthenian index from Layer 1 descendants
    let mut slavic_to_qru: BTreeMap<(String, String), Vec<EntryKey>> = BTreeMap::new();
    for ((lang, norm_w), links) in &descendant_index {
        let targets = slavic_to_qru
            .entry((lang.clone(), norm_w.clone()))
            .or_default();
        for link in links {
            let pair = (
                link.qru_word.clone(),
                link.pos.clone(),
                link.psl_etymon.clone(),
            );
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

            let shares_present = |key: &EntryKey| -> Option<bool> {
                let shown = entry_hints.softened != entry_hints.unsoftened;
                let drops = entry_hints.softened > entry_hints.unsoftened;
                let proto = proto_presents.get(key).filter(|_| shown)?;
                Some(*proto == drops)
            };

            // The word's own Ruthenian spelling, with the root consonant its forms show.
            let restored = |word: &str| {
                // One person of the present: `нести`, `несут` must not lend its ending `т`.
                let present = raw.forms.iter().filter(|form| {
                    let has = |tag: &str| form.tags.iter().any(|t| t == tag);
                    (has("present") || has("future")) && has("first-person") && has("singular")
                });
                let word = &crate::ortho::restore_root_before_sti(
                    lang,
                    word,
                    present.map(|form| form.form.as_str()),
                );
                restore_velar_infinitive(
                    lang,
                    word,
                    std::iter::once(raw_word.as_str())
                        .chain(raw.forms.iter().map(|form| form.form.as_str()))
                        .chain(
                            raw.senses
                                .iter()
                                .flat_map(|sense| &sense.alt_of)
                                .map(|alt| alt.word.as_str()),
                        ),
                )
            };
            let mut ortho_candidate = lemma_ortho(lang, &raw_word, &pos);
            let fleeting = pos == "adj" && crate::raw::drops_last_vowel(lang, &raw);
            if fleeting {
                ortho_candidate = cited_adjective(long_stem(ortho_candidate));
            }
            // Stress on the suffix marks the first `-ova-`: `голов-ува́ти`.
            if lang == "uk" && raw.forms.iter().any(|f| has_stressed_uva(&f.form)) {
                ortho_candidate = first_ova(ortho_candidate);
            }
            // Belarusian writes an unstressed `о` as `а`: `творчасць`, `цудоўна`.
            if lang == "be" {
                ortho_candidate = without_akanje(&raw_word, &pos, ortho_candidate);
            }
            let is_neuter = entry_hints.is_neuter() && loan_source(&raw).is_none();
            ortho_candidate = with_ije(lang, &raw_word, &pos, is_neuter, ortho_candidate);
            ortho_candidate = with_ija_stem(ortho_candidate);
            // Russian shortens `-ся` after a vowel: `вестись`.
            if lang == "ru"
                && pos == "verb"
                && let Some(verb) = raw_word.strip_suffix("сь")
            {
                ortho_candidate = format!("{}sja", restored(&lemma_ortho(lang, verb, &pos)));
            }
            if loan_source(&raw).is_none()
                && let Some(own) = lawful_root(lang, &norm_word, &ortho_candidate, &slavic_to_qru)
            {
                ortho_candidate = own;
            }
            if crate::raw::has_vowel_before_a(&raw)
                && let Some(stem) = ortho_candidate.strip_suffix("ja")
                && !stem.ends_with(['a', 'e', 'i', 'o', 'u', 'y'])
            {
                ortho_candidate = format!("{stem}ija");
            }
            if crate::raw::is_labial_iterative(&raw)
                && let Some(stem) = ortho_candidate.strip_suffix("jatj")
            {
                ortho_candidate = format!("{stem}ljatj");
            }
            if pos == "verb" {
                ortho_candidate = restored(&ortho_candidate);
                if crate::raw::keeps_uva(&raw) && loan_source(&raw).is_none() {
                    for (end, own) in [("ovatj", "uvatj"), ("ovatjsja", "uvatjsja")] {
                        if let Some(stem) = ortho_candidate.strip_suffix(end) {
                            ortho_candidate = format!("{stem}{own}");
                            break;
                        }
                    }
                }
                if crate::raw::contracts_to_uj(&raw) {
                    ortho_candidate = crate::ortho::verbal_ova(&ortho_candidate);
                    contracted_verbs.insert(ortho_candidate.clone());
                }
            }

            // Step A: Layer 1 cognate join (descendant tree OR upward `sla-pro` / Polish Etymology tree)
            let ancestor = extract_psl_etymon(&raw);
            let borrowed = raw.etymology_templates.iter().any(|t| {
                matches!(t.name.as_str(), "bor" | "bor+" | "lbor" | "ubor")
                    && t.arg_str("2") != Some("sla-pro")
            });
            let abbreviated = raw
                .senses
                .iter()
                .any(|s| s.tags.iter().any(|t| t == "abbreviation"));
            // A month abbreviation such as Polish lis belongs to its explicit
            // expansion (listopad), not to a noun with the same short spelling.
            let alternate = raw
                .senses
                .first()
                .filter(|_| raw.senses.len() == 1)
                .and_then(|s| s.alt_of.first())
                .map(|alt| normalize_lookup_key(lang, &alt.word));
            let expanded = abbreviated && alternate.is_some();
            let lookup = alternate.unwrap_or_else(|| norm_word.clone());
            let links = descendant_index.get(&(lang.to_owned(), lookup));
            let direct = links
                .into_iter()
                .flatten()
                .filter(|l| l.pos == pos && !borrowed && (!abbreviated || expanded))
                .filter(|l| {
                    expanded
                        || ancestor.as_ref().is_none_or(|a| {
                            l.psl_etymon.trim_start_matches('*').split('#').next() == Some(a)
                                || (!psl_etymon_index.contains_key(a)
                                    && sense_support(
                                        entries.get(&(
                                            l.qru_word.clone(),
                                            l.pos.clone(),
                                            l.psl_etymon.clone(),
                                        )),
                                        &senses,
                                    ) > 0)
                        })
                })
                .map(|l| {
                    (
                        l.via_ocs,
                        (l.qru_word.clone(), l.pos.clone(), l.psl_etymon.clone()),
                    )
                })
                .min_by_key(|(via_ocs, k)| {
                    (
                        *via_ocs,
                        shares_present(k) == Some(false),
                        std::cmp::Reverse(sense_support(entries.get(k), &senses)),
                    )
                })
                .map(|(_, k)| k);
            let upward = || {
                let norm = ancestor.as_ref()?;
                let key = if let Some(keys) = psl_etymon_index.get(norm) {
                    let mut exact = keys.iter().filter(|k| k.1 == pos).peekable();
                    let k = exact.next()?;
                    if exact.peek().is_some() {
                        std::iter::once(k)
                            .chain(exact)
                            .filter_map(|k| {
                                let shared = shares_present(k) == Some(true);
                                let score = sense_support(entries.get(k), &senses);
                                (shared || score != 0).then_some(((shared, score), k))
                            })
                            .max_by_key(|(score, _)| *score)?
                            .1
                            .clone()
                    } else {
                        k.clone()
                    }
                } else {
                    let restored = crate::layer1::restore_cited_velar(norm, &velar_infinitives);
                    let proto = restored.as_deref().unwrap_or(norm);
                    let trace = match pos.as_str() {
                        "adj" => slovnik_phonology::derive_adjective(proto),
                        _ => slovnik_phonology::derive_psl(proto),
                    };
                    let word = sanitize_to_ruthenian_ascii(&trace.output);
                    let word = match pos.as_str() {
                        "verb" => crate::paradigm::rooted_infinitive(norm, None, word, &roots),
                        _ => word,
                    };
                    (word, pos.clone(), crate::layer1::psl_identity(norm, None))
                };
                // An inherited infinitive can still lack the analogical d (uk піти).
                let source = lemma_ortho(lang, &raw_word, &pos);
                let compatible = same_consonants(&source, &key.0)
                    || (pos == "verb"
                        && key.0.strip_suffix("idti").is_some_and(|prefix| {
                            same_consonants(&source, &format!("{prefix}iti"))
                        }));
                (!key.0.is_empty() && compatible).then_some(key)
            };
            if !raw_word.chars().next().is_some_and(char::is_uppercase)
                && let Some((qru_w, target_pos, extra_psl)) = direct
                    .or_else(|| if abbreviated { None } else { upward() })
                    .map(|(word, target_pos, etymon)| {
                        if target_pos == "verb" && is_fused(&word) {
                            (restored(&word), target_pos, etymon)
                        } else {
                            (word, target_pos, etymon)
                        }
                    })
                    .filter(|(word, target_pos, _)| target_pos != "verb" || !is_fused(word))
            {
                let hints = if lends_gender(&raw_word, &extra_psl) {
                    entry_hints
                } else {
                    entry_hints.without_gender()
                };
                let steps = vec![format!(
                    "upward_psl({lang}): {raw_word} <- {extra_psl} -> {qru_w}"
                )];
                let (effective_layer, pair) = upsert_entry(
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
                grammatical_hints
                    .entry(pair.clone())
                    .or_default()
                    .merge(&hints);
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
            let loan = extract_classical_etymon(&raw)
                .map(|etymon| adapt_classical_etymon(etymon.lang, &etymon.word, &pos, &layer0))
                .filter(|(word, ..)| {
                    same_loan_consonants(&lemma_ortho(lang, &raw_word, &pos), word)
                });
            if let Some((qru_w, etym_tag, steps)) = loan {
                let (effective_layer, pair) = upsert_entry(
                    &mut entries,
                    qru_w.clone(),
                    pos.clone(),
                    Layer::Layer3LearnedLoan,
                    Confidence::EtymonLoan,
                    etym_tag,
                    steps,
                    lang,
                    &raw_word,
                    senses,
                    None,
                    None,
                );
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
            let replayed = extract_affix_etymon(&raw)
                .and_then(|affix| {
                    let (word, root, steps) = try_replay_derivation(
                        lang,
                        &pos,
                        &raw_word,
                        &affix,
                        &slavic_to_qru,
                        &known_roots,
                    )?;
                    let word = if fleeting { long_stem(word) } else { word };
                    let word = with_ija_stem(with_ije(lang, &raw_word, &pos, is_neuter, word));
                    let etymon = format!("{lang}:{raw_word} ({})", affix.parts.join("+"));
                    Some((word, root, steps, etymon))
                })
                .filter(|(word, ..)| {
                    // `весть` is not `в` + `есть`, whatever its page says.
                    lang != "ru" || pos != "verb" || !word.contains("'j") || raw_word.contains('ъ')
                })
                .filter(|(word, ..)| {
                    pos != "verb"
                        || !is_infinitive(&ortho_candidate)
                        || (is_infinitive(word)
                            && verb_fits(lang, &raw_word, word)
                            && (lang != "uk"
                                || !ortho_candidate.contains("ovatj")
                                || word.contains("ovatj")))
                })
                .or_else(|| {
                    if pos != "verb" || loan_source(&raw).is_some() {
                        return None;
                    }
                    let (word, root, steps) =
                        join_prefixed_verb(lang, &norm_word, &ortho_candidate, &|rest| {
                            known_verb(lang, rest, &slavic_to_qru)
                        })?;
                    Some((word, root, steps, format!("{lang}:{raw_word}")))
                });
            if let Some((qru_w, root, steps, etymon)) = replayed {
                // The base has two roots, and the word shows its own: `впасти`, `впаду`.
                let qru_w = if pos == "verb" {
                    restored(&qru_w)
                } else {
                    qru_w
                };
                let (effective_layer, pair) = upsert_entry(
                    &mut entries,
                    qru_w.clone(),
                    pos.clone(),
                    Layer::Layer2DerivationReplay,
                    Confidence::DerivationRule,
                    etymon,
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
                    .insert(pair.clone());
                link_derivative(&mut entries, &root, &qru_w);
                known_roots.insert(qru_w.clone());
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
            let ortho_candidate = restore_orz_prefix(lang, &ortho_candidate, |tail| {
                segment_slavic_word(tail, &known_roots).is_some_and(|seg| seg.root.len() >= 3)
            })
            .unwrap_or(ortho_candidate);
            if !ortho_candidate.contains(' ')
                && ortho_candidate.len() >= 4
                // A fused infinitive hides its root: `sjeczj` is not `sjecz` + `j`.
                && (pos != "verb" || is_infinitive(&ortho_candidate))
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
                let (effective_layer, pair) = upsert_entry(
                    &mut entries,
                    ortho_candidate.clone(),
                    pos.clone(),
                    Layer::Layer2MorphSegmentation,
                    Confidence::DerivationRule,
                    loan_source(&raw).unwrap_or_else(|| format!("root:{}", seg.root)),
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
                    .insert(pair.clone());
                link_derivative(&mut entries, &seg.root, &ortho_candidate);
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
                ortho: ortho_candidate,
                pos,
                senses,
                raw_sense_count: sense_count,
                hints: entry_hints,
                loan: loan_source(&raw),
            });

            seen_lemmas += 1;
            if let Some(limit) = config.max_entries_per_lang
                && seen_lemmas >= limit
            {
                break;
            }
        }
    }

    // 3b. A deferred verb may be a prefix and a verb that came later in the dump,
    // or one that is itself deferred. Shorter verbs settle first, so every base
    // is final when it is used.
    let deferred: BTreeMap<(String, String), String> = pending_layer5
        .iter()
        .filter(|item| item.pos == "verb" && is_infinitive(&item.ortho))
        .map(|item| {
            (
                (
                    item.lang.clone(),
                    normalize_lookup_key(&item.lang, &item.raw_word),
                ),
                item.ortho.clone(),
            )
        })
        .collect();
    let mut order: Vec<usize> = (0..pending_layer5.len()).collect();
    order.sort_by_key(|&idx| {
        pending_layer5
            .get(idx)
            .map_or(0, |item| item.raw_word.chars().count())
    });
    let velar_verbs: BTreeSet<String> = entries
        .keys()
        .filter(|(word, pos, _)| {
            pos == "verb" && !word.contains(' ') && (word.ends_with("kti") || word.ends_with("gti"))
        })
        .map(|(word, _, _)| word.clone())
        .collect();
    let mut joined: BTreeSet<usize> = BTreeSet::new();
    for idx in order {
        let Some(item) = pending_layer5.get(idx) else {
            continue;
        };
        if item.pos != "verb" || item.loan.is_some() {
            continue;
        }
        let norm = normalize_lookup_key(&item.lang, &item.raw_word);
        let known = |rest: &str| known_verb(&item.lang, rest, &slavic_to_qru);
        let own = item.ortho.as_str();
        let settled = join_prefixed_verb(&item.lang, &norm, own, &known)
            .or_else(|| {
                join_prefixed_verb(&item.lang, &norm, own, &|rest| {
                    deferred.get(&(item.lang.clone(), rest.to_owned())).cloned()
                })
            })
            .or_else(|| {
                let word = velar_match(&item.lang, &norm, &velar_verbs)?;
                let step = format!("morph_segment({}): {} -> {word}", item.lang, item.raw_word);
                Some((word.clone(), word, vec![step]))
            })
            .or_else(|| {
                join_prefixed_verb(&item.lang, &norm, own, &|rest| {
                    velar_match(&item.lang, rest, &velar_verbs)
                })
            });
        let Some((word, root, steps)) = settled else {
            continue;
        };
        let (layer, pair) = upsert_entry(
            &mut entries,
            word.clone(),
            item.pos.clone(),
            Layer::Layer2DerivationReplay,
            Confidence::DerivationRule,
            format!("{}:{}", item.lang, item.raw_word),
            steps,
            &item.lang,
            &item.raw_word,
            item.senses.clone(),
            None,
            Some(root.clone()),
        );
        word_families
            .entry(root.clone())
            .or_default()
            .insert(pair.clone());
        link_derivative(&mut entries, &root, &word);
        grammatical_hints
            .entry(pair.clone())
            .or_default()
            .merge(&item.hints);
        let targets = slavic_to_qru.entry((item.lang.clone(), norm)).or_default();
        if !targets.contains(&pair) {
            targets.push(pair);
        }
        audit.record_mapped(&item.lang, item.raw_sense_count, layer, None);
        joined.insert(idx);
    }
    pending_layer5 = pending_layer5
        .into_iter()
        .enumerate()
        .filter(|(idx, _)| !joined.contains(idx))
        .map(|(_, item)| item)
        .collect();
    // What is still fused is no infinitive of a known root: a participle filed as a
    // verb (Serbo-Croatian `trenirajući`) or a dialect word without a trace of its
    // consonant. §7.3 has no verb in `-czj`, so it is a word of no known class.
    for item in &mut pending_layer5 {
        if item.pos == "verb" && is_fused(&item.ortho) {
            item.pos = "other".to_owned();
        }
    }
    pending_lookup.clear();
    for (idx, item) in pending_layer5.iter().enumerate() {
        pending_lookup
            .entry((
                item.lang.clone(),
                normalize_lookup_key(&item.lang, &item.raw_word),
            ))
            .or_default()
            .push(idx);
    }

    // 4. Stream `English.jsonl`: Translation Join + Layer 3/4 English Superset!
    // Also record cross-Slavic alignment hints for deferred Layer 5 entries AND
    // collect English concept -> Ruthenian headwords for §12.4 synonym ranking & colexification.
    let mut concept_map: BTreeMap<String, BTreeSet<EntryKey>> = BTreeMap::new();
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
            let mut matched_qru_keys: BTreeSet<EntryKey> = BTreeSet::new();
            let mut matched_pending_indices: BTreeSet<usize> = BTreeSet::new();

            for (tr_lang, tr_words) in &slavic_targets {
                for tr_norm in tr_words {
                    if let Some(qru_list) = slavic_to_qru.get(&(tr_lang.clone(), tr_norm.clone())) {
                        let candidates: Vec<_> = qru_list.iter().filter(|k| k.1 == pos).collect();
                        if candidates.len() > 1 {
                            // The donor word itself can be a homonym. Prefer an
                            // independently glossed match over a spelling match.
                            let support = |k: &EntryKey| {
                                entries.get(k).map_or(0, |e| e.gloss_support(&raw_word))
                            };
                            let best = candidates.iter().map(|k| support(k)).max().unwrap_or(0);
                            let layer = |k: &EntryKey| entries.get(k).map(|e| e.provenance.layer);
                            let first = candidates.iter().filter_map(|k| layer(k)).min();
                            let (glossed, inherited): (Vec<_>, Vec<_>) = (
                                candidates
                                    .iter()
                                    .filter(|k| best > 0 && support(k) == best)
                                    .collect(),
                                candidates.iter().filter(|k| layer(k) == first).collect(),
                            );
                            // No gloss decides: the one best sourced homonym takes the word.
                            let chosen = if best > 0 || inherited.len() != 1 {
                                glossed
                            } else {
                                inherited
                            };
                            matched_qru_keys.extend(chosen.into_iter().map(|k| (*k).clone()));
                        } else {
                            matched_qru_keys.extend(candidates.into_iter().cloned());
                        }
                    }
                    if let Some(p_idxs) = pending_lookup.get(&(tr_lang.clone(), tr_norm.clone())) {
                        for &idx in p_idxs {
                            if pending_layer5.get(idx).is_none_or(|item| item.pos != pos) {
                                continue;
                            }
                            let donor = (tr_lang.clone(), tr_norm.clone());
                            if slavic_to_qru.get(&donor).is_some_and(|keys| {
                                keys.iter().any(|k| {
                                    k.1 == pos
                                        && entries
                                            .get(k)
                                            .is_some_and(|e| e.gloss_support(&raw_word) > 0)
                                })
                            }) {
                                continue;
                            }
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
            } else if let Some(word) = etymology.withheld(&raw_word, &pos, raw.etymology_number) {
                // Zaimstvujet sja korjenj, a nje postrojeno czuzzoje slovo.
                audit.record_withheld("en", sense_count);
                withheld.push(word);
            } else if let Some(cl_etym) = extract_classical_etymon(&raw) {
                // English entry with no Slavic translation, but Latin/Greek/Sanskrit etymon -> Layer 3!
                let (qru_w, etym_tag, steps) =
                    adapt_classical_etymon(cl_etym.lang, &cl_etym.word, &pos, &layer0);
                let (effective_layer, pair) = upsert_entry(
                    &mut entries,
                    qru_w.clone(),
                    pos.clone(),
                    Layer::Layer3LearnedLoan,
                    Confidence::EtymonLoan,
                    etym_tag,
                    steps,
                    "en",
                    &raw_word,
                    senses,
                    Some(EnglishOrigin::Layer3LearnedLoan),
                    None,
                );
                concept_map.entry(concept_key).or_default().insert(pair);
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
                let (effective_layer, pair) = upsert_entry(
                    &mut entries,
                    qru_w.clone(),
                    pos.clone(),
                    layer,
                    conf,
                    loan_source(&raw).unwrap_or_else(|| format!("en:{raw_word}")),
                    steps,
                    "en",
                    &raw_word,
                    senses,
                    Some(en_orig),
                    None,
                );
                concept_map.entry(concept_key).or_default().insert(pair);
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

    // 4b. A word without a known root still shows the prefix when what follows it
    // is a word, or follows another prefix, in its own language: `raspredelitj`
    // beside `opredelitj`, but no `-nyj` beside `raznyj`.
    let mut spelled: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (lang, word) in slavic_to_qru.keys().chain(pending_lookup.keys()) {
        spelled.entry(lang.clone()).or_default().extend([
            slavic_ortho_to_ruthenian(lang, word),
            lemma_ortho(lang, word, "verb"),
        ]);
    }
    let own_prefix = |lang: &str, word: &str| -> Option<String> {
        let words = spelled.get(lang)?;
        let (first, rest) = word.split_once(' ').unwrap_or((word, ""));
        let first = restore_orz_prefix(lang, first, |tail| {
            tail.trim_end_matches('\'').len() >= 4
                && (words.contains(tail)
                    || verb_prefixes(lang).into_iter().any(|(spelling, qru)| {
                        let spelling = slavic_ortho_to_ruthenian(lang, spelling);
                        qru != "roz" && words.contains(&format!("{spelling}{tail}"))
                    }))
        })?;
        Some(format!("{first} {rest}").trim_end().to_owned())
    };

    // 5. Finalize Layer 5: Resolve ALL remaining Slavic lemmas with cognate alignment or ortho fallback
    for (idx, item) in pending_layer5.into_iter().enumerate() {
        let aligned_map = pending_cognates.remove(&idx).unwrap_or_default();
        let (qru_w, was_aligned, steps) = cognate_aligned_fallback(
            &item.lang,
            &item.pos,
            &item.raw_word,
            item.ortho,
            &aligned_map,
        );
        // An aligned Ukrainian word is spelled as its Russian cognate.
        let native = item.loan.is_none() && !item.raw_word.starts_with(char::is_uppercase);
        let spelling = if was_aligned { "ru" } else { &item.lang };
        let source = normalize_lookup_key(&item.lang, &item.raw_word);
        let qru_w = native
            .then(|| {
                lawful_prefix(&item.lang, &source, &qru_w, &slavic_to_qru)
                    .or_else(|| own_prefix(spelling, &qru_w))
            })
            .flatten()
            .unwrap_or(qru_w);
        let qru_w = native
            .then(|| lawful_orz_root(&item.lang, &source, &qru_w, &slavic_to_qru))
            .flatten()
            .unwrap_or(qru_w);
        let is_east = |head: &str| {
            ["ru", "uk", "be"].iter().any(|lang| {
                spelled.get(*lang).is_some_and(|words| {
                    let mut next = words.range(head.to_owned()..);
                    next.next().is_some_and(|word| word.starts_with(head))
                })
            })
        };
        let qru_w = native
            .then(|| lawful_pleophony(&item.lang, &source, &qru_w, &slavic_to_qru, is_east))
            .flatten()
            .unwrap_or(qru_w);
        let qru_w = lawful_h(
            &item.lang,
            &source,
            &qru_w,
            item.loan.as_deref(),
            &slavic_to_qru,
        )
        .unwrap_or(qru_w);
        let qru_w = single_s(qru_w);
        let (layer, conf) = if was_aligned {
            (Layer::Layer5FallbackAligned, Confidence::CognateAligned)
        } else {
            (
                Layer::Layer5FallbackOrtho,
                Confidence::UnreconstructedFallback,
            )
        };

        let (effective_layer, pair) = upsert_entry(
            &mut entries,
            qru_w.clone(),
            item.pos.clone(),
            layer,
            conf,
            item.loan
                .unwrap_or_else(|| format!("{}:{}", item.lang, item.raw_word)),
            steps,
            &item.lang,
            &item.raw_word,
            item.senses,
            None,
            None,
        );
        grammatical_hints
            .entry(pair.clone())
            .or_default()
            .merge(&item.hints);

        // Attach any English translations that pointed to this pending Slavic entry
        if let Some(en_list) = pending_en_attachments.remove(&idx) {
            let key = pair;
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
    let mut rename_map: BTreeMap<EntryKey, String> = BTreeMap::new();
    let mut normalized_entries: BTreeMap<EntryKey, CompiledEntry> = BTreeMap::new();
    let heirs = inherited_marks(entries.keys(), &grammatical_hints);
    let words = |kind: &str| -> BTreeSet<String> {
        let of_kind = entries.keys().filter(|(_, pos, _)| pos == kind);
        of_kind
            .map(|(word, ..)| crate::ortho::loan_au(word.to_lowercase()))
            .collect()
    };
    let (verbs, nouns) = (words("verb"), words("noun"));
    let inherited_verbs: BTreeSet<String> = entries
        .iter()
        .filter(|(key, entry)| {
            key.1 == "verb" && entry.provenance.layer == Layer::Layer1ProtoSlavic
        })
        .map(|(key, _)| key.0.clone())
        .collect();
    for (key, mut entry) in entries {
        let (old_word, pos, id) = key.clone();
        let softened = (entry.provenance.layer > Layer::Layer1OcsDoublet)
            .then(|| {
                let sources = &entry.provenance.attested_sources;
                let east = ["ru", "uk", "be"].iter().flat_map(|lang| {
                    let words = sources.get(*lang).into_iter().flatten();
                    words.map(|word| (*lang, word.as_str()))
                });
                east_slavic_l(&old_word, east)
            })
            .flatten();
        let spelled = softened.as_deref().unwrap_or(&old_word);
        let new_word = if heirs.contains(&key) {
            format!("{spelled}'")
        } else if let Some(hints) = grammatical_hints.get(&key) {
            apply_section_2_1_citation_form(spelled, &pos, hints)
        } else {
            spelled.to_owned()
        };
        let new_word = long_adjective_citation(&new_word, &pos, &entry.provenance);
        // Only Russian tells `ы` from `и`: Ukrainian `артистка` has the same letter as `риба`.
        let real_y = entry.provenance.layer == Layer::Layer1ProtoSlavic
            || entry
                .provenance
                .attested_sources
                .get("ru")
                .is_some_and(|words| words.iter().any(|word| word.contains('ы')));
        // A suffix (`-ывать`) is no beginning of a word.
        let sources = entry.provenance.attested_sources.values().flatten();
        let affix = sources.into_iter().any(|word| word.starts_with('-'));
        let new_word = if affix {
            new_word
        } else {
            lawful_spelling(new_word, &pos, real_y)
        };
        let sources = &entry.provenance.attested_sources;
        let east = ["ru", "uk", "be"].iter().any(|l| sources.contains_key(*l));
        let new_word = if entry.provenance.layer == Layer::Layer1ProtoSlavic {
            let etymon = entry.provenance.source_etymon.as_deref().unwrap_or("");
            crate::ortho::lawful_s_prefix(&new_word, etymon, |root| {
                psl_etymon_index
                    .range(root.to_owned()..)
                    .next()
                    .is_some_and(|(key, _)| key.starts_with(root))
            })
            .unwrap_or(new_word)
        } else if east {
            new_word
        } else {
            let is_verb = |verb: &str| verbs.contains(verb);
            let polish = sources.get("pl").is_some_and(|words| {
                words
                    .iter()
                    .any(|word| word.contains("on") && !word.contains("łon"))
            });
            let new_word = Some(polish)
                .filter(|polish| *polish && pos != "noun")
                .and_then(|_| crate::ortho::with_participle_jen(&new_word, is_verb))
                .unwrap_or(new_word);
            crate::ortho::with_labial_l(&new_word, is_verb).unwrap_or(new_word)
        };
        let new_word = if entry.provenance.layer == Layer::Layer1ProtoSlavic {
            new_word
        } else {
            // One or two prefixes: `s-po-`, `pjerje-`.
            let bare = |verb: &str| -> Vec<String> {
                let rests = VERB_PREFIX_SPELLINGS
                    .iter()
                    .filter_map(|row| verb.strip_prefix(row.2));
                rests.map(str::to_owned).collect()
            };
            let is_prefixed = |verb: &str| {
                let once = bare(verb);
                let twice = once.iter().flat_map(|rest| bare(rest));
                once.iter()
                    .cloned()
                    .chain(twice)
                    .any(|rest| inherited_verbs.contains(&rest))
            };
            crate::ortho::with_full_iotation(&new_word, |verb| verbs.contains(verb), is_prefixed)
                .unwrap_or(new_word)
        };
        let new_word =
            crate::ortho::with_loan_ju(&new_word, sources.values().flatten().map(String::as_str))
                .unwrap_or(new_word);
        let ist = pos == "noun"
            && !sources
                .iter()
                .filter(|(lang, _)| *lang != "en")
                .flat_map(|(_, words)| words)
                .any(|word| word.ends_with('а'))
            && sources.keys().any(|lang| lang != "en");
        let new_word = match new_word.strip_suffix("ista'").filter(|_| ist) {
            Some(stem) => format!("{stem}ist"),
            None => new_word,
        };
        let new_word = crate::ortho::with_verbal_ova(
            &new_word,
            |verb| verbs.contains(verb),
            // A prefix does not change the class: `vykorczovatj` is as `korczovatj`.
            |verb| {
                contracted_verbs.contains(verb)
                    || VERB_PREFIX_SPELLINGS.iter().any(|row| {
                        verb.strip_prefix(row.2)
                            .is_some_and(|rest| contracted_verbs.contains(rest))
                    })
            },
        )
        .unwrap_or(new_word);
        let new_word = match entry.provenance.layer {
            Layer::Layer1ProtoSlavic => new_word,
            // `-енный`, `-ный` after an adjective or a noun make no participle: `здоровенный`.
            _ if entry
                .provenance
                .source_etymon
                .as_deref()
                .is_some_and(adjective_of_a_noun) =>
            {
                new_word
            }
            _ => participle_with_one_n(
                &new_word,
                |verb| verbs.contains(verb),
                |noun| nouns.contains(noun),
            )
            .unwrap_or(new_word),
        };
        let new_word = if pos == "adj" {
            cited_adjective(new_word)
        } else {
            new_word
        };
        if new_word != old_word {
            rename_map.insert(key, new_word.clone());
            entry
                .provenance
                .derivation_steps
                .push(format!("citation_norm(§2.1): {old_word} -> {new_word}"));
            entry.word = new_word.clone();
        }
        let new_key = (new_word, pos, id);
        if let Some(existing) = normalized_entries.get_mut(&new_key) {
            if entry.provenance.layer < existing.provenance.layer {
                std::mem::swap(existing, &mut entry);
            }
            merge_entry(existing, entry);
        } else {
            normalized_entries.insert(new_key, entry);
        }
    }
    let mut entries = normalized_entries;

    let joined = join_one_etymon(&mut entries);
    let aliases = resolve_unknown(&mut entries);
    if !rename_map.is_empty() || !joined.is_empty() || !aliases.is_empty() {
        // A pointer knows only a spelling: it means the strongest homonym, so a
        // renamed one takes it over only from weaker nouns that kept the name.
        let kept: BTreeMap<String, Layer> = {
            let mut kept = BTreeMap::new();
            for ((word, pos, _), entry) in &entries {
                if pos == cited_as(word) {
                    let best = kept.entry(word.clone()).or_insert(entry.provenance.layer);
                    *best = (*best).min(entry.provenance.layer);
                }
            }
            kept
        };
        let renamed_layers: BTreeMap<EntryKey, Layer> = rename_map
            .iter()
            .filter_map(|(old, name)| {
                let key = (name.clone(), old.1.clone(), old.2.clone());
                Some((old.clone(), entries.get(&key)?.provenance.layer))
            })
            .collect();
        let map_noun_name = |w: &str| -> String {
            let mut matches = rename_map
                .range((w.to_owned(), cited_as(w).to_owned(), String::new())..)
                .take_while(|((word, pos, _), _)| word == w && pos == cited_as(w));
            match (matches.next(), matches.next()) {
                (Some((old, name)), None)
                    if kept.get(w).is_none_or(|layer| {
                        renamed_layers.get(old).is_some_and(|own| own < layer)
                    }) =>
                {
                    name.clone()
                }
                _ => w.to_owned(),
            }
        };
        let rename = |mut k: EntryKey| {
            if let Some(w) = rename_map.get(&k) {
                k.0.clone_from(w);
            }
            let k = joined.get(&k).cloned().unwrap_or(k);
            aliases.get(&k).cloned().unwrap_or(k)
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
            *set = std::mem::take(set).into_iter().map(rename).collect();
        }
        let mut updated_families: BTreeMap<String, BTreeSet<EntryKey>> = BTreeMap::new();
        for (root, kids) in word_families {
            updated_families
                .entry(map_noun_name(&root))
                .or_default()
                .extend(kids.into_iter().map(rename));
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

    // §7.3: an infinitive shows its root, so no verb is cited in `-czj`.
    if let Some((word, ..)) = entries.keys().find(|k| k.1 == "verb" && is_fused(&k.0)) {
        return Err(CompileError::SupersetInvariantViolation(format!(
            "verb `{word}` hides its root behind -czj (§7.3)"
        )));
    }

    // 6. HARD CHECKED INVARIANT: 100.00% Superset Totality Audit!
    audit.total_qru_entries = entries.len();
    let unique_words: BTreeSet<&str> = entries.keys().map(|(w, _, _)| w.as_str()).collect();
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
    // BTreeMap order is the common section order for JSONL, shards and links.
    let mut by_word = entries.values_mut().peekable();
    while let Some(first) = by_word.next() {
        if by_word.peek().is_some_and(|e| e.word == first.word) {
            first.h = Some(1);
            let mut n = 1;
            while let Some(e) = by_word.next_if(|e| e.word == first.word) {
                n += 1;
                e.h = Some(n);
            }
        }
    }
    let mut ranked_synonym_updates: BTreeMap<EntryKey, Vec<RankedSynonym>> = BTreeMap::new();
    for (concept, candidates) in &concept_map {
        if candidates.len() < 2 {
            continue;
        }
        let mut ranked: Vec<(crate::model::EntryRankKey, &EntryKey, &CompiledEntry)> = candidates
            .iter()
            .filter_map(|k| entries.get(k).map(|e| (e.rank_key(), k, e)))
            .collect();
        ranked.sort_by(|a, b| a.0.cmp(&b.0));

        // Attach ranked synonyms (up to top 12 peers) to every participant
        for (_, key, self_entry) in &ranked {
            let self_key = (*key).clone();
            let dest = ranked_synonym_updates.entry(self_key).or_default();
            for ((rank_score, _, _, _, _), _, peer) in ranked.iter().take(12) {
                if peer.word == self_entry.word && peer.pos == self_entry.pos {
                    continue;
                }
                if !dest.iter().any(|s| s.word == peer.word && s.h == peer.h) {
                    dest.push(RankedSynonym {
                        h: peer.h,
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
    // A headword is defined by its translation equivalents (see `equivalents`).
    let definitions = translation_evidence.define_all(&entries);
    let mut enriched_vec: Vec<(EntryKey, CompiledEntry)> = entries.into_iter().collect();
    enriched_vec
        .par_iter_mut()
        .zip(definitions.senses)
        .for_each(|((_, entry), senses)| {
            entry.syllables = syllabify(&entry.word);
            entry.forms = generate_entry_forms(entry);
            entry.senses = senses;
            entry.origin = Some(etymology.of(entry));
        });
    let entries: BTreeMap<EntryKey, CompiledEntry> = enriched_vec.into_iter().collect();

    let core = crate::core::build(
        &config.dumps_dir,
        &config.bibles_dir,
        &translation_evidence,
        &entries,
        &etymology,
    )?;

    Ok(CompiledLexicon {
        velar_infinitives,
        roots,
        manifest,
        entries,
        audit,
        layer0,
        concept_map,
        word_families,
        english_headwords: definitions.english,
        withheld,
        core,
        graph,
    })
}

/// Whether a descendant can lend its gender to the word of its etymon. A stem in
/// `*-ъ` is masculine, and a descendant in `-a` has left it for another stem:
/// Serbian `šara` says nothing of `*šarъ`. Russian `отрасль` from `*otraslъ` is
/// itself a feminine consonant stem, and `*-ь` may be feminine by itself.
fn lends_gender(descendant: &str, etymon: &str) -> bool {
    let stem = etymon.split('#').next().unwrap_or(etymon);
    !stem.ends_with('ъ')
        || !descendant
            .trim_end_matches('\u{301}')
            .ends_with(['a', 'а', 'я'])
}

#[cfg(test)]
mod tests {
    use super::{
        Layer, etymon_key, is_infinitive, join_prefixed_verb, restore_orz_prefix, verb_prefixes,
    };

    #[test]
    fn a_descendant_in_a_lends_no_gender_to_a_hard_stem() {
        use super::lends_gender;
        assert!(!lends_gender("šara", "*šarъ"));
        assert!(!lends_gender("drabka", "*drabъ#1"));
        assert!(lends_gender("отрасль", "*otraslъ"));
        assert!(lends_gender("plecha", "*plešь"));
        assert!(lends_gender("вода", "*voda"));
    }

    #[test]
    fn a_verb_without_a_present_follows_its_base() {
        use super::{BTreeMap, GrammaticalHints, inherited_marks};
        let key = |word: &str, id: &str| (word.to_owned(), "verb".to_owned(), id.to_owned());
        let mut hints = BTreeMap::new();
        let mut vote = |word: &str, softened, unsoftened| {
            let hint = GrammaticalHints {
                softened,
                unsoftened,
                ..Default::default()
            };
            hints.insert(key(word, "a"), hint);
        };
        vote("kriczatj", 2, 0);
        vote("sluszatj", 0, 2);
        vote("pokazatj", 0, 0);
        vote("kazatj", 3, 0);
        vote("nakazatj", 0, 1);
        let keys = [
            key("kriczatj", "a"),
            key("kriczatj", "b"),
            key("vykriczatj", "c"),
            key("vysluszatj", "c"),
            key("kriczatj", "de:x"),
            key("sluszatj", "a"),
            key("kazatj", "a"),
            key("pokazatj", "a"),
            key("nakazatj", "a"),
        ];
        let marked = inherited_marks(keys.iter(), &hints);
        let words: Vec<&str> = marked.iter().map(|key| key.0.as_str()).collect();
        assert_eq!(words, ["kriczatj", "pokazatj", "vykriczatj"]);
    }

    #[test]
    fn a_prefixed_verb_joins_the_root_of_its_base() {
        let base = |rest: &str| {
            Some(
                match rest {
                    "péct" | "piec" | "пячы" => "pjekti",
                    "ići" | "jít" | "йти" => "idti",
                    "основать" => "osnutj",
                    "шибиться" => "szibatjsja",
                    "ратиться" => "rotitj",
                    _ => return None,
                }
                .to_owned(),
            )
        };
        for (lang, word, expected) in [
            ("cs", "dopéct", "dopjekti"),
            ("pl", "dopiec", "dopjekti"),
            ("be", "дапячы", "dopjekti"),
            ("sh", "podići", "podoidti"),
            ("cs", "odjít", "otoidti"),
            ("ru", "обосновать", "x"),
            ("ru", "ушибиться", "x"),
            ("ru", "обратиться", "x"),
        ] {
            let own = &super::lemma_ortho(lang, word, "verb");
            let got = join_prefixed_verb(lang, word, own, &base);
            if expected == "x" {
                assert!(got.is_none(), "{word}: {got:?}");
            } else {
                assert_eq!(got.unwrap().0, expected, "{word}");
            }
        }
    }

    #[test]
    fn a_loan_shows_that_its_stem_never_had_a_jer() {
        for (lang, word, suffix, never) in [
            ("ru", "рейнский", "skij", true),
            ("pl", "alwernijski", "skij", true),
            ("ru", "деревенский", "skij", false),
            ("ru", "равенство", "stvo", false),
            ("pl", "Dębiński", "skij", false),
            ("cs", "vojenský", "skij", false),
            ("ru", "сильный", "nyj", false),
            ("ru", "ядерный", "nyj", false),
            ("ru", "реформный", "nyj", true),
            ("ru", "культный", "nyj", true),
            ("ru", "судебный", "nyj", false),
            ("cs", "jadrný", "nyj", false),
            ("cs", "úmyslný", "nyj", true),
        ] {
            assert_eq!(super::never_had_jer(lang, word, suffix), never, "{word}");
        }
    }

    #[test]
    fn a_respelled_word_shows_its_prefix_through_its_relatives() {
        let key = |word: &str| vec![(word.to_owned(), "verb".to_owned(), String::new())];
        let mut built = std::collections::BTreeMap::new();
        for (source, word) in [
            ("исчерпать", "izczerpatj"),
            ("искра", "Iskra"),
            ("порядок", "porjadok"),
            ("ступать", "stupatj"),
            ("кринка", "krinka"),
            ("греть", "grjetj"),
            ("овый", "ovyj"),
        ] {
            built.insert(("ru".to_owned(), source.to_owned()), key(word));
        }
        for (source, spelled, lawful) in [
            ("исчерпывать", "isczerpyvatj", Some("izczerpyvatj")),
            ("беспорядок", "bjesporjadok", Some("bjezporjadok")),
            ("искринка", "iskrinka", None),
            ("вступать", "vstupatj", None),
            ("обогреть", "obogrjetj", None),
            ("история", "istorija", None),
            ("расовый", "rasovyj", None),
        ] {
            let found = super::lawful_prefix("ru", source, spelled, &built);
            assert_eq!(found.as_deref(), lawful, "{source}");
        }
    }

    #[test]
    fn a_replayed_suffix_obeys_the_spelling_laws() {
        let verb = ("stojatj".to_owned(), "verb".to_owned(), String::new());
        let base = super::normalize_lookup_key("ru", "стоять");
        let known = [(("ru".to_owned(), base), vec![verb])].into();
        let affix = super::AffixEtymon {
            kind: "af",
            parts: vec!["стоять".to_owned(), "-яние".to_owned()],
        };
        let (word, root, _) = super::try_replay_derivation(
            "ru",
            "noun",
            "стояние",
            &affix,
            &known,
            &Default::default(),
        )
        .unwrap();
        assert_eq!((word.as_str(), root.as_str()), ("stojanije", "stojatj"));
    }

    #[test]
    fn a_polish_verb_fits_the_east_slavic_labial() {
        assert!(super::verb_fits("pl", "wyrabiać", "vyrobljatj"));
        assert!(!super::verb_fits("pl", "wyrabiać", "vyroblatj"));
        assert!(!super::verb_fits("be", "выдумляць", "vydumatj"));
    }

    #[test]
    fn a_root_keeps_the_grade_that_the_word_shows() {
        let target = ("sopjetj".to_owned(), "verb".to_owned(), String::new());
        let base = super::normalize_lookup_key("ru", "сопеть");
        let known = [(("ru".to_owned(), base), vec![target])].into();
        let affix = super::AffixEtymon {
            kind: "af",
            parts: vec!["сопеть".to_owned(), "-ог".to_owned()],
        };
        let replay = |word: &str| {
            super::try_replay_derivation("ru", "noun", word, &affix, &known, &Default::default())
        };
        assert!(replay("сапог").is_none());
        assert!(replay("сопог").is_some());
    }

    #[test]
    fn a_suffix_keeps_the_vowel_that_its_source_keeps() {
        for (lang, word, verb, root, suffix, expected) in [
            (
                "ru",
                "мечтатель",
                "мечта́ть",
                "mjecztatj",
                "-тель",
                "mjecztatjelj",
            ),
            ("ru", "житель", "жить", "zzitj", "-тель", "zzitjelj"),
            ("ru", "указание", "указа́ть", "ukazatj'", "-ние", "ukazanije"),
            ("cs", "bádání", "bádat", "badatj", "-ní", "badani"),
            (
                "ru",
                "посыльный",
                "посыла́ть",
                "posylatj",
                "-ный",
                "posyljnyj",
            ),
            ("ru", "внешний", "вне", "vnje", "-шний", "vnjesznij"),
            ("ru", "зимний", "зима́", "zima", "-ний", "zimnyj"),
            ("pl", "gorzel", "gorzeć", "gorjetj'", "-el", "gorjelj"),
            ("pl", "doganiać", "dogonić", "dogonitj", "-ać", "dogonjatj"),
            (
                "pl",
                "podziwiać",
                "podziwić",
                "podivitj",
                "-ać",
                "podivljatj",
            ),
            ("pl", "łososiowy", "łosoś", "lososj", "-owy", "lososjevyj"),
            ("pl", "domowy", "dom", "dom", "-owy", "domovyj"),
            (
                "pl",
                "przynaglać",
                "przynaglić",
                "prinaglitj",
                "-ać",
                "prinagljatj",
            ),
            ("pl", "skutkować", "skutek", "skutok", "-ować", "skutkovatj"),
            ("pl", "Orlewicz", "orzeł", "orjel", "-ewicz", "orljevicz"),
            ("ru", "воробушек", "вороб", "vorob", "-ушек", "vorobuszok"),
            (
                "pl",
                "zamierzony",
                "zamierzyć",
                "zamjeritj",
                "-ony",
                "zamjerjenyj",
            ),
            (
                "ru",
                "ослеплять",
                "ослепить",
                "osljepitj",
                "-ять",
                "osljepljatj",
            ),
            (
                "pl",
                "szczepionka",
                "szczepić",
                "szczepitj",
                "-onka",
                "szczepjenka",
            ),
            ("pl", "chodziarka", "chodzić", "hoditj", "-arka", "hodjarka"),
            ("sh", "novac", "nov", "nov", "-ac", "novjec"),
            ("pl", "rzymianka", "Rzym", "Rim", "-anka", "rimjanka"),
            (
                "cs",
                "pobuřovat",
                "pobouřit",
                "poburitj",
                "-ovat",
                "poburjovatj",
            ),
        ] {
            let pos = if is_infinitive(root) { "verb" } else { "noun" };
            let target = (root.to_owned(), pos.to_owned(), String::new());
            let known = [(
                (lang.to_owned(), super::normalize_lookup_key(lang, verb)),
                vec![target],
            )];
            let affix = super::AffixEtymon {
                kind: "af",
                parts: vec![verb.to_owned(), suffix.to_owned()],
            };
            let class = if expected.ends_with("yj") {
                "adj"
            } else {
                "noun"
            };
            let replayed = super::try_replay_derivation(
                lang,
                class,
                word,
                &affix,
                &known.into(),
                &Default::default(),
            );
            assert_eq!(replayed.unwrap().0, expected, "{word}");
        }
    }

    #[test]
    fn a_reflexive_has_the_root_of_its_plain_verb() {
        let drink = |rest: &str| (rest == "пить").then(|| "pitj".to_owned());
        let (word, root, _) = join_prefixed_verb("ru", "напиться", "napitjsja", &drink).unwrap();
        assert_eq!((word.as_str(), root.as_str()), ("napitjsja", "pitj"));
    }

    #[test]
    fn the_forms_of_a_verb_overrule_its_spelling() {
        let go = |rest: &str| (rest == "ići").then(|| "idti".to_owned());
        assert!(join_prefixed_verb("sh", "podići", "podigti", &go).is_none());
        let verbs = std::collections::BTreeSet::from(["vljekti", "sjekti"].map(str::to_owned));
        assert_eq!(
            super::velar_match("sh", "vleči", &verbs).as_deref(),
            Some("vljekti")
        );
        assert_eq!(super::velar_match("sh", "saći", &verbs), None);
        assert!(!super::verb_fits("pl", "zgarniać", "sgarnuatj"));
        assert!(!super::verb_fits("pl", "zbijać", "sbatj"));
    }

    #[test]
    fn every_dialect_spelling_has_one_prefix() {
        for (lang, spelling, expected) in [
            ("uk", "від", "ot"),
            ("be", "ад", "ot"),
            ("cs", "od", "ot"),
            ("ru", "от", "ot"),
            ("be", "па", "po"),
            ("pl", "roz", "roz"),
            ("uk", "з", "s"),
            ("ru", "с", "s"),
        ] {
            let found: Vec<_> = verb_prefixes(lang)
                .into_iter()
                .filter(|(sp, _)| *sp == spelling)
                .collect();
            assert_eq!(found, [(spelling, expected)], "{lang}");
        }
        assert!(is_infinitive("pjekti") && is_infinitive("uczitjsja"));
        assert!(!is_infinitive("dopeczj") && !is_infinitive("dom"));
    }

    #[test]
    fn a_second_ova_is_the_imperfective_yva() {
        assert_eq!(super::after_verb("obdarovatj", "ovatj"), "yvatj");
        assert_eq!(super::after_verb("obdarovatj", "anije"), "anije");
        assert_eq!(super::after_verb("kupitj", "ovatj"), "ovatj");
        assert!(super::has_stressed_uva("головува\u{301}ти"));
        assert!(!super::has_stressed_uva("організо\u{301}вувати"));
        assert_eq!(super::first_ova("golovyvatj".to_owned()), "golovovatj");
    }

    #[test]
    fn a_stem_in_ij_meets_its_suffix() {
        for (stem, suffix, expected) in [
            ("zmij", "inyj", "zmij"),
            ("zmij", "ka", "zmij"),
            ("filosofij", "icznyj", "filosof"),
            ("informacij", "onnyj", "informaci"),
            ("konstrukcij", "nyj", "konstrukcij"),
            ("jaj", "ovyj", "jaj"),
        ] {
            assert_eq!(super::before_suffix(stem, suffix), expected, "{suffix}");
        }
    }

    #[test]
    fn the_prefix_raz_is_written_by_its_law() {
        let tails = ["djelitj", "skaz", "skazatj", "kol", "sypatj", "umno"];
        let is_tail = |tail: &str| tails.contains(&tail);
        for (lang, spelling, expected) in [
            ("ru", "razdjelitj", Some("rozdjelitj")),
            ("ru", "rasskaz", Some("rozskaz")),
            ("ru", "raskol", Some("rozkol")),
            ("sh", "rasypatj", Some("rozsypatj")),
            ("ru", "razumno", Some("rozumno")),
            // No other word is known, but the spelling can be nothing else.
            ("ru", "razvitije", Some("rozvitije")),
            ("sh", "razlika", Some("rozlika")),
            ("ru", "raspra", Some("rozpra")),
            ("ru", "rastvorimyj", Some("roztvorimyj")),
            ("orv", "razum", Some("rozum")),
            ("ru", "raz", None),
            ("ru", "razovyj", None),
            ("ru", "raznoobraznyj", None),
            ("ru", "razitj", None),
            ("ru", "rastjenije", None),
            ("uk", "razom", None),
            ("ru", "raznyj", None),
            ("ru", "rasa", None),
            ("pl", "razdjelitj", None),
        ] {
            assert_eq!(
                restore_orz_prefix(lang, spelling, is_tail).as_deref(),
                expected,
                "{lang}: {spelling}"
            );
        }
    }

    #[test]
    fn classical_length_and_accusative_are_not_new_origins() {
        let key = |tag| etymon_key(Layer::Layer3LearnedLoan, tag, "en");
        assert_eq!(key("la:adversiō"), key("la:adversiōnem"));
        assert_eq!(key("grc:πάθος"), key("grc:πᾰ́θος"));
    }
}
