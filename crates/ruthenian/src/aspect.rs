//! Vid glagologo: djejstvije trajet ili jest gotovo, i drugi glagol toj zze pary.
//!
//! Vid sljedujet iz drjevogo slovogo, i poslednjij szag rjeszajet: prost glagol trajet, pristavka i
//! `-nu-` dajut gotovo djejstvije, `-yva-`, `-va-` i `-a-` znovu dajut trajanije. Tablica
//! `aspect.tsv` imjejet toljko to, czto iz drjevogo nje sljedujet: `datj` jest gotovo, `hoditj` pod
//! pristavkoj trajet, i `pisatj'` imjejet paru `napisatj'`.
use crate::affix::AFFIXES;
use crate::root::{Pos, roots, today};
use crate::word::Word;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// Vid glagologo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Aspect {
    /// Djejstvije trajet ili sja povtorjajet: `pisatj'`.
    Ongoing,
    /// Djejstvije jest cjelo i imjejet konjec: `napisatj'`.
    Finished,
    /// Glagol sluzzit oboim: `rjealizovatj`.
    Both,
}

/// Stroka tablicy.
#[derive(Clone, Copy, Debug, Default)]
struct Row {
    own: Option<Aspect>,
    under: Option<Aspect>,
    partner: &'static str,
    repeated: &'static str,
}

fn key(form: &str) -> String {
    let low = form.to_lowercase();
    low.strip_suffix("sja")
        .unwrap_or(&low)
        .trim_end_matches('\'')
        .to_owned()
}

fn table() -> &'static HashMap<String, Row> {
    static TABLE: LazyLock<HashMap<String, Row>> = LazyLock::new(|| {
        let aspect = |cell: &str| match cell {
            "finished" => Some(Aspect::Finished),
            "ongoing" => Some(Aspect::Ongoing),
            "both" => Some(Aspect::Both),
            _ => None,
        };
        let row = |line: &'static str| {
            let mut cells = line.split('\t');
            let verb = key(cells.next()?);
            let row = Row {
                own: aspect(cells.next().unwrap_or_default()),
                under: aspect(cells.next().unwrap_or_default()),
                partner: cells.next().unwrap_or_default(),
                repeated: cells.next().unwrap_or_default(),
            };
            Some((verb, row))
        };
        include_str!("aspect.tsv").lines().filter_map(row).collect()
    });
    &TABLE
}

/// Zapisany glagoly bjez znakogo i ih pisjmo.
fn verbs() -> &'static HashMap<String, &'static str> {
    static VERBS: LazyLock<HashMap<String, &'static str>> = LazyLock::new(|| {
        let own = roots().iter().map(|r| (r.form, r.pos));
        let all = own.chain(today().iter().map(|t| (t.0, t.1)));
        all.filter(|v| v.1 == Pos::Verb)
            .map(|v| (key(v.0), v.0))
            .collect()
    });
    &VERBS
}

/// Vid po samomu pisjmu, bjez rozborogo i bjez tablicy.
#[doc(hidden)]
pub fn spelled(form: &str) -> (Option<String>, Aspect) {
    let own = key(form);
    let Some((_, rest)) = hidden(&own) else {
        let once = own.ends_with("nutj");
        return (
            None,
            if once {
                Aspect::Finished
            } else {
                Aspect::Ongoing
            },
        );
    };
    let again = lengthened(&rest) || rest.ends_with("yvatj") || rest.ends_with("ivatj");
    let aspect = if again {
        Aspect::Ongoing
    } else {
        Aspect::Finished
    };
    (Some(rest), aspect)
}

/// Zapisany glagoly gotovogo djejstvijego. Rozbor kazzdogo jest dolg, poetomu govorit pisjmo.
pub(crate) fn finished() -> HashSet<&'static str> {
    let done = |form: &&str| {
        let row = |verb: &str| table().get(verb).copied().unwrap_or_default();
        let (rest, aspect) = spelled(form);
        let under = rest.and_then(|rest| row(&rest).under);
        row(&key(form)).own.or(under).unwrap_or(aspect) == Aspect::Finished
    };
    verbs().values().copied().filter(done).collect()
}

fn prefixes() -> &'static [&'static str] {
    static PREFIXES: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
        let own = AFFIXES.iter().filter(|a| a.prefix && a.from == Pos::Verb);
        let mut all: Vec<&str> = own.map(|a| a.shape).filter(|s| *s != "nje").collect();
        all.sort_by_key(|p| std::cmp::Reverse(p.len()));
        all
    });
    &PREFIXES
}

/// Glagol bjez pristavok, i pristavky ot vnjeszznjej.
fn bare(word: &Word) -> (Word, Vec<&'static str>) {
    match word {
        Word::Affixed(affix, base) if affix.prefix && affix.from == Pos::Verb => {
            let (inner, mut all) = bare(base);
            if affix.shape != "nje" {
                all.insert(0, affix.shape);
            }
            (inner, all)
        }
        Word::Affixed(affix, base) => {
            let (inner, all) = bare(base);
            (inner.with(affix), all)
        }
        _ => (word.clone(), Vec::new()),
    }
}

