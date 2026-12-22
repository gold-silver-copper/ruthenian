//! Zapis drjeva v `S-expressions`: iz teksta v [`Sentence`] i [`Np`].
//!
//! V zapisu stojat toljko slovarnyje formy. Padjezz, czislo, rod i lico strojit drjevo.
//!
//! **Imja.** Atom jest suszczestvitjeljnoje ili mjestoimjenije. V spisku pjervoje jest glava, a
//! dalje stojat jeje oprjedjelenija: `(jazyk poln (dlja mysl'))`.
//!
//! | Zapis | Smysl |
//! |---|---|
//! | `poln`, `moj`, `8`, `"x"` | prilagatjeljnoje, oprjedjelitjelj, czislo, bukvaljnyj tekst |
//! | `(bolje a)`, `(naj a)` | sravnitjeljnaja i prjevoshodnaja stjepjenj |
//! | `(djelan v)`, `(djelajuszcz v)`, `(djelajem v)` | priczastija |
//! | `(kogo x)`, `(dlja x)`, `(izze czastj)` | roditjeljnyj padjezz, prjedlog, otnositjeljnaja czastj |
//! | `(mn x)`, `(dv x)`, `(izv x)`, `(to a)`, `(tot a)` | mnozzina, dvojina, izvjestnoje, prilagatjeljnoje jako imja |
//! | `(zz ty)` | zzenskij rod mjestoimjenija |
//! | `(i x y)`, `(ili x y)`, `(a x y)`, `(no x y)`, `(jako x y)`, `(, x y)` | sojuzy i zapjataja |
//!
//! **Czastj.** `(glagol podljezzaszczeje dopolnjenije …)`; `_` znaczit, czto podljezzaszczego nje
//! jest. `(jest x y)` jest svjazka s imjenem, `(kakov x a)` s prilagatjeljnym. Dopolnjenija:
//! `(komu x)`, `(czem x)`, `(czego x)`, `(kak narjeczije)`, `(inf c)`, prjedlogi i pridatocznaja
//! czastj na konjeci `(kogda c)`. Okolo czasti stojat `(! c)`, `(nje c)`, `(sja c)`, `(byl c)`,
//! `(budu c)`, `(by c)`. Prikaz i infinitiv nje imjut podljezzaszczego.
//!
//! **Prjedlozzenije.** Czastj, `(? c)`, `(rjecz c …)` s zapjatymi ili `(jesli uslovije c …)`.
use crate::{
    AdjMod, AdjStyle, Animacy, Arg, Case, Clause, Conj, CopulaComp, Det, Gender, Head, Lexeme, Np,
    NumSpec, Number, ParticipleKind, Person, Polarity, Pos, Pp, Predicate, Prep, PronKind,
    Punctuation, RelClause, RelPron, Role, Sentence, SubConj, TenseMood, Voice,
};

/// Uzel zapisa.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sexpr {
    /// Slovo ili czislo.
    Atom(String),
    /// Bukvaljnyj tekst v kavyczkah.
    Text(String),
    /// Spisok v skobkah.
    List(Vec<Self>),
}

use Sexpr::{Atom, List, Text};

/// Rezuljtat cztjenija; oszibka jest gotovyj tekst dlja czelovjeka.
type Read<T> = Result<T, String>;

impl std::fmt::Display for Sexpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Atom(a) => f.write_str(a),
            Text(t) => write!(f, "{t:?}"),
            List(items) => {
                f.write_str("(")?;
                for (i, item) in items.iter().enumerate() {
                    write!(f, "{}{item}", if i > 0 { " " } else { "" })?;
                }
                f.write_str(")")
            }
        }
    }
}

