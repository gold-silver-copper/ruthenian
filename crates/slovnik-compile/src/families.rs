//! Slovarj kornej: kazzdoj statji jejo korjenj i put, kazzdomu korjenju jego
//! slova, dorogi i rodstvenniki.
//!
//! Zaimstvujet sja korjenj, a nje cjeloje slovo. Anglijskoje slovo, ktoroje samo
//! jest postrojeno (`ovoviviparously`, `coffee table`), nje jest statja:
//! ostajet jego korjenj, a slova iz njego stroji rusinskij jazyk.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::Path;

use rayon::prelude::*;
use serde::Serialize;
use slovnik_phonology::{adapt_greek, adapt_latin, adapt_modern_ipa, adapt_sanskrit, derive_psl};

use crate::CompileError;
use crate::compiler::CompiledLexicon;
use crate::guess::{ACCEPT, Answer, Guesser, WORDS, distance};
use crate::layer0::Layer0Index;
use crate::layer1::restore_cited_velar;
use crate::model::{CompiledEntry, Layer};
use crate::origin::{Graph, Kind, Origin, PIE, PSL, PathStep, Rel, SLAVIC, family, is_affix};
use crate::ortho::sanitize_to_ruthenian_ascii;

/// Czomu slovo istocznikogo nje jest svoja statja.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Withheld {
    /// Njeskoljko slov.
    Phrase,
    /// Slovo s czuzzimi affiksami ili slozzenoje.
    Built,
    /// Drugoje napisanije ili forma.
    Variant,
    /// Czuzzij affiks.
    Affix,
}

/// Odno slovo, ktoroje ustupilo mjesto svojemu korjenju.
#[derive(Debug, Clone, Serialize)]
pub struct WithheldWord {
    pub word: String,
    pub pos: String,
    pub reason: Withheld,
    /// Osnova, ktoraja ostajet.
    pub base: String,
}

/// Korjenj i put odnoj statji.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordOrigin {
    pub kind: Kind,
    pub origins: Vec<Origin>,
    /// 100, jesli tak kazzet istocznik; inacze vjerojatnostj pravilogo v procentah.
    pub weight: u32,
    pub clue: &'static str,
    pub law: String,
    /// Korni, ktoryje nazyvajut drugije istoczniki togo zze slovogo.
    pub rivals: Vec<String>,
}

impl WordOrigin {
    /// Korjenj izvjesten, daze jesli njeizvjestno, otkuda on sam.
    pub fn known_root(&self) -> bool {
        !self.origins.is_empty()
            && (self.kind != Kind::Unknown || matches!(self.clue, "source" | "phrase"))
    }
}

pub struct Etymology<'g> {
    pub graph: &'g Graph,
    slavic: Guesser<'g>,
    english: Guesser<'g>,
}

impl<'g> Etymology<'g> {
    pub fn new(graph: &'g Graph) -> Self {
        Self {
            graph,
            slavic: Guesser::new(graph, WORDS),
            english: Guesser::new(graph, &["en"]),
        }
    }

    fn pages(&self, lang: &str, word: &str, pos: &str, number: Option<u32>) -> Vec<usize> {
        let all: Vec<usize> =
            self.graph
                .find(lang, word)
                .iter()
                .copied()
                .filter(|&i| {
                    self.graph.pages().get(i).is_some_and(|p| {
                        p.word.trim_start_matches('*') == word.trim_start_matches('*')
                    })
                })
                .collect();
        let page = |i: usize| self.graph.pages().get(i);
        // Stranica formy odvjeczajet toljko togda, kogda inoj njet.
        let main: Vec<usize> = all
            .iter()
            .copied()
            .filter(|&i| page(i).is_some_and(|p| !p.form))
            .collect();
        let all = if main.is_empty() { all } else { main };
        let pick = |test: &dyn Fn(usize) -> bool| -> Vec<usize> {
            all.iter().copied().filter(|&i| test(i)).collect()
        };
        let exact = pick(&|i| {
            page(i).is_some_and(|p| p.pos == pos && number.is_none_or(|n| p.number == Some(n)))
        });
        if !exact.is_empty() {
            return exact;
        }
        let same = pick(&|i| page(i).is_some_and(|p| p.pos == pos));
        if same.is_empty() { all } else { same }
    }

