//! Definitions by translation equivalence.
//!
//! English Wiktionary files every translation under the sense it renders:
//! under *nail* the Russian `ноготь` stands with "on fingers and toes" and
//! `гвоздь` with "spike-shaped metal fastener". Such a labelled sense is a
//! *concept*, and the Ruthenian headwords its Slavic translations lead to are
//! equivalents of one another in exactly that sense. A headword is defined by
//! the other members of its concepts, never by a bare English word, which may
//! stand for several things.
//!
//! The rules, each of which removes a family of wrong definitions:
//!
//! 1. One source word supports one headword, the best ranked (§12.4) of its
//!    part of speech, so a dialect spelling never defines its own word.
//! 2. Only an equivalent attested by an East Slavic language *in that concept*
//!    counts: `gvozd` is "forest" in Czech and Serbo-Croatian alone, and so
//!    does not define `ljes`.
//! 3. A concept counts for a headword when at least half as many East Slavic
//!    languages attest it there as attest its best concept; fewer is one
//!    language's private sense, or a homograph.
//! 4. Outside its leading concept a headword is defined only by words that
//!    share at least two concepts with it. One shared narrow sense ("night
//!    spent away from home") makes no synonym.
//! 5. A word does not define the word it is derived from, nor a mere respelling
//!    of itself; an Old Church Slavonic doublet (§2.6a) may.
//! 6. A diminutive, augmentative or female form defines only words of its own
//!    kind: `golovka` says nothing about what `golova` means.
//!
//! Every sense and every word that passes is listed, best attested first: the
//! language is maximal, so nothing valid is dropped to keep a definition short.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::model::{CompiledEntry, CompiledSense, EntryRankKey, Layer};
use crate::ortho::normalize_lookup_key;

/// The Slavic languages whose translations are read, East Slavic first.
const LANGS: [&str; 9] = ["ru", "uk", "be", "orv", "pl", "cu", "cs", "sh", "bg"];
/// Bits of `LANGS` that are East Slavic.
const EAST_SLAVIC: u16 = 0b1111;

fn lang_bit(lang: &str) -> Option<u16> {
    LANGS.iter().position(|l| *l == lang).map(|i| 1 << i)
}

/// `(East Slavic languages, all languages)` attesting a member of a concept.
fn strength(mask: u16) -> (u32, u32) {
    ((mask & EAST_SLAVIC).count_ones(), mask.count_ones())
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Concept {
    english: String,
    pos: String,
    label: String,
}

/// Every Slavic translation of every labelled English sense, as read from the
/// English dump; headwords are resolved later, when all layers are compiled.
#[derive(Debug, Default)]
pub struct TranslationEvidence {
    concepts: Vec<Concept>,
    ids: HashMap<Concept, u32>,
    rows: Vec<(u32, u16, String)>,
}

/// `(English word, part of speech, sense)` and its `(language, word)` pairs.
pub type ConceptRows<'a> = ((&'a str, &'a str, &'a str), Vec<(&'static str, &'a str)>);

/// What the translation evidence says once every headword is known.
#[derive(Debug, Default)]
pub struct Definitions {
    /// The senses of each entry, in the order of the entries.
    pub senses: Vec<Vec<CompiledSense>>,
    /// `(English word, part of speech)` to the headword of its leading sense.
    pub english: BTreeMap<(String, String), String>,
}

impl TranslationEvidence {
    /// Record that `word` of `lang` translates the sense `label` of the English
    /// `english`. An unlabelled translation says nothing about which sense it
    /// renders, so callers pass it only for an English word with one sense.
    pub fn record(&mut self, english: &str, pos: &str, label: &str, lang: &str, word: &str) {
        let Some(bit) = lang_bit(lang) else {
            return;
        };
        // `ЦАР` is not `цар`: an abbreviation shares nothing with the word it spells.
        let letters = word.chars().filter(|c| c.is_alphabetic()).count();
        if letters >= 2 && word.chars().all(|c| !c.is_alphabetic() || c.is_uppercase()) {
            return;
        }
        let lower = label.trim().to_lowercase();
        if [
            "abbreviation",
            "initialism",
            "acronym",
            "clipping",
            "short for",
        ]
        .iter()
        .any(|kind| lower.starts_with(kind))
        {
            return;
        }
        let norm = normalize_lookup_key(lang, word);
        if norm.is_empty() {
            return;
        }
        let concept = Concept {
            english: english.to_owned(),
            pos: pos.to_owned(),
            label: label.trim().to_owned(),
        };
        let next = u32::try_from(self.concepts.len()).unwrap_or(u32::MAX);
        let id = *self.ids.entry(concept.clone()).or_insert_with(|| {
            self.concepts.push(concept);
            next
        });
        self.rows.push((id, bit, norm));
    }

    /// Every labelled sense with the Slavic words that render it.
    pub fn by_concept(&self) -> Vec<ConceptRows<'_>> {
        let mut rows: Vec<Vec<(&'static str, &str)>> = vec![Vec::new(); self.concepts.len()];
        for (id, bit, word) in &self.rows {
            let lang = LANGS.get(bit.trailing_zeros() as usize);
            if let (Some(slot), Some(lang)) = (rows.get_mut(*id as usize), lang) {
                slot.push((lang, word));
            }
        }
        self.concepts
            .iter()
            .zip(rows)
            .map(|(c, rows)| ((c.english.as_str(), c.pos.as_str(), c.label.as_str()), rows))
            .collect()
    }