/// Czitajet vsje uzly teksta. `;` naczinajet zamjetku do konjeca stroki.
pub fn parse(source: &str) -> Read<Vec<Sexpr>> {
    let mut open: Vec<(usize, Vec<Sexpr>)> = vec![(0, vec![])];
    let mut chars = source.chars().peekable();
    let mut line = 1;
    while let Some(c) = chars.next() {
        let node = match c {
            '\n' => {
                line += 1;
                continue;
            }
            c if c.is_whitespace() => continue,
            ';' => {
                while chars.next_if(|c| *c != '\n').is_some() {}
                continue;
            }
            '(' => {
                open.push((line, vec![]));
                continue;
            }
            ')' => match open.pop() {
                Some((_, items)) if !open.is_empty() => List(items),
                _ => return Err(format!("stroka {line}: lisznja skobka `)`")),
            },
            '"' => {
                let mut text = String::new();
                loop {
                    match chars.next() {
                        Some('"') => break Text(text),
                        Some('\\') => text.extend(chars.next()),
                        Some(c) => text.push(c),
                        None => return Err(format!("stroka {line}: kavyczki nje sut zakryty")),
                    }
                }
            }
            c => {
                let mut atom = String::from(c);
                while let Some(c) = chars.next_if(|c| !c.is_whitespace() && !"();\"".contains(*c)) {
                    atom.push(c);
                }
                Atom(atom)
            }
        };
        if let Some((_, items)) = open.last_mut() {
            items.push(node);
        }
    }
    match (open.pop(), open.is_empty()) {
        (Some((_, items)), true) => Ok(items),
        (Some((line, _)), false) => Err(format!("stroka {line}: skobka `(` nje jest zakryta")),
        (None, _) => Ok(vec![]),
    }
}

/// Imja i vnutrjennosti spiska, kotoryj naczinajet sja slovom.
fn call(node: &Sexpr) -> Option<(&str, &[Sexpr])> {
    match node {
        List(items) => match items.split_first() {
            Some((Atom(head), rest)) => Some((head, rest)),
            _ => None,
        },
        _ => None,
    }
}

/// Jedinstvjennyj uzel v spisku.
fn only<'a>(head: &str, rest: &'a [Sexpr]) -> Read<&'a Sexpr> {
    match rest {
        [one] => Ok(one),
        _ => Err(format!(
            "`{head}` bjerjet odin uzel, a tut jest {}",
            rest.len()
        )),
    }
}

/// Jedinstvjennoje slovo v spisku.
fn word<'a>(head: &str, rest: &'a [Sexpr]) -> Read<&'a str> {
    match only(head, rest)? {
        Atom(a) => Ok(a),
        other => Err(format!("`{head}` bjerjet slovo, a tut jest `{other}`")),
    }
}

/// `v` i `na` sut mjesto, `v>` i `na>` putj; `s` jest vmjestje, `s<` jest otkuda.
fn preposition(head: &str) -> Option<Prep> {
    Some(match head {
        "v>" => Prep::VInto,
        "na>" => Prep::NaOnto,
        "za>" => Prep::ZaInto,
        "pod>" => Prep::PodUnderInto,
        "s<" => Prep::SFrom,
        "po<" => Prep::PoAfter,
        "v" => Prep::VIn,
        "na" => Prep::NaOn,
        "za" => Prep::ZaBehind,
        "pod" => Prep::PodUnder,
        "s" => Prep::SWith,
        "po" => Prep::PoAlong,
        _ => return Prep::ALL.iter().copied().find(|p| p.word() == head),
    })
}

/// Sojuz mezz gruppami; `,` jest zapjataja.
fn conjunction(head: &str) -> Option<Conj> {
    Some(match head {
        "i" => Conj::I,
        "ili" => Conj::Ili,
        "a" => Conj::A,
        "no" => Conj::No,
        "jako" => Conj::Jako,
        "," => Conj::Zapjataja,
        _ => return None,
    })
}

/// Sojuz pridatocznoj czasti.
fn subordinator(head: &str) -> Option<SubConj> {
    use SubConj::{Czto, Da, Hotja, Ibo, Jako, Jesli, Kogda, Poka};
    [Czto, Da, Kogda, Jesli, Ibo, Hotja, Poka, Jako]
        .into_iter()
        .find(|s| s.word() == head)
}

