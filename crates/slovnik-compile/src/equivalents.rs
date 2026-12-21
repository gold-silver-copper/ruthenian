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
//!    does not define `lis`.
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

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::model::{CompiledEntry, CompiledSense, EntryRankKey, Layer};
use crate::ortho::normalize_lookup_key;

/// The Slavic languages whose translations are read, East Slavic first.
const LANGS: [&str; 9] = ["ru", "uk", "be", "orv", "pl", "cu", "cs", "sh", "bg"];
/// Bits of `LANGS` that are East Slavic.
const EAST_SLAVIC: u16 = 0b1111;

const MAX_SENSES: usize = 4;
const MAX_EQUIVALENTS_PER_SENSE: usize = 3;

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
        shared_glosses(&list, &mut senses);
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
                if words.len() == MAX_EQUIVALENTS_PER_SENSE {
                    break;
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
            if senses.len() == MAX_SENSES {
                break;
            }
        }
        senses
    }
}

// If every East Slavic translation resolves to the same inherited word,
// look for a second lemma independently glossed by the same *pair* of
// equivalents in one donor sense. A single polysemous gloss is insufficient.
fn shared_glosses(list: &[&CompiledEntry], definitions: &mut [Vec<CompiledSense>]) {
    let mut index = BTreeMap::new();
    for (i, entry) in list.iter().enumerate() {
        for sense in &entry.senses {
            if !sense
                .source_langs
                .iter()
                .any(|l| lang_bit(l).is_some_and(|b| b & EAST_SLAVIC != 0))
            {
                continue;
            }
            for gloss in &sense.glosses {
                if !gloss.contains(',') {
                    continue;
                }
                let alts = slovnik_ling::gloss_alternatives(gloss);
                if let [a, b, ..] = alts.as_slice()
                    && a != b
                {
                    index
                        .entry((&entry.pos, a.clone(), b.clone()))
                        .or_insert_with(Vec::new)
                        .push((i, sense));
                }
            }
        }
    }
    for group in index.values() {
        for &(head, own) in group {
            let Some(entry) = list.get(head) else {
                continue;
            };
            let Some(slot) = definitions.get_mut(head) else {
                continue;
            };
            if !slot.is_empty() || entry.provenance.layer != Layer::Layer1ProtoSlavic {
                continue;
            }
            let best = group
                .iter()
                .filter_map(|(i, _)| list.get(*i))
                .filter(|e| skeleton(&e.word) != skeleton(&entry.word) && !e.word.contains(' '))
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
                "lis",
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
        assert_eq!(word("forest").as_deref(), Some("lis"));
        assert_eq!(word("head").as_deref(), Some("golova"));

        // Rule 6: a form the source dictionary calls a diminutive defines no base word.
        assert!(glosses(&ev, &entries, "okno").is_empty());
        assert_eq!(glosses(&ev, &entries, "okoszko"), ["okno"]);
        // Two senses of one English word stay apart; the Serbo-Croatian `klin` is no nail here.
        assert_eq!(glosses(&ev, &entries, "gvozdj"), ["cvjah"]);
        assert!(glosses(&ev, &entries, "nogotj").is_empty());
        // Rule 2: a word no East Slavic language uses in the sense defines nothing.
        assert!(glosses(&ev, &entries, "lis").is_empty());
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
}