    /// The senses of every entry (one per concept, its gloss the comma-separated
    /// equivalents) and the headword that best renders each English word.
    pub fn define_all<K>(&self, entries: &BTreeMap<K, CompiledEntry>) -> Definitions {
        let list: Vec<&CompiledEntry> = entries.values().collect();
        let ranks: Vec<EntryRankKey> = list.iter().map(|e| e.rank_key()).collect();
        // Rule 6, read from the source dictionaries' own words for such forms.
        let marked_form: Vec<bool> = list
            .iter()
            .map(|e| {
                e.senses.iter().flat_map(|s| &s.glosses).any(|gloss| {
                    let gloss = gloss.to_lowercase();
                    ["diminutive of", "augmentative of", "female equivalent of"]
                        .iter()
                        .any(|kind| gloss.contains(kind))
                })
            })
            .collect();

        // (language, source word) -> the entries it is attested for.
        let mut index: HashMap<(u16, String), Vec<usize>> = HashMap::new();
        for (i, entry) in list.iter().enumerate() {
            for (lang, words) in &entry.provenance.attested_sources {
                let Some(bit) = lang_bit(lang) else {
                    continue;
                };
                for word in words {
                    let norm = normalize_lookup_key(lang, word);
                    if !norm.is_empty() {
                        index.entry((bit, norm)).or_default().push(i);
                    }
                }
            }
        }

        // Rule 1: each source word supports its best-ranked headword only.
        let mut members: Vec<BTreeMap<usize, u16>> = vec![BTreeMap::new(); self.concepts.len()];
        for (id, bit, norm) in &self.rows {
            let (Some(concept), Some(slot)) = (
                self.concepts.get(*id as usize),
                members.get_mut(*id as usize),
            ) else {
                continue;
            };
            let candidates = index
                .get(&(*bit, norm.clone()))
                .into_iter()
                .flatten()
                .filter(|i| list.get(**i).is_some_and(|e| e.pos == concept.pos));
            let ambiguous = candidates.clone().nth(1).is_some();
            let best = candidates.min_by_key(|i| {
                let support = if ambiguous {
                    list.get(**i)
                        .map_or(0, |e| e.gloss_support(&concept.english))
                } else {
                    0
                };
                (std::cmp::Reverse(support), ranks.get(**i))
            });
            if let Some(best) = best {
                *slot.entry(*best).or_default() |= bit;
            }
        }

        let mut concepts_of: Vec<Vec<usize>> = vec![Vec::new(); list.len()];
        for (id, group) in members.iter().enumerate() {
            for entry in group.keys() {
                if let Some(slot) = concepts_of.get_mut(*entry) {
                    slot.push(id);
                }
            }
        }

        // The headword for an English word: the East Slavic word best attested
        // in the sense most languages translate, which is its ordinary one.
        let mut leading: BTreeMap<(String, String), (u32, usize)> = BTreeMap::new();
        for (id, (concept, group)) in self.concepts.iter().zip(&members).enumerate() {
            let breadth = group.values().fold(0u16, |all, m| all | m).count_ones();
            let key = (concept.english.to_lowercase(), concept.pos.clone());
            let slot = leading.entry(key).or_insert((breadth, id));
            if breadth > slot.0 {
                *slot = (breadth, id);
            }
        }
        let english = leading
            .into_iter()
            .filter_map(|(key, (_, id))| {
                let best = members
                    .get(id)?
                    .iter()
                    .filter(|(_, mask)| strength(**mask).0 > 0)
                    .min_by_key(|(entry, mask)| {
                        let (east, all) = strength(**mask);
                        (
                            std::cmp::Reverse(east),
                            std::cmp::Reverse(all),
                            ranks.get(**entry),
                        )
                    })?;
                Some((key, list.get(*best.0)?.word.clone()))
            })
            .collect();

        let mut senses: Vec<_> = (0..list.len())
            .map(|head| self.define(head, &list, &ranks, &marked_form, &members, &concepts_of))
            .collect();
        shared_glosses(&list, &marked_form, &mut senses);
        inherit_doublet_senses(&list, &mut senses);
        Definitions { senses, english }
    }