/// Mjestoimjenije jak glava gruppy.
fn pronoun(word: &str) -> Option<Head<Lexeme>> {
    use {Gender::*, Number::*, Person::*};
    let (kind, number, gender) = match word {
        "ja" => (PronKind::Personal(First), Singular, Masculine),
        "ty" => (PronKind::Personal(Second), Singular, Masculine),
        "my" => (PronKind::Personal(First), Plural, Masculine),
        "vy" => (PronKind::Personal(Second), Plural, Masculine),
        "on" => (PronKind::Personal(Third), Singular, Masculine),
        "ona" => (PronKind::Personal(Third), Singular, Feminine),
        "ono" => (PronKind::Personal(Third), Singular, Neuter),
        "oni" => (PronKind::Personal(Third), Plural, Masculine),
        "kto" => (PronKind::Who, Singular, Masculine),
        "czto" => (PronKind::What, Singular, Neuter),
        "to" => (PronKind::That, Singular, Neuter),
        "sje" => (PronKind::This, Singular, Neuter),
        _ => return None,
    };
    Some(Head::Pronoun {
        kind,
        number,
        gender,
    })
}

/// Oprjedjelitjelj pri glavje.
fn determiner(word: &str) -> Option<Det> {
    let possessive = |person, poss_number, poss_gender| Det::Possessive {
        person,
        poss_number,
        poss_gender,
    };
    use {Gender::*, Number::*, Person::*};
    Some(match word {
        "sjej" => Det::This,
        "tot" => Det::That,
        "vsj" => Det::Every,
        "jakyj" => Det::WhatKind,
        "kotoryj" => Det::Which,
        "svoj" => Det::ReflexivePossessive,
        "moj" => possessive(First, Singular, Masculine),
        "tvoj" => possessive(Second, Singular, Masculine),
        "nasz" => possessive(First, Plural, Masculine),
        "vasz" => possessive(Second, Plural, Masculine),
        "jego" => possessive(Third, Singular, Masculine),
        "jeje" => possessive(Third, Singular, Feminine),
        "jih" => possessive(Third, Plural, Masculine),
        _ => return None,
    })
}

/// Imjennaja gruppa.
pub fn noun_phrase(node: &Sexpr) -> Read<Np<Lexeme>> {
    let (head, rest) = match node {
        Text(t) => return Ok(Np::new(Head::Literal(t.clone()))),
        Atom(a) => {
            return Ok(Np::new(
                pronoun(a).unwrap_or_else(|| Head::Noun(Lexeme::noun(a))),
            ));
        }
        List(items) => match items.split_first() {
            Some((Atom(head), rest)) => (head.as_str(), rest),
            // Oprjedjelenije stojit i okolo gruppy: `((mn slovo) nov)`.
            Some((group, rest)) => return modified(noun_phrase(group)?, rest),
            None => return Err("pustyje skobky".into()),
        },
    };
    if let Some(conj) = conjunction(head) {
        let mut members = rest.iter().map(noun_phrase);
        let first = members
            .next()
            .ok_or_else(|| format!("`{head}` bjerjet gruppy"))??;
        return members.try_fold(first, |np, next| Ok(np.link(conj, next?)));
    }
    let substantive = |gender, animacy| {
        let lemma = Lexeme::adj(word(head, rest)?);
        Ok(Np::new(Head::SubstAdj {
            lemma,
            gender,
            animacy,
        }))
    };
    match head {
        "mn" => Ok(noun_phrase(only(head, rest)?)?.with_number(Number::Plural)),
        "dv" => Ok(noun_phrase(only(head, rest)?)?.with_number(Number::Dual)),
        "izv" => Ok(noun_phrase(only(head, rest)?)?.definite()),
        "zz" => {
            let mut np = noun_phrase(only(head, rest)?)?;
            match &mut np.head {
                Head::Pronoun { gender, .. } => *gender = Gender::Feminine,
                _ => return Err(format!("`{node}`: `zz` bjerjet mjestoimjenije")),
            }
            Ok(np)
        }
        "to" if matches!(rest, [Atom(_)]) => substantive(Gender::Neuter, Animacy::Inanimate),
        "tot" => substantive(Gender::Masculine, Animacy::Animate),
        _ => modified(noun_phrase(&Atom(head.to_owned()))?, rest),
    }
}

