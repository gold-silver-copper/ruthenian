//! Root families by time depth (`stations/roots.json` and a page for each root).
//!
//! A root is a set of words the rules of one stage connect, so every member
//! carries the shallowest stage at which it still belongs:
//!
//! - `sla-pro`: a vowel grade or an affix that was productive in Proto-Slavic;
//! - `ine-bsl-pro`: the source names a Slavic base, but the affix was dead by then;
//! - `ine-pro`: only the Indo-European root is shared.
//!
//! The Ruthenian stage is not stored: the generator computes it in the page.
//! Membership always rests on a source page. A word that merely has the
//! predicted spelling (`*nosъ` "nose" beside `*nesti`) is kept apart.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::OnceLock;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use slovnik_phonology::{YatSource, grade_words, normalize_psl, yat_source};

use crate::CompileError;
use crate::layer1::{levelled_infinitive, psl_identity, restore_cited_velar, velar_stem};
use crate::raw::{RawEtymTemplate, RawForm, RawSense, etymology_number};

/// An affix counts as alive in Slavic when it built words there on this many
/// bases. Words inherited from an older stage prove nothing about it.
const PRODUCTIVE: usize = 5;

const PSL: &str = "sla-pro";
const PBS: &str = "ine-bsl-pro";
const PIE: &str = "ine-pro";

/// Words in a source text that mark a claim as less than certain.
const HEDGES: &[&str] = &[
    "perhaps",
    "possibly",
    "uncertain",
    "unclear",
    "disputed",
    "alternatively",
    "according to",
    "unexplained",
    "conflated",
    "probably",
    "likely",
    "may be",
    "might",
];

#[derive(Debug, Default, Deserialize)]
struct Term {
    #[serde(default)]
    word: String,
}

#[derive(Debug, Default, Deserialize)]
struct Node {
    #[serde(default)]
    lang_code: String,
    #[serde(default)]
    word: Option<String>,
    #[serde(default)]
    roman: Option<String>,
    #[serde(default)]
    sense: Option<String>,
    #[serde(default)]
    raw_tags: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    descendants: Vec<Node>,
}

impl Node {
    fn tagged(&self, tag: &str) -> bool {
        self.tags
            .iter()
            .chain(&self.raw_tags)
            .any(|t| t.contains(tag))
    }
}

/// One dictionary page with the fields a family needs.
#[derive(Debug, Default, Deserialize)]
struct Page {
    #[serde(default)]
    word: String,
    #[serde(default)]
    pos: String,
    #[serde(default, deserialize_with = "etymology_number")]
    etymology_number: Option<u32>,
    #[serde(default)]
    etymology_text: Option<String>,
    #[serde(default)]
    etymology_templates: Vec<RawEtymTemplate>,
    #[serde(default)]
    senses: Vec<RawSense>,
    #[serde(default)]
    forms: Vec<RawForm>,
    #[serde(default)]
    descendants: Vec<Node>,
    #[serde(default)]
    derived: Vec<Term>,
    #[serde(default)]
    related: Vec<Term>,
}

impl Page {
    fn gloss(&self) -> String {
        self.senses
            .iter()
            .flat_map(|s| &s.glosses)
            .find(|g| !g.trim().is_empty())
            .cloned()
            .unwrap_or_default()
    }

    fn is_affix(&self) -> bool {
        matches!(
            self.pos.as_str(),
            "suffix" | "prefix" | "interfix" | "infix"
        )
    }

    /// The first sentence of the etymology that hedges.
    fn hedge(&self) -> Option<String> {
        self.etymology_text
            .as_deref()?
            .split(['\n'])
            .flat_map(|line| line.split_inclusive(". "))
            .find(|sentence| hedges(sentence))
            .map(|sentence| sentence.trim().to_owned())
    }
}

/// Whether a sentence hedges in its own words. A quoted gloss (“great, mighty”)
/// says what a word means, not how sure the author is.
fn hedges(sentence: &str) -> bool {
    let mut own = String::from(" ");
    let mut quoted = false;
    for c in sentence.chars() {
        match c {
            '“' => quoted = true,
            '”' => quoted = false,
            _ if quoted => {}
            c if c.is_alphanumeric() => own.extend(c.to_lowercase()),
            _ if own.ends_with(' ') => {}
            _ => own.push(' '),
        }
    }
    own.push(' ');
    HEDGES.iter().any(|h| own.contains(&format!(" {h} ")))
}

/// The steps of a descent as shown. A source may name only the language of a
/// step (`-` or nothing for the word), and may name one step twice.
fn shown_steps(steps: &[(String, String)]) -> Vec<String> {
    let mut out: Vec<String> = steps
        .iter()
        .map(|(lang, form)| match form.as_str() {
            "" | "-" => lang.clone(),
            form => format!("{lang}:{form}"),
        })
        .collect();
    out.dedup();
    out
}

/// A word another page cites: its language, form and sense id.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Citation {
    lang: String,
    form: String,
    id: Option<String>,
}

/// Every starred form in a template argument, with the language in force there:
/// `ine-bsl-pro:*tek-<id:flow><ety:inh<ine-pro:*tekʷ->>` cites two.
fn citations(arg: &str, default_lang: &str) -> Vec<Citation> {
    let mut lang = default_lang.to_owned();
    let mut out = Vec::new();
    for (at, _) in arg.match_indices('*') {
        let (before, rest) = arg.split_at(at);
        let token = before
            .rsplit(['<', '>', ',', ' ', '(', '\n'])
            .next()
            .unwrap_or("");
        match token.strip_suffix(':') {
            Some("alt" | "t" | "id" | "ref" | "text") => continue,
            Some(code) => code.clone_into(&mut lang),
            None if token.is_empty() => {}
            None => continue,
        }
        let rest = rest.trim_start_matches('*');
        let end = rest
            .find(['<', '>', ',', ' ', ')', ';', '\n'])
            .unwrap_or(rest.len());
        let (form, tail) = rest.split_at(end);
        let id = tail
            .strip_prefix("<id:")
            .and_then(|t| t.split_once('>'))
            .map(|(id, _)| id.to_owned());
        if !form.is_empty() {
            out.push(Citation {
                lang: lang.clone(),
                form: form.to_owned(),
                id,
            });
        }
    }
    out
}

/// The spelling a Proto-Slavic word is looked up by: no accents, and optional
/// sounds written out (`*o(b)tokъ` is `obtokъ`).
fn key(word: &str) -> String {
    normalize_psl(word).replace(['(', ')'], "")
}

/// Whether a derivative can contain its base: it keeps the base's first
/// consonants, up to palatalization. A page that merely compares another
/// formation (`*čędo`: "as `*stati` + `*-do`") fails this.
fn keeps_onset(word: &str, base: &str) -> bool {
    let base = hardened(base);
    let onset: String = base
        .chars()
        .take_while(|c| !"aeiouyěęǫъь".contains(*c))
        .collect();
    hardened(word).contains(&onset)
}

/// Whether the etymology text names the verb or its root, other than to deny it.
fn mentions(page: &Page, verb: &str, roots: &BTreeSet<String>) -> bool {
    page.etymology_text
        .iter()
        .flat_map(|text| text.split('\n'))
        .flat_map(|line| line.split(". "))
        .filter(|sentence| {
            let low = sentence.to_lowercase();
            ![
                "not ",
                "unrelated",
                "different",
                "homonym",
                "compare",
                "cf.",
            ]
            .iter()
            .any(|no| low.contains(no))
        })
        .flat_map(|sentence| citations(sentence, PSL))
        .any(|c| key(&c.form) == verb || roots.contains(&c.form))
}

/// Positional arguments of a template after the page's own language.
fn positional(t: &RawEtymTemplate) -> Vec<(usize, &str)> {
    let mut args: Vec<(usize, &str)> = t
        .args
        .iter()
        .filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?)))
        .filter(|(n, v)| *n > 1 && !v.is_empty())
        .collect();
    args.sort_unstable();
    args
}

/// The ancestors a page claims, in any language.
fn ancestors(page: &Page) -> BTreeSet<Citation> {
    let mut out = BTreeSet::new();
    for t in &page.etymology_templates {
        let args = positional(t);
        match t.name.as_str() {
            "etymon" | "ety" => {
                // An unmarked form is in the page's own language.
                let own = t.arg_str("1").unwrap_or(PSL);
                for (_, arg) in args {
                    out.extend(citations(arg, own));
                }
            }
            "inh" | "inh+" | "der" | "der+" | "bor" | "bor+" | "root" | "PIE root" | "dercat"
            | "uder" => {
                let mut args = args.into_iter();
                let lang = args.next().map_or("", |(_, lang)| lang);
                for (_, arg) in args {
                    out.extend(citations(arg, lang));
                }
            }
            _ => {}
        }
    }
    out
}