    /// Czi anglijskoje slovo jest postrojeno, i iz czego.
    pub fn withheld(&self, word: &str, pos: &str, number: Option<u32>) -> Option<WithheldWord> {
        let say = |reason, base: String| {
            Some(WithheldWord {
                word: word.to_owned(),
                pos: pos.to_owned(),
                reason,
                base,
            })
        };
        if is_affix(word) {
            return say(Withheld::Affix, String::new());
        }
        let page = self
            .pages("en", word, pos, number)
            .first()
            .copied()
            .or_else(|| self.graph.find("en", word).first().copied());
        let parts = page.map(|i| self.graph.parts(i)).unwrap_or_default();
        if word.contains(' ') {
            let base = if parts.is_empty() {
                word.split(' ').map(str::to_owned).collect()
            } else {
                parts
            };
            return say(Withheld::Phrase, base.join(" + "));
        }
        if !parts.is_empty() {
            return say(Withheld::Built, parts.join(" + "));
        }
        if word.trim_matches('-').contains('-') {
            return say(
                Withheld::Built,
                word.split('-').collect::<Vec<_>>().join(" + "),
            );
        }
        let page = page?;
        if self.graph.pages().get(page).is_some_and(|p| p.form) {
            return say(Withheld::Variant, String::new());
        }
        // Slovo s donorom iz drugogo jazyka jest zaimstvovanije, a nje proizvodnoje.
        if self.graph.pages().get(page)?.sourced() {
            return None;
        }
        let base = self.english.formation_base(page)?;
        say(Withheld::Built, base)
    }

    /// Korjenj statji iz vsjeh jejo svidjetjeljstv.
    pub fn of(&self, entry: &CompiledEntry) -> WordOrigin {
        let p = &entry.provenance;
        let etymon = p.source_etymon.as_deref().unwrap_or("");
        if matches!(p.layer, Layer::Layer1ProtoSlavic | Layer::Layer1OcsDoublet)
            && etymon.starts_with('*')
        {
            return self.inherited(entry, etymon);
        }
        let mut answers: Vec<(Answer, bool)> = Vec::new();
        for lang in SLAVIC {
            for word in p.attested_sources.get(*lang).into_iter().flatten() {
                for page in self.pages(lang, word, &entry.pos, None) {
                    if let Some(a) = self.slavic.answer(page) {
                        let deep = a
                            .origins
                            .first()
                            .is_some_and(|o| !self.slavic.is_shallow(&o.root));
                        answers.push((a, deep));
                    }
                }
            }
        }
        let slavic = SLAVIC.iter().any(|l| p.attested_sources.contains_key(*l));
        if answers.is_empty() {
            return if slavic {
                self.own_base(entry)
            } else {
                self.foreign(entry)
            };
        }
        // Istocznik jest siljnjejszij pravilogo, glubokij korjenj mjelkogo.
        let rank = |(a, deep): &(Answer, bool)| (a.clue == "source", *deep, a.weight);
        let mut best = 0;
        for (i, a) in answers.iter().enumerate() {
            let better = answers.get(best).is_none_or(|b| {
                let (x, y) = (rank(a), rank(b));
                (x.0, x.1)
                    .cmp(&(y.0, y.1))
                    .then(x.2.total_cmp(&y.2))
                    .is_gt()
            });
            if better {
                best = i;
            }
        }
        let rivals: BTreeSet<String> = answers
            .iter()
            .filter(|(a, deep)| a.clue == "source" && *deep)
            .filter_map(|(a, _)| a.origins.first())
            .map(|o| o.root.clone())
            .collect();
        if best >= answers.len() {
            return unknown();
        }
        let (best, _) = answers.swap_remove(best);
        let own: BTreeSet<&str> = best.origins.iter().map(|o| o.root.as_str()).collect();
        WordOrigin {
            kind: if best.weight < ACCEPT {
                Kind::Unknown
            } else {
                best.origins.first().map_or(Kind::Unknown, |o| o.kind)
            },
            rivals: rivals
                .into_iter()
                .filter(|r| !own.contains(r.as_str()))
                .collect(),
            origins: best.origins,
            weight: percent(best.weight),
            clue: best.clue,
            law: best.law,
        }
    }

    /// Korni slovogo istocznikogo, jesli jih kazzet stranica ili dostatoczno
    /// vjernoje pravilo.
    pub fn roots(&self, lang: &str, word: &str, pos: &str) -> BTreeSet<String> {
        self.pages_normal(lang, word, pos)
            .into_iter()
            .filter_map(|page| self.slavic.answer(page))
            .filter(|a| a.weight >= ACCEPT)
            .flat_map(|a| a.origins)
            .map(|o| o.root)
            .collect()
    }