/// Dodavajet k gruppje jeje oprjedjelenija.
fn modified(mut np: Np<Lexeme>, modifiers: &[Sexpr]) -> Read<Np<Lexeme>> {
    for node in modifiers {
        match node {
            Text(t) => np = np.link(Conj::Prilozzenije, Np::new(Head::Literal(t.clone()))),
            Atom(a) => {
                if let Some(det) = determiner(a) {
                    np.det = Some(det);
                } else if let Ok(n) = a.parse() {
                    np.numeral = Some(NumSpec::Digits(n));
                } else {
                    np.adjs.push(adjective(node)?);
                }
            }
            List(_) => {
                let Some((head, rest)) = call(node) else {
                    return Err(format!("`{node}` nje jest oprjedjelenije"));
                };
                let participle = match head {
                    "djelan" => Some(ParticipleKind::PastPassive),
                    "djelajuszcz" => Some(ParticipleKind::PresentActive),
                    "djelajem" => Some(ParticipleKind::PresentPassive),
                    _ => None,
                };
                if let Some(kind) = participle {
                    np = np.with_participle(verb(word(head, rest)?), kind);
                } else if head == "kogo" {
                    np.genitive_mod = Some(Box::new(noun_phrase(only(head, rest)?)?));
                } else if head == "izze" {
                    np.rel_clause = Some(relative(rest)?);
                } else if let Some(prep) = preposition(head) {
                    let object = noun_phrase(only(head, rest)?)?;
                    np.pp_mods.push(Pp { prep, object });
                } else {
                    np.adjs.push(adjective(node)?);
                }
            }
        }
    }
    Ok(np)
}

/// Otnositjeljnaja czastj: mjesto `izze` v njej jest `izze` ili `(prjedlog izze)`.
fn relative(rest: &[Sexpr]) -> Read<RelClause<Lexeme>> {
    let node = only("izze", rest)?;
    let gap = Atom("izze".into());
    let mut inner = clause(node, TenseMood::Present)?;
    let is_gap = |np: &Np<Lexeme>| np.head == Head::Noun(Lexeme::noun("izze"));
    let (role, prep) = if inner.subject.as_ref().is_some_and(is_gap) {
        inner.subject = None;
        (Role::Subject, None)
    } else {
        let at = inner.args.iter().position(|(_, arg)| match arg {
            Arg::Np(np) => is_gap(np),
            Arg::Pp(pp) => is_gap(&pp.object),
            _ => false,
        });
        match at.map(|i| inner.args.remove(i)) {
            Some((role, Arg::Pp(pp))) => (role, Some(pp.prep)),
            Some((role, _)) => (role, None),
            None => return Err(format!("v `{node}` nje jest mjesta `{gap}`")),
        }
    };
    Ok(RelClause {
        pron: RelPron::Izze,
        role,
        prep,
        clause: Box::new(inner),
    })
}

/// Prilagatjeljnoje i jego stjepjenj.
fn adjective(node: &Sexpr) -> Read<AdjMod<Lexeme>> {
    let (lemma, style) = match (node, call(node)) {
        // Otnositjeljnyje na `-sk-` i mjestoimjennyje nje imjut kratkoj formy.
        (Atom(a), _) if a.ends_with("sk") || matches!(a.as_str(), "kazzd" | "drug") => {
            (a.as_str(), AdjStyle::Long)
        }
        (Atom(a), _) => (a.as_str(), AdjStyle::Auto),
        (_, Some(("bolje", rest))) => (word("bolje", rest)?, AdjStyle::Comparative),
        (_, Some(("naj", rest))) => (word("naj", rest)?, AdjStyle::Superlative),
        _ => return Err(format!("`{node}` nje jest prilagatjeljnoje")),
    };
    // Okonczanije stroit drjevo; `gluboka` by dala `glubokaoj`.
    if lemma.ends_with(['a', 'e', 'i', 'o', 'u', 'y'])
        || ["yj", "ij"].iter().any(|end| lemma.ends_with(end))
    {
        return Err(format!(
            "`{lemma}`: piszi osnovu prilagatjeljnogo bjez okonczanijego"
        ));
    }
    Ok(AdjMod {
        lemma: Lexeme::adj(lemma),
        style,
    })
}