/// How the source splits a word: its parts, and whether that is only a surface analysis.
fn splits(page: &Page) -> Vec<Vec<Citation>> {
    page.etymology_templates
        .iter()
        .filter_map(|t| {
            let args = positional(t);
            let affixal = match t.name.as_str() {
                "affix" | "af" | "suffix" | "suf" | "surf" | "prefix" | "pre" | "deverbal" => true,
                "etymon" | "ety" => args.iter().any(|(_, a)| {
                    a.starts_with(":af") || a.starts_with(":deverbal") || a.starts_with(":surf")
                }),
                _ => false,
            };
            affixal.then(|| {
                args.iter()
                    // A nested ancestor belongs to the part, not to the word.
                    .filter_map(|(_, a)| {
                        let part = citations(a, PSL).into_iter().next()?;
                        (part.lang == PSL).then_some(part)
                    })
                    .collect::<Vec<_>>()
            })
        })
        .chain(page.etymology_text.iter().flat_map(|text| {
            text.match_indices("orphologically *")
                .filter_map(|(at, _)| {
                    let (_, rest) = text.split_at(at);
                    let sentence = rest.split(['.', '\n', ',']).next()?;
                    sentence.contains(" + *").then(|| citations(sentence, PSL))
                })
        }))
        .filter(|parts| !parts.is_empty())
        .collect()
}

fn bound(form: &str) -> bool {
    form.starts_with('-') || form.ends_with('-')
}

/// Proto-Slavic pages and the links between them.
struct Slavic {
    pages: Vec<Page>,
    by_word: BTreeMap<String, Vec<usize>>,
    /// Page -> (base page, affixes, whether the citation fits several homonyms).
    bases: BTreeMap<usize, Vec<(usize, Vec<String>, bool)>>,
    /// Affix -> number of distinct bases it built new Slavic words on.
    productivity: BTreeMap<String, usize>,
    /// Every affix in use -> the parts of speech it builds, by what it builds
    /// them on: `-ъkъ` makes nouns of nouns and adjectives of adjectives.
    affixes: BTreeMap<String, BTreeMap<(String, String), usize>>,
    /// Page -> the Indo-European roots it names, and whether it is inherited.
    origins: OnceLock<Vec<(BTreeSet<String>, bool)>>,
}

/// A word's stem before its last affix, and that affix without its hyphen.
fn stems(word: &str) -> Vec<&str> {
    let Some(bare) = word.strip_suffix("ti") else {
        return vec![
            word.strip_suffix(|c| "aeiouyěęǫъь".contains(c))
                .unwrap_or(word),
        ];
    };
    let mut stems = vec![bare];
    // `*stojati` builds on `stoj-` as well as on `stoja-`.
    stems.extend(bare.strip_suffix(['a', 'i', 'ě']));
    stems
}

/// Consonants before palatalization, for comparing a base with its derivative.
fn hardened(word: &str) -> String {
    word.chars()
        .map(|c| match c {
            'č' | 'c' => 'k',
            'ž' => 'g',
            'š' => 'x',
            c => c,
        })
        .collect()
}

fn is_verb(word: &str) -> bool {
    word.ends_with("ti") || word.ends_with("ťi")
}

/// Step kind, verb on verb, stem length, the listing page itself, verb base.
type Rank = (u8, bool, usize, bool, bool);

/// Where a listed word hangs in its family.
struct Place {
    base: String,
    affixes: Vec<String>,
}