    /// Stranicy po kljuczu bjez velikih bukv.
    fn pages_normal(&self, lang: &str, word: &str, pos: &str) -> Vec<usize> {
        self.graph
            .find(lang, word)
            .iter()
            .copied()
            .filter(|&i| {
                self.graph
                    .pages()
                    .get(i)
                    .is_some_and(|p| p.pos == pos && !p.form)
            })
            .collect()
    }

    /// Slovo postrojeno iz svojej osnovy, a dalje istocznik moljczit: korjenj
    /// jest ta osnova, i jejo proishozzdjenije jest njeizvjestno.
    fn own_base(&self, entry: &CompiledEntry) -> WordOrigin {
        let mut best: Option<Vec<Origin>> = None;
        for lang in SLAVIC {
            for word in entry
                .provenance
                .attested_sources
                .get(*lang)
                .into_iter()
                .flatten()
            {
                for page in self.pages(lang, word, &entry.pos, None) {
                    let origins: Vec<Origin> = self
                        .graph
                        .origins(page)
                        .into_iter()
                        .filter(|o| o.path.len() > 1)
                        .collect();
                    if best.is_none() && !origins.is_empty() {
                        best = Some(origins);
                    }
                }
            }
        }
        best.map_or_else(unknown, |origins| WordOrigin {
            kind: Kind::Unknown,
            origins,
            weight: 100,
            clue: "source",
            law: String::new(),
            rivals: Vec::new(),
        })
    }

    fn inherited(&self, entry: &CompiledEntry, etymon: &str) -> WordOrigin {
        let (form, number) = etymon
            .split_once('#')
            .map_or((etymon, None), |(f, n)| (f, n.parse().ok()));
        let found = self
            .graph
            .find(PSL, form)
            .iter()
            .copied()
            .filter_map(|i| self.graph.pages().get(i).map(|p| (i, p)))
            .filter(|(_, p)| !is_affix(&p.word) || is_affix(form))
            .max_by_key(|(i, p)| {
                (
                    number.is_some() && p.number == number,
                    p.pos == entry.pos,
                    std::cmp::Reverse(*i),
                )
            });
        if let Some((page, _)) = found
            && let Some(a) = self.slavic.answer(page)
        {
            return WordOrigin {
                kind: Kind::Inherited,
                origins: a.origins,
                weight: percent(a.weight),
                clue: a.clue,
                law: a.law,
                rivals: Vec::new(),
            };
        }
        WordOrigin {
            kind: Kind::Inherited,
            origins: vec![Origin {
                kind: Kind::Inherited,
                root: format!("{PSL}:{}", crate::origin::title_key(PSL, form)),
                path: vec![PathStep {
                    rel: Rel::Inherited,
                    lang: PSL.to_owned(),
                    form: form.to_owned(),
                    affixes: Vec::new(),
                }],
                deep: BTreeSet::new(),
                ambiguous: false,
            }],
            weight: 100,
            clue: "source",
            law: String::new(),
            rivals: Vec::new(),
        }
    }

    /// Zaimstvovanije bjez slavjanskogo svidjetjeljstvogo: put idet ot anglijskoj
    /// stranicy, a slovo bjez prjedkov samo jest korjenj.
    fn foreign(&self, entry: &CompiledEntry) -> WordOrigin {
        let mut best: Option<Vec<Origin>> = None;
        for (lang, words) in &entry.provenance.attested_sources {
            for word in words {
                for page in self.pages(lang, word, &entry.pos, None) {
                    let origins = self.graph.origins(page);
                    let moved = |o: &[Origin]| o.first().map_or(0, |o| o.path.len());
                    if best.as_deref().is_none_or(|b| moved(&origins) > moved(b)) {
                        best = Some(origins);
                    }
                }
            }
        }
        let mut origins = best.unwrap_or_default();
        if origins.is_empty() {
            // Istocznik znajet toljko samo slovo: ono i jest zaimstvovanyj korjenj.
            let first = entry
                .provenance
                .attested_sources
                .iter()
                .find_map(|(lang, words)| Some((lang, words.first()?)));
            let Some((lang, word)) = first else {
                return unknown();
            };
            origins.push(Origin {
                kind: Kind::Borrowed,
                root: format!("{lang}:{}", crate::origin::title_key(lang, word)),
                path: vec![PathStep {
                    rel: Rel::Variant,
                    lang: lang.clone(),
                    form: word.clone(),
                    affixes: Vec::new(),
                }],
                deep: BTreeSet::new(),
                ambiguous: false,
            });
        }
        for o in &mut origins {
            o.kind = Kind::Borrowed;
        }
        WordOrigin {
            kind: Kind::Borrowed,
            origins,
            weight: 100,
            clue: "source",
            law: String::new(),
            rivals: Vec::new(),
        }
    }
}