    fn define(
        &self,
        head: usize,
        list: &[&CompiledEntry],
        ranks: &[EntryRankKey],
        marked_form: &[bool],
        members: &[BTreeMap<usize, u16>],
        concepts_of: &[Vec<usize>],
    ) -> Vec<CompiledSense> {
        let (Some(entry), Some(own)) = (list.get(head), concepts_of.get(head)) else {
            return Vec::new();
        };
        let mask_in = |concept: usize, member: usize| -> u16 {
            members
                .get(concept)
                .and_then(|group| group.get(&member))
                .copied()
                .unwrap_or(0)
        };
        let breadth = |concept: usize| -> u32 {
            members
                .get(concept)
                .map_or(0, |g| g.values().fold(0u16, |all, m| all | m).count_ones())
        };

        // The headword's concepts, best attested first.
        let mut ordered: Vec<(usize, (u32, u32))> = own
            .iter()
            .map(|c| (*c, strength(mask_in(*c, head))))
            .collect();
        ordered.sort_by(|(a, sa), (b, sb)| {
            (sb.0, sb.1, breadth(*b))
                .cmp(&(sa.0, sa.1, breadth(*a)))
                .then_with(|| self.concepts.get(*a).cmp(&self.concepts.get(*b)))
        });
        // Rule 3.
        let top = ordered.first().map_or(0, |(_, s)| s.0);
        if top == 0 {
            ordered.truncate(1);
        } else {
            ordered.retain(|(_, s)| s.0 >= top.div_ceil(2).max(1));
        }

        let head_word = citation_key(&entry.word);
        let head_skeleton = skeleton(&entry.word);
        let head_is_doublet = entry.provenance.layer == Layer::Layer1OcsDoublet;
        let head_is_marked = marked_form.get(head).copied().unwrap_or(false);
        let acceptable = |concept: usize, member: usize| -> bool {
            let Some(other) = list.get(member) else {
                return false;
            };
            // Rule 2.
            if member == head || strength(mask_in(concept, member)).0 == 0 {
                return false;
            }
            let word = citation_key(&other.word);
            if word == head_word || word.len() < 2 || other.word.contains(' ') {
                return false;
            }
            // Rule 6.
            if marked_form.get(member).copied().unwrap_or(false) && !head_is_marked {
                return false;
            }
            // Rule 5.
            let doublet = head_is_doublet || other.provenance.layer == Layer::Layer1OcsDoublet;
            if !doublet && skeleton(&other.word) == head_skeleton {
                return false;
            }
            let derived_from_head = other
                .word_family_root
                .as_deref()
                .is_some_and(|root| citation_key(root) == head_word);
            !derived_from_head
        };

        let mut shared: BTreeMap<usize, usize> = BTreeMap::new();
        let candidates: Vec<Vec<usize>> = ordered
            .iter()
            .map(|(concept, _)| {
                let found: Vec<usize> = members
                    .get(*concept)
                    .into_iter()
                    .flat_map(|group| group.keys().copied())
                    .filter(|member| acceptable(*concept, *member))
                    .collect();
                for member in &found {
                    *shared.entry(*member).or_default() += 1;
                }
                found
            })
            .collect();

        let mut senses = Vec::new();
        let mut used: BTreeSet<String> = BTreeSet::new();
        for (position, ((concept, _), found)) in ordered.iter().zip(candidates).enumerate() {
            // Rule 4.
            let mut found: Vec<usize> = found
                .into_iter()
                .filter(|m| position == 0 || shared.get(m).copied().unwrap_or(0) >= 2)
                .collect();
            found.sort_by(|a, b| {
                let (sa, sb) = (
                    strength(mask_in(*concept, *a)),
                    strength(mask_in(*concept, *b)),
                );
                (sb.0, shared.get(b), sb.1)
                    .cmp(&(sa.0, shared.get(a), sa.1))
                    .then_with(|| ranks.get(*a).cmp(&ranks.get(*b)))
            });
            let mut words: Vec<&str> = Vec::new();
            let mut sections = BTreeMap::new();
            let mut skeletons: BTreeSet<String> = BTreeSet::new();
            for member in found {
                let Some(other) = list.get(member) else {
                    continue;
                };
                // The same word in two East Slavic spellings is listed once.
                if used.contains(&citation_key(&other.word))
                    || !skeletons.insert(skeleton(&other.word))
                {
                    continue;
                }
                words.push(&other.word);
                if let Some(n) = other.h {
                    sections.insert(other.word.clone(), n);
                }
            }
            if words.is_empty() {
                continue;
            }
            used.extend(words.iter().map(|w| citation_key(w)));
            let mask = mask_in(*concept, head);
            senses.push(CompiledSense {
                sections,
                glosses: vec![words.join(", ")],
                source_langs: LANGS
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, l)| (*l).to_owned())
                    .collect(),
                english_lemmas: self
                    .concepts
                    .get(*concept)
                    .map(|c| c.english.clone())
                    .into_iter()
                    .collect(),
                tags: BTreeSet::new(),
            });
        }
        senses
    }
}

// If every East Slavic translation resolves to the same inherited word,
// look for a second lemma independently glossed by the same *pair* of
// equivalents in one donor sense. A single polysemous gloss is insufficient.
fn shared_glosses(
    list: &[&CompiledEntry],
    marked_form: &[bool],
    definitions: &mut [Vec<CompiledSense>],
) {
    type GlossPairKey<'a> = (&'a str, String, String);
    type GlossPairHit<'a> = (usize, &'a CompiledSense, bool);
    let mut index: BTreeMap<GlossPairKey<'_>, Vec<GlossPairHit<'_>>> = BTreeMap::new();
    for (i, entry) in list.iter().enumerate() {
        for sense in &entry.senses {
            let is_east_slavic = sense
                .source_langs
                .iter()
                .any(|l| lang_bit(l).is_some_and(|b| b & EAST_SLAVIC != 0));
            let is_psl_head = entry.provenance.layer == Layer::Layer1ProtoSlavic
                && sense.source_langs.contains("sla-pro");
            if !is_east_slavic && !is_psl_head {
                continue;
            }
            for gloss in &sense.glosses {
                if !gloss.contains([',', ';']) {
                    continue;
                }
                let alts = slovnik_ling::gloss_alternatives(gloss);
                if let [a, b, ..] = alts.as_slice()
                    && a != b
                {
                    let (first, second) = if a < b {
                        (a.clone(), b.clone())
                    } else {
                        (b.clone(), a.clone())
                    };
                    index
                        .entry((entry.pos.as_str(), first, second))
                        .or_default()
                        .push((i, sense, is_east_slavic));
                }
            }
        }
    }
    for group in index.values() {
        for &(head, own, _) in group {
            let Some(entry) = list.get(head) else {
                continue;
            };
            let Some(slot) = definitions.get_mut(head) else {
                continue;
            };
            if !slot.is_empty() || entry.provenance.layer != Layer::Layer1ProtoSlavic {
                continue;
            }
            let head_word = citation_key(&entry.word);
            let head_skeleton = skeleton(&entry.word);
            let head_is_marked = marked_form.get(head).copied().unwrap_or(false);
            let best = group
                .iter()
                .filter(|(i, _, is_es)| *i != head && *is_es)
                .filter_map(|(i, _, _)| list.get(*i).map(|e| (*i, e)))
                .filter(|(i, e)| {
                    let word = citation_key(&e.word);
                    if word == head_word || word.len() < 2 || e.word.contains(' ') {
                        return false;
                    }
                    if skeleton(&e.word) == head_skeleton {
                        return false;
                    }
                    if marked_form.get(*i).copied().unwrap_or(false) && !head_is_marked {
                        return false;
                    }
                    let derived_from_head = e
                        .word_family_root
                        .as_deref()
                        .is_some_and(|root| citation_key(root) == head_word);
                    !derived_from_head
                })
                .map(|(_, e)| e)
                .min_by_key(|e| e.rank_key());
            if let Some(other) = best {
                slot.push(CompiledSense {
                    sections: other
                        .h
                        .map(|n| (other.word.clone(), n))
                        .into_iter()
                        .collect(),
                    glosses: vec![other.word.clone()],
                    source_langs: own.source_langs.clone(),
                    english_lemmas: BTreeSet::new(),
                    tags: BTreeSet::new(),
                });
            }
        }
    }
}