/// `iskatj/szcz`: posle `/` stojit skryta osnova nastojaszczego vrjemjeni.
fn verb(word: &str) -> Lexeme {
    match word.split_once('/').map(|(v, h)| (v, h.chars().next())) {
        Some((v, Some(hidden))) => Lexeme::verb(v).with_hidden_stem(hidden),
        _ => Lexeme::verb(word),
    }
}

/// Odno dopolnjenije glagola.
fn argument(node: &Sexpr) -> Read<(Role, Arg<Lexeme>)> {
    let adverb = |lemma: &str, pos| {
        let mut lexeme = Lexeme::invariable(lemma);
        lexeme.pos = pos;
        (Role::Adverbial, Arg::Adverb(lexeme))
    };
    if let Text(t) = node {
        return Ok(adverb(t, Pos::Other));
    }
    if let Some((head, rest)) = call(node) {
        let role = match head {
            "komu" => Some(Role::IndirectObject),
            "czem" => Some(Role::Instrument),
            // Roditjeljnyj padjezz po upravljeniju samogo glagola.
            "czego" => Some(Role::Subject),
            _ => None,
        };
        if let Some(role) = role {
            return Ok((role, Arg::Np(noun_phrase(only(head, rest)?)?)));
        }
        if head == "kak" {
            return Ok(adverb(word(head, rest)?, Pos::Adverb));
        }
        if head == "inf" {
            let inner = clause(only(head, rest)?, TenseMood::Infinitive)?;
            return Ok((Role::DirectObject, Arg::Clause(Box::new(inner))));
        }
        if let Some(prep) = preposition(head) {
            let object = noun_phrase(only(head, rest)?)?;
            return Ok((Role::Adverbial, Arg::Pp(Pp { prep, object })));
        }
    }
    Ok((Role::DirectObject, Arg::Np(noun_phrase(node)?)))
}

/// Pridatocznyje czasti na konjeci: `(kogda c)` rjadom s dopolnjenijami.
fn split_subordinate(items: &[Sexpr]) -> Read<(Vec<&Sexpr>, Vec<Clause<Lexeme>>)> {
    let mut plain = vec![];
    let mut subordinate = vec![];
    for node in items {
        match call(node).map(|(head, rest)| (subordinator(head), rest)) {
            Some((Some(link), [one])) => {
                subordinate.push(clause(one, TenseMood::Present)?.with_subordinator(link));
            }
            _ => plain.push(node),
        }
    }
    Ok((plain, subordinate))
}

/// Glagol i jego dopolnjenija. Pjervoje jest podljezzaszczeje; prikaz i infinitiv jego nje imjut.
fn verbal(items: &[Sexpr], tense: TenseMood) -> Read<Clause<Lexeme>> {
    let subject = !matches!(tense, TenseMood::Imperative | TenseMood::Infinitive);
    let Some((Atom(lemma), mut rest)) = items.split_first() else {
        return Err("czastj naczinajet sja glagolom".into());
    };
    let mut lexeme = verb(lemma);
    let mut who = None;
    if subject {
        let Some((first, args)) = rest.split_first() else {
            return Err(format!("`{lemma}`: nje jest podljezzaszczego; piszi `_`"));
        };
        if *first != Atom("_".into()) {
            who = Some(noun_phrase(first)?);
        }
        rest = args;
    }
    let (rest, subordinate) = split_subordinate(rest)?;
    let args = rest.into_iter().map(argument).collect::<Read<Vec<_>>>()?;
    if args.iter().any(|(role, _)| *role == Role::Subject) {
        lexeme.valency = lexeme.valency.with_role(Role::Subject, Case::Genitive);
    }
    let mut out = Clause::new(Predicate::Verbal {
        verb: lexeme,
        tense,
        voice: Voice::Active,
        reflexive: false,
    });
    out.subject = who;
    out.args = args;
    out.subordinate = subordinate;
    Ok(out)
}