fn unknown() -> WordOrigin {
    WordOrigin {
        kind: Kind::Unknown,
        origins: Vec::new(),
        weight: 0,
        clue: "none",
        law: String::new(),
        rivals: Vec::new(),
    }
}

/// Put v statji: `bor|la|visio|-tio`.
fn step_text(step: &PathStep) -> String {
    let rel = match step.rel {
        Rel::Inherited => "inh",
        Rel::Borrowed => "bor",
        Rel::Derived => "der",
        Rel::Built => "af",
        Rel::Variant => "var",
        Rel::Cognate => "cog",
    };
    let form = step.form.replace('|', "/");
    if step.affixes.is_empty() {
        format!("{rel}|{}|{form}", step.lang)
    } else {
        format!(
            "{rel}|{}|{form}|{}",
            step.lang,
            step.affixes.join(" ").replace('|', "/")
        )
    }
}

/// Korjenj statji, jak jego cztet stranica.
#[derive(Debug, Clone, Serialize)]
pub struct SiteOrigin {
    /// `i` nasljedovanoje, `b` zaimstvovanoje, `u` njeizvjestnoje.
    k: char,
    /// Korni i skoljko slov imjet kazzdyj.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    r: Vec<(String, usize)>,
    /// Put k kazzdomu korjenju.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    p: Vec<Vec<String>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    d: Vec<String>,
    /// Vjerojatnostj v procentah, jesli korjenj najdjen pravilom.
    #[serde(skip_serializing_if = "Option::is_none")]
    w: Option<u32>,
    #[serde(skip_serializing_if = "str::is_empty")]
    c: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    law: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    v: Vec<String>,
}

fn percent(weight: f64) -> u32 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = (weight.clamp(0.0, 1.0) * 100.0) as u32;
    n
}

/// Slova kazzdogo korjenjego: indeksy statjej v poradku slovarja.
pub struct Families {
    words: BTreeMap<String, Vec<usize>>,
}

impl Families {
    pub fn new(entries: &[&CompiledEntry]) -> Self {
        let mut words: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, entry) in entries.iter().enumerate() {
            let Some(origin) = &entry.origin else {
                continue;
            };
            if !origin.known_root() {
                continue;
            }
            for o in &origin.origins {
                words.entry(o.root.clone()).or_default().push(i);
            }
        }
        Self { words }
    }

    pub fn site_origin(&self, origin: &WordOrigin) -> SiteOrigin {
        let guessed = !matches!(origin.clue, "source" | "none" | "phrase");
        SiteOrigin {
            k: match origin.kind {
                Kind::Inherited => 'i',
                Kind::Borrowed => 'b',
                Kind::Unknown => 'u',
            },
            r: origin
                .origins
                .iter()
                .map(|o| (o.root.clone(), self.words.get(&o.root).map_or(0, Vec::len)))
                .collect(),
            p: origin
                .origins
                .iter()
                .map(|o| o.path.iter().map(step_text).collect())
                .collect(),
            d: origin
                .origins
                .iter()
                .flat_map(|o| o.deep.iter().cloned())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
            w: guessed.then_some(origin.weight),
            c: if guessed { origin.clue } else { "" },
            law: origin.law.clone(),
            v: origin.rivals.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct Cognate {
    l: String,
    w: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    g: String,
}

#[derive(Debug, Serialize)]
struct RootWord<'a> {
    w: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<usize>,
    p: &'a str,
    /// Doroga: jazyki putjego ot slovogo k korjenju.
    r: String,
    /// Nasljedovano ili zaimstvovano.
    k: char,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    q: bool,
}

#[derive(Debug, Serialize)]
struct RootOut<'a> {
    l: String,
    f: String,
    /// Rusinskij vid korjenjego i zakony, ktoryje jego dajut.
    #[serde(skip_serializing_if = "String::is_empty")]
    q: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    s: Vec<String>,
    p: String,
    g: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    d: Vec<String>,
    /// Czto stoit za korjenjem v istocznikah.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    a: Vec<String>,
    w: Vec<RootWord<'a>>,
    /// Drugije korni togo zze glubokogo korjenjego i jih slova.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    c: Vec<(String, String, usize)>,
    /// Rodstvennyje slova, ktoryh rusinskij nje bral.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    z: Vec<Cognate>,
}