impl Slavic {
    fn new(pages: Vec<Page>) -> Self {
        let mut by_word: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, page) in pages.iter().enumerate() {
            if !page.is_affix() && page.pos != "prep" {
                by_word.entry(key(&page.word)).or_default().push(i);
            }
        }
        let mut slavic = Self {
            pages,
            by_word,
            bases: BTreeMap::new(),
            productivity: BTreeMap::new(),
            affixes: BTreeMap::new(),
            origins: OnceLock::new(),
        };
        let mut built: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        let mut builds = slavic.verb_prefixes();
        for (i, page) in slavic.pages.iter().enumerate() {
            if page.is_affix() {
                continue;
            }
            let inherited = ancestors(page)
                .iter()
                .any(|c| (c.lang == PBS || c.lang == PIE) && !bound(&c.form));
            for parts in splits(page) {
                let (affixes, free): (Vec<_>, Vec<_>) =
                    parts.into_iter().partition(|p| bound(&p.form));
                // Two free parts make a compound, which has no single root.
                let [base] = free.as_slice() else { continue };
                let Some((base, ambiguous)) = slavic.resolve(base) else {
                    continue;
                };
                let kept = slavic
                    .page(base)
                    .is_some_and(|b| keeps_onset(&key(&page.word), &key(&b.word)));
                if base == i || !kept {
                    continue;
                }
                let affixes: Vec<String> = affixes.iter().map(|a| normalize_psl(&a.form)).collect();
                let on = slavic.page(base).map_or("", |b| b.pos.as_str());
                for affix in &affixes {
                    *builds
                        .entry(affix.clone())
                        .or_default()
                        .entry((on.to_owned(), page.pos.clone()))
                        .or_default() += 1;
                }
                for affix in affixes.iter().filter(|_| !inherited) {
                    built.entry(affix.clone()).or_default().insert(base);
                }
                let known = slavic.bases.entry(i).or_default();
                if !known.iter().any(|(b, ..)| *b == base) {
                    known.push((base, affixes, ambiguous));
                }
            }
        }
        slavic.affixes = builds;
        slavic.productivity = built.into_iter().map(|(k, v)| (k, v.len())).collect();
        slavic
    }

    fn page(&self, i: usize) -> Option<&Page> {
        self.pages.get(i)
    }

    /// The roots page `i` names, and whether it continues an older word.
    fn origin(&self, i: usize, pie: &Pie) -> (&BTreeSet<String>, bool) {
        static NONE: BTreeSet<String> = BTreeSet::new();
        let read = |page: &Page| {
            let old = ancestors(page)
                .iter()
                .any(|c| c.lang == PBS || c.lang == PIE);
            (pie.roots_of(page), old)
        };
        self.origins
            .get_or_init(|| self.pages.iter().map(read).collect())
            .get(i)
            .map_or((&NONE, false), |(roots, old)| (roots, *old))
    }

    /// Words no other Slavic word explains: each may head a family.
    fn heads(&self) -> Vec<usize> {
        let used: BTreeSet<usize> = self.bases.values().flatten().map(|(b, ..)| *b).collect();
        (0..self.pages.len())
            .filter(|i| !self.bases.contains_key(i))
            .filter(|&i| {
                self.page(i).is_some_and(|p| {
                    p.pos == "verb"
                        || (matches!(p.pos.as_str(), "noun" | "adj") && used.contains(&i))
                })
            })
            .collect()
    }

    /// The page a citation means. Homonyms are told apart by sense id; a
    /// citation without one is reported as ambiguous.
    fn resolve(&self, cited: &Citation) -> Option<(usize, bool)> {
        let found = self.by_word.get(&key(&cited.form))?;
        let named = found.iter().copied().find(|&i| {
            cited.id.is_some()
                && self.page(i).is_some_and(|p| {
                    p.etymology_templates
                        .iter()
                        .any(|t| t.arg_str("id") == cited.id.as_deref())
                })
        });
        match named {
            Some(i) => Some((i, false)),
            None => found.first().map(|&i| (i, found.len() > 1)),
        }
    }

    /// Productive prefixes and suffixes; no affix at all is a bare conversion.
    fn alive(&self, affixes: &[String]) -> bool {
        affixes
            .iter()
            .all(|a| self.productivity.get(a).copied().unwrap_or(0) >= PRODUCTIVE)
    }

    fn id(&self, i: usize) -> String {
        self.page(i)
            .map(|p| psl_identity(&p.word, p.etymology_number))
            .unwrap_or_default()
    }

    /// Prefixes the verbs themselves show, since few have a page: whatever
    /// stands before another verb in enough words (`*o-`, `*za-`).
    fn verb_prefixes(&self) -> BTreeMap<String, BTreeMap<(String, String), usize>> {
        let verb = || ("verb".to_owned(), "verb".to_owned());
        let words: BTreeSet<String> = self
            .pages
            .iter()
            .flat_map(|p| std::iter::once(&p.word).chain(p.derived.iter().map(|d| &d.word)))
            .map(|w| key(w))
            .filter(|w| is_verb(w) && is_psl_spelling(w))
            .collect();
        let mut found: BTreeMap<String, BTreeMap<(String, String), usize>> = BTreeMap::new();
        for word in &words {
            for (at, _) in word.char_indices().skip(1) {
                let (prefix, rest) = word.split_at(at);
                if rest.chars().count() > 3 && words.contains(rest) {
                    *found
                        .entry(format!("{prefix}-"))
                        .or_default()
                        .entry(verb())
                        .or_default() += 1;
                }
            }
        }
        found.retain(|_, uses| uses.values().sum::<usize>() >= PRODUCTIVE);
        found
    }

    /// The part of speech an affix mostly makes of such a base.
    fn makes(&self, affix: &str, on: &str) -> Option<&str> {
        let uses = self.affixes.get(affix)?;
        let most = |same: bool| {
            uses.iter()
                .filter(|((from, _), _)| !same || from == on)
                .max_by_key(|((_, to), n)| (**n, std::cmp::Reverse(to)))
                .map(|((_, to), _)| to.as_str())
        };
        most(true).or_else(|| most(false))
    }

    /// The affix a spelling stands for, up to palatalization at the seam.
    fn affix(&self, tail: &str, hard: &str) -> Option<String> {
        let exact = format!("-{tail}");
        if self.affixes.contains_key(&exact) {
            return Some(exact);
        }
        let hard = format!("-{hard}");
        self.affixes.keys().find(|a| hardened(a) == hard).cloned()
    }

    /// The nearest base of a word that a page lists without splitting it, best
    /// first: the owner with a prefix, a suffix (`*nastati` -> `*nastavati`), a
    /// prefix and suffix on the owner, then the same on another word. `None`
    /// when no known affix explains the word.
    fn place(&self, word: &str, owner: &str, bases: &BTreeSet<String>) -> Option<Place> {
        let whole = hardened(word);
        let suffix = |skip: usize, stem: &str, base: &str| -> Option<String> {
            // Hardening keeps the number of letters, not of bytes.
            let at = skip + stem.chars().count();
            let tail = |w: &str| w.chars().skip(at).collect::<String>();
            let hard = tail(&whole);
            // A bare ending on another noun only changes its gender or number.
            let ending = hard.chars().count() < 2 && !is_verb(base);
            let same: String = whole.chars().skip(skip).take(at - skip).collect();
            if ending || hard.is_empty() || same != stem || tail(word) == "ti" {
                return None;
            }
            self.affix(&tail(word), &hard)
        };
        let prefixes: Vec<&str> = self
            .affixes
            .keys()
            .filter_map(|a| a.strip_suffix('-'))
            .filter(|p| !p.is_empty() && !p.starts_with('-') && word.starts_with(p))
            .collect();
        let mut best: Option<(Rank, Place)> = None;
        for base in bases.iter().filter(|b| b.as_str() != word) {
            // Only a verb may be longer than the noun made from it.
            let longer = base.chars().count() >= word.chars().count();
            if longer && (is_verb(word) || !is_verb(base)) {
                continue;
            }
            let owned = base == owner;
            let kin = is_verb(word) && is_verb(base);
            let mut offer = |step: u8, stem: usize, affixes: Vec<String>| {
                let rank = (step, kin, stem, owned, is_verb(base));
                if best.as_ref().is_none_or(|(top, _)| rank > *top) {
                    best = Some((
                        rank,
                        Place {
                            base: base.clone(),
                            affixes,
                        },
                    ));
                }
            };
            for prefix in prefixes
                .iter()
                .filter(|p| word.strip_prefix(**p) == Some(base))
            {
                offer(if owned { 4 } else { 1 }, 0, vec![format!("{prefix}-")]);
            }
            for stem in stems(&hardened(base)) {
                if let Some(affix) = suffix(0, stem, base) {
                    offer(3, stem.len(), vec![affix]);
                }
                for prefix in prefixes
                    .iter()
                    .filter(|p| word.strip_prefix(**p) != Some(base))
                {
                    if let Some(affix) = suffix(prefix.chars().count(), stem, base) {
                        let step = if owned { 2 } else { 0 };
                        offer(step, stem.len(), vec![format!("{prefix}-"), affix]);
                    }
                }
            }
        }
        best.map(|(_, place)| place)
    }

    /// Places every listed word (word -> owner) among the known ones.
    fn places(
        &self,
        listed: &BTreeMap<String, String>,
        paged: &BTreeSet<String>,
    ) -> BTreeMap<String, Place> {
        let settle = |bases: &BTreeSet<String>, verbs: bool| -> BTreeMap<String, Place> {
            listed
                .iter()
                .filter(|(word, _)| is_verb(word) == verbs)
                .filter_map(|(word, owner)| Some((word.clone(), self.place(word, owner, bases)?)))
                .collect()
        };
        let mut bases: BTreeSet<String> = paged.iter().chain(listed.keys()).cloned().collect();
        let mut out = settle(&bases, true);
        // A verb made from a noun is never the base of that noun's own family.
        bases.retain(|b| {
            paged.contains(b) || !is_verb(b) || out.get(b).is_some_and(|p| is_verb(&p.base))
        });
        let nouns = settle(&bases, false);
        // An unexplained word explains nothing else.
        bases.retain(|b| is_verb(b) || paged.contains(b) || nouns.contains_key(b));
        out.extend(settle(&bases, false));
        // The rest are other forms of the word they share the longest stem with.
        for word in listed.keys() {
            if out.contains_key(word) {
                continue;
            }
            let near = bases
                .iter()
                .filter(|b| *b != word)
                .flat_map(|b| {
                    let found: Vec<_> = stems(b).into_iter().map(|s| (s.len(), b)).collect();
                    found
                })
                .filter(|(n, b)| *n > 1 && word.get(..*n) == b.get(..*n))
                .max_by_key(|(n, b)| (*n, std::cmp::Reverse(*b)));
            if let Some((_, base)) = near {
                let place = Place {
                    base: base.clone(),
                    affixes: Vec::new(),
                };
                out.insert(word.clone(), place);
            }
        }
        // Whatever still runs in a circle goes back to its owner.
        let circular: Vec<String> = out
            .keys()
            .filter(|word| {
                let mut at = *word;
                for _ in 0..=out.len() {
                    match out.get(at) {
                        Some(place) => at = &place.base,
                        None => return false,
                    }
                }
                true
            })
            .cloned()
            .collect();
        for word in circular {
            out.remove(&word);
        }
        out
    }

    /// Whether the source itself connects a word to a base.
    fn sourced(&self, word: usize, base: usize, roots: &BTreeSet<String>, pie: &Pie) -> bool {
        self.bases
            .get(&word)
            .is_some_and(|b| b.iter().any(|(b, ..)| *b == base))
            || self.page(base).zip(self.page(word)).is_some_and(|(b, w)| {
                let lists = |page: &Page, name: &str| {
                    page.derived
                        .iter()
                        .chain(&page.related)
                        .any(|d| key(&d.word) == name)
                };
                lists(b, &key(&w.word))
                    || lists(w, &key(&b.word))
                    || !self.origin(word, pie).0.is_disjoint(roots)
                    || mentions(w, &key(&b.word), roots)
            })
    }
}

/// Indo-European root pages, by exact form. `*h₁neḱ-` and `*neḱ-` are different roots.
struct Pie {
    pages: BTreeMap<String, Page>,
    /// Indo-European word -> the roots its own page names: `*sth₂éh₁yeti` -> `*steh₂-`.
    words: BTreeMap<String, BTreeSet<String>>,
    /// Balto-Slavic word -> the roots its own page names.
    baltic: BTreeMap<String, BTreeSet<String>>,
}

impl Pie {
    fn new(pages: Vec<Page>, baltic: &[Page]) -> Self {
        let (roots, words): (Vec<_>, Vec<_>) = pages.into_iter().partition(|p| p.pos == "root");
        let bare = |p: &Page| p.word.trim_start_matches('*').to_owned();
        let mut pie = Self {
            pages: roots.into_iter().map(|p| (bare(&p), p)).collect(),
            words: BTreeMap::new(),
            baltic: BTreeMap::new(),
        };
        let mut named: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for word in words.iter().filter(|p| !p.is_affix()) {
            named
                .entry(bare(word))
                .or_default()
                .extend(pie.named_by(word));
        }
        pie.words = named;
        pie.baltic = baltic
            .iter()
            .map(|p| (unaccented(&p.word), pie.named_by(p)))
            .collect();
        pie
    }

    fn named_by(&self, page: &Page) -> BTreeSet<String> {
        ancestors(page)
            .into_iter()
            .filter(|c| c.lang == PIE)
            .flat_map(|c| {
                if self.pages.contains_key(&c.form) {
                    BTreeSet::from([c.form])
                } else {
                    self.words.get(&c.form).cloned().unwrap_or_default()
                }
            })
            .collect()
    }

    /// The roots a page names, itself or through its Balto-Slavic ancestor.
    fn roots_of(&self, page: &Page) -> BTreeSet<String> {
        let mut roots = self.named_by(page);
        for c in ancestors(page).iter().filter(|c| c.lang == PBS) {
            roots.extend(
                self.baltic
                    .get(&unaccented(&c.form))
                    .into_iter()
                    .flatten()
                    .cloned(),
            );
        }
        roots
    }
}

