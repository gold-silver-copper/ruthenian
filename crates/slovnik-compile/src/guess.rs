//! Korjenj slovogo, ktorogo istocznik nje objasnjajet.
//!
//! Pravila zdjes nikto nje pisal rukoju: jih dajut objasnjenyje slova. Kazzdaja
//! para «slovo, jego osnova» pokazujet, jak jazyk stroit slova (`книжный` iz
//! `книга`: `-жный` vmjesto `-га`), i kazzdoje takoje pravilo provjerjajet sja na
//! vsjeh slovah s izvjestnym korjenjem. Dolja vjernyh otvjetov jest jego vjes.
//! Tak samo vjesjat sja drugije svidjetjeli:
//!
//! - slovo sestrinskogo jazykogo ili praslavjanskoje slovo s tjemi zze
//!   soglasnymi i smyslom;
//! - mjezzdunarodnoje slovo, ktoroje zvuczit jak svoj anglijskij pjerjevod.
//!
//! Otvjet nizzej poroga nje jest etimologija: on idet v spisok somnjenijev.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Write as _;
use std::path::Path;

use rayon::prelude::*;
use serde::Serialize;

use crate::CompileError;
use crate::origin::{Graph, Kind, Origin, PIE, PSL, PathStep, Rel, SLAVIC};
use crate::ortho::lemma_ortho;

/// Pravilo, vidjenoje rjezze, nje jest pravilo.
const SEEN: u32 = 3;
/// Otvjet s takoju vjerojatnostju jest etimologija, nizzej jest somnjenije.
pub const ACCEPT: f64 = 0.85;
pub const DOUBT: f64 = 0.4;
const ROUNDS: usize = 3;
/// Jazyki, czji slova objasnjajut drug druga.
pub const WORDS: &[&str] = &["ru", "uk", "be", "pl", "cu", "orv", "cs", "sh", "bg", PSL];
const ENOUGH: u32 = 8;
/// Dolja slov, czej korjenj nje znajet nikto iz izvjestnyh: jih svidjetjeli
/// vsje jesut lozznyje, i vjerojatnostj musit sje pomnitj.
const STRANGERS: f64 = 0.25;

/// Czto pravilo smjenjajet: slovo `do + X + noju` ot osnovy `X + ga`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Shape {
    prefix: String,
    suffix: String,
    base_prefix: String,
    base_suffix: String,
    pos: String,
    base_pos: String,
}

#[derive(Debug, Clone, Copy, Default)]
struct Tally {
    right: u32,
    tried: u32,
}

/// Prodolzzajet put do korjenjego `next`. Jesli `next` prohodit czerez poslednij
/// szag, dalje idet jego put. Inacze pomagajet rodstvennoje slovo, no toljko
/// starszimi szagami: iz prajazyka put nje idet v mladszij jazyk.
fn prolong(origin: &mut Origin, next: &Origin) -> bool {
    let same = |a: &PathStep, b: &PathStep| {
        a.lang == b.lang
            && crate::origin::title_key(&a.lang, &a.form)
                == crate::origin::title_key(&b.lang, &b.form)
    };
    let Some(last) = origin.path.last().cloned() else {
        return false;
    };
    let joint = next.path.iter().rposition(|s| same(s, &last));
    let age = crate::origin::age(&last.lang);
    let mut added: Vec<PathStep> = match joint {
        Some(at) => next.path.iter().skip(at + 1).cloned().collect(),
        None => next
            .path
            .iter()
            .skip(1)
            .skip_while(|s| crate::origin::age(&s.lang) > age)
            .cloned()
            .collect(),
    };
    if joint.is_none()
        && let Some(first) = added.first_mut()
    {
        first.rel = Rel::Cognate;
    }
    added.retain(|s| !origin.path.iter().any(|o| same(o, s)));
    let rooted =
        origin.path.iter().chain(&added).any(|s| {
            next.root == format!("{}:{}", s.lang, crate::origin::title_key(&s.lang, &s.form))
        });
    if !rooted {
        return false;
    }
    origin.path.extend(added);
    origin.root.clone_from(&next.root);
    origin.deep.extend(next.deep.iter().cloned());
    true
}

/// Put, ktoryj uzze doszjol do praindoeuropskogo, dalje nje idet.
fn whole(origin: &Origin) -> bool {
    origin.path.iter().any(|s| s.lang == PIE)
}

impl Tally {
    fn add(&mut self, right: bool) {
        self.tried += 1;
        self.right += u32::from(right);
    }

    /// Odin udacznyj sluczaj jeszcze nje dokazyvajet pravilogo.
    fn weight(self) -> f64 {
        f64::from(self.right) / (f64::from(self.tried) + 1.0)
    }
}

/// Czto svjazujet slovo so svidjetjeljem.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Clue {
    /// Pravilo slovotvorenijego, obszczij smysl i dolgota osnovy.
    Formation(usize, Option<bool>, Option<usize>),
    /// Sestrinskoje slovo: razlicije zapisi, smysl, klas, dolgota, prajazyk.
    Sister(usize, bool, bool, usize, bool),
    /// Mjezzdunarodnoje slovo: razlicije kostjaka, jego dolgota, bukva v bukvu.
    Loan(usize, usize, bool),
}