/// Czislo skrinjek dlja stranic kornej; `site/js/data.js` imjet to zze.
const SHARDS: u32 = 1024;

fn shard(id: &str) -> u32 {
    id.bytes().fold(0x811c_9dc5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    }) % SHARDS
}

/// Rusinskij vid korjenjego po zakonam jego jazyka.
fn adapted(layer0: &Layer0Index, lang: &str, form: &str, pos: &str) -> (String, Vec<String>) {
    let key = crate::ortho::normalize_lookup_key(lang, form);
    let form = match lang {
        "sa" => layer0.sanskrit_stems.get(&key).map_or(form, String::as_str),
        "grc" => layer0
            .greek_romanizations
            .get(&key)
            .map_or(form, String::as_str),
        _ => form,
    };
    let loan = match lang {
        PSL => {
            let trace = derive_psl(&format!("*{form}"));
            return (trace.output, Vec::new());
        }
        _ if lang.ends_with("-pro") => return (String::new(), Vec::new()),
        "la" => adapt_latin(form, None, pos),
        "grc" => adapt_greek(form, pos),
        "sa" => adapt_sanskrit(form, pos),
        _ if form.chars().any(|c| c > '\u{024F}') => return (String::new(), Vec::new()),
        _ => adapt_modern_ipa("", form, pos),
    };
    let steps = loan
        .steps
        .iter()
        .map(|s| format!("{}: {} > {}", s.rule, s.before, s.after))
        .collect();
    if loan.ruthenian.is_empty() {
        return (String::new(), Vec::new());
    }
    (sanitize_to_ruthenian_ascii(&loan.ruthenian), steps)
}

/// Vid praslavjanskogo korjenjego jest slovo, ktoroje on dal slovarju: tam uzze
/// djejstvovali vsje zakony (`*moťi` > `mogti`). Iz njeskoljkih slov beret sja
/// najblizzszeje k zvukovomu zakonu, a mezz ravnymi pjervyj omonim: stranica
/// pokazyvajet jego znaczenije.
fn nearest<'a>(words: &BTreeSet<(u32, &'a str)>, derived: &str) -> Option<&'a str> {
    words
        .iter()
        .min_by_key(|(number, w)| (distance(&w.to_lowercase(), derived), *number))
        .map(|(_, w)| *w)
}

fn short(text: &str, n: usize) -> String {
    let mut out: String = text.chars().take(n).collect();
    if text.chars().count() > n {
        out.push('…');
    }
    out
}

#[derive(Serialize)]
struct Index {
    /// `[id, rusinskij vid, znaczjenije, skoljko slov]`
    roots: Vec<(String, String, String, usize)>,
    counts: BTreeMap<&'static str, usize>,
    withheld: BTreeMap<Withheld, usize>,
    /// Primjery slov, ktoryje ustupili mjesto korjenju.
    samples: BTreeMap<Withheld, Vec<(String, String)>>,
}

#[derive(Serialize)]
struct Doubt<'a> {
    w: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<usize>,
    /// Vozmozznyj korjenj i drugije.
    r: Vec<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    n: Option<u32>,
}

/// Rodstvenniki po glubokomu korjenju: nasljedovanyje slova latinskogo,
/// grjeczeskogo, sanskritskogo i anglijskogo jazyka.
fn cognates(graph: &Graph) -> BTreeMap<String, BTreeSet<Cognate>> {
    let found: Vec<(BTreeSet<String>, Cognate)> = (0..graph.pages().len())
        .into_par_iter()
        .filter_map(|i| {
            let p = graph.pages().get(i)?;
            if !matches!(p.lang.as_str(), "la" | "grc" | "sa" | "en")
                || p.form
                || p.word.contains(' ')
                || is_affix(&p.word)
            {
                return None;
            }
            let origins = graph.origins(i);
            let [o] = origins.as_slice() else { return None };
            let native = o.path.iter().skip(1).all(|s| {
                matches!(s.rel, Rel::Inherited | Rel::Derived)
                    && (s.lang.ends_with("-pro") || family(&s.lang) == family(&p.lang))
            });
            (native && !o.deep.is_empty()).then(|| {
                (
                    o.deep.clone(),
                    Cognate {
                        l: p.lang.clone(),
                        w: p.word.clone(),
                        g: short(&p.gloss, 48),
                    },
                )
            })
        })
        .collect();
    let mut out: BTreeMap<String, BTreeSet<Cognate>> = BTreeMap::new();
    for (roots, cognate) in found {
        for root in roots {
            out.entry(root).or_default().insert(cognate.clone());
        }
    }
    out
}

