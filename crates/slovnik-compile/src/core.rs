//! Jadro jazyka: ponjatija, bjez ktoryh nje obojdet sja nikto.
//!
//! Spisok nikto nje pisal. Ponjatije jest odin smysl anglijskogo slovogo s
//! pjerjevodami na slavjanskije jazyki. Jego mjesto dajut tri svidjetjeli:
//!
//! 1. **nasljedovanije**: v skoljkih jazykah jego slovo jest praslavjanskoje;
//! 2. **korjenj**: jak blizko glavnoje slovo stoit k svojemu korjenju, a mezz
//!    ravnymi, skoljko slov dal korjenj (`dym` pjerjed `zadymljenije`);
//! 3. **tjeksty**: jak czasto jego slova stojat v Biblijah i v primjerah slovarjev.
//!
//! Kazzdyj svidjetjelj dajet porjadok, a jadro jest srjednij porjadok trjoh:
//! tak nje trjeba vybiratj vjesov. Mezz ponjatijami s odnim glavnym slovom
//! ostajet pjervoje.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::CompileError;
use crate::equivalents::TranslationEvidence;
use crate::families::Etymology;
use crate::model::{CompiledEntry, EntryKey};
use crate::origin::{DUMPS, Kind, PSL, PathStep, Rel, SLAVIC};
use crate::ortho::normalize_lookup_key;

/// Skoljko ponjatij jest jadro.
pub const SIZE: usize = 1000;
/// Stihi odnogo otryvka.
const PASSAGE: usize = 8;

#[derive(Debug, Default, Deserialize)]
struct Example {
    #[serde(default)]
    text: String,
}

#[derive(Debug, Default, Deserialize)]
struct Sense {
    #[serde(default)]
    examples: Vec<Example>,
}