/// Pristavka zapisanogo glagologo i ostatok, jezze sam jest zapisan glagol.
fn hidden(form: &str) -> Option<(&'static str, String)> {
    prefixes().iter().find_map(|prefix| {
        // `v` i `o` samy sut czasto naczalo korjenjego.
        let rest = form
            .strip_prefix(prefix)
            .filter(|_| !["v", "o"].contains(prefix))?;
        let known = rest.len() > 3 && verbs().contains_key(rest);
        known.then(|| (*prefix, rest.to_owned()))
    })
}

/// Osnova glagologo, jego pristavky i vid po zakonu, bjez tablicy.
///
/// Zapisan glagol mozzet imjetj pristavku toljko v pisjmi: `napisatj'` stoji v spisku, i `pisatj'` tozze.
#[doc(hidden)]
pub fn law(word: &Word) -> (String, Vec<&'static str>, Aspect) {
    let (inner, mut all) = bare(word);
    let mut base = key(&inner.lemma());
    if all.is_empty()
        && let Some((prefix, rest)) = hidden(&base)
    {
        (base, all) = (rest, vec![prefix]);
    }
    let steps = word.affixes();
    let suffixes: Vec<_> = steps
        .iter()
        .filter(|a| !a.prefix && a.shape != "sja")
        .collect();
    let again = suffixes
        .last()
        .is_some_and(|a| a.from == Pos::Verb && ["a", "va", "yva", "ova"].contains(&a.shape));
    // `kljucz`, `zakljuczatj`: glagol na `-a-` iz imjenjego pod pristavkoj trajet.
    let named = suffixes
        .iter()
        .any(|a| a.shape == "a" && a.from == Pos::Noun);
    // `proczitatj`: osnova `czitatj` sama jest obyczn glagol, i jego `-a-` nje povtorjajet.
    let again = again && !(suffixes.len() == 1 && common(&base));
    let again = again || base.ends_with("yvatj") || base.ends_with("ivatj");
    let long = |p: &str| p.len() > 1 && base.starts_with(p) && base.len() > p.len() + 5;
    let noun_prefix = || prefixes().iter().any(|p| long(p));
    let aspect = if !all.is_empty() {
        match again || named || lengthened(&base) {
            true => Aspect::Ongoing,
            false => Aspect::Finished,
        }
    } else if base.ends_with("nutj") {
        Aspect::Finished
    } else {
        // `nauka`, `nauczitj`: pristavka jest juzze v imjeni.
        match suffixes.as_slice() {
            [only] if only.shape == "i" && only.from == Pos::Noun && noun_prefix() => {
                Aspect::Finished
            }
            _ => Aspect::Ongoing,
        }
    };
    (base, all, aspect)
}

/// Glagol, izze sam strojit gotovu paru pristavkoj: `czitatj`, `proczitatj`.
fn common(base: &str) -> bool {
    let partner = table().get(base).map_or("", |row| row.partner);
    !partner.is_empty() && key(partner).len() > base.len() && key(partner).ends_with(base)
}

/// Dolgij stupjenj korjenjego bjez glasnogo: `mrjetj`, `-miratj`; `bratj'`, `-biratj`.
fn lengthened(base: &str) -> bool {
    let Some(body) = base.strip_suffix("atj") else {
        return false;
    };
    let mut back = body.char_indices().rev();
    let (Some((at, last)), Some((mid, vowel)), Some((_, first))) =
        (back.next(), back.next(), back.next())
    else {
        return false;
    };
    if !"rlnmvkph".contains(last) || !"iy".contains(vowel) || "aeiouyj".contains(first) {
        return false;
    }
    let (Some(head), Some(tail)) = (body.get(..mid), body.get(at..)) else {
        return false;
    };
    ["atj", "jetj", "jatj", "utj"]
        .iter()
        .any(|end| verbs().contains_key(&format!("{head}{tail}{end}")))
}

/// Dlitjeljna forma glagologo pod pristavkoj po zakonu: `-pisyvatj`, `-bivatj`, `-biratj`.
#[doc(hidden)]
pub fn repeated(word: &Word) -> Option<Word> {
    let lemma = key(&word.lemma());
    let shapes = match lemma.ends_with("atj") && !lemma.ends_with("jatj") {
        // `bratj'`, `slatj'`: korotkij korjenj sja prodolzzajet.
        true if lemma.chars().filter(|c| "aeiouy".contains(*c)).count() > 1 => ["yva", "va", "a"],
        _ => ["va", "a", "yva"],
    };
    let find = |shape: &str| {
        AFFIXES
            .iter()
            .find(|a| a.shape == shape && a.from == Pos::Verb && a.to == Pos::Verb && !a.prefix)
    };
    let affix = shapes
        .iter()
        .filter_map(|shape| find(shape))
        .find(|a| word.takes(a))?;
    Some(word.clone().with(affix))
}