/// A Balto-Slavic form without accent marks, which pages write differently.
fn unaccented(form: &str) -> String {
    form.trim_start_matches('*')
        .chars()
        .filter_map(|c| match c {
            '\u{0300}'..='\u{036F}' => None,
            'á' | 'à' | 'ã' => Some('a'),
            'é' | 'è' | 'ẽ' => Some('e'),
            'í' | 'ì' => Some('i'),
            'ú' | 'ù' => Some('u'),
            'ḗ' | 'ḕ' => Some('ē'),
            c => Some(c),
        })
        .collect()
}

#[derive(Debug, Serialize)]
struct Ancestor {
    stage: &'static str,
    form: String,
    gloss: String,
    source: String,
}

#[derive(Debug, Serialize)]
struct Member {
    id: String,
    word: String,
    /// The form the sound laws read: `*obteťi` is `*obtekti`.
    form: String,
    pos: String,
    gloss: String,
    /// The shallowest stage at which the word still belongs to the root.
    stage: &'static str,
    /// `grade`, `affix`, `listed` or `shared`.
    link: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    affixes: Vec<String>,
    /// Bases the source gives the least productive of those affixes.
    #[serde(skip_serializing_if = "Option::is_none")]
    productivity: Option<usize>,
    base: String,
    source: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    rivals: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    doubt: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct Relative {
    lang: String,
    word: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    roman: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    gloss: String,
    /// The older formation it continues, or the languages a loan came through.
    via: Vec<String>,
    stage: &'static str,
    source: String,
    /// Other roots the source offers for the same word.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    rivals: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    doubt: Option<String>,
}

#[derive(Debug, Serialize)]
struct Root {
    id: String,
    word: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    number: Option<u32>,
    pos: String,
    /// The word as cited, an infinitive with its own consonant: `*teťi` is `*tekti`.
    citation: String,
    stem: String,
    vowel: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    yat: Option<YatSource>,
    gloss: String,
    ancestors: Vec<Ancestor>,
    members: Vec<Member>,
    slavic: Vec<Relative>,
    relatives: Vec<Relative>,
    loans: Vec<Relative>,
}

/// What became of one word the vowel-grade rule predicts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    /// The word exists and a source connects it to the verb.
    Hit,
    /// The word exists and its source names another origin.
    OtherRoot,
    /// The word exists and its source does not say where it is from.
    Unsourced,
    /// No such Proto-Slavic word is recorded.
    Gap,
}

#[derive(Debug, Serialize)]
struct Prediction {
    verb: String,
    stem: String,
    word: String,
    outcome: Outcome,
    #[serde(skip_serializing_if = "String::is_empty")]
    gloss: String,
}

#[derive(Debug, Serialize)]
struct Doubt {
    root: String,
    word: String,
    reason: String,
    quote: String,
}

#[derive(Debug, Serialize)]
struct RootsFile {
    roots: Vec<RootLine>,
    review: Vec<Doubt>,
    grades: Vec<Prediction>,
}

/// One root in the list of all; its page is `stations/roots/<file>.json`.
#[derive(Debug, Serialize)]
struct RootLine {
    id: String,
    citation: String,
    /// The word the sound laws make of it.
    word: String,
    gloss: String,
    file: usize,
    /// How many sourced words Proto-Slavic itself connects.
    words: usize,
    doubts: usize,
    /// The Ruthenian words of the family at every stage, to find it by.
    family: Vec<String>,
}

#[derive(Debug, Serialize)]
struct RootPage<'a> {
    root: &'a Root,
    review: Vec<&'a Doubt>,
}

fn read_pages(path: &Path, mut keep: impl FnMut(&str) -> bool) -> Result<Vec<Page>, CompileError> {
    let io = |source| CompileError::Io {
        path: path.display().to_string(),
        source,
    };
    let mut pages = Vec::new();
    if !path.exists() {
        return Ok(pages);
    }
    for line in BufReader::with_capacity(1 << 20, File::open(path).map_err(io)?).lines() {
        let line = line.map_err(io)?;
        if keep(&line) {
            pages.extend(serde_json::from_str::<Page>(&line));
        }
    }
    Ok(pages)
}

/// The root's stem: `tek` from `*teťi`, `ved` from `*vesti`, `sta` from `*stati`.
fn verb_stem(page: &Page) -> Option<String> {
    const VOWELS: &str = "aeiouyěęǫъь";
    let word = normalize_psl(&page.word);
    let participles = page
        .forms
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "l-participle"))
        .map(|f| f.form.as_str());
    if let Some(stem) = velar_stem(&word, participles) {
        return Some(stem);
    }
    let word = levelled_infinitive(&word, &page.forms).unwrap_or(word);
    let bare = word.strip_suffix("ti")?;
    let bare = ["a", "ě", "nǫ"]
        .iter()
        .find_map(|theme| {
            bare.strip_suffix(theme)
                .filter(|root| root.contains(|c| VOWELS.contains(c)))
        })
        .unwrap_or(bare);
    if bare.ends_with('s') {
        // `-sti` hides `d` and `t`; the first person shows them.
        let onset = bare.trim_end_matches('s');
        let present = page.forms.iter().find_map(|f| {
            let form = normalize_psl(&f.form);
            let stem = form.strip_suffix('ǫ')?;
            let coda = stem.strip_prefix(onset)?;
            matches!(coda, "d" | "t" | "s" | "z").then(|| stem.to_owned())
        });
        if let Some(stem) = present {
            return Some(stem);
        }
    }
    Some(bare.to_owned())
}

fn is_psl_spelling(word: &str) -> bool {
    word.ends_with(|c| "aeiouyěęǫъь".contains(c))
        && word
            .chars()
            .all(|c| "abcdefghijklmnoprstuvxyzěęǫъьčšžťďľňřś".contains(c))
}