#[derive(Debug, Default, Deserialize)]
struct Form {
    #[serde(default)]
    form: String,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct Page {
    #[serde(default)]
    word: String,
    #[serde(default)]
    pos: String,
    #[serde(default)]
    forms: Vec<Form>,
    #[serde(default)]
    senses: Vec<Sense>,
}

/// Slova odnogo jazyka v tjekstah.
#[derive(Default)]
struct Texts {
    /// Forma -> glavnyje slova, ktorym ona mozzet prinadlezzatj.
    lemmas: HashMap<String, Vec<String>>,
    counts: HashMap<String, f64>,
    total: f64,
}

fn tokens(lang: &str, text: &str) -> Vec<String> {
    let plain = normalize_lookup_key(lang, text);
    plain
        .split(|c: char| !c.is_alphabetic() && c != '\'')
        .map(|w| w.trim_matches('\''))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

impl Texts {
    fn read(dumps: &Path, lang: &str, bible: Option<&Path>) -> Result<Self, CompileError> {
        let mut out = Self::default();
        let Some((_, file)) = DUMPS.iter().find(|(code, _)| *code == lang) else {
            return Ok(out);
        };
        let path = dumps.join(file);
        if !path.exists() {
            return Ok(out);
        }
        let io = |source| CompileError::Io {
            path: path.display().to_string(),
            source,
        };
        let mut words: Vec<String> = Vec::new();
        let mut heads: BTreeSet<String> = BTreeSet::new();
        for line in BufReader::with_capacity(1 << 20, File::open(&path).map_err(io)?).lines() {
            let Ok(page) = serde_json::from_str::<Page>(&line.map_err(io)?) else {
                continue;
            };
            let head = normalize_lookup_key(lang, &page.word);
            // Imena nje sut leksika.
            if page.pos == "name" || head.contains(' ') {
                continue;
            }
            for form in &page.forms {
                if form.tags.iter().any(|t| {
                    matches!(
                        t.as_str(),
                        "romanization" | "table-tags" | "inflection-template" | "class"
                    )
                }) {
                    continue;
                }
                let form = normalize_lookup_key(lang, &form.form);
                if form != head && !form.contains(' ') && !form.is_empty() {
                    let known = out.lemmas.entry(form).or_default();
                    if known.len() < 6 && !known.contains(&head) {
                        known.push(head.clone());
                    }
                }
            }
            for example in page.senses.iter().flat_map(|s| &s.examples) {
                words.extend(tokens(lang, &example.text));
            }
            heads.insert(head);
        }
        // Glavnoje slovo jest i svoja forma.
        for head in heads {
            let known = out.lemmas.entry(head.clone()).or_default();
            if !known.contains(&head) {
                known.insert(0, head);
            }
        }
        if let Some(bible) = bible.filter(|p| p.exists()) {
            let text = std::fs::read_to_string(bible).map_err(|source| CompileError::Io {
                path: bible.display().to_string(),
                source,
            })?;
            for line in text.lines().filter(|l| !l.starts_with('=')) {
                words.extend(tokens(lang, line));
            }
        }
        for word in words {
            let Some(lemmas) = out.lemmas.get(&word) else {
                continue;
            };
            let share = 1.0 / f64::from(u32::try_from(lemmas.len()).unwrap_or(1));
            out.total += 1.0;
            for lemma in lemmas {
                *out.counts.entry(lemma.clone()).or_default() += share;
            }
        }
        Ok(out)
    }

    /// Skoljko raz na million slov, po desjaticznoj stupjeni.
    fn weight(&self, word: &str) -> f64 {
        let n = self.counts.get(word).copied().unwrap_or(0.0);
        ((n + 0.1) * 1e6 / self.total.max(1.0)).log10().max(0.0)
    }
}

/// Odno ponjatije so vsjemi svojimi slovami.
#[derive(Debug, Clone)]
pub struct CoreConcept {
    pub english: String,
    pub label: String,
    /// Drugije anglijskije imena togo zze glavnogo slovogo: `tongue` pri `language`.
    pub also: Vec<String>,
    pub pos: String,
    /// Slova ot najlucszje zasvjedjetjeljstvovanogo i czislo jih jazykov.
    pub words: Vec<(EntryKey, u32)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CoreVerse {
    pub r: String,
    pub t: String,
}

#[derive(Debug, Clone, Default)]
pub struct Core {
    pub concepts: Vec<CoreConcept>,
    pub text: Vec<CoreVerse>,
    /// Dolja slov otryvka, ktoraja prinadlezzit jadru, v procentah.
    pub covered: u32,
}

struct Candidate {
    concept: CoreConcept,
    inherited: u32,
    /// Szagi slovotvorenijego ot korjenjego do glavnogo slovogo.
    steps: usize,
    family: usize,
    texts: f64,
}

/// Skoljko raz slovo bylo postrojeno posle praslavjanskogo. `*velikъ` jest iz
/// `*velь`, no `velik` nasljedovan cjelym i dlja nas jest prostoje slovo.
fn built(path: &[PathStep]) -> usize {
    path.iter()
        .take_while(|s| s.lang != PSL)
        .filter(|s| s.rel == Rel::Built)
        .count()
}

/// Czastica, sojuz, prjedlog, mjestoimjenije: gramatika, a nje slovarj.
fn grammatical(pos: &str) -> bool {
    matches!(pos, "prep" | "conj" | "particle" | "pron" | "other")
}

pub fn build(
    dumps: &Path,
    bibles: &Path,
    evidence: &TranslationEvidence,
    entries: &BTreeMap<EntryKey, CompiledEntry>,
    etymology: &Etymology<'_>,
) -> Result<Core, CompileError> {
    let texts: BTreeMap<&str, Texts> = SLAVIC
        .par_iter()
        .map(|lang| {
            let bible = match *lang {
                "ru" => Some(bibles.join("biblija_ru.txt")),
                "uk" => Some(bibles.join("biblija_ukr.txt")),
                _ => None,
            };
            Ok((*lang, Texts::read(dumps, lang, bible.as_deref())?))
        })
        .collect::<Result<_, CompileError>>()?;

    let mut by_source: HashMap<(&str, String), Vec<&EntryKey>> = HashMap::new();
    let mut families: HashMap<&str, usize> = HashMap::new();
    for (key, entry) in entries {
        for (lang, words) in &entry.provenance.attested_sources {
            if !SLAVIC.contains(&lang.as_str()) {
                continue;
            }
            for word in words {
                by_source
                    .entry((lang, normalize_lookup_key(lang, word)))
                    .or_default()
                    .push(key);
            }
        }
        if let Some(o) = entry.origin.as_ref().filter(|o| o.known_root()) {
            for o in &o.origins {
                *families.entry(&o.root).or_default() += 1;
            }
        }
    }

    // Jedino czto znaczit slovo istocznikogo, kogda jego napisanije jest
    // dvusmyslno: statja s takim zze korjenjem, jak u samoj stranicy.
    let pick = |lang: &str, word: &str, pos: &str, english: &str| -> Option<&EntryKey> {
        let found: Vec<&EntryKey> = by_source
            .get(&(lang, word.to_owned()))?
            .iter()
            .copied()
            .filter(|k| k.1 == pos)
            .collect();
        let roots = etymology.roots(lang, word, pos);
        let fits: Vec<&EntryKey> = found
            .into_iter()
            .filter(|k| {
                let own = entries.get(*k).and_then(|e| e.origin.as_ref());
                roots.is_empty()
                    || own.is_none_or(|o| {
                        !o.known_root() || o.origins.iter().any(|o| roots.contains(&o.root))
                    })
            })
            .collect();
        if fits.len() < 2 {
            return fits.first().copied();
        }
        fits.into_iter()
            .filter_map(|k| {
                let e = entries.get(k)?;
                let n = e.gloss_support(english);
                (n > 0).then_some((n, std::cmp::Reverse(e.rank_key()), k))
            })
            .max()
            .map(|(_, _, k)| k)
    };

    let mut candidates: Vec<Candidate> = evidence
        .by_concept()
        .into_par_iter()
        .filter(|(c, rows)| {
            !grammatical(c.1) && !c.0.contains(' ') && {
                let langs: BTreeSet<&str> = rows.iter().map(|(l, _)| *l).collect();
                langs.len() >= 5
            }
        })
        .filter_map(|((english, pos, label), rows)| {
            let mut words: BTreeMap<&EntryKey, BTreeSet<&str>> = BTreeMap::new();
            let mut best: BTreeMap<&str, f64> = BTreeMap::new();
            let mut native: BTreeSet<&str> = BTreeSet::new();
            for (lang, word) in rows {
                let Some(key) = pick(lang, word, pos, english) else {
                    continue;
                };
                words.entry(key).or_default().insert(lang);
                let weight = texts.get(lang).map_or(0.0, |t| t.weight(word));
                let slot = best.entry(lang).or_default();
                *slot = slot.max(weight);
                let kind = entries
                    .get(key)
                    .and_then(|e| e.origin.as_ref())
                    .map(|o| o.kind);
                if kind == Some(Kind::Inherited) {
                    native.insert(lang);
                }
            }
            let mut words: Vec<(&EntryKey, u32)> = words
                .into_iter()
                .map(|(k, langs)| (k, u32::try_from(langs.len()).unwrap_or(0)))
                .collect();
            words.sort_by_key(|(k, n)| {
                (
                    std::cmp::Reverse(*n),
                    entries.get(*k).map(CompiledEntry::rank_key),
                )
            });
            let (head, _) = words.first()?;
            let origins = &entries.get(*head)?.origin.as_ref()?.origins;
            // Slozzenoje slovo stoit dalje na kazzduju lisznjuju czastj.
            let steps = origins
                .first()
                .map_or(usize::from(u8::MAX), |o| built(&o.path) + origins.len() - 1);
            let family = origins
                .first()
                .and_then(|o| families.get(o.root.as_str()))
                .copied()
                .unwrap_or(0);
            // Srjednij jazyk, cztoby odna czastaja omonimnaja forma nje reszala.
            let mut weights: Vec<f64> = best.into_values().collect();
            weights.sort_by(f64::total_cmp);
            let median = weights.get(weights.len() / 2).copied().unwrap_or(0.0);
            Some(Candidate {
                inherited: u32::try_from(native.len()).unwrap_or(0),
                steps,
                family,
                texts: median,
                concept: CoreConcept {
                    english: english.to_owned(),
                    label: label.to_owned(),
                    also: Vec::new(),
                    pos: pos.to_owned(),
                    words: words.into_iter().map(|(k, n)| (k.clone(), n)).collect(),
                },
            })
        })
        .collect();

    // Srjednij porjadok po trjom svidjetjeljam.
    let place = |value: &dyn Fn(&Candidate) -> f64| -> Vec<f64> {
        let mut order: Vec<usize> = (0..candidates.len()).collect();
        let of = |i: usize| candidates.get(i).map_or(0.0, value);
        order.sort_by(|a, b| of(*b).total_cmp(&of(*a)));
        let mut places = vec![0.0; candidates.len()];
        let mut at = 0.0;
        let mut last = f64::NAN;
        for (n, i) in order.into_iter().enumerate() {
            // Ravnyje stojat na odnom mjestje.
            if of(i).total_cmp(&last).is_ne() {
                at = f64::from(u32::try_from(n).unwrap_or(u32::MAX));
                last = of(i);
            }
            if let Some(slot) = places.get_mut(i) {
                *slot = at;
            }
        }
        places
    };
    let inherited = place(&|c| f64::from(c.inherited));
    let near = place(&|c| {
        let number = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
        number(c.family) - number(c.steps) * 1e6
    });
    let in_texts = place(&|c| c.texts);
    let mut order: Vec<(f64, usize)> = inherited
        .iter()
        .zip(&near)
        .zip(&in_texts)
        .enumerate()
        .map(|(i, ((a, b), c))| (a + b + c, i))
        .collect();
    order.sort_by(|a, b| {
        a.0.total_cmp(&b.0).then_with(|| {
            let name = |i: usize| {
                candidates
                    .get(i)
                    .map(|c| (&c.concept.english, &c.concept.label))
            };
            name(a.1).cmp(&name(b.1))
        })
    });

    let mut heads: BTreeMap<EntryKey, usize> = BTreeMap::new();
    let mut names: BTreeSet<(String, String)> = BTreeSet::new();
    let mut concepts: Vec<CoreConcept> = Vec::new();
    for (_, i) in order {
        let Some(c) = candidates.get_mut(i) else {
            continue;
        };
        let Some((head, _)) = c.concept.words.first() else {
            continue;
        };
        let name = (c.concept.english.to_lowercase(), c.concept.pos.clone());
        if names.contains(&name) {
            continue;
        }
        if let Some(first) = heads.get(head).and_then(|&at| concepts.get_mut(at)) {
            first.also.push(c.concept.english.clone());
            names.insert(name);
            continue;
        }
        heads.insert(head.clone(), concepts.len());
        names.insert(name);
        concepts.push(c.concept.clone());
        if concepts.len() == SIZE {
            break;
        }
    }
    let (text, covered) = passage(bibles, texts.get("ru"), &concepts, &by_source);
    Ok(Core {
        concepts,
        text,
        covered,
    })
}

/// Otryvok, czji slova najbolje prinadlezzat jadru.
fn passage(
    bibles: &Path,
    russian: Option<&Texts>,
    concepts: &[CoreConcept],
    by_source: &HashMap<(&str, String), Vec<&EntryKey>>,
) -> (Vec<CoreVerse>, u32) {
    let (Some(russian), Ok(text)) = (
        russian,
        std::fs::read_to_string(bibles.join("biblija_ru.txt")),
    ) else {
        return (Vec::new(), 0);
    };
    let core: BTreeSet<&EntryKey> = concepts
        .iter()
        .flat_map(|c| c.words.iter().map(|(k, _)| k))
        .collect();
    let known = |word: &str| -> bool {
        russian.lemmas.get(word).is_some_and(|lemmas| {
            lemmas.iter().any(|lemma| {
                by_source
                    .get(&("ru", lemma.clone()))
                    .is_some_and(|keys| keys.iter().any(|k| core.contains(k) || grammatical(&k.1)))
            })
        })
    };
    let verses = crate::stations::bible_verses(&text);
    let counted: Vec<(usize, usize)> = verses
        .par_iter()
        .map(|(_, _, body)| {
            let words = tokens("ru", body);
            (words.iter().filter(|w| known(w)).count(), words.len())
        })
        .collect();
    let mut best: Option<((usize, usize), usize)> = None;
    for start in 0..verses.len().saturating_sub(PASSAGE) {
        let chapter = |i: usize| verses.get(i).map(|v| &v.0);
        if chapter(start) != chapter(start + PASSAGE - 1) {
            continue;
        }
        let window = counted.get(start..start + PASSAGE).unwrap_or(&[]);
        let hit: usize = window.iter().map(|w| w.0).sum();
        let all: usize = window.iter().map(|w| w.1).sum();
        // Otryvok, a nje odni korotkije vozglasy.
        if all < PASSAGE * 12 {
            continue;
        }
        if best.is_none_or(|((h, a), _)| hit * a > h * all) {
            best = Some(((hit, all), start));
        }
    }
    let Some(((hit, all), start)) = best else {
        return (Vec::new(), 0);
    };
    let text = verses
        .iter()
        .skip(start)
        .take(PASSAGE)
        .map(|(chapter, n, body)| CoreVerse {
            r: format!("{chapter}:{n}"),
            t: body.clone(),
        })
        .collect();
    (text, u32::try_from(hit * 100 / all.max(1)).unwrap_or(0))
}

#[derive(Serialize)]
struct Row<'a> {
    /// Slova: `[slovo, nomjer statji, czislo jazykov]`.
    w: Vec<(&'a str, Option<usize>, u32)>,
    p: &'a str,
    e: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    g: &'a str,
    /// Drugije ponjatija s tjem zze glavnym slovom.
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    a: &'a [String],
}

#[derive(Serialize)]
struct Station<'a> {
    concepts: Vec<Row<'a>>,
    text: Vec<CoreVerse>,
    covered: u32,
}

/// Piszet `stations/core.json`.
pub fn emit_core(
    site_data: &Path,
    core: &Core,
    entries: &BTreeMap<EntryKey, CompiledEntry>,
    verse: impl Fn(&str) -> String,
) -> Result<(), CompileError> {
    let concepts = core
        .concepts
        .iter()
        .map(|c| Row {
            w: c.words
                .iter()
                .filter_map(|(k, n)| entries.get(k).map(|e| (e.word.as_str(), e.h, *n)))
                .collect(),
            p: &c.pos,
            e: &c.english,
            g: &c.label,
            a: &c.also,
        })
        .collect();
    let station = Station {
        concepts,
        text: core
            .text
            .iter()
            .map(|v| CoreVerse {
                r: v.r.clone(),
                t: verse(&v.t),
            })
            .collect(),
        covered: core.covered,
    };
    crate::emit::write_json_compact(&site_data.join("stations").join("core.json"), &station)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_inherited_whole_is_simple() {
        let step = |rel, lang: &str| PathStep {
            rel,
            lang: lang.to_owned(),
            form: "x".to_owned(),
            affixes: Vec::new(),
        };
        // великий < *velikъ < *velь
        let big = [
            step(Rel::Variant, "ru"),
            step(Rel::Inherited, PSL),
            step(Rel::Built, PSL),
        ];
        assert_eq!(built(&big), 0);
        // задымление < задымить < дым < *dymъ
        let smoke = [
            step(Rel::Variant, "ru"),
            step(Rel::Built, "ru"),
            step(Rel::Built, "ru"),
            step(Rel::Inherited, PSL),
        ];
        assert_eq!(built(&smoke), 2);
    }
}