/// Svjazka: `(jest x y)` i `(kakov x a)`.
fn copular(head: &str, rest: &[Sexpr], tense: TenseMood) -> Read<Clause<Lexeme>> {
    let (nodes, subordinate) = split_subordinate(rest)?;
    let [who, what] = nodes[..] else {
        return Err(format!("`{head}` bjerjet dva uzla"));
    };
    let complement = match call(what) {
        _ if head == "kakov" => {
            let mut adj = adjective(what)?;
            if !matches!(adj.style, AdjStyle::Comparative | AdjStyle::Superlative) {
                adj.style = AdjStyle::Short;
            }
            CopulaComp::Adj(adj)
        }
        Some((prep, object)) if preposition(prep).is_some() => match preposition(prep) {
            Some(prep) => CopulaComp::Pp(Pp {
                prep,
                object: noun_phrase(only(head, object)?)?,
            }),
            None => return Err(format!("`{what}`")),
        },
        _ => CopulaComp::Np(noun_phrase(what)?),
    };
    let mut out = Clause::new(Predicate::Copular { tense, complement });
    out.subordinate = subordinate;
    if *who != Atom("_".into()) {
        out.subject = Some(noun_phrase(who)?);
    }
    Ok(out)
}

/// Odna czastj prjedlozzenija.
fn clause(node: &Sexpr, tense: TenseMood) -> Read<Clause<Lexeme>> {
    let Some((head, rest)) = call(node) else {
        return Err(format!("`{node}` nje jest czastj prjedlozzenija"));
    };
    let inner = |tense| clause(only(head, rest)?, tense);
    match head {
        "!" => inner(TenseMood::Imperative),
        "byl" => inner(TenseMood::Perfect),
        "budu" => inner(TenseMood::Future),
        "by" => inner(TenseMood::Conditional),
        "nje" => Ok(Clause {
            polarity: Polarity::Negative,
            ..inner(tense)?
        }),
        "sja" => {
            let mut out = inner(tense)?;
            match &mut out.predicate {
                Predicate::Verbal { reflexive, .. } => *reflexive = true,
                Predicate::Copular { .. } => return Err("`sja` bjerjet glagol".into()),
            }
            Ok(out)
        }
        "jest" | "kakov" => copular(head, rest, tense),
        _ => match node {
            List(items) => verbal(items, tense),
            _ => Err(format!("`{node}`")),
        },
    }
}

/// Prjedlozzenije: odna czastj, `(rjecz c …)` s zapjatymi, `(jesli uslovije c …)` ili `(? c)`.
pub fn sentence(node: &Sexpr) -> Read<Sentence<Lexeme>> {
    let mut punctuation = Punctuation::Period;
    let node = match call(node) {
        Some(("?", rest)) => {
            punctuation = Punctuation::Question;
            only("?", rest)?
        }
        _ => node,
    };
    let clauses = match call(node) {
        Some(("rjecz", rest)) => {
            let parts = rest.iter().map(|part| Ok(sentence(part)?.clauses));
            parts.collect::<Read<Vec<_>>>()?.concat()
        }
        // Pridatocznaja czastj stojit pjerjed glavnymi, i mezz nimi jest zapjataja.
        Some((head, [first, mains @ ..])) if !mains.is_empty() && subordinator(head).is_some() => {
            let mut out = clause(first, TenseMood::Present)?;
            out.subordinator = subordinator(head);
            let mains = mains.iter().map(|main| clause(main, TenseMood::Present));
            [Ok(out)].into_iter().chain(mains).collect::<Read<_>>()?
        }
        _ => vec![clause(node, TenseMood::Present)?],
    };
    Ok(Sentence {
        clauses,
        punctuation,
    })
}