/// Builds one root page from the word that heads the family.
fn build_root(head: usize, slavic: &Slavic, pie: &Pie, baltic: &[Page]) -> Option<Root> {
    let page = slavic.page(head)?;
    let word = key(&page.word);
    let stem = if page.pos == "verb" {
        verb_stem(page)?
    } else {
        (*stems(&word).first()?).to_owned()
    };
    let velar = BTreeMap::from([(word.clone(), format!("{stem}ti"))]);
    let form = |word: &str| {
        let restored = word
            .ends_with("ťi")
            .then(|| restore_cited_velar(word, &velar))
            .flatten();
        format!("*{}", restored.as_deref().unwrap_or(word))
    };
    let cited = ancestors(page);
    let bsl = cited.iter().find(|c| c.lang == PBS);
    let roots = slavic.origin(head, pie).0.clone();
    let vowel = stem.chars().find(|c| "aeiouyěęǫъь".contains(*c))?;
    let yat = (vowel == 'ě').then(|| bsl.map_or(YatSource::Unknown, |c| yat_source(&c.form)));
    let source = format!("{PSL}:{}", page.word);

    let mut line = Vec::new();
    if let Some(c) = bsl {
        let gloss = baltic
            .iter()
            .find(|p| unaccented(&p.word) == unaccented(&c.form))
            .map(Page::gloss)
            .unwrap_or_default();
        line.push(Ancestor {
            stage: PBS,
            form: format!("*{}", c.form),
            gloss,
            source: source.clone(),
        });
    }
    for root in &roots {
        line.push(Ancestor {
            stage: PIE,
            form: format!("*{root}"),
            gloss: pie.pages.get(root).map(Page::gloss).unwrap_or_default(),
            source: source.clone(),
        });
    }

    let mut members: BTreeMap<String, Member> = BTreeMap::new();
    let mut family = BTreeSet::from([head]);
    let describe = |i: usize, base: usize, stage, link, affixes: Vec<String>| -> Option<Member> {
        let page = slavic.page(i)?;
        let own = slavic.origin(i, pie).0;
        let ambiguous = slavic
            .bases
            .get(&i)
            .is_some_and(|b| b.iter().any(|(b, _, twin)| *b == base && *twin));
        let base_id = slavic.id(base);
        // A head that names no older root contradicts none.
        let rivals: Vec<String> = own
            .difference(&roots)
            .filter(|_| !roots.is_empty())
            .map(|r| format!("*{r}"))
            .chain(
                slavic
                    .bases
                    .get(&i)
                    .into_iter()
                    .flatten()
                    .filter(|(b, ..)| *b != base)
                    .map(|(b, ..)| slavic.id(*b))
                    .filter(|id| *id != base_id),
            )
            .collect();
        let productivity = affixes
            .iter()
            .map(|a| slavic.productivity.get(a).copied().unwrap_or(0))
            .min();
        Some(Member {
            id: slavic.id(i),
            word: format!("*{}", key(&page.word)),
            form: form(&key(&page.word)),
            pos: page.pos.clone(),
            gloss: page.gloss(),
            stage,
            link,
            affixes,
            productivity,
            base: slavic.id(base),
            source: format!("{PSL}:{}", page.word),
            rivals,
            doubt: page
                .hedge()
                .or_else(|| ambiguous.then(|| format!("{}?", slavic.id(base)))),
        })
    };

    // Vowel grades, then productive affixes on anything already in the family.
    let grades = if page.pos == "verb" {
        grade_words(&stem, yat.unwrap_or(YatSource::Unknown))
    } else {
        Vec::new()
    };
    for grade in grades {
        for &i in slavic
            .by_word
            .get(grade.proto.trim_start_matches('*'))
            .into_iter()
            .flatten()
        {
            if slavic.sourced(i, head, &roots, pie) && family.insert(i) {
                members.extend(
                    describe(i, head, PSL, "grade", vec![grade.affix.clone()])
                        .map(|m| (m.id.clone(), m)),
                );
            }
        }
    }
    loop {
        let before = family.len();
        for (&i, bases) in &slavic.bases {
            if family.contains(&i) {
                continue;
            }
            let link = bases
                .iter()
                .find(|(b, affixes, _)| family.contains(b) && slavic.alive(affixes));
            if let Some((base, affixes, _)) = link {
                family.insert(i);
                members.extend(
                    describe(i, *base, PSL, "affix", affixes.clone()).map(|m| (m.id.clone(), m)),
                );
            }
        }
        if family.len() == before {
            break;
        }
    }
    // Dead affixes join one stage down; a bare shared root joins at the bottom.
    let mut stages: BTreeMap<usize, &'static str> = family.iter().map(|&i| (i, PSL)).collect();
    for (i, page) in slavic.pages.iter().enumerate() {
        if page.is_affix() || family.contains(&i) {
            continue;
        }
        let dead = slavic
            .bases
            .get(&i)
            .into_iter()
            .flatten()
            .find(|(b, ..)| family.contains(b));
        let found = match dead {
            Some((base, affixes, _)) => {
                let stage = if slavic.origin(i, pie).1 { PBS } else { PSL };
                describe(i, *base, stage, "affix", affixes.clone())
            }
            None if !slavic.origin(i, pie).0.is_disjoint(&roots) => {
                describe(i, head, PIE, "shared", Vec::new())
            }
            None => None,
        };
        if let Some(m) = found {
            stages.insert(i, m.stage);
            members.insert(m.id.clone(), m);
        }
    }
    // What a deeper word built in Slavic follows it (`*prostъ` -> `*prostiti`),
    // also when the page names only the root they share.
    loop {
        let mut moved = false;
        for (&i, bases) in &slavic.bases {
            let direct = members
                .get(&slavic.id(i))
                .is_none_or(|m| m.link == "shared");
            if family.contains(&i) || !direct {
                continue;
            }
            let link = bases.iter().find_map(|(b, affixes, _)| {
                let stage = stages.get(b)?;
                slavic.alive(affixes).then_some((*b, *stage, affixes))
            });
            if let Some((base, stage, affixes)) = link {
                stages.insert(i, stage);
                members.extend(
                    describe(i, base, stage, "affix", affixes.clone()).map(|m| (m.id.clone(), m)),
                );
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }

    // Words a family page lists without a page of their own, each under the
    // nearest base the family has.
    let mut listed: BTreeMap<String, (usize, &'static str)> = BTreeMap::new();
    for (&base, &stage) in &stages {
        let Some(owner) = slavic.page(base) else {
            continue;
        };
        let words: Vec<String> = owner.derived.iter().map(|d| key(&d.word)).collect();
        // A list with modern words in it is a descendants table read as one.
        if !words.iter().all(|w| is_psl_spelling(w)) {
            continue;
        }
        for word in words {
            if !slavic.by_word.contains_key(&word) {
                listed.entry(word).or_insert((base, stage));
            }
        }
    }
    let paged: BTreeMap<String, (String, &'static str)> = stages
        .iter()
        .filter_map(|(&i, &stage)| Some((key(&slavic.page(i)?.word), (slavic.id(i), stage))))
        .collect();
    let owners: BTreeMap<String, String> = listed
        .iter()
        .filter_map(|(word, (owner, _))| Some((word.clone(), key(&slavic.page(*owner)?.word))))
        .collect();
    let places = slavic.places(&owners, &paged.keys().cloned().collect());
    // What each listed word is follows from its base and last affix.
    let pos_of = |word: &str| -> String {
        let mut path = Vec::new();
        let mut at = word;
        while let Some(place) = places.get(at) {
            path.push(place);
            at = &place.base;
        }
        let paged_pos = slavic
            .by_word
            .get(at)
            .and_then(|found| slavic.page(*found.first()?))
            .map(|p| p.pos.clone());
        let start =
            paged_pos.unwrap_or_else(|| if is_verb(at) { "verb" } else { "noun" }.to_owned());
        // With no known affix the class is unknown too: a noun is the usual case.
        path.iter().rev().fold(start, |on, place| {
            place
                .affixes
                .last()
                .and_then(|a| slavic.makes(a, &on))
                .unwrap_or("noun")
                .to_owned()
        })
    };
    for (word, (owner, own_stage)) in &listed {
        let Some(page) = slavic.page(*owner) else {
            continue;
        };
        let place = places.get(word);
        // A word is no older than the deepest step under it.
        let mut stage = *own_stage;
        let mut at = place;
        while let Some(step) = at {
            if let Some((_, deeper)) = paged.get(&step.base) {
                stage = if [stage, *deeper].contains(&PIE) {
                    PIE
                } else if [stage, *deeper].contains(&PBS) {
                    PBS
                } else {
                    PSL
                };
            }
            at = places.get(&step.base);
        }
        let pos = if is_verb(word) {
            "verb".to_owned()
        } else {
            pos_of(word)
        };
        let id = format!("*{word}");
        members.insert(
            id.clone(),
            Member {
                word: id.clone(),
                form: form(word),
                id,
                pos,
                gloss: String::new(),
                stage,
                link: "listed",
                affixes: place.map(|p| p.affixes.clone()).unwrap_or_default(),
                productivity: None,
                base: place.map_or_else(
                    || slavic.id(*owner),
                    |p| {
                        paged
                            .get(&p.base)
                            .map_or_else(|| format!("*{}", p.base), |(id, _)| id.clone())
                    },
                ),
                source: format!("{PSL}:{}", page.word),
                rivals: Vec::new(),
                doubt: None,
            },
        );
    }
    let mut slavic_words = Vec::new();
    collect_slavic(&page.descendants, &source, false, &mut slavic_words);
    let mut relatives = BTreeSet::new();
    let mut loans = BTreeSet::new();
    for root in &roots {
        if let Some(p) = pie.pages.get(root) {
            let from = format!("{PIE}:{root}");
            collect_relatives(&p.descendants, &from, None, &mut relatives, &mut loans);
        }
    }
    Some(Root {
        id: slavic.id(head),
        word: format!("*{word}"),
        number: page.etymology_number,
        pos: page.pos.clone(),
        citation: if let Some(full) = levelled_infinitive(&word, &page.forms) {
            format!("*{full}")
        } else if word.ends_with("ťi") {
            format!("*{stem}ti")
        } else {
            format!("*{word}")
        },
        stem,
        vowel: vowel.to_string(),
        yat,
        gloss: page.gloss(),
        ancestors: line,
        members: members.into_values().collect(),
        slavic: slavic_words,
        relatives: relatives.into_iter().collect(),
        loans: loans.into_iter().collect(),
    })
}

const SLAVIC_LANGS: &[&str] = &[
    "ru", "uk", "be", "pl", "cs", "sk", "sl", "sh", "bg", "mk", "cu", "orv",
];

/// The first inherited word of each Slavic language.
fn collect_slavic(nodes: &[Node], source: &str, borrowed: bool, out: &mut Vec<Relative>) {
    for node in nodes {
        let loan = borrowed || node.tagged("borrowed") || node.tagged("Church Slavonic");
        let word = node.word.as_deref().unwrap_or("").trim();
        let modern = !word.is_empty()
            && !word.starts_with(['*', '-'])
            && !word.contains(|c| ('\u{2C00}'..='\u{2C5F}').contains(&c));
        if modern
            && !loan
            && SLAVIC_LANGS.contains(&node.lang_code.as_str())
            && !out.iter().any(|r| r.lang == node.lang_code)
        {
            out.push(Relative {
                lang: node.lang_code.clone(),
                word: word.to_owned(),
                roman: None,
                gloss: node.sense.clone().unwrap_or_default(),
                via: Vec::new(),
                stage: PSL,
                source: source.to_owned(),
                rivals: Vec::new(),
                doubt: node.tagged("uncertain").then(|| "uncertain".to_owned()),
            });
        }
        collect_slavic(&node.descendants, source, loan, out);
    }
}

/// Latin, Greek, Sanskrit and English words in the tree of an Indo-European root.
fn collect_relatives(
    nodes: &[Node],
    source: &str,
    via: Option<&str>,
    out: &mut BTreeSet<Relative>,
    loans: &mut BTreeSet<Relative>,
) {
    for node in nodes {
        let word = node.word.as_deref().unwrap_or("").trim();
        let next = if word.starts_with('*') {
            Some(word)
        } else {
            via
        };
        if matches!(node.lang_code.as_str(), "la" | "grc" | "sa" | "en") && !word.is_empty() {
            let relative = Relative {
                lang: node.lang_code.clone(),
                word: word.to_owned(),
                roman: node.roman.clone(),
                gloss: node.sense.clone().unwrap_or_default(),
                via: via.into_iter().map(str::to_owned).collect(),
                stage: PIE,
                source: source.to_owned(),
                rivals: Vec::new(),
                doubt: node.tagged("uncertain").then(|| "uncertain".to_owned()),
            };
            if node.tagged("borrowed") {
                loans.insert(relative);
            } else {
                out.insert(relative);
            }
        }
        collect_relatives(&node.descendants, source, next, out, loans);
    }
}

/// Languages whose words a Slavic or English page can only have borrowed.
fn donor(lang: &str) -> bool {
    !lang.is_empty()
        && !lang.ends_with("-pro")
        && !SLAVIC_LANGS.contains(&lang)
        && !matches!(
            lang,
            "en" | "enm" | "ang" | "sco" | "zlw-opl" | "zlw-ocs" | "zle-ort" | "ine"
        )
}

/// Adds the words of one language whose own page cites exactly one of the roots.
fn scan_language(
    dumps: &Path,
    file: &str,
    lang: &str,
    roots: &mut [Root],
    pie: &Pie,
    review: &mut Vec<Doubt>,
) -> Result<(), CompileError> {
    let wanted: BTreeMap<String, Vec<usize>> = {
        let mut map: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, root) in roots.iter().enumerate() {
            for a in root.ancestors.iter().filter(|a| a.stage == PIE) {
                let form = a.form.trim_start_matches('*').to_owned();
                map.entry(form).or_default().push(i);
            }
        }
        map
    };
    let unglossed: BTreeSet<String> = roots
        .iter()
        .flat_map(|r| r.relatives.iter().chain(&r.loans))
        .filter(|r| r.lang == lang && r.gloss.is_empty())
        .map(|r| r.word.clone())
        .collect();
    // A page that names a root names its language too.
    let pages = read_pages(&dumps.join(file), |line| {
        line.contains(PIE)
            || line.contains(PBS)
            || line
                .split("\"word\": \"")
                .skip(1)
                .filter_map(|rest| rest.split('"').next())
                .any(|word| unglossed.contains(word))
    })?;
    let slavic = SLAVIC_LANGS.contains(&lang);
    for page in pages {
        let gloss = page.gloss();
        for known in roots
            .iter_mut()
            .flat_map(|r| r.relatives.iter_mut().chain(&mut r.loans))
            .filter(|r| r.lang == lang && r.word == page.word && r.gloss.is_empty())
        {
            known.gloss.clone_from(&gloss);
        }
        if page.is_affix() || page.senses.iter().all(|s| !s.form_of.is_empty()) {
            continue;
        }
        let cited = pie.roots_of(&page);
        let steps = |names: &[&str]| -> Vec<(String, String)> {
            page.etymology_templates
                .iter()
                .filter(|t| names.contains(&t.name.as_str()))
                .filter_map(|t| {
                    let form = ["3", "4"]
                        .iter()
                        .filter_map(|n| t.arg_str(n))
                        .find(|f| !f.is_empty())
                        .unwrap_or("");
                    Some((t.arg_str("2")?.to_owned(), form.to_owned()))
                })
                .collect()
        };
        let inherited = steps(&["inh", "inh+"]);
        let route: Vec<(String, String)> =
            steps(&["bor", "bor+", "lbor", "ubor", "slbor", "der", "der+"])
                .into_iter()
                .filter(|(l, _)| donor(l))
                .collect();
        let native = if slavic {
            inherited.iter().any(|(l, _)| l == PSL)
                || ancestors(&page)
                    .iter()
                    .any(|c| c.lang == PSL && !bound(&c.form))
        } else if lang == "en" {
            // Middle English alone may continue French: only Old English or a
            // Germanic ancestor shows a native word.
            inherited
                .iter()
                .any(|(l, _)| l == "ang" || l.ends_with("-pro"))
        } else {
            route.is_empty() || !inherited.is_empty()
        };
        // Words built inside the language repeat their base.
        let built = page.etymology_templates.iter().any(|t| {
            matches!(
                t.name.as_str(),
                "af" | "affix"
                    | "suffix"
                    | "suf"
                    | "prefix"
                    | "pre"
                    | "compound"
                    | "com"
                    | "confix"
            )
        });
        let loan = !native && !route.is_empty();
        // Slavic words inherited from the root are already in the family.
        // The source names the root of a Slavic word but not how it came.
        if slavic && !native && !loan && !built {
            for i in cited.iter().filter_map(|r| wanted.get(r)).flatten() {
                review.extend(roots.get(*i).map(|root| Doubt {
                    root: root.id.clone(),
                    word: format!("{lang}:{}", page.word),
                    reason: "bor?".to_owned(),
                    quote: page.etymology_text.clone().unwrap_or_default(),
                }));
            }
        }
        if !loan && (slavic || built || !native) {
            continue;
        }
        let relative = Relative {
            lang: lang.to_owned(),
            word: page.word.clone(),
            roman: page
                .forms
                .iter()
                .find(|f| f.tags.iter().any(|t| t == "romanization"))
                .map(|f| f.form.clone()),
            gloss: page.gloss(),
            via: shown_steps(if loan { &route } else { &inherited }),
            stage: PIE,
            source: format!("{lang}:{}", page.word),
            rivals: Vec::new(),
            doubt: page.hedge(),
        };
        let compound = names_parts(&page);
        for (own, i) in cited
            .iter()
            .filter_map(|r| Some((r, wanted.get(r)?)))
            .flat_map(|(r, found)| found.iter().map(move |i| (r, i)))
        {
            let Some(root) = roots.get_mut(*i) else {
                continue;
            };
            let mut relative = relative.clone();
            if !compound {
                relative.rivals = cited
                    .iter()
                    .filter(|r| *r != own)
                    .map(|r| format!("*{r}"))
                    .collect();
            }
            let list = if loan {
                &mut root.loans
            } else {
                &mut root.relatives
            };
            match list
                .iter_mut()
                .find(|r| r.lang == relative.lang && r.word == relative.word)
            {
                // The word's own page knows more than the list it was found in.
                Some(known) => {
                    if known.gloss.is_empty() {
                        known.gloss = relative.gloss;
                    }
                    if known.rivals.is_empty() {
                        known.rivals = relative.rivals;
                    }
                    known.doubt = relative.doubt.or(known.doubt.take());
                }
                None => list.push(relative),
            }
        }
    }
    Ok(())
}

/// Runs the vowel-grade rule on every primary verb and records what it finds.
fn grade_report(slavic: &Slavic, pie: &Pie) -> Vec<Prediction> {
    let mut out = Vec::new();
    for (i, page) in slavic.pages.iter().enumerate() {
        // A verb built from another word has that word's vowel, not a root's own.
        if page.pos != "verb" || slavic.bases.contains_key(&i) {
            continue;
        }
        let Some(stem) = verb_stem(page) else {
            continue;
        };
        let yat = ancestors(page)
            .iter()
            .find(|c| c.lang == PBS)
            .map_or(YatSource::Unknown, |c| yat_source(&c.form));
        let roots = pie.roots_of(page);
        for grade in grade_words(&stem, yat) {
            let found = slavic.by_word.get(grade.proto.trim_start_matches('*'));
            let found: &[usize] = found.map_or(&[], Vec::as_slice);
            let hit = found
                .iter()
                .find(|&&w| w != i && slavic.sourced(w, i, &roots, pie));
            let (outcome, seen) = match (hit, found.first()) {
                (Some(&w), _) => (Outcome::Hit, Some(w)),
                (None, None) => (Outcome::Gap, None),
                (None, Some(&w)) => {
                    let origin = slavic.bases.contains_key(&w)
                        || slavic.page(w).is_some_and(|p| {
                            ancestors(p)
                                .iter()
                                .any(|c| matches!(c.lang.as_str(), PIE | PBS))
                        });
                    let outcome = if origin && !roots.is_empty() {
                        Outcome::OtherRoot
                    } else {
                        Outcome::Unsourced
                    };
                    (outcome, Some(w))
                }
            };
            out.push(Prediction {
                verb: slavic.id(i),
                stem: stem.clone(),
                word: grade.proto,
                outcome,
                gloss: seen
                    .and_then(|w| slavic.page(w))
                    .map(Page::gloss)
                    .unwrap_or_default(),
            });
        }
    }
    out
}

/// Whether one `root` template names several roots: then they are the parts of
/// a compound (`system`), not rival origins (`τόπος`).
fn names_parts(page: &Page) -> bool {
    page.etymology_templates.iter().any(|t| {
        t.name == "root"
            && ["3", "4", "5", "6"]
                .iter()
                .filter(|n| t.arg_str(n).is_some_and(|form| !form.is_empty()))
                .count()
                > 1
    })
}

/// Everything about a root the source is unsure of, for a person to decide.
fn review_list(roots: &[Root]) -> Vec<Doubt> {
    let entry = |root: &Root, word: String, rivals: &[String], doubt: &Option<String>| {
        (doubt.is_some() || !rivals.is_empty()).then(|| Doubt {
            root: root.id.clone(),
            word,
            reason: if rivals.is_empty() {
                "hedged".to_owned()
            } else {
                rivals.join(", ")
            },
            quote: doubt.clone().unwrap_or_default(),
        })
    };
    let mut out = Vec::new();
    for root in roots {
        out.extend(
            root.members
                .iter()
                .filter_map(|m| entry(root, m.id.clone(), &m.rivals, &m.doubt)),
        );
        out.extend(
            root.relatives
                .iter()
                .chain(&root.loans)
                .filter_map(|r| entry(root, format!("{}:{}", r.lang, r.word), &r.rivals, &r.doubt)),
        );
    }
    out
}

/// A word two families claim in Proto-Slavic names the other as its rival.
fn name_rivals(roots: &mut [Root]) {
    let mut claims: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for root in roots.iter() {
        for m in root.members.iter().filter(|m| m.stage == PSL) {
            claims
                .entry(m.id.clone())
                .or_default()
                .push(root.id.clone());
        }
    }
    for root in roots {
        for m in root.members.iter_mut().filter(|m| m.stage == PSL) {
            for other in claims.get(&m.id).into_iter().flatten() {
                if *other != root.id && !m.rivals.contains(other) {
                    m.rivals.push(other.clone());
                }
            }
        }
    }
}

/// The links only a person can settle: a Slavic word with several origins,
/// once each. What a source merely hedges stays on the root's own page.
fn decisions(roots: &[Root]) -> Vec<Doubt> {
    let mut out: BTreeMap<&str, Doubt> = BTreeMap::new();
    for root in roots {
        let family: BTreeSet<&String> = root
            .members
            .iter()
            .map(|m| &m.id)
            .chain([&root.id])
            .collect();
        for m in root.members.iter().filter(|m| m.stage == PSL) {
            // Two bases in one family are one origin.
            let rivals: Vec<&str> = m
                .rivals
                .iter()
                .filter(|id| !family.contains(id))
                .map(String::as_str)
                .collect();
            // A listed word follows its base: deciding the base decides it.
            if !rivals.is_empty() && m.link != "listed" {
                out.entry(&m.id).or_insert_with(|| Doubt {
                    root: root.id.clone(),
                    word: m.id.clone(),
                    reason: rivals.join(", "),
                    quote: m.doubt.clone().unwrap_or_default(),
                });
            }
        }
    }
    out.into_values().collect()
}

/// Drops a root whose head already belongs to another family in Proto-Slavic.
fn independent(mut roots: Vec<Root>) -> Vec<Root> {
    let inside: BTreeMap<String, String> = roots
        .iter()
        .flat_map(|r| {
            r.members
                .iter()
                .filter(|m| m.stage == PSL)
                .map(|m| (m.id.clone(), r.id.clone()))
        })
        .collect();
    // Two heads inside each other are one family: the first in order keeps it.
    roots.retain(|r| {
        inside
            .get(&r.id)
            .is_none_or(|owner| inside.get(owner) == Some(&r.id) && r.id < *owner)
    });
    roots
}

/// What the sound laws make of every word of the root, each once.
fn family_words(root: &Root) -> Vec<String> {
    let words: BTreeSet<String> = root
        .members
        .iter()
        .map(|m| match m.pos.as_str() {
            "adj" => slovnik_phonology::derive_adjective(&m.form).output,
            _ => slovnik_phonology::derive_psl(&m.form).output,
        })
        .collect();
    words.into_iter().collect()
}

/// Writes `stations/roots.json` with a page for each root beside it, and
/// returns a one-line summary.
pub fn emit_roots(dumps: &Path, site_data: &Path) -> Result<String, CompileError> {
    let slavic = Slavic::new(read_pages(&dumps.join("ProtoSlavic.jsonl"), |_| true)?);
    let baltic = read_pages(&dumps.join("ProtoBaltoSlavic.jsonl"), |_| true)?;
    let pie = Pie::new(
        read_pages(&dumps.join("ProtoIndoEuropean.jsonl"), |_| true)?,
        &baltic,
    );
    let mut roots: Vec<Root> = slavic
        .heads()
        .into_par_iter()
        .filter_map(|head| build_root(head, &slavic, &pie, &baltic))
        .filter(|root| root.members.iter().any(|m| m.stage == PSL))
        .collect();
    roots.sort_by(|a, b| a.id.cmp(&b.id));
    roots.dedup_by(|a, b| a.id == b.id);
    let mut roots = independent(roots);
    name_rivals(&mut roots);
    let mut unsure = Vec::new();
    for (file, lang) in [
        ("Latin.jsonl", "la"),
        ("AncientGreek.jsonl", "grc"),
        ("Sanskrit.jsonl", "sa"),
        ("English.jsonl", "en"),
        ("Russian.jsonl", "ru"),
        ("Ukrainian.jsonl", "uk"),
        ("Polish.jsonl", "pl"),
    ] {
        scan_language(dumps, file, lang, &mut roots, &pie, &mut unsure)?;
    }
    let mut review = review_list(&roots);
    review.append(&mut unsure);
    let grades = grade_report(&slavic, &pie);
    let count = |o| grades.iter().filter(|g| g.outcome == o).count();
    let mut affixes: Vec<_> = slavic.productivity.iter().collect();
    affixes.sort_by_key(|(affix, n)| (std::cmp::Reverse(**n), *affix));
    let summary = format!(
        "{} roots, {} doubtful links; vowel grades: {} hits, {} other root, {} unsourced, {} gaps\naffix productivity: {affixes:?}",
        roots.len(),
        review.len(),
        count(Outcome::Hit),
        count(Outcome::OtherRoot),
        count(Outcome::Unsourced),
        count(Outcome::Gap)
    );
    let mut doubts: BTreeMap<&str, Vec<&Doubt>> = BTreeMap::new();
    for doubt in &review {
        doubts.entry(&doubt.root).or_default().push(doubt);
    }
    let stations = site_data.join("stations");
    let mut lines = Vec::new();
    for (file, root) in roots.iter().enumerate() {
        let review = doubts.remove(root.id.as_str()).unwrap_or_default();
        lines.push(RootLine {
            id: root.id.clone(),
            citation: root.citation.clone(),
            word: slovnik_phonology::derive_psl(&root.citation).output,
            gloss: root.gloss.clone(),
            file,
            words: root.members.iter().filter(|m| m.stage == PSL).count(),
            doubts: review.len(),
            family: family_words(root),
        });
        let path = stations.join("roots").join(format!("{file}.json"));
        crate::emit::write_json_compact(&path, &RootPage { root, review })?;
    }
    let file = RootsFile {
        roots: lines,
        review: decisions(&roots),
        grades,
    };
    crate::emit::write_json_compact(&stations.join("roots.json"), &file)?;
    Ok(summary)
}

/// The Ruthenian form of a Proto-Slavic word, for tests of the whole path.
#[cfg(test)]
fn ruthenian(word: &str) -> String {
    slovnik_phonology::derive_psl(word).output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(json: &str) -> Page {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn citations_follow_nested_languages_and_skip_display_forms() {
        let found = citations(
            "ine-bsl-pro:*tek-<id:flow><ety:inh<ine-pro:*tekʷ-<id:run>>>",
            PSL,
        );
        let flat: Vec<_> = found
            .iter()
            .map(|c| (c.lang.as_str(), c.form.as_str(), c.id.as_deref()))
            .collect();
        assert_eq!(
            flat,
            [(PBS, "tek-", Some("flow")), (PIE, "tekʷ-", Some("run"))]
        );
        assert_eq!(citations("ine-pro:*steh₂-<alt:*sth₂-ró-s>", PSL).len(), 1);
    }

    #[test]
    fn a_grade_joins_only_with_a_source_and_a_dead_affix_joins_deeper() {
        let split = |word: &str, pos: &str, affix: &str| {
            page(&format!(
                r#"{{"word":"{word}","pos":"{pos}","etymology_templates":[
                {{"name":"inh","args":{{"1":"sla-pro","2":"ine-bsl-pro","3":"*x"}}}},
                {{"name":"affix","args":{{"1":"sla-pro","2":"*nesti","3":"{affix}"}}}}]}}"#
            ))
        };
        let slavic = Slavic::new(vec![
            page(
                r#"{"word":"nestì","pos":"verb","etymology_templates":[
                {"name":"inh","args":{"1":"sla-pro","2":"ine-pro","3":"*h₁neḱ-"}}]}"#,
            ),
            split("nosìti", "verb", "*-iti"),
            page(
                r#"{"word":"nȍsъ","pos":"noun","etymology_templates":[
                {"name":"inh","args":{"1":"sla-pro","2":"ine-pro","3":"*néh₂s"}}]}"#,
            ),
            split("nesrъ", "adj", "*-rъ"),
            page(
                r#"{"word":"noša","pos":"noun","etymology_templates":[
                {"name":"inh","args":{"1":"sla-pro","2":"ine-pro","3":"*h₁noḱéyeti"}}]}"#,
            ),
        ]);
        let pie = Pie::new(
            vec![
                page(r#"{"word":"h₁neḱ-","pos":"root"}"#),
                page(
                    r#"{"word":"h₁noḱéyeti","pos":"verb","etymology_templates":[
                    {"name":"root","args":{"1":"ine-pro","2":"ine-pro","3":"*h₁neḱ-"}}]}"#,
                ),
            ],
            &[],
        );
        let root = build_root(0, &slavic, &pie, &[]).unwrap();
        let stages: BTreeMap<_, _> = root
            .members
            .iter()
            .map(|m| (m.word.as_str(), (m.stage, m.link)))
            .collect();
        assert_eq!(stages["*nositi"], (PSL, "grade"));
        assert_eq!(stages["*nesrъ"], (PBS, "affix"));
        // A page may name an Indo-European word instead of its root.
        assert_eq!(stages["*noša"], (PIE, "shared"));
        assert!(!stages.contains_key("*nosъ"));
        assert_eq!(ruthenian("*nositi"), "nositj");
        let report: BTreeMap<_, _> = grade_report(&slavic, &pie)
            .into_iter()
            .map(|g| (g.word, g.outcome))
            .collect();
        assert_eq!(report["*nositi"], Outcome::Hit);
        assert_eq!(report["*nosъ"], Outcome::OtherRoot);
    }

    #[test]
    fn a_listed_word_hangs_on_its_nearest_base() {
        let split = |word: &str, pos: &str, base: &str, affix: &str| {
            page(&format!(
                r#"{{"word":"{word}","pos":"{pos}","etymology_templates":[
                {{"name":"affix","args":{{"1":"sla-pro","2":"*{base}","3":"*{affix}"}}}}]}}"#
            ))
        };
        let plain = |word: &str, pos: &str| page(&format!(r#"{{"word":"{word}","pos":"{pos}"}}"#));
        let mut pages = vec![
            plain("stati", "verb"),
            plain("stojati", "verb"),
            split("stolъ", "noun", "stati", "-olъ"),
            split("stanъ", "noun", "stati", "-nъ"),
            split("stavati", "verb", "stati", "-vati"),
            split("statъ", "noun", "stati", "-tъ"),
            split("statъkъ", "noun", "statъ", "-ъkъ"),
            split("rězъkъ", "adj", "rězati", "-ъkъ"),
            split("krěpъkъ", "adj", "krěpiti", "-ъkъ"),
            split("silьnъ", "adj", "sila", "-ьnъ"),
            split("synovъ", "adj", "synъ", "-ovъ"),
            split("tokъ", "noun", "teťi", "-ъ"),
            split("medvědь", "noun", "věděti", "-ь"),
            split("běliti", "verb", "bělъ", "-iti"),
            plain("rězati", "verb"),
            plain("krěpiti", "verb"),
            plain("sila", "noun"),
            plain("synъ", "noun"),
            plain("teťi", "verb"),
            plain("věděti", "verb"),
            plain("bělъ", "adj"),
        ];
        // No page describes `*o-`: enough verbs that begin with it do.
        for verb in ["nesti", "vesti", "lzěti", "rězati", "krěpiti"] {
            pages.push(plain(verb, "verb"));
            pages.push(plain(&format!("o{verb}"), "verb"));
            pages.push(plain(&format!("na{verb}"), "verb"));
        }
        let slavic = Slavic::new(pages);
        let paged: BTreeSet<String> = ["stati", "stojati", "stolъ", "stanъ", "stavati"]
            .map(str::to_owned)
            .into();
        let mut listed: BTreeMap<String, String> = [
            "nastati",
            "nastavati",
            "ostati",
            "ostatъ",
            "ostatъkъ",
            "ostatъčьnъ",
            "ostojь",
            "ostaty",
        ]
        .map(|w| (w.to_owned(), "stati".to_owned()))
        .into();
        for (word, owner) in [
            ("nastolъ", "stolъ"),
            ("stanovъ", "stanъ"),
            ("stanoviti", "stanъ"),
        ] {
            listed.insert(word.to_owned(), owner.to_owned());
        }
        let places = slavic.places(&listed, &paged);
        let at = |word: &str| (places[word].base.as_str(), places[word].affixes.join(" "));
        for (word, base, affixes) in [
            ("nastati", "stati", "na-"),
            ("nastavati", "nastati", "-vati"),
            ("nastolъ", "stolъ", "na-"),
            ("ostati", "stati", "o-"),
            ("ostatъ", "ostati", "-tъ"),
            ("ostatъkъ", "ostatъ", "-ъkъ"),
            ("ostatъčьnъ", "ostatъkъ", "-ьnъ"),
            ("ostojь", "stojati", "o- -ь"),
            // A plural is another form of its noun, with no affix to show.
            ("ostaty", "ostatъ", ""),
            // The verb comes from the adjective, not both from each other.
            ("stanovъ", "stanъ", "-ovъ"),
            ("stanoviti", "stanovъ", "-iti"),
        ] {
            assert_eq!(at(word), (base, affixes.to_owned()), "{word}");
        }
        assert_eq!(slavic.makes("-ъkъ", "noun"), Some("noun"));
        assert_eq!(slavic.makes("-ъkъ", "verb"), Some("adj"));
    }

    #[test]
    fn two_roots_in_one_template_are_a_compound_not_rivals() {
        let compound = r#"{"word":"system","etymology_templates":[{"name":"root","args":{"1":"en","2":"ine-pro","3":"*sem-","4":"*steh₂-"}}]}"#;
        let rivals = r#"{"word":"τόπος","etymology_templates":[{"name":"der","args":{"1":"grc","2":"ine-pro","3":"*tep-"}},{"name":"der","args":{"1":"grc","2":"ine-pro","3":"*tekʷ-"}}]}"#;
        assert!(names_parts(&page(compound)));
        assert!(!names_parts(&page(rivals)));
    }

    #[test]
    fn a_gloss_is_not_a_hedge_and_a_missing_word_is_not_a_step() {
        assert!(!hedges("From Old English stōr (“great, mighty, might”)."));
        assert!(!hedges("From a mighty root."));
        assert!(hedges("Perhaps from *steh₂- (“to stand”)"));
        assert!(hedges("It may be a loan; according to Beekes, Greek."));
        let step = |lang: &str, form: &str| (lang.to_owned(), form.to_owned());
        assert_eq!(
            shown_steps(&[step("xsc", "-"), step("la", "sto"), step("la", "sto")]),
            ["xsc", "la:sto"]
        );
    }

    #[test]
    fn a_comparison_is_not_a_derivation() {
        assert!(keeps_onset("točiti", "teťi") && keeps_onset("konъ", "čęti"));
        assert!(keeps_onset("ostatъkъ", "stati"));
        assert!(!keeps_onset("čędo", "stati"));
        assert_eq!(key("*o(b)tokъ"), "obtokъ");
        let old = page(
            r#"{"word":"starъ","pos":"adj","etymology_text":"From X. Morphologically *stati + *-rъ. More."}"#,
        );
        let parts: Vec<_> = splits(&old).concat().into_iter().map(|c| c.form).collect();
        assert_eq!(parts, ["stati", "-rъ"]);
    }

    #[test]
    fn the_paradigm_shows_the_stem_the_infinitive_hides() {
        let verb = |word: &str, form: &str, tag: &str| {
            verb_stem(&page(&format!(
                r#"{{"word":"{word}","pos":"verb","forms":[{{"form":"{form}","tags":["{tag}"]}}]}}"#
            )))
        };
        assert_eq!(
            verb("teťi", "teklъ", "l-participle").as_deref(),
            Some("tek")
        );
        assert_eq!(verb("vesti", "vedǫ", "present").as_deref(), Some("ved"));
        assert_eq!(verb("nestì", "nesǫ", "present").as_deref(), Some("nes"));
        assert_eq!(verb("stàti", "stanǫ", "present").as_deref(), Some("sta"));
        assert_eq!(verb("česati", "čěsǫ", "present").as_deref(), Some("čes"));
    }
}