fn record_best_entry<K: Ord>(
    map: &mut BTreeMap<K, (EntryRankKey, usize)>,
    key: K,
    rank: EntryRankKey,
    idx: usize,
) {
    map.entry(key)
        .and_modify(|(best_rank, best_idx)| {
            if rank < *best_rank {
                *best_rank = rank.clone();
                *best_idx = idx;
            }
        })
        .or_insert((rank, idx));
}

fn filter_doublet_sense(
    sense: &CompiledSense,
    head_key: &str,
    native_key: &str,
    native_h: Option<usize>,
) -> Option<CompiledSense> {
    let mut new_glosses = Vec::new();
    let mut new_sections = BTreeMap::new();
    for gloss in &sense.glosses {
        let mut kept: Vec<&str> = Vec::new();
        for token in gloss.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            let key = citation_key(token);
            if key == head_key {
                continue;
            }
            if key == native_key && sense.sections.get(token).copied() == native_h {
                continue;
            }
            kept.push(token);
            if let Some(&n) = sense.sections.get(token) {
                new_sections.insert(token.to_owned(), n);
            }
        }
        if !kept.is_empty() {
            new_glosses.push(kept.join(", "));
        }
    }
    if new_glosses.is_empty() {
        return None;
    }
    Some(CompiledSense {
        sections: new_sections,
        glosses: new_glosses,
        source_langs: sense.source_langs.clone(),
        english_lemmas: sense.english_lemmas.clone(),
        tags: sense.tags.clone(),
    })
}