/// Piszet `stations/etymons.json`, stranicy kornej i spisok somnjenijev.
pub fn emit_families(
    site_data: &Path,
    out_dir: &Path,
    entries: &[&CompiledEntry],
    families: &Families,
    lexicon: &CompiledLexicon,
) -> Result<String, CompileError> {
    let withheld = lexicon.withheld.as_slice();
    let graph: &Graph = &lexicon.graph;
    let mut deep_of: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut under: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut ways: BTreeMap<&str, &Origin> = BTreeMap::new();
    for entry in entries {
        let Some(origin) = entry.origin.as_ref().filter(|o| o.known_root()) else {
            continue;
        };
        for o in &origin.origins {
            ways.entry(&o.root).or_insert(o);
            for d in &o.deep {
                deep_of.entry(&o.root).or_default().insert(d);
                under.entry(d).or_default().insert(&o.root);
            }
        }
    }
    let cognates = cognates(graph);
    let describe = |id: &str| -> (String, String, String) {
        let (lang, form) = id.split_once(':').unwrap_or(("", id));
        let page = graph
            .find(lang, form)
            .iter()
            .filter_map(|&i| graph.pages().get(i))
            .find(|p| !p.form && !p.gloss.is_empty());
        (
            page.map_or_else(|| form.to_owned(), |p| p.word.clone()),
            page.map_or_else(|| "other".to_owned(), |p| p.pos.clone()),
            page.map(|p| short(&p.gloss, 90)).unwrap_or_default(),
        )
    };
    let mut given: BTreeMap<String, BTreeSet<(u32, &str)>> = BTreeMap::new();
    for entry in entries {
        let p = &entry.provenance;
        if let (Layer::Layer1ProtoSlavic, Some(etymon)) = (p.layer, p.source_etymon.as_deref()) {
            let (form, number) = etymon.split_once('#').unwrap_or((etymon, "0"));
            given
                .entry(crate::origin::title_key(PSL, form))
                .or_default()
                .insert((number.parse().unwrap_or(0), &entry.word));
        }
    }
    let spelled = |lang: &str, form: &str, pos: &str| -> (String, Vec<String>) {
        let by_law = |form: &str| adapted(&lexicon.layer0, lang, form, pos);
        let (derived, steps) = by_law(form);
        if lang != PSL || is_affix(form) {
            return (derived, steps);
        }
        if let Some(word) = given.get(form).and_then(|words| nearest(words, &derived)) {
            return (word.to_owned(), steps);
        }
        restore_cited_velar(form, &lexicon.velar_infinitives)
            .map_or((derived, steps), |infinitive| by_law(&infinitive))
    };
    let title = |id: &str| -> String {
        let (lang, form) = id.split_once(':').unwrap_or(("", id));
        let (word, pos, _) = describe(id);
        let shown = if lang == PSL { form.to_owned() } else { word };
        spelled(lang, &shown, &pos).0
    };
    let mut pages: Vec<(String, RootOut<'_>)> = families
        .words
        .par_iter()
        .filter(|(id, words)| words.len() > 1 || id.starts_with(PSL))
        .map(|(id, words)| {
            let (lang, form) = id.split_once(':').unwrap_or(("", id));
            let (word, pos, gloss) = describe(id);
            let shown = if lang == PSL { form.to_owned() } else { word };
            let (q, s) = spelled(lang, &shown, &pos);
            let deep: Vec<String> = deep_of
                .get(id.as_str())
                .into_iter()
                .flatten()
                .map(|d| (*d).to_owned())
                .collect();
            let beyond = ways.get(id.as_str()).map_or_else(Vec::new, |o| {
                let at = o.path.iter().position(|s| {
                    s.lang == lang && crate::origin::title_key(lang, &s.form) == form
                });
                at.map_or_else(Vec::new, |at| {
                    o.path.iter().skip(at + 1).map(step_text).collect()
                })
            });
            let sisters: BTreeSet<&str> = deep
                .iter()
                .filter_map(|d| under.get(d.as_str()))
                .flatten()
                .copied()
                .filter(|other| *other != id)
                .collect();
            let kin: BTreeSet<Cognate> = deep
                .iter()
                .filter_map(|d| cognates.get(d))
                .flatten()
                .filter(|c| *c.l != *lang || c.w != form)
                .cloned()
                .collect();
            let words = words
                .iter()
                .filter_map(|&i| entries.get(i))
                .map(|e| root_word(e, id))
                .collect();
            let out = RootOut {
                l: lang.to_owned(),
                f: shown,
                q,
                s,
                p: pos,
                g: gloss,
                d: deep,
                a: beyond,
                w: words,
                c: sisters
                    .into_iter()
                    .map(|other| {
                        let n = families.words.get(other).map_or(0, Vec::len);
                        (other.to_owned(), describe(other).2, n)
                    })
                    .collect(),
                z: kin.into_iter().take(80).collect(),
            };
            (id.clone(), out)
        })
        .collect();
    for (deep, roots) in &under {
        let id = format!("{PIE}:{deep}");
        let (_, pos, gloss) = describe(&id);
        pages.push((
            id,
            RootOut {
                l: PIE.to_owned(),
                f: format!("*{deep}"),
                q: String::new(),
                s: Vec::new(),
                p: pos,
                g: gloss,
                d: Vec::new(),
                a: Vec::new(),
                w: Vec::new(),
                c: roots
                    .iter()
                    .map(|r| {
                        let n = families.words.get(*r).map_or(0, Vec::len);
                        ((*r).to_owned(), describe(r).2, n)
                    })
                    .collect(),
                z: cognates
                    .get(*deep)
                    .into_iter()
                    .flatten()
                    .take(200)
                    .cloned()
                    .collect(),
            },
        ));
    }

    let stations = site_data.join("stations");
    let mut roots: Vec<(String, String, String, usize)> = pages
        .par_iter()
        .map(|(id, page)| {
            let n = page.w.len()
                + page.c.iter().map(|c| c.2).sum::<usize>() * usize::from(page.l == PIE);
            (id.clone(), title(id), short(&page.g, 40), n)
        })
        .collect();
    roots.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.0.cmp(&b.0)));
    let mut shards: BTreeMap<u32, BTreeMap<&str, &RootOut<'_>>> = BTreeMap::new();
    for (id, page) in &pages {
        shards.entry(shard(id)).or_default().insert(id, page);
    }
    for (n, shard) in &shards {
        crate::emit::write_json_compact(
            &stations.join("etymons").join(format!("{n}.json")),
            shard,
        )?;
    }

    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut doubts = Vec::new();
    for entry in entries {
        let Some(o) = &entry.origin else { continue };
        let key = match (o.kind, o.clue) {
            (Kind::Unknown, "source") => "own_base",
            (Kind::Unknown, _) => "unknown",
            (Kind::Inherited, "source" | "phrase") => "inherited_source",
            (Kind::Borrowed, "source" | "phrase") => "borrowed_source",
            (Kind::Inherited, _) => "inherited_rule",
            (Kind::Borrowed, _) => "borrowed_rule",
        };
        *counts.entry(key).or_default() += 1;
        let guess = !o.known_root() && !o.origins.is_empty();
        if guess || !o.rivals.is_empty() {
            doubts.push(Doubt {
                w: &entry.word,
                h: entry.h,
                r: o.origins
                    .first()
                    .map(|o| o.root.as_str())
                    .into_iter()
                    .chain(o.rivals.iter().map(String::as_str))
                    .collect(),
                n: guess.then_some(o.weight),
            });
        }
    }
    let mut reasons: BTreeMap<Withheld, usize> = BTreeMap::new();
    for w in withheld {
        *reasons.entry(w.reason).or_default() += 1;
    }
    let mut samples: BTreeMap<Withheld, Vec<(String, String)>> = BTreeMap::new();
    for reason in reasons.keys() {
        let of: Vec<&WithheldWord> = withheld.iter().filter(|w| w.reason == *reason).collect();
        let step = (of.len() / 40).max(1);
        samples.insert(
            *reason,
            of.iter()
                .step_by(step)
                .take(40)
                .map(|w| (w.word.clone(), w.base.clone()))
                .collect(),
        );
    }
    let summary = format!(
        "{} root pages, {counts:?}, {} doubts, withheld {reasons:?}",
        pages.len(),
        doubts.len()
    );
    crate::emit::write_json_compact(&stations.join("doubts.json"), &doubts)?;
    let langs: BTreeMap<&str, String> = graph
        .language_names()
        .map(|(code, name)| {
            (
                code,
                language_name(lexicon, name).unwrap_or_else(|| name.to_owned()),
            )
        })
        .collect();
    crate::emit::write_json_compact(&stations.join("langs.json"), &langs)?;
    crate::emit::write_json_compact(
        &stations.join("etymons.json"),
        &Index {
            roots,
            counts,
            withheld: reasons,
            samples,
        },
    )?;
    let path = out_dir.join("withheld.jsonl");
    let io = |source| CompileError::Io {
        path: path.display().to_string(),
        source,
    };
    let mut file = std::io::BufWriter::new(std::fs::File::create(&path).map_err(io)?);
    for w in withheld {
        let line = serde_json::to_string(w).map_err(|source| CompileError::Serialize {
            path: path.display().to_string(),
            source,
        })?;
        writeln!(file, "{line}").map_err(io)?;
    }
    Ok(summary)
}