impl Clue {
    fn name(&self) -> &'static str {
        match self {
            Self::Formation(..) => "formation",
            Self::Sister(..) => "sister",
            Self::Loan(..) => "loan",
        }
    }
}

struct Word {
    page: usize,
    lang: &'static str,
    word: String,
    pos: String,
    /// Slovo zakonami rusinskogo pisjma i jego soglasnyj kostjak.
    spelled: String,
    bones: String,
    senses: BTreeSet<String>,
}

/// Najdjenyj korjenj slovogo bjez istocznikogo.
#[derive(Debug, Clone)]
pub struct Answer {
    pub origins: Vec<Origin>,
    pub weight: f64,
    pub clue: &'static str,
    /// Pravilo, po ktoromu najdjen korjenj, i jak czasto ono vjerno.
    pub law: String,
}

#[derive(Clone)]
struct Known {
    origins: Vec<Origin>,
    weight: f64,
    clue: &'static str,
    law: String,
}

impl Known {
    fn root(&self) -> &str {
        self.origins.first().map_or("", |o| o.root.as_str())
    }
}

/// Soglasnyj kostjak: to, czto prjezzivajet put mezz jazykami.
pub fn bones(word: &str) -> String {
    let mut text: String = word
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();
    for (from, to) in [
        ("szcz", "S"),
        ("cz", "S"),
        ("sz", "S"),
        ("zz", "Z"),
        ("ph", "f"),
        ("th", "t"),
        ("sh", "S"),
        ("ch", "h"),
        ("qu", "kv"),
        ("ck", "k"),
        ("x", "ks"),
        ("ce", "ze"),
        ("ci", "zi"),
        ("cy", "zy"),
        ("cj", "zj"),
        ("c", "k"),
        ("q", "k"),
        ("w", "v"),
    ] {
        text = text.replace(from, to);
    }
    let mut out = String::new();
    for c in text.chars() {
        let c = match c {
            'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'j' => continue,
            'h' => 'g',
            's' => 'z',
            c => c,
        };
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    out
}

pub(crate) fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut next = Vec::with_capacity(row.len());
        next.push(i + 1);
        for ((y, up), diagonal) in b.iter().zip(row.iter().skip(1)).zip(&row) {
            let left = next.last().copied().unwrap_or(0);
            next.push((diagonal + usize::from(x != *y)).min(up + 1).min(left + 1));
        }
        row = next;
    }
    row.last().copied().unwrap_or(0)
}

/// Najdolszaja obszczaja czastj dvuh slov: naczalo v kazzdom i dolgota.
fn shared(a: &[char], b: &[char]) -> (usize, usize, usize) {
    let mut best = (0, 0, 0);
    let mut row = vec![0usize; b.len() + 1];
    for (i, x) in a.iter().enumerate() {
        let mut next = vec![0usize; b.len() + 1];
        for (j, y) in b.iter().enumerate() {
            if x == y {
                let run = row.get(j).copied().unwrap_or(0) + 1;
                if let Some(slot) = next.get_mut(j + 1) {
                    *slot = run;
                }
                if run > best.2 {
                    best = (i + 1 - run, j + 1 - run, run);
                }
            }
        }
        row = next;
    }
    best
}

fn shape(word: &str, base: &str, pos: &str, base_pos: &str) -> Option<Shape> {
    let w: Vec<char> = word.chars().collect();
    let b: Vec<char> = base.chars().collect();
    let (i, j, n) = shared(&w, &b);
    let text = |c: Option<&[char]>| c.unwrap_or(&[]).iter().collect::<String>();
    let out = Shape {
        prefix: text(w.get(..i)),
        suffix: text(w.get(i + n..)),
        base_prefix: text(b.get(..j)),
        base_suffix: text(b.get(j + n..)),
        pos: pos.to_owned(),
        base_pos: base_pos.to_owned(),
    };
    let short = |s: &str, n: usize| s.chars().count() <= n;
    (n >= 2
        && short(&out.prefix, 7)
        && short(&out.suffix, 9)
        && out.base_prefix.is_empty()
        && short(&out.base_suffix, 5))
    .then_some(out)
}

/// Bukvy imjeni nje jesut zvuki slovogo: `sRNA` nje jest `srna`.
fn initials(word: &str) -> bool {
    word.chars()
        .zip(word.chars().skip(1))
        .any(|(a, b)| a.is_uppercase() && b.is_uppercase())
}