fn gloss_signature(glosses: &[String]) -> Vec<String> {
    glosses
        .iter()
        .map(|g| {
            g.split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(citation_key)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .collect()
}

/// Inherit Ruthenian definitions across §2.6a `Layer1ProtoSlavic` <->
/// `Layer1OcsDoublet` doublet pairs without self-definition.
fn inherit_doublet_senses(list: &[&CompiledEntry], definitions: &mut [Vec<CompiledSense>]) {
    let mut native_by_etymon: BTreeMap<(String, &str, &str), (EntryRankKey, usize)> =
        BTreeMap::new();
    let mut native_by_word: BTreeMap<(String, &str), (EntryRankKey, usize)> = BTreeMap::new();
    let mut doublet_by_etymon: BTreeMap<(String, &str, &str), (EntryRankKey, usize)> =
        BTreeMap::new();
    let mut doublet_by_word: BTreeMap<(String, &str), (EntryRankKey, usize)> = BTreeMap::new();

    for (i, entry) in list.iter().enumerate() {
        match entry.provenance.layer {
            Layer::Layer1ProtoSlavic => {
                let word_key = citation_key(&entry.word);
                let rank = entry.rank_key();
                if let Some(etymon) = entry.provenance.source_etymon.as_deref() {
                    record_best_entry(
                        &mut native_by_etymon,
                        (word_key.clone(), entry.pos.as_str(), etymon),
                        rank.clone(),
                        i,
                    );
                }
                record_best_entry(&mut native_by_word, (word_key, entry.pos.as_str()), rank, i);
            }
            Layer::Layer1OcsDoublet => {
                let word_key = citation_key(&entry.word);
                let rank = entry.rank_key();
                if let Some(etymon) = entry.provenance.source_etymon.as_deref() {
                    record_best_entry(
                        &mut doublet_by_etymon,
                        (word_key.clone(), entry.pos.as_str(), etymon),
                        rank.clone(),
                        i,
                    );
                }
                record_best_entry(
                    &mut doublet_by_word,
                    (word_key, entry.pos.as_str()),
                    rank,
                    i,
                );
            }
            _ => {}
        }
    }

    // Pass 1: every `Layer1OcsDoublet` inherits its native `Layer1ProtoSlavic`
    // partner as its primary defining sense, followed by any distinct own
    // Wiktionary senses and all resolved partner senses.
    for (i, entry) in list.iter().enumerate() {
        if entry.provenance.layer != Layer::Layer1OcsDoublet {
            continue;
        }
        let Some(native_word) = entry.provenance.doublet_of.as_deref() else {
            continue;
        };
        let native_lookup = citation_key(native_word);
        let native_idx = entry
            .provenance
            .source_etymon
            .as_deref()
            .and_then(|etymon| {
                native_by_etymon
                    .get(&(native_lookup.clone(), entry.pos.as_str(), etymon))
                    .map(|(_, idx)| *idx)
            })
            .or_else(|| {
                native_by_word
                    .get(&(native_lookup, entry.pos.as_str()))
                    .map(|(_, idx)| *idx)
            });
        let Some(native_idx) = native_idx else {
            continue;
        };
        let Some(native) = list.get(native_idx) else {
            continue;
        };
        let head_key = citation_key(&entry.word);
        let native_key = citation_key(&native.word);
        if native_idx == i || native_key == head_key {
            continue;
        }

        let mut primary_sections = BTreeMap::new();
        if let Some(n) = native.h {
            primary_sections.insert(native.word.clone(), n);
        }
        let mut primary_langs = BTreeSet::new();
        primary_langs.insert("cu".to_owned());
        let mut primary_tags = BTreeSet::new();
        primary_tags.insert("ocs-doublet".to_owned());
        primary_tags.insert("learned-register".to_owned());

        let mut merged = Vec::new();
        let mut seen_senses: BTreeSet<(Vec<String>, BTreeMap<String, usize>)> = BTreeSet::new();
        seen_senses.insert((vec![native_key.clone()], primary_sections.clone()));

        merged.push(CompiledSense {
            sections: primary_sections,
            glosses: vec![native.word.clone()],
            source_langs: primary_langs,
            english_lemmas: BTreeSet::new(),
            tags: primary_tags,
        });

        let existing_senses = definitions.get(i).cloned().unwrap_or_default();
        let native_senses = definitions.get(native_idx).cloned().unwrap_or_default();

        for sense in existing_senses.iter().chain(native_senses.iter()) {
            let Some(filtered) = filter_doublet_sense(sense, &head_key, &native_key, native.h)
            else {
                continue;
            };
            let key = (
                gloss_signature(&filtered.glosses),
                filtered.sections.clone(),
            );
            if seen_senses.insert(key) {
                merged.push(filtered);
            }
        }

        if let Some(slot) = definitions.get_mut(i) {
            *slot = merged;
        }
    }

    // Pass 2: if a `Layer1ProtoSlavic` entry still has no resolved senses and
    // points to an existing `Layer1OcsDoublet`, emit a clean link to its doublet.
    for (i, entry) in list.iter().enumerate() {
        if entry.provenance.layer != Layer::Layer1ProtoSlavic {
            continue;
        }
        if !definitions.get(i).is_some_and(Vec::is_empty) {
            continue;
        }
        let Some(doublet_word) = entry.provenance.ocs_doublet.as_deref() else {
            continue;
        };
        let doublet_lookup = citation_key(doublet_word);
        let doublet_idx = entry
            .provenance
            .source_etymon
            .as_deref()
            .and_then(|etymon| {
                doublet_by_etymon
                    .get(&(doublet_lookup.clone(), entry.pos.as_str(), etymon))
                    .map(|(_, idx)| *idx)
            })
            .or_else(|| {
                doublet_by_word
                    .get(&(doublet_lookup, entry.pos.as_str()))
                    .map(|(_, idx)| *idx)
            });
        let Some(doublet_idx) = doublet_idx else {
            continue;
        };
        let Some(doublet) = list.get(doublet_idx) else {
            continue;
        };
        let head_key = citation_key(&entry.word);
        let doublet_key = citation_key(&doublet.word);
        if doublet_idx == i || doublet_key == head_key {
            continue;
        }

        let mut sections = BTreeMap::new();
        if let Some(n) = doublet.h {
            sections.insert(doublet.word.clone(), n);
        }
        let mut source_langs = BTreeSet::new();
        source_langs.insert("cu".to_owned());
        let mut tags = BTreeSet::new();
        tags.insert("ocs-doublet".to_owned());

        if let Some(slot) = definitions.get_mut(i) {
            slot.push(CompiledSense {
                sections,
                glosses: vec![doublet.word.clone()],
                source_langs,
                english_lemmas: BTreeSet::new(),
                tags,
            });
        }
    }
}

/// A headword without its citation marks and capital.
fn citation_key(word: &str) -> String {
    word.trim_matches('\'').to_ascii_lowercase()
}

/// The consonants of a headword, one symbol each, with the differences that
/// only separate East Slavic spellings of one word folded away (`g`/`h`,
/// Belarusian `dz`).
fn skeleton(word: &str) -> String {
    citation_key(word)
        .replace("szcz", "S")
        .replace("cz", "C")
        .replace("sz", "S")
        .replace("zz", "Z")
        .replace("dz", "d")
        .replace('h', "g")
        .chars()
        .filter(|c| c.is_ascii_alphabetic() && !"aeiouyj".contains(*c))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Confidence, Provenance, SourceTier};

    fn glossed(mut e: CompiledEntry, gloss: &str) -> CompiledEntry {
        e.senses.push(CompiledSense {
            sections: BTreeMap::new(),
            glosses: vec![gloss.to_owned()],
            source_langs: BTreeSet::new(),
            english_lemmas: BTreeSet::new(),
            tags: BTreeSet::new(),
        });
        e
    }

    fn entry(
        word: &str,
        layer: Layer,
        root: Option<&str>,
        sources: &[(&str, &str)],
    ) -> CompiledEntry {
        let mut attested: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (lang, w) in sources {
            attested
                .entry((*lang).to_owned())
                .or_default()
                .push((*w).to_owned());
        }
        CompiledEntry {
            h: None,
            hidden_stem: None,
            word: word.to_owned(),
            pos: "noun".to_owned(),
            provenance: Provenance {
                layer,
                source_etymon: None,
                pie_root: None,
                pbs_etymon: None,
                derivation_steps: Vec::new(),
                attested_sources: attested,
                reflexes: BTreeMap::new(),
                tier: SourceTier::Primary,
                confidence: Confidence::ExactSoundLaw,
                english_origin: None,
                doublet_of: None,
                ocs_doublet: None,
            },
            senses: Vec::new(),
            synonyms: Vec::new(),
            syllables: Vec::new(),
            forms: Vec::new(),
            word_family_root: root.map(str::to_owned),
            origin: None,
            derived_words: BTreeSet::new(),
        }
    }

    fn glosses(
        evidence: &TranslationEvidence,
        entries: &BTreeMap<(String, String), CompiledEntry>,
        word: &str,
    ) -> Vec<String> {
        let at = entries
            .keys()
            .position(|(w, _)| w == word)
            .unwrap_or_else(|| panic!("{word} missing"));
        evidence.define_all(entries).senses[at]
            .iter()
            .flat_map(|s| s.glosses.clone())
            .collect()
    }

    #[test]
    fn a_word_is_defined_by_its_east_slavic_equivalents_in_the_same_sense() {
        let l1 = Layer::Layer1ProtoSlavic;
        let l5 = Layer::Layer5FallbackOrtho;
        let entries: BTreeMap<(String, String), CompiledEntry> = [
            entry("gvozdj", l1, None, &[("ru", "гвоздь"), ("pl", "gwóźdź")]),
            entry("cvjah", l5, None, &[("uk", "цвях")]),
            entry("nogotj", l1, None, &[("ru", "ноготь"), ("uk", "ніготь")]),
            entry("klin", l1, None, &[("sh", "klin"), ("ru", "клин")]),
            entry(
                "ljes",
                l1,
                None,
                &[("ru", "лес"), ("uk", "ліс"), ("pl", "las")],
            ),
            entry("gvozd", l1, None, &[("cs", "hvozd"), ("sh", "gvozd")]),
            entry("voda", l1, None, &[("ru", "вода"), ("be", "вада")]),
            entry("vada", l5, None, &[("be", "вада")]),
            entry("golova", l1, None, &[("ru", "голова"), ("uk", "голова")]),
            entry("golovka", l5, Some("golova"), &[("ru", "головка")]),
            entry("baszka", l5, None, &[("ru", "башка")]),
            entry("okno", l1, None, &[("ru", "окно"), ("uk", "вікно")]),
            glossed(
                entry("okoszko", l5, None, &[("ru", "окошко")]),
                "diminutive of окно́ (oknó): small window",
            ),
        ]
        .into_iter()
        .map(|e| ((e.word.clone(), e.pos.clone()), e))
        .collect();

        let mut ev = TranslationEvidence::default();
        for (label, lang, word) in [
            ("spike-shaped metal fastener", "ru", "гво́здь"),
            ("spike-shaped metal fastener", "pl", "gwóźdź"),
            ("spike-shaped metal fastener", "uk", "цвях"),
            ("spike-shaped metal fastener", "sh", "klin"),
            ("on fingers and toes", "ru", "но́готь"),
            ("on fingers and toes", "uk", "ніготь"),
        ] {
            ev.record("nail", "noun", label, lang, word);
        }
        for (lang, word) in [
            ("ru", "лес"),
            ("uk", "ліс"),
            ("pl", "las"),
            ("cs", "hvozd"),
            ("sh", "gvozd"),
        ] {
            ev.record("forest", "noun", "dense collection of trees", lang, word);
        }
        for (lang, word) in [("ru", "вода"), ("be", "вада")] {
            ev.record("water", "noun", "liquid", lang, word);
        }
        for (lang, word) in [
            ("ru", "голова"),
            ("uk", "голова"),
            ("ru", "головка"),
            ("ru", "башка"),
        ] {
            ev.record("head", "noun", "part of the body", lang, word);
        }

        for (lang, word) in [("ru", "окно"), ("uk", "вікно"), ("ru", "окошко")] {
            ev.record("window", "noun", "opening for light and air", lang, word);
        }

        // English words are rendered by the East Slavic word of their leading sense.
        let english = ev.define_all(&entries).english;
        let word = |en: &str| english.get(&(en.to_owned(), "noun".to_owned())).cloned();
        assert_eq!(word("nail").as_deref(), Some("gvozdj"));
        assert_eq!(word("forest").as_deref(), Some("ljes"));
        assert_eq!(word("head").as_deref(), Some("golova"));

        // Rule 6: a form the source dictionary calls a diminutive defines no base word.
        assert!(glosses(&ev, &entries, "okno").is_empty());
        assert_eq!(glosses(&ev, &entries, "okoszko"), ["okno"]);
        // Two senses of one English word stay apart; the Serbo-Croatian `klin` is no nail here.
        assert_eq!(glosses(&ev, &entries, "gvozdj"), ["cvjah"]);
        assert!(glosses(&ev, &entries, "nogotj").is_empty());
        // Rule 2: a word no East Slavic language uses in the sense defines nothing.
        assert!(glosses(&ev, &entries, "ljes").is_empty());
        // Rule 1: the Belarusian spelling of `voda` is `voda`.
        assert!(glosses(&ev, &entries, "voda").is_empty());
        // Rule 5: the diminutive does not define its base, but the base defines it.
        assert_eq!(glosses(&ev, &entries, "golova"), ["baszka"]);
        assert_eq!(glosses(&ev, &entries, "golovka"), ["golova, baszka"]);
    }

    #[test]
    fn abbreviations_and_unknown_languages_are_not_evidence() {
        let mut ev = TranslationEvidence::default();
        ev.record("Central African Republic", "noun", "country", "ru", "ЦАР");
        ev.record("November", "noun", "abbreviation of November", "be", "ліс");
        ev.record("house", "noun", "abode", "de", "Haus");
        assert!(ev.rows.is_empty());
    }

    #[test]
    fn ocs_doublet_inherits_native_partner_and_senses_without_self_definition() {
        let mut golova = entry(
            "golova",
            Layer::Layer1ProtoSlavic,
            None,
            &[("ru", "голова"), ("uk", "голова")],
        );
        golova.provenance.source_etymon = Some("*golvà".to_owned());
        golova.provenance.ocs_doublet = Some("glava".to_owned());

        let mut glava = entry("glava", Layer::Layer1OcsDoublet, None, &[("cu", "глава")]);
        glava.provenance.source_etymon = Some("*golvà".to_owned());
        glava.provenance.doublet_of = Some("golova".to_owned());

        let baszka = entry(
            "baszka",
            Layer::Layer5FallbackOrtho,
            None,
            &[("ru", "башка")],
        );

        let entries: BTreeMap<(String, String), CompiledEntry> = [golova, glava, baszka]
            .into_iter()
            .map(|e| ((e.word.clone(), e.pos.clone()), e))
            .collect();

        // English Wiktionary has East Slavic translations for `golova`/`baszka`,
        // but no OCS translation for `glava` (so `define()` yields empty for `glava`).
        let mut ev = TranslationEvidence::default();
        for (lang, word) in [("ru", "голова"), ("uk", "голова"), ("ru", "башка")] {
            ev.record("head", "noun", "part of the body", lang, word);
        }

        let defs = ev.define_all(&entries);
        let glava_idx = entries
            .keys()
            .position(|(w, _)| w == "glava")
            .unwrap_or_else(|| panic!("glava missing"));
        let glava_senses = &defs.senses[glava_idx];

        assert_eq!(
            glava_senses
                .iter()
                .flat_map(|s| s.glosses.iter().cloned())
                .collect::<Vec<_>>(),
            ["golova", "baszka"]
        );
        assert!(glava_senses[0].source_langs.contains("cu"));
        assert!(glava_senses[0].tags.contains("ocs-doublet"));
        assert!(glava_senses[0].tags.contains("learned-register"));
        assert!(
            glava_senses
                .iter()
                .flat_map(|s| s.glosses.iter())
                .flat_map(|g| g.split(','))
                .all(|tok| citation_key(tok.trim()) != "glava")
        );
    }

    #[test]
    fn ocs_doublet_filters_self_from_partner_senses_and_keeps_distinct_own_senses() {
        let mut golova = entry(
            "golova",
            Layer::Layer1ProtoSlavic,
            None,
            &[("ru", "голова"), ("uk", "голова")],
        );
        golova.provenance.source_etymon = Some("*golvà".to_owned());
        golova.provenance.ocs_doublet = Some("glava".to_owned());

        // `glava` is also attested in East Slavic here, so `golova` resolves to `glava, baszka`,
        // while `glava` also has its own distinct Wiktionary sense (`rozdjel`, "chapter").
        let mut glava = entry(
            "glava",
            Layer::Layer1OcsDoublet,
            None,
            &[("cu", "глава"), ("ru", "глава")],
        );
        glava.provenance.source_etymon = Some("*golvà".to_owned());
        glava.provenance.doublet_of = Some("golova".to_owned());

        let baszka = entry(
            "baszka",
            Layer::Layer5FallbackOrtho,
            None,
            &[("ru", "башка")],
        );
        let rozdjel = entry(
            "rozdjel",
            Layer::Layer5FallbackOrtho,
            None,
            &[("ru", "раздел")],
        );

        let entries: BTreeMap<(String, String), CompiledEntry> = [golova, glava, baszka, rozdjel]
            .into_iter()
            .map(|e| ((e.word.clone(), e.pos.clone()), e))
            .collect();

        let mut ev = TranslationEvidence::default();
        for (lang, word) in [
            ("ru", "голова"),
            ("uk", "голова"),
            ("ru", "глава"),
            ("ru", "башка"),
        ] {
            ev.record("head", "noun", "part of the body", lang, word);
        }
        for (lang, word) in [("ru", "глава"), ("ru", "раздел")] {
            ev.record("chapter", "noun", "section of a book", lang, word);
        }
        // Give `glava` two shared concepts with `rozdjel` so Rule 4 keeps `rozdjel`.
        for (lang, word) in [("ru", "глава"), ("ru", "раздел")] {
            ev.record("section", "noun", "part of a document", lang, word);
        }

        // Confirm `golova` itself resolved to `glava, baszka`, then verify `glava`
        // strips self-references while keeping its distinct Wiktionary sense.
        assert_eq!(glosses(&ev, &entries, "golova"), ["glava, baszka"]);
        let glava_glosses = glosses(&ev, &entries, "glava");
        assert_eq!(glava_glosses.first().map(String::as_str), Some("golova"));
        assert!(glava_glosses.iter().any(|g| g == "rozdjel"));
        assert!(glava_glosses.iter().any(|g| g == "baszka"));
        assert!(
            glava_glosses
                .iter()
                .flat_map(|g| g.split(','))
                .all(|tok| citation_key(tok.trim()) != "glava")
        );
    }

    #[test]
    fn ocs_doublet_preserves_homonymous_native_partner_sections() {
        let mut golova_1 = entry(
            "golova",
            Layer::Layer1ProtoSlavic,
            None,
            &[("ru", "голова"), ("uk", "голова")],
        );
        golova_1.h = Some(1);
        golova_1.provenance.source_etymon = Some("*golvà#1".to_owned());
        golova_1.senses.push(CompiledSense {
            sections: BTreeMap::new(),
            glosses: vec!["head".to_owned()],
            source_langs: BTreeSet::from(["sla-pro".to_owned()]),
            english_lemmas: BTreeSet::new(),
            tags: BTreeSet::new(),
        });

        let mut golova_2 = entry(
            "golova",
            Layer::Layer1ProtoSlavic,
            None,
            &[("ru", "голова")],
        );
        golova_2.h = Some(2);
        golova_2.provenance.source_etymon = Some("*golvà#2".to_owned());
        golova_2.provenance.ocs_doublet = Some("glava".to_owned());
        golova_2.senses.push(CompiledSense {
            sections: BTreeMap::new(),
            glosses: vec!["top".to_owned()],
            source_langs: BTreeSet::from(["sla-pro".to_owned()]),
            english_lemmas: BTreeSet::new(),
            tags: BTreeSet::new(),
        });

        let mut verh = entry("verh", Layer::Layer1ProtoSlavic, None, &[("ru", "верх")]);
        verh.h = Some(4);
        verh.provenance.source_etymon = Some("*vьrxъ".to_owned());

        let mut glava = entry("glava", Layer::Layer1OcsDoublet, None, &[("cu", "глава")]);
        glava.provenance.source_etymon = Some("*golvà#2".to_owned());
        glava.provenance.doublet_of = Some("golova".to_owned());

        let entries: BTreeMap<(String, String, String), CompiledEntry> =
            [golova_1, golova_2, verh, glava]
                .into_iter()
                .map(|e| {
                    let etym = e.provenance.source_etymon.clone().unwrap_or_default();
                    ((e.word.clone(), e.pos.clone(), etym), e)
                })
                .collect();

        let mut ev = TranslationEvidence::default();
        for (lang, word) in [("ru", "голова"), ("ru", "верх")] {
            ev.record("top", "noun", "highest part", lang, word);
        }

        let defs = ev.define_all(&entries);
        let glava_idx = entries
            .keys()
            .position(|(w, _, _)| w == "glava")
            .unwrap_or_else(|| panic!("glava missing"));
        let glava_senses = &defs.senses[glava_idx];

        assert_eq!(glava_senses.len(), 2);
        assert_eq!(glava_senses[0].glosses, ["golova"]);
        assert_eq!(glava_senses[0].sections.get("golova"), Some(&2));
        assert_eq!(glava_senses[1].glosses, ["verh"]);
        assert_eq!(glava_senses[1].sections.get("verh"), Some(&4));
    }

    #[test]
    fn proto_slavic_without_wiktionary_equivalents_links_to_ocs_doublet() {
        let mut vorog = entry("vorog", Layer::Layer1ProtoSlavic, None, &[("ru", "ворог")]);
        vorog.provenance.source_etymon = Some("*vorgъ".to_owned());
        vorog.provenance.ocs_doublet = Some("vrag".to_owned());

        let mut vrag = entry("vrag", Layer::Layer1OcsDoublet, None, &[("cu", "врагъ")]);
        vrag.h = Some(2);
        vrag.provenance.source_etymon = Some("*vorgъ".to_owned());
        vrag.provenance.doublet_of = Some("vorog".to_owned());

        let mut self_ref = entry("bereg", Layer::Layer1ProtoSlavic, None, &[("ru", "берег")]);
        self_ref.provenance.ocs_doublet = Some("bereg".to_owned());

        let entries: BTreeMap<(String, String), CompiledEntry> = [vorog, vrag, self_ref]
            .into_iter()
            .map(|e| ((e.word.clone(), e.pos.clone()), e))
            .collect();

        let mut ev = TranslationEvidence::default();
        ev.record("enemy", "noun", "hostile person", "ru", "ворог");

        let defs = ev.define_all(&entries);
        let vorog_idx = entries
            .keys()
            .position(|(w, _)| w == "vorog")
            .unwrap_or_else(|| panic!("vorog missing"));
        let vrag_idx = entries
            .keys()
            .position(|(w, _)| w == "vrag")
            .unwrap_or_else(|| panic!("vrag missing"));
        let bereg_idx = entries
            .keys()
            .position(|(w, _)| w == "bereg")
            .unwrap_or_else(|| panic!("bereg missing"));

        assert_eq!(defs.senses[vorog_idx].len(), 1);
        assert_eq!(defs.senses[vorog_idx][0].glosses, ["vrag"]);
        assert_eq!(defs.senses[vorog_idx][0].sections.get("vrag"), Some(&2));
        assert!(defs.senses[vorog_idx][0].tags.contains("ocs-doublet"));

        assert_eq!(defs.senses[vrag_idx].len(), 1);
        assert_eq!(defs.senses[vrag_idx][0].glosses, ["vorog"]);
        assert!(defs.senses[bereg_idx].is_empty());
    }

    #[test]
    fn shared_glosses_matches_reversed_pairs_and_blocks_diminutives() {
        let mut lis = entry("ljes", Layer::Layer1ProtoSlavic, None, &[("ru", "лес")]);
        lis.senses.push(CompiledSense {
            sections: BTreeMap::new(),
            glosses: vec!["woods, forest".to_owned()],
            source_langs: BTreeSet::from(["sla-pro".to_owned()]),
            english_lemmas: BTreeSet::new(),
            tags: BTreeSet::new(),
        });

        let mut bor = entry("bor", Layer::Layer1ProtoSlavic, None, &[("ru", "бор")]);
        bor.senses.push(CompiledSense {
            sections: BTreeMap::new(),
            glosses: vec!["forest, woods".to_owned()],
            source_langs: BTreeSet::from(["ru".to_owned()]),
            english_lemmas: BTreeSet::new(),
            tags: BTreeSet::new(),
        });

        // Higher attestation rank than `bor`, but marked diminutive so Rule 6 must reject it.
        let mut lisok = entry(
            "ljesok",
            Layer::Layer1ProtoSlavic,
            None,
            &[("ru", "лесок"), ("uk", "лісок"), ("be", "лясок")],
        );
        lisok.senses.push(CompiledSense {
            sections: BTreeMap::new(),
            glosses: vec!["diminutive of лес".to_owned()],
            source_langs: BTreeSet::from(["ru".to_owned()]),
            english_lemmas: BTreeSet::new(),
            tags: BTreeSet::new(),
        });
        lisok.senses.push(CompiledSense {
            sections: BTreeMap::new(),
            glosses: vec!["forest, woods".to_owned()],
            source_langs: BTreeSet::from(["ru".to_owned()]),
            english_lemmas: BTreeSet::new(),
            tags: BTreeSet::new(),
        });

        let entries: BTreeMap<(String, String), CompiledEntry> = [lis, bor, lisok]
            .into_iter()
            .map(|e| ((e.word.clone(), e.pos.clone()), e))
            .collect();

        let ev = TranslationEvidence::default();
        assert_eq!(glosses(&ev, &entries, "ljes"), ["bor"]);
    }
}