/// Rusinskoje imja jazyka iz anglijskogo, slovo za slovom po samomu slovniku:
/// `Old French` -> `staryj francuzskij`, `Proto-Italic` -> `pra-italijskij`.
fn language_name(lexicon: &CompiledLexicon, english: &str) -> Option<String> {
    use ruthenian_core::{Adjective, Animacy, Case, Gender, Number};
    // `Italic` jest jazyk, a `italic` jest kursiv. Imja naroda prinimajet sja,
    // jesli istocznik rusinskogo slovogo toljkujet jego s bolszoj bukvy.
    let names = |found: &str, word: &str| {
        lexicon.first(found, "adj").is_some_and(|entry| {
            entry
                .provenance
                .attested_sources
                .iter()
                .flat_map(|(lang, forms)| forms.iter().map(move |f| (lang, f)))
                .flat_map(|(lang, form)| lexicon.graph.find(lang, form))
                .filter_map(|&i| lexicon.graph.pages().get(i))
                .any(|p| {
                    p.gloss
                        .split(|c: char| !c.is_alphanumeric() && c != '-')
                        .any(|w| w == word)
                })
        })
    };
    let adjective = |word: &str, plain: bool| -> Option<String> {
        let found = lexicon
            .english_headwords
            .get(&(word.to_lowercase(), "adj".to_owned()))
            .filter(|found| plain || names(found, word))?;
        if found.ends_with("yj") || found.ends_with("ij") {
            return Some(found.clone());
        }
        let stem = found.trim_end_matches(['y', 'i']);
        Some(if stem.len() < found.len() {
            format!("{found}j")
        } else {
            Adjective::new(stem).long(
                Case::Nominative,
                Number::Singular,
                Gender::Masculine,
                Animacy::Inanimate,
            )
        })
    };
    let last = english.split(' ').count().saturating_sub(1);
    english
        .split(' ')
        .enumerate()
        .map(|(i, word)| match word.strip_prefix("Proto-") {
            Some(rest) => {
                let parts: Option<Vec<String>> =
                    rest.split('-').map(|w| adjective(w, i < last)).collect();
                Some(format!("pra-{}", parts?.join("-")))
            }
            None => adjective(word, i < last),
        })
        .collect::<Option<Vec<_>>>()
        .map(|words| words.join(" "))
}