/// Glagol po pisjmu; zapisan glagol polucajet svoj znak: `bratj` jest `bratj'`.
#[doc(hidden)]
pub fn simple(form: &str) -> Option<Word> {
    let form = verbs().get(&key(form)).copied().unwrap_or(form);
    match roots()
        .iter()
        .find(|r| r.pos == Pos::Verb && r.form == form)
    {
        Some(root) => Some(Word::Root(root)),
        None => crate::word::read(form)
            .into_iter()
            .find(|w| w.class().pos == Pos::Verb),
    }
}

/// Glagol so pristavkoj i `sja` drugogo glagologo.
fn verb(prefixes: &[&str], form: &str, model: &Word) -> Option<Word> {
    let mut word = simple(form)?;
    for prefix in prefixes.iter().rev() {
        let own = |a: &&crate::Affix| a.prefix && a.from == Pos::Verb && a.shape == *prefix;
        word = word.with(AFFIXES.iter().find(own)?);
    }
    if model.lemma().ends_with("sja") {
        word = word.with(AFFIXES.iter().find(|a| a.shape == "sja")?);
    }
    Some(word)
}

impl Word {
    /// Vid glagologo; u drugih slovov jego nit.
    ///
    /// ```
    /// use ruthenian::{Aspect::*, read};
    /// let aspect = |verb: &str| read(verb)[0].aspect();
    /// assert_eq!(aspect("czitatj"), Some(Ongoing));
    /// assert_eq!(aspect("datj"), Some(Finished));
    /// assert_eq!(aspect("davatj"), Some(Ongoing));
    /// ```
    pub fn aspect(&self) -> Option<Aspect> {
        if self.class().pos != Pos::Verb {
            return None;
        }
        if let Some(own) = table().get(&key(&self.lemma())).and_then(|row| row.own) {
            return Some(own);
        }
        let (base, prefixes, aspect) = law(self);
        let under = table().get(&base).and_then(|row| row.under);
        Some(match under {
            Some(under) if !prefixes.is_empty() => under,
            _ => aspect,
        })
    }

    /// Drugi glagol pary: `pisatj'` i `napisatj'`, `podpisatj'` i `podpisyvatj`.
    ///
    /// Bjez otvjetogo jest glagol, u kotorogo tablica pary nje znajet.
    pub fn partner(&self) -> Option<Word> {
        let own = key(&self.lemma());
        let aspect = self.aspect()?;
        if let Some(row) = table().get(&own).filter(|row| !row.partner.is_empty()) {
            return verb(&[], row.partner, self);
        }
        let (base, prefixes, _) = law(self);
        if aspect == Aspect::Finished {
            // `napisatj'` jest para samogo `pisatj'`.
            let simple = table()
                .get(&base)
                .is_some_and(|row| key(row.partner) == own);
            if simple {
                return verb(&[], &base, self);
            }
            if prefixes.is_empty() {
                return None;
            }
            let form = match table().get(&base).filter(|row| !row.repeated.is_empty()) {
                Some(row) => row.repeated.to_owned(),
                None => repeated(&verb(&[], &base, &bare(self).0)?)?.lemma(),
            };
            return verb(&prefixes, &form, self);
        }
        if prefixes.is_empty() {
            return None;
        }
        // `prihoditj`: iszczem glagol, jego dlitjeljna forma jest `hoditj`.
        static BACK: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
            let mut back = HashMap::new();
            let mut stored: Vec<_> = table()
                .iter()
                .filter(|r| !r.1.repeated.is_empty())
                .collect();
            stored.sort_by_key(|r| r.0);
            for (verb, row) in &stored {
                back.entry(key(row.repeated))
                    .or_insert_with(|| (*verb).clone());
            }
            let done: HashSet<&String> = stored.iter().map(|r| r.0).collect();
            let mut plain: Vec<_> = roots()
                .iter()
                .filter(|r| r.pos == Pos::Verb && !done.contains(&key(r.form)))
                .collect();
            plain.sort_by_key(|r| (r.tier, r.form));
            for root in plain {
                if let Some(word) = repeated(&Word::Root(root)) {
                    back.entry(key(&word.lemma()))
                        .or_insert_with(|| root.form.to_owned());
                }
            }
            back
        });
        verb(&prefixes, BACK.get(&base)?, self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelling_and_tree_agree_on_the_aspect_of_a_stored_verb() {
        let quick = finished();
        let differ: Vec<&str> = verbs()
            .values()
            .copied()
            .filter(|form| {
                let tree = simple(form).and_then(|w| w.aspect()) == Some(Aspect::Finished);
                tree != quick.contains(form)
            })
            .collect();
        assert!(differ.is_empty(), "{} {differ:?}", differ.len());
    }
}