pub struct Guesser<'g> {
    graph: &'g Graph,
    words: Vec<Word>,
    /// Stranica -> slovo.
    by_page: HashMap<usize, usize>,
    by_spelling: HashMap<(&'static str, String), Vec<usize>>,
    by_bones: HashMap<String, Vec<usize>>,
    known: Vec<Option<Known>>,
    shapes: Vec<Shape>,
    by_affix: HashMap<(&'static str, String, String), Vec<usize>>,
    tallies: HashMap<Clue, Tally>,
    /// Syroj vjes i otryv ot vtorogo otvjeta -> dolja vjernyh otvjetov.
    scale: BTreeMap<(usize, usize), Tally>,
}

fn bin(raw: f64, margin: f64) -> (usize, usize) {
    // Vjes jest mezz 0 i 1, i stupjenj jest malaja.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let step = |x: f64, n: f64| (x.clamp(0.0, 1.0) * n) as usize;
    (step(raw, 40.0), step(margin, 5.0))
}

/// Postojannoje czislo mezz 0 i 1 dlja korjenjego (FNV-1a).
fn part(root: &str) -> f64 {
    let hash = root.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    f64::from(u32::try_from((hash >> 32) & 0xffff_ffff).unwrap_or(0)) / f64::from(u32::MAX)
}

struct Evidence {
    clue: Clue,
    /// Svidjetjelj: slovo ili anglijskaja stranica.
    known: Known,
    link: PathStep,
}

impl<'g> Guesser<'g> {
    /// `langs` jesut jazyki, czji slova trjeba objasnitj.
    pub fn new(graph: &'g Graph, langs: &[&'static str]) -> Self {
        let words: Vec<Word> = graph
            .pages()
            .par_iter()
            .enumerate()
            .filter_map(|(page, p)| {
                let lang = langs.iter().find(|l| **l == p.lang).copied()?;
                let plain = !p.form
                    && !p.word.contains([' ', '-'])
                    && p.pos != "affix"
                    && (lang == "en" || !initials(&p.word));
                if !plain {
                    return None;
                }
                let spelled = if lang == PSL {
                    match p.pos.as_str() {
                        "adj" => slovnik_phonology::derive_adjective(&p.word).output,
                        _ => slovnik_phonology::derive_psl(&p.word).output,
                    }
                } else {
                    lemma_ortho(lang, &p.word, &p.pos)
                };
                Some(Word {
                    page,
                    lang,
                    word: crate::origin::title_key(lang, &p.word).to_lowercase(),
                    pos: p.pos.clone(),
                    bones: bones(&spelled),
                    spelled: spelled.to_lowercase(),
                    senses: p.senses.iter().cloned().collect(),
                })
            })
            .collect();
        let known = words
            .par_iter()
            .map(|w| {
                let origins: Vec<Origin> = graph
                    .origins(w.page)
                    .into_iter()
                    .filter(|o| o.kind != Kind::Unknown || w.lang == PSL)
                    .map(|mut o| {
                        // Praslavjanskoje slovo bjez istocznikogo samo jest korjenj.
                        o.kind = o.kind.max_known();
                        o
                    })
                    .collect();
                (!origins.is_empty()).then_some(Known {
                    origins,
                    weight: 1.0,
                    clue: "source",
                    law: String::new(),
                })
            })
            .collect();
        let mut by_spelling: HashMap<_, Vec<usize>> = HashMap::new();
        let mut by_bones: HashMap<_, Vec<usize>> = HashMap::new();
        let mut by_page = HashMap::new();
        for (i, w) in words.iter().enumerate() {
            by_page.insert(w.page, i);
            by_spelling
                .entry((w.lang, w.word.clone()))
                .or_default()
                .push(i);
            if w.bones.len() >= 2 {
                by_bones.entry(w.bones.clone()).or_default().push(i);
            }
        }
        let mut guesser = Self {
            graph,
            words,
            by_page,
            by_spelling,
            by_bones,
            known,
            shapes: Vec::new(),
            by_affix: HashMap::new(),
            tallies: HashMap::new(),
            scale: BTreeMap::new(),
        };
        guesser.learn_shapes(langs);
        guesser.weigh();
        guesser.calibrate();
        if langs.contains(&PSL) {
            guesser.deepen();
            guesser.weigh();
            guesser.calibrate();
        }
        for _ in 0..ROUNDS {
            if guesser.settle_round() == 0 {
                break;
            }
        }
        guesser
    }

    /// Sobirajet pravila iz par, ktoryje nazval istocznik.
    fn learn_shapes(&mut self, langs: &[&'static str]) {
        let found: Vec<(&'static str, Shape)> = self
            .words
            .par_iter()
            .filter_map(|w| {
                let base = self.graph.base(w.page)?;
                let b = self.words.get(*self.by_page.get(&base)?)?;
                if b.lang != w.lang {
                    return None;
                }
                Some((w.lang, shape(&w.word, &b.word, &w.pos, &b.pos)?))
            })
            .collect();
        let mut counts: BTreeMap<(&'static str, Shape), u32> = BTreeMap::new();
        for pair in found {
            *counts.entry(pair).or_default() += 1;
        }
        // Odno napisanije mozzet bytj dvumja klasami slov: `больной`.
        let classes: BTreeSet<&str> = self.words.iter().map(|w| w.pos.as_str()).collect();
        let mut same = Vec::new();
        for lang in langs {
            for a in &classes {
                for b in &classes {
                    same.push((
                        *lang,
                        Shape {
                            prefix: String::new(),
                            suffix: String::new(),
                            base_prefix: String::new(),
                            base_suffix: String::new(),
                            pos: (*a).to_owned(),
                            base_pos: (*b).to_owned(),
                        },
                    ));
                }
            }
        }
        let rules = counts
            .into_iter()
            .filter(|(_, n)| *n >= SEEN)
            .map(|(rule, _)| rule)
            .chain(same)
            .collect::<BTreeSet<_>>();
        for (lang, shape) in rules {
            self.by_affix
                .entry((lang, shape.prefix.clone(), shape.suffix.clone()))
                .or_default()
                .push(self.shapes.len());
            self.shapes.push(shape);
        }
    }

    /// Korjenj, za ktorym istoczniki moljczat, bo njet jego stranicy:
    /// `zlw-opl:kamień`, `de:Kollege`.
    fn shallow(&self, root: &str) -> bool {
        root.split_once(':')
            .is_none_or(|(lang, form)| self.graph.find(lang, form).is_empty())
    }

    /// Vjedet mjelkije korni glubzze. Slova odnogo mjelkogo korjenjego glasujut
    /// svojimi sestrami, a praslavjanskoje slovo iszczet svoju osnovu.
    fn deepen(&mut self) {
        // Pjervo korotkije: jih korjenj uzze gotov, kogda jega iszczet dolgoje.
        let mut slavic: Vec<usize> = (0..self.words.len())
            .filter(|&i| self.words.get(i).is_some_and(|w| w.lang == PSL))
            .filter(|&i| {
                self.words
                    .get(i)
                    .is_some_and(|w| self.graph.base(w.page).is_none())
            })
            .collect();
        slavic.sort_by_key(|&i| self.words.get(i).map_or(0, |w| w.word.chars().count()));
        for i in slavic {
            let own = self.known.get(i).and_then(Option::as_ref).cloned();
            let Some(own) = own.filter(|k| !k.origins.iter().all(whole)) else {
                continue;
            };
            let found = self.guess_from(i, |e| {
                e.known.root() != own.root()
                    && self
                        .graph
                        .pages()
                        .get(self.words.get(i).map_or(0, |w| w.page))
                        .is_some_and(|p| p.word.chars().count() > e.link.form.chars().count())
            });
            if let (Some(k), Some(slot)) = (found, self.known.get_mut(i))
                && k.weight >= ACCEPT
            {
                *slot = Some(k);
            }
        }
        let mut votes: BTreeMap<String, Known> = BTreeMap::new();
        let found: Vec<(String, Known)> = (0..self.words.len())
            .into_par_iter()
            .filter_map(|i| {
                let own = self.known.get(i)?.as_ref()?;
                let root = own.root().to_owned();
                if own.origins.len() != 1 || !self.shallow(&root) {
                    return None;
                }
                let k = self.guess_from(i, |e| !self.shallow(e.known.root()))?;
                (k.weight >= ACCEPT).then_some((root, k))
            })
            .collect();
        for (root, k) in found {
            if votes.get(&root).is_none_or(|v| k.weight > v.weight) {
                votes.insert(root, k);
            }
        }
        // Praslavjanskaja osnova tozze jest prodolzzenije korjenjego.
        for (word, known) in self.words.iter().zip(&self.known) {
            if let (PSL, Some(k)) = (word.lang, known)
                && k.root() != format!("{PSL}:{}", crate::origin::title_key(PSL, &word.word))
            {
                votes.insert(
                    format!("{PSL}:{}", crate::origin::title_key(PSL, &word.word)),
                    k.clone(),
                );
            }
        }
        for slot in self.known.iter_mut().flatten() {
            for origin in &mut slot.origins {
                if whole(origin) {
                    continue;
                }
                let Some(deeper) = votes.get(&origin.root) else {
                    continue;
                };
                let Some(next) = deeper.origins.first() else {
                    continue;
                };
                // Njeslavjanskij korjenj nje vyhodit iz slavjanskogo slovogo.
                let slavic = |root: &str| {
                    root.split_once(':').is_some_and(|(lang, _)| {
                        lang == PSL || crate::origin::family(lang) == "sla"
                    })
                };
                if slavic(&next.root) && !slavic(&origin.root) {
                    continue;
                }
                // Starszij korjenj nje vyhodit iz mladszego slovogo.
                let old = |root: &str| crate::origin::age(root.split(':').next().unwrap_or(""));
                if old(&next.root) > old(&origin.root) {
                    continue;
                }
                if !prolong(origin, next) {
                    continue;
                }
                if next.root.starts_with(PSL) {
                    origin.kind = Kind::Inherited;
                }
            }
        }
    }

    /// Provjerjajet kazzdoje pravilo na vsjeh slovah s izvjestnym korjenjem.
    fn weigh(&mut self) {
        self.tallies.clear();
        let tries: Vec<Vec<(Clue, bool)>> = (0..self.words.len())
            .into_par_iter()
            .map(|i| {
                let Some(own) = self.known.get(i).and_then(Option::as_ref) else {
                    return Vec::new();
                };
                let roots: BTreeSet<&str> = own.origins.iter().map(|o| o.root.as_str()).collect();
                let short = roots.iter().any(|r| self.shallow(r));
                self.evidence(i)
                    .into_iter()
                    // O mjelkom korjenji njelzja skazatj, czi on jest drugoj.
                    .filter(|e| {
                        roots.contains(e.known.root()) || !(short || self.shallow(e.known.root()))
                    })
                    .map(|e| {
                        let right = roots.contains(e.known.root());
                        (e.clue, right)
                    })
                    .collect()
            })
            .collect();
        for (clue, right) in tries.into_iter().flatten() {
            if let Clue::Formation(rule, sense, _) = clue {
                for wider in [
                    Clue::Formation(rule, sense, None),
                    Clue::Formation(rule, None, None),
                ] {
                    self.tallies.entry(wider).or_default().add(right);
                }
            }
            self.tallies.entry(clue).or_default().add(right);
        }
    }

    fn weight(&self, clue: &Clue) -> f64 {
        let of = |c: &Clue| self.tallies.get(c).copied().unwrap_or_default();
        // Rjedkomu sluczaju otvjeczajet jego obszczejszoje pravilo.
        if let Clue::Formation(rule, sense, _) = clue {
            let by_sense = of(&Clue::Formation(*rule, *sense, None));
            return [of(clue), by_sense]
                .into_iter()
                .find(|t| t.tried >= ENOUGH)
                .unwrap_or_else(|| of(&Clue::Formation(*rule, None, None)))
                .weight();
        }
        of(clue).weight()
    }

    /// Pravilo, jak jega mozzno procztjetj: `-га > -жный 812/830`.
    fn law(&self, clue: &Clue) -> String {
        let (tally, text) = match clue {
            Clue::Formation(rule, _, _) => {
                let tally = self
                    .tallies
                    .get(&Clue::Formation(*rule, None, None))
                    .copied()
                    .unwrap_or_default();
                let text = self.shapes.get(*rule).map_or_else(String::new, |s| {
                    let prefix = if s.prefix.is_empty() {
                        String::new()
                    } else {
                        format!("{}- ", s.prefix)
                    };
                    format!("{prefix}-{} > -{}", s.base_suffix, s.suffix)
                });
                (tally, text)
            }
            other => (
                self.tallies.get(other).copied().unwrap_or_default(),
                String::new(),
            ),
        };
        format!("{text} {}/{}", tally.right, tally.tried)
            .trim_start()
            .to_owned()
    }

    fn evidence(&self, i: usize) -> Vec<Evidence> {
        let Some(word) = self.words.get(i) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        self.formations(i, word, &mut out);
        // Praslavjanskoje slovo objasnjajet toljko praslavjanskoje, a
        // anglijskoje toljko anglijskoje.
        if SLAVIC.contains(&word.lang) {
            self.sisters(i, word, &mut out);
            self.loans(word, &mut out);
        }
        out
    }

    fn formations(&self, i: usize, word: &Word, out: &mut Vec<Evidence>) {
        let letters: Vec<char> = word.word.chars().collect();
        for p in 0..=letters.len().min(7) {
            for s in 0..=letters.len().min(9) {
                let Some(middle) = letters.get(p..letters.len().saturating_sub(s)) else {
                    continue;
                };
                if middle.len() < 2 {
                    continue;
                }
                let prefix: String = letters.iter().take(p).collect();
                let suffix: String = letters.iter().skip(letters.len() - s).collect();
                let Some(rules) = self.by_affix.get(&(word.lang, prefix, suffix)) else {
                    continue;
                };
                let stem = middle.len().min(5);
                let middle: String = middle.iter().collect();
                for &rule in rules {
                    let Some(shape) = self.shapes.get(rule).filter(|r| r.pos == word.pos) else {
                        continue;
                    };
                    let base = format!("{}{middle}{}", shape.base_prefix, shape.base_suffix);
                    let found = self.by_spelling.get(&(word.lang, base));
                    for &b in found.into_iter().flatten() {
                        let Some((other, known)) = self
                            .words
                            .get(b)
                            .zip(self.known.get(b).and_then(Option::as_ref))
                        else {
                            continue;
                        };
                        if b == i || other.pos != shape.base_pos {
                            continue;
                        }
                        let sense = !word.senses.is_disjoint(&other.senses);
                        let mut affixes = Vec::new();
                        if !shape.prefix.is_empty() {
                            affixes.push(format!("{}-", shape.prefix));
                        }
                        if !shape.suffix.is_empty() {
                            affixes.push(format!("-{}", shape.suffix));
                        }
                        out.push(Evidence {
                            clue: Clue::Formation(rule, Some(sense), Some(stem)),
                            known: known.clone(),
                            link: self.step(b, Rel::Built, affixes),
                        });
                    }
                }
            }
        }
    }

    fn step(&self, i: usize, rel: Rel, affixes: Vec<String>) -> PathStep {
        let page = self
            .words
            .get(i)
            .and_then(|w| self.graph.pages().get(w.page));
        PathStep {
            rel,
            lang: page.map(|p| p.lang.clone()).unwrap_or_default(),
            form: page.map(|p| p.word.clone()).unwrap_or_default(),
            affixes,
        }
    }

    fn sisters(&self, i: usize, word: &Word, out: &mut Vec<Evidence>) {
        let found = self.by_bones.get(&word.bones);
        for &b in found.into_iter().flatten() {
            let Some((other, known)) = self
                .words
                .get(b)
                .zip(self.known.get(b).and_then(Option::as_ref))
            else {
                continue;
            };
            if b == i || other.lang == word.lang {
                continue;
            }
            // Odin kostjak jeszcze nje jest odno slovo: `kapatj`, `kopatj`.
            let apart = distance(&other.spelled, &word.spelled).min(3);
            let sense = !word.senses.is_disjoint(&other.senses);
            if apart > 0 && !sense {
                continue;
            }
            let clue = Clue::Sister(
                apart,
                sense,
                other.pos == word.pos,
                word.bones.len().min(5),
                other.lang == PSL,
            );
            out.push(Evidence {
                clue,
                known: known.clone(),
                link: self.step(b, Rel::Cognate, Vec::new()),
            });
        }
    }

    fn loans(&self, word: &Word, out: &mut Vec<Evidence>) {
        if word.bones.len() < 2 {
            return;
        }
        for sense in &word.senses {
            for &page in self.graph.find("en", sense) {
                let Some(p) = self.graph.pages().get(page) else {
                    continue;
                };
                if p.pos != word.pos && p.pos != "name" {
                    continue;
                }
                let other = bones(&p.word);
                let longest = word.bones.len().max(other.len());
                let step = distance(&word.bones, &other) * 10 / longest.max(1);
                if step > 5 {
                    continue;
                }
                let origins: Vec<Origin> = self
                    .graph
                    .origins(page)
                    .into_iter()
                    .map(|mut o| {
                        o.kind = Kind::Borrowed;
                        o
                    })
                    .collect();
                let head = |s: &str| s.chars().next();
                out.push(Evidence {
                    clue: Clue::Loan(
                        step,
                        longest.min(6),
                        head(&word.spelled) == head(&p.word.to_lowercase()),
                    ),
                    known: Known {
                        origins,
                        weight: 1.0,
                        clue: "loan",
                        law: String::new(),
                    },
                    link: PathStep {
                        rel: Rel::Cognate,
                        lang: "en".to_owned(),
                        form: p.word.clone(),
                        affixes: Vec::new(),
                    },
                });
            }
        }
    }

    /// Provjerjajet cjeluju procjeduru na slovah s izvjestnym korjenjem. U
    /// czetvjertoj czasti skryt cjelyj rod, jak u slovogo bjez rodstvennikov.
    fn calibrate(&mut self) {
        self.scale.clear();
        let tried: Vec<((usize, usize), bool)> = (0..self.words.len())
            .into_par_iter()
            .filter_map(|i| {
                let own = self.known.get(i)?.as_ref()?;
                if own.weight < 1.0 || own.origins.iter().any(|o| self.shallow(&o.root)) {
                    return None;
                }
                let roots: BTreeSet<&str> = own.origins.iter().map(|o| o.root.as_str()).collect();
                let stranger = part(own.root()) < STRANGERS;
                let (raw, margin, k) = self.raw_guess(i, |e| {
                    !(stranger && roots.contains(e.known.root())) && !self.shallow(e.known.root())
                })?;
                Some((bin(raw, margin), roots.contains(k.root())))
            })
            .collect();
        for (at, right) in tried {
            self.scale.entry(at).or_default().add(right);
        }
    }

    /// Dolja vjernyh otvjetov s takim syrym vjesom i otryvom.
    fn calibrated(&self, raw: f64, margin: f64) -> f64 {
        let (weight, apart) = bin(raw, margin);
        // Sosjednije stupjeni skladajut sja, poka primjerov malo.
        let mut sum = Tally::default();
        for reach in 0..=20usize {
            sum = Tally::default();
            for ((w, a), t) in &self.scale {
                if *a == apart && w.abs_diff(weight) <= reach {
                    sum.right += t.right;
                    sum.tried += t.tried;
                }
            }
            if sum.tried >= 50 {
                break;
            }
        }
        sum.weight()
    }

    /// Najluczszij otvjet dlja slovogo; soglasnyje svidjetjeli skladajut sja.
    fn guess(&self, i: usize) -> Option<Known> {
        self.guess_from(i, |_| true)
    }

    fn guess_from(&self, i: usize, admits: impl Fn(&Evidence) -> bool) -> Option<Known> {
        let (raw, margin, mut known) = self.raw_guess(i, admits)?;
        known.weight = self.calibrated(raw, margin);
        Some(known)
    }

    /// Syroj vjes najluczszego otvjeta i jego otryv ot vtorogo.
    fn raw_guess(&self, i: usize, admits: impl Fn(&Evidence) -> bool) -> Option<(f64, f64, Known)> {
        let mut roots: BTreeMap<String, BTreeMap<&'static str, (f64, Evidence)>> = BTreeMap::new();
        for e in self.evidence(i).into_iter().filter(|e| admits(e)) {
            let weight = self.weight(&e.clue) * e.known.weight;
            let root = e.known.root().to_owned();
            if root.is_empty() {
                continue;
            }
            let kinds = roots.entry(root).or_default();
            if kinds.get(e.clue.name()).is_none_or(|(w, _)| weight > *w) {
                kinds.insert(e.clue.name(), (weight, e));
            }
        }
        let mut ranked: Vec<_> = roots
            .into_values()
            .map(|kinds| {
                let miss: f64 = kinds.values().map(|(w, _)| 1.0 - w).product();
                (1.0 - miss, kinds)
            })
            .collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut ranked = ranked.into_iter();
        let (weight, best) = ranked.next()?;
        let second = ranked.next().map_or(0.0, |(w, _)| w);
        let (_, evidence) = best.into_values().max_by(|a, b| a.0.total_cmp(&b.0))?;
        let own = self.step(i, Rel::Variant, Vec::new());
        let origins = evidence
            .known
            .origins
            .into_iter()
            .map(|mut o| {
                let mut path = vec![own.clone(), evidence.link.clone()];
                path.extend(o.path.into_iter().skip(1));
                o.path = path;
                o
            })
            .collect();
        let known = Known {
            origins,
            weight,
            clue: evidence.clue.name(),
            law: self.law(&evidence.clue),
        };
        Some((weight, weight - second, known))
    }

    fn settle_round(&mut self) -> usize {
        let found: Vec<(usize, Known)> = (0..self.words.len())
            .into_par_iter()
            .filter(|&i| self.known.get(i).is_some_and(Option::is_none))
            .filter(|&i| self.words.get(i).is_some_and(|w| w.lang != PSL))
            .filter_map(|i| Some((i, self.guess(i)?)))
            .filter(|(_, k)| k.weight >= ACCEPT)
            .collect();
        let n = found.len();
        for (i, k) in found {
            if let Some(slot) = self.known.get_mut(i) {
                *slot = Some(k);
            }
        }
        n
    }

    /// Otvjet dlja stranicy: iz istocznikogo, iz pravil ili somnjenije.
    pub fn answer(&self, page: usize) -> Option<Answer> {
        let Some(&i) = self.by_page.get(&page) else {
            return self.composed(page);
        };
        let known = self
            .known
            .get(i)?
            .clone()
            .or_else(|| self.guess(i).filter(|k| k.weight >= DOUBT))?;
        Some(Answer {
            origins: known.origins,
            weight: known.weight,
            clue: known.clue,
            law: known.law,
        })
    }

    /// Vyrazzenije ili slovo s czertoju: jego korni jesut korni jego slov, jesli
    /// istocznik nje kazzet inogo.
    fn composed(&self, page: usize) -> Option<Answer> {
        let p = self.graph.pages().get(page)?;
        let lang = SLAVIC.iter().find(|l| **l == p.lang)?;
        // Forma ili umjenjszitjeljnoje slovo jdet za svojim glavnym slovom.
        if let Some(main) = self.graph.variant_of(page)
            && self.by_page.contains_key(&main)
        {
            let mut answer = self.answer(main)?;
            for o in &mut answer.origins {
                o.path.insert(
                    0,
                    PathStep {
                        rel: Rel::Variant,
                        lang: p.lang.clone(),
                        form: p.word.clone(),
                        affixes: Vec::new(),
                    },
                );
            }
            return Some(answer);
        }
        let sourced: Vec<Origin> = self
            .graph
            .origins(page)
            .into_iter()
            .filter(|o| o.kind != Kind::Unknown)
            .collect();
        if !sourced.is_empty() {
            return Some(Answer {
                origins: sourced,
                weight: 1.0,
                clue: "source",
                law: String::new(),
            });
        }
        let own = PathStep {
            rel: Rel::Variant,
            lang: p.lang.clone(),
            form: p.word.clone(),
            affixes: Vec::new(),
        };
        let mut origins: Vec<Origin> = Vec::new();
        let mut weight = 1.0_f64;
        for part in p
            .word
            .split([' ', '-', '–'])
            .filter(|w| w.chars().count() > 2)
        {
            let Some(found) = self
                .graph
                .find(lang, part)
                .iter()
                .chain(self.graph.find(lang, &part.to_lowercase()))
                .find_map(|&i| {
                    let content = |p: &crate::origin::Page| {
                        !matches!(p.pos.as_str(), "prep" | "conj" | "particle" | "pron")
                    };
                    if !self.graph.pages().get(i).is_some_and(content) {
                        return None;
                    }
                    self.by_page
                        .get(&i)
                        .and_then(|w| self.known.get(*w)?.as_ref())
                        .map(|k| (k.origins.clone(), k.weight))
                        .or_else(|| {
                            let origins: Vec<Origin> = self
                                .graph
                                .origins(i)
                                .into_iter()
                                .filter(|o| o.kind != Kind::Unknown)
                                .collect();
                            (!origins.is_empty()).then_some((origins, 1.0))
                        })
                })
            else {
                continue;
            };
            weight = weight.min(found.1);
            for mut o in found.0 {
                if origins.iter().any(|known| known.root == o.root) {
                    continue;
                }
                if let Some(first) = o.path.first_mut() {
                    first.rel = Rel::Built;
                }
                o.path.insert(0, own.clone());
                origins.push(o);
            }
        }
        (!origins.is_empty()).then_some(Answer {
            origins,
            weight,
            clue: "phrase",
            law: String::new(),
        })
    }

    /// Najdjenaja osnova slovogo, jesli pravilo slovotvorenijego dostatoczno vjerno.
    pub fn formation_base(&self, page: usize) -> Option<String> {
        let i = *self.by_page.get(&page)?;
        if let Some(b) = self.graph.base(page) {
            return self.graph.pages().get(b).map(|p| p.word.clone());
        }
        let k = self.guess(i).filter(|k| k.weight >= ACCEPT)?;
        (k.clue == "formation").then(|| {
            k.origins
                .first()
                .and_then(|o| o.path.get(1))
                .map(|s| s.form.clone())
        })?
    }

    /// Korjenj, za ktorym istocznik nje idet, i jego glubszije prodolzzenije.
    pub fn is_shallow(&self, root: &str) -> bool {
        self.shallow(root)
    }

    pub fn summary(&self) -> String {
        let mut loose: BTreeMap<String, Tally> = BTreeMap::new();
        for (clue, tally) in &self.tallies {
            if !matches!(clue, Clue::Formation(..)) {
                loose.insert(format!("{clue:?}"), *tally);
            }
        }
        let clues: Vec<String> = loose
            .iter()
            .map(|(c, t)| format!("{c} {}/{}", t.right, t.tried))
            .collect();
        format!("{} shapes\n{}", self.shapes.len(), clues.join("\n"))
    }
}

#[derive(Serialize)]
struct Line<'a> {
    lang: &'a str,
    word: &'a str,
    pos: &'a str,
    gloss: &'a str,
    roots: Vec<&'a str>,
    deep: BTreeSet<&'a str>,
    path: Vec<String>,
    rule: String,
    weight: f64,
}

/// Piszet otvjet dlja kazzdogo slavjanskogo slovogo, i somnjenija tozze.
pub fn emit_answers(graph: &Graph, out: &Path, accept: f64) -> Result<String, CompileError> {
    let guesser = Guesser::new(graph, WORDS);
    let io = |source| CompileError::Io {
        path: out.display().to_string(),
        source,
    };
    let lines: Vec<String> = guesser
        .words
        .par_iter()
        .filter(|w| w.lang != PSL)
        .filter_map(|w| {
            let p = graph.pages().get(w.page)?;
            let answer = guesser.answer(w.page).filter(|a| a.weight >= accept);
            let origins = answer.as_ref().map_or(&[][..], |a| &a.origins);
            serde_json::to_string(&Line {
                lang: &p.lang,
                word: &p.word,
                pos: &p.pos,
                gloss: &p.gloss,
                roots: origins.iter().map(|o| o.root.as_str()).collect(),
                deep: origins
                    .iter()
                    .flat_map(|o| &o.deep)
                    .map(String::as_str)
                    .collect(),
                path: origins
                    .first()
                    .map(|o| {
                        o.path
                            .iter()
                            .map(|s| {
                                format!("{}:{}", s.lang, crate::origin::title_key(&s.lang, &s.form))
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                rule: answer.as_ref().map_or("none", |a| a.clue).to_owned(),
                weight: answer.as_ref().map_or(0.0, |a| a.weight),
            })
            .ok()
        })
        .collect();
    let mut file = std::io::BufWriter::new(std::fs::File::create(out).map_err(io)?);
    for line in &lines {
        writeln!(file, "{line}").map_err(io)?;
    }
    Ok(format!("{} words; {}", lines.len(), guesser.summary()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_is_what_the_pair_does_not_share() {
        let s = shape("книжный", "книга", "adj", "noun").unwrap();
        assert_eq!((s.prefix.as_str(), s.suffix.as_str()), ("", "жный"));
        assert_eq!(s.base_suffix, "га");
        let s = shape("переписать", "писать", "verb", "verb").unwrap();
        assert_eq!((s.prefix.as_str(), s.suffix.as_str()), ("пере", ""));
        // A base that starts with something the word lacks explains nothing.
        assert!(shape("вера", "зверь", "noun", "noun").is_none());
    }

    #[test]
    fn bones_survive_the_way_between_languages() {
        for (a, b) in [
            ("agrjessor", "aggressor"),
            ("fonologija", "phonology"),
            ("mjehanik", "mechanic"),
        ] {
            let (a, b) = (bones(a), bones(b));
            assert!(distance(&a, &b) <= 1, "{a} {b}");
        }
        assert_eq!(distance("abc", "abc"), 0);
        assert_eq!(distance("", "abc"), 3);
        assert!(distance(&bones("voda"), &bones("water")) > 1);
    }

    #[test]
    fn a_younger_root_needs_a_path_through_the_last_step() {
        let origin = |root: &str, steps: &[(&str, &str)]| Origin {
            kind: Kind::Borrowed,
            root: root.to_owned(),
            path: steps
                .iter()
                .map(|(lang, form)| PathStep {
                    rel: Rel::Derived,
                    lang: (*lang).to_owned(),
                    form: (*form).to_owned(),
                    affixes: Vec::new(),
                })
                .collect(),
            deep: BTreeSet::new(),
            ambiguous: false,
        };
        let hero = origin("grc:ἥρως", &[("en", "hero"), ("grc", "ἥρως")]);
        let mut bohater = origin(
            "orv:богатырь",
            &[("orv", "богатырь"), ("trk-pro", "*bagatur")],
        );
        assert!(!prolong(&mut bohater, &hero));
        assert_eq!(bohater.root, "orv:богатырь");

        let altar = origin(
            "la:altare",
            &[("de", "Altar"), ("gmw-pro", "*altārī"), ("la", "altāre")],
        );
        let mut oltar = origin("goh:altari", &[("goh", "altāri"), ("gmw-pro", "*altārī")]);
        assert!(prolong(&mut oltar, &altar));
        assert_eq!(oltar.root, "la:altare");
        assert_eq!(oltar.path.last().unwrap().lang, "la");
    }

    #[test]
    fn initials_have_no_sister_words() {
        assert!(initials("sRNA") && initials("США"));
        assert!(!initials("Srna") && !initials("Я") && !initials("срна"));
    }

    #[test]
    fn one_lucky_case_proves_no_rule() {
        assert!(Tally { right: 1, tried: 1 }.weight() < ACCEPT);
        assert!(
            Tally {
                right: 99,
                tried: 100
            }
            .weight()
                > ACCEPT
        );
    }
}