fn root_word<'a>(entry: &'a CompiledEntry, root: &str) -> RootWord<'a> {
    let origin = entry.origin.as_ref();
    let own = origin.and_then(|o| o.origins.iter().find(|o| o.root == root));
    let mut route: Vec<&str> = Vec::new();
    for step in own.into_iter().flat_map(|o| &o.path) {
        let at = format!(
            "{}:{}",
            step.lang,
            crate::origin::title_key(&step.lang, &step.form)
        );
        if route.last() != Some(&step.lang.as_str()) {
            route.push(&step.lang);
        }
        if at == root {
            break;
        }
    }
    RootWord {
        w: &entry.word,
        h: entry.h,
        p: &entry.pos,
        r: route.join(" "),
        k: match origin.map(|o| o.kind) {
            Some(Kind::Inherited) => 'i',
            Some(Kind::Borrowed) => 'b',
            _ => 'u',
        },
        q: origin.is_some_and(|o| o.clue != "source"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_root_is_written_as_the_word_it_gave() {
        let words = BTreeSet::from([(0, "vljekti"), (0, "volokti")]);
        assert_eq!(nearest(&words, "voloczj"), Some("volokti"));
        assert_eq!(
            nearest(&BTreeSet::from([(0, "Vjeprj")]), "vjeprj"),
            Some("Vjeprj")
        );
        // `*reťi` "say" and `*reťi` "cut" are two verbs: the first one names the page.
        let twins = BTreeSet::from([(2, "rjegti"), (1, "rjekti")]);
        assert_eq!(nearest(&twins, "rjeczj"), Some("rjekti"));
        assert_eq!(nearest(&BTreeSet::new(), "mok"), None);
    }
}
