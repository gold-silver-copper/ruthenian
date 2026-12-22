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
//! | `(bolje a)`, `(bolje a x)`, `(naj a)` | `dobrjejszij`, `dobrjejszij brata`, `najdobrjejszij` |
//! | `(slovom 2)` | czislo slovom |
//! | `(djelan v)`, `(djelajuszcz v)`, `(djelajem v)` | priczastija |
//! | `(kogo x)`, `(dlja x)` | roditjeljnyj padjezz, prjedlog |
//! | `(izze czastj)`, `(kotoryj czastj)` | otnositjeljnaja czastj: ograniczivajet ili toljko dobavljajet |
//! | `(mn x)`, `(dv x)`, `(izv x)`, `(to a)`, `(tot a)` | mnozzina, dvojina, izvjestnoje, prilagatjeljnoje jako imja |
//! | `(zz ty)` | zzenskij rod mjestoimjenija |
//! | `@Furje` | sobstvjenna imja: `bazis Furjego` |
//! | `(i x y)`, `(ili x y)`, `(a x y)`, `(no x y)`, `(jako x y)`, `(, x y)` | sojuzy i zapjataja |
//! | `(a-nje x y)`, `(: x y)` | `zakon, a nje spisok`; dvojetoczije pjerjed ob'jasnjenijem |
//!
//! **Czastj.** `(glagol podljezzaszczeje dopolnjenije …)`; `_` znaczit, czto podljezzaszczego nje
//! jest. `(jest x y)` jest svjazka s imjenem, `(kakov x a)` s prilagatjeljnym. Dopolnjenija:
//! `(komu x)`, `(czem x)`, `(czego x)`, `(kak narjeczije)`, `(kako sam)`, `(inf c)`, prjedlogi,
//! djejepriczastija `(djelaja c)`, `(djelav c)` i pridatocznaja czastj na konjeci `(kogda c)`, `(li c)`. V `(kakov x (i a b))` stojat njeskoljko prilagatjeljnyh.
//!
//! **Podljezzaszczeje v okonczaniji.** `_ty` dajet soglasovanije, no nje zvuczit: `(imjetj _ty x)`
//! jest `imjejesz x`. Takozze glagol: `(_otdjeljatj mjehanizm (ot politika))` povtorjajet prjezznij glagol
//! bjez zvukogo.
//!
//! **Tjema i fokus (§10.1).** `(^ x)` stoit v naczali czasti, `($ x)` na konjeci. Bjez znakov
//! porjadok jest njejtraljnyj. Okolo czasti stojat `(! c)`, `(nje c)`, `(sja c)`, `(byl c)`,
//! `(budu c)`, `(by c)`. Prikaz i infinitiv nje imjut podljezzaszczego.
//!
//! **Prjedlozzenije.** Czastj, `(? c)`, `(rjecz c …)` s zapjatymi, `(jesli uslovije c …)` ili czasti s
//! sojuzom: `(i c d)`, `(ili c d)`, `(a c d)`, `(no c d)`, `(: c d)`.
use crate::{
    AdjMod, AdjStyle, Animacy, Arg, Case, Clause, ClauseOrder, Conj, CopulaComp, Det, Gender, Head,
    Lexeme, Np, NumSpec, Number, ParticipleKind, Person, Polarity, Pos, Pp, Predicate, Prep,
    PronKind, Punctuation, RelClause, RelPron, Role, Sentence, Slot, SubConj, TenseMood, Voice,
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
/// Dopolnjenije i jego rolj.
type Argument = (Role, Arg<Lexeme>);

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
        "a-nje" => Conj::ANje,
        ":" => Conj::Dvojetoczije,
        "," => Conj::Zapjataja,
        _ => return None,
    })
}

/// Sojuz pridatocznoj czasti.
fn subordinator(head: &str) -> Option<SubConj> {
    use SubConj::{Czto, Cztoby, Da, Hotja, Ibo, Jako, Jesli, Kdje, Kogda, Kuda, Poczemu, Poka};
    [
        Czto, Cztoby, Da, Kogda, Jesli, Ibo, Hotja, Poka, Jako, Kdje, Kuda, Poczemu,
    ]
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
        "vje" => (PronKind::Personal(First), Dual, Masculine),
        "vy" => (PronKind::Personal(Second), Plural, Masculine),
        "on" => (PronKind::Personal(Third), Singular, Masculine),
        "ona" => (PronKind::Personal(Third), Singular, Feminine),
        "ono" => (PronKind::Personal(Third), Singular, Neuter),
        "oni" => (PronKind::Personal(Third), Plural, Masculine),
        "kto" => (PronKind::Who, Singular, Masculine),
        "czto" => (PronKind::What, Singular, Neuter),
        "to" => (PronKind::That, Singular, Neuter),
        "sje" => (PronKind::This, Singular, Neuter),
        "sjebja" => (PronKind::Reflexive, Singular, Masculine),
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
        "naju" => possessive(First, Dual, Masculine),
        "vasz" => possessive(Second, Plural, Masculine),
        "jego" => possessive(Third, Singular, Masculine),
        "jeje" => possessive(Third, Singular, Feminine),
        "jih" => possessive(Third, Plural, Masculine),
        "jeju" => possessive(Third, Dual, Masculine),
        _ => return None,
    })
}

/// Imjennaja gruppa.
pub fn noun_phrase(node: &Sexpr) -> Read<Np<Lexeme>> {
    let (head, rest) = match node {
        Text(t) => return Ok(Np::new(Head::Literal(t.clone()))),
        Atom(a) => {
            return Ok(Np::new(pronoun(a).unwrap_or_else(|| {
                let name = a.strip_prefix('@');
                let mut noun = Lexeme::noun(name.unwrap_or(a));
                noun.name = name.is_some();
                Head::Noun(noun)
            })));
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
        // Sojuz stoit pjerjed posljednjej gruppoj, pjerjed drugimi jest zapjataja.
        let last = rest.len().saturating_sub(2);
        return members.enumerate().try_fold(first, |np, (i, next)| {
            Ok(np.link(if i == last { conj } else { Conj::Zapjataja }, next?))
        });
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
                } else if head == "slovom" {
                    let n = word(head, rest)?;
                    let n = n.parse().map_err(|_| format!("`{n}` nje jest czislo"))?;
                    np.numeral = Some(NumSpec::Words(n));
                } else if let Some(pron) = [RelPron::Izze, RelPron::Kotoryj]
                    .into_iter()
                    .find(|p| relative_word(*p) == head)
                {
                    np.rel_clause = Some(relative(pron, rest)?);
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

/// Vynimajet pustoje mjesto iz dopolnjenijev, takzze iz infinitiva: `vyvod, jegazze mogu provjeritj`.
fn take_gap(
    clause: &mut Clause<Lexeme>,
    is_gap: &impl Fn(&Np<Lexeme>) -> bool,
) -> Option<(Role, Option<Prep>)> {
    let at = clause.args.iter().position(|(_, arg)| match arg {
        Arg::Np(np) => is_gap(np),
        Arg::Pp(pp) => is_gap(&pp.object),
        _ => false,
    });
    match at.map(|i| clause.args.remove(i)) {
        Some((role, Arg::Pp(pp))) => Some((role, Some(pp.prep))),
        Some((role, _)) => Some((role, None)),
        None => clause.args.iter_mut().find_map(|(_, arg)| match arg {
            Arg::Clause(inner) => take_gap(inner, is_gap),
            _ => None,
        }),
    }
}

/// Slovo otnositjeljnogo mjestoimjenijego.
fn relative_word(pron: RelPron) -> &'static str {
    match pron {
        RelPron::Izze => "izze",
        RelPron::Kotoryj => "kotoryj",
    }
}

/// Otnositjeljnaja czastj: pustoje mjesto v njej jest `izze` ili `(prjedlog izze)`.
fn relative(pron: RelPron, rest: &[Sexpr]) -> Read<RelClause<Lexeme>> {
    let node = only(relative_word(pron), rest)?;
    let gap = Atom("izze".into());
    let mut inner = clause(node, TenseMood::Present)?;
    let is_gap = |np: &Np<Lexeme>| np.head == Head::Noun(Lexeme::noun("izze"));
    let (role, prep) = if inner.subject.as_ref().is_some_and(is_gap) {
        inner.subject = None;
        (Role::Subject, None)
    } else {
        take_gap(&mut inner, &is_gap)
            .ok_or_else(|| format!("v `{node}` nje jest mjesta `{gap}`"))?
    };
    // Nomjery dopolnjenijev sja sut izmjenili: porjadok ostavajet njejtraljnyj.
    inner.order = ClauseOrder::Default;
    Ok(RelClause {
        pron,
        role,
        prep,
        clause: Box::new(inner),
    })
}

/// Prilagatjeljnoje i jego stjepjenj.
fn adjective(node: &Sexpr) -> Read<AdjMod<Lexeme>> {
    let mut than = None;
    let (lemma, style) = match (node, call(node)) {
        // Mjestoimjennyje prilagatjeljnyje sut vsjegda polny.
        (Atom(a), _) if matches!(a.as_str(), "kazzd" | "drug") => (a.as_str(), AdjStyle::Long),
        (Atom(a), _) => (a.as_str(), AdjStyle::Auto),
        (_, Some(("bolje", [Atom(a), rest @ ..]))) => {
            if !rest.is_empty() {
                than = Some(Box::new(noun_phrase(only(a, rest)?)?));
            }
            (a.as_str(), AdjStyle::Comparative)
        }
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
        than,
    })
}

/// `iskatj/szcz`: posle `/` stojit skryta osnova nastojaszczego vrjemjeni.
fn verb(word: &str) -> Lexeme {
    match word.split_once('/').map(|(v, h)| (v, h.chars().next())) {
        Some((v, Some(hidden))) => Lexeme::verb(v).with_hidden_stem(hidden),
        _ => Lexeme::verb(word),
    }
}

/// Mjestoimjenije bjez fokusogo jest klitika (§5.1a): polna forma stoit toljko po prjedlozi, v
/// naczali i na konjeci.
fn clitic((role, arg): Argument) -> Argument {
    let arg = match arg {
        Arg::Np(Np {
            head:
                Head::Pronoun {
                    kind: PronKind::Personal(person),
                    number,
                    gender,
                },
            coord,
            ..
        }) if coord.is_empty() && role != Role::Instrument => Arg::CliticPron {
            person,
            number,
            gender,
        },
        arg => arg,
    };
    (role, arg)
}

/// Podljezzaszczeje i jego zvucznostj: `_ty` jest vidno toljko v okonczaniji glagola.
fn subject(node: &Sexpr) -> Read<(Option<Np<Lexeme>>, bool)> {
    let silent = |node: &Sexpr| match node {
        Atom(a) => a.strip_prefix('_').map(|a| Atom(a.into())),
        _ => None,
    };
    Ok(match (silent(node), node) {
        (Some(Atom(a)), _) if a.is_empty() => (None, false),
        (Some(np), _) => (Some(noun_phrase(&np)?), true),
        (None, List(items)) => match items.as_slice() {
            [Atom(zz), inner] if zz == "zz" && silent(inner).is_some() => {
                let np = silent(inner).unwrap_or_else(|| inner.clone());
                (Some(noun_phrase(&List(vec![Atom(zz.clone()), np]))?), true)
            }
            _ => (Some(noun_phrase(node)?), false),
        },
        (None, _) => (Some(noun_phrase(node)?), false),
    })
}

/// Tjema `(^ x)` naczinajet czastj, fokus `($ x)` ju konczajet.
fn placed(node: &Sexpr) -> Read<(u8, &Sexpr)> {
    Ok(match call(node) {
        Some(("^", rest)) => (0, only("^", rest)?),
        Some(("$", rest)) => (2, only("$", rest)?),
        _ => (1, node),
    })
}

/// Stavit czasti po znakam tjemy i fokusogo.
fn arrange(clause: &mut Clause<Lexeme>, subject: u8, args: &[u8]) {
    if subject != 1 || args.iter().any(|p| *p != 1) {
        let mut slots = clause.slots();
        slots.sort_by_key(|slot| match slot {
            Slot::Subject => subject,
            Slot::Predicate => 1,
            Slot::Arg(i) => args.get(*i).copied().unwrap_or(1),
        });
        clause.order = ClauseOrder::Explicit(slots);
    }
}

/// Dopolnjenija i jih mjesta.
fn arguments(nodes: &[&Sexpr]) -> Read<(Vec<Argument>, Vec<u8>)> {
    let read = |node: &&Sexpr| -> Read<(Argument, u8)> {
        let (place, node) = placed(node)?;
        let arg = argument(node)?;
        Ok((if place == 1 { clitic(arg) } else { arg }, place))
    };
    Ok(nodes
        .iter()
        .map(read)
        .collect::<Read<Vec<_>>>()?
        .into_iter()
        .unzip())
}

/// Odno dopolnjenije glagola.
fn argument(node: &Sexpr) -> Read<Argument> {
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
        if head == "kako" {
            let mut adj = adjective(only(head, rest)?)?;
            adj.style = AdjStyle::Short;
            return Ok((Role::Adverbial, Arg::Depictive(adj)));
        }
        if head == "kak" {
            return Ok(adverb(word(head, rest)?, Pos::Adverb));
        }
        let embedded = match head {
            "inf" => Some((Role::DirectObject, TenseMood::Infinitive)),
            "djelaja" => Some((Role::Adverbial, TenseMood::Gerund)),
            "djelav" => Some((Role::Adverbial, TenseMood::PastGerund)),
            _ => None,
        };
        if let Some((role, tense)) = embedded {
            let inner = clause(only(head, rest)?, tense)?;
            return Ok((role, Arg::Clause(Box::new(inner))));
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
                let mut clauses = sentence(one)?.clauses;
                if let Some(first) = clauses.first_mut() {
                    first.subordinator = Some(link);
                }
                subordinate.append(&mut clauses);
            }
            _ => match call(node) {
                Some(("li", [one])) => {
                    let mut inner = clause(one, TenseMood::Present)?;
                    inner.interrogative = true;
                    let mut slots = inner.slots();
                    slots.sort_by_key(|slot| *slot != Slot::Predicate);
                    inner.order = ClauseOrder::Explicit(slots);
                    subordinate.push(inner);
                }
                _ => plain.push(node),
            },
        }
    }
    Ok((plain, subordinate))
}

/// Glagol i jego dopolnjenija. Pjervoje jest podljezzaszczeje; prikaz i infinitiv jego nje imjut.
fn verbal(items: &[Sexpr], tense: TenseMood) -> Read<Clause<Lexeme>> {
    let personal = !matches!(
        tense,
        TenseMood::Imperative | TenseMood::Infinitive | TenseMood::Gerund | TenseMood::PastGerund
    );
    let Some((Atom(lemma), mut rest)) = items.split_first() else {
        return Err("czastj naczinajet sja glagolom".into());
    };
    let mut lexeme = verb(lemma);
    let mut who = (None, false);
    let mut subject_place = 1;
    if personal {
        let Some((first, args)) = rest.split_first() else {
            return Err(format!("`{lemma}`: nje jest podljezzaszczego; piszi `_`"));
        };
        let (place, first) = placed(first)?;
        subject_place = place;
        who = subject(first)?;
        rest = args;
    }
    // Prikaz obraszcza sja k `ty`; `(zz _ty)` dajet jemu zzenskij rod.
    if !personal
        && let Some((first, args)) = rest.split_first()
        && let Ok((Some(np), true)) = subject(first)
    {
        who = (Some(np), true);
        rest = args;
    }
    let (rest, subordinate) = split_subordinate(rest)?;
    let (args, places) = arguments(&rest)?;
    if args.iter().any(|(role, _)| *role == Role::Subject) {
        lexeme.valency = lexeme.valency.with_role(Role::Subject, Case::Genitive);
    }
    let mut out = Clause::new(Predicate::Verbal {
        verb: lexeme,
        tense,
        voice: Voice::Active,
        reflexive: false,
    });
    (out.subject, out.silent_subject) = who;
    out.args = args;
    out.subordinate = subordinate;
    arrange(&mut out, subject_place, &places);
    Ok(out)
}

/// Svjazka: `(jest x y)` i `(kakov x a)`; dalje mogut stojatj dopolnjenija.
fn copular(head: &str, rest: &[Sexpr], tense: TenseMood) -> Read<Clause<Lexeme>> {
    let (nodes, subordinate) = split_subordinate(rest)?;
    let [who, what, ref rest @ ..] = nodes[..] else {
        return Err(format!("`{head}` bjerjet dva uzla"));
    };
    let short = |node: &Sexpr| -> Read<AdjMod<Lexeme>> {
        let mut adj = adjective(node)?;
        if !matches!(adj.style, AdjStyle::Comparative | AdjStyle::Superlative) {
            adj.style = AdjStyle::Short;
        }
        Ok(adj)
    };
    let complement = match call(what) {
        Some((conj, members)) if head == "kakov" && conjunction(conj).is_some() => {
            let last = members.len().saturating_sub(1);
            let link = |i| match conjunction(conj) {
                Some(conj) if i == last => conj,
                _ => Conj::Zapjataja,
            };
            let mut list = vec![];
            for (i, node) in members.iter().enumerate() {
                list.push((link(i), short(node)?));
            }
            CopulaComp::Adjs(list)
        }
        _ if head == "kakov" => CopulaComp::Adj(short(what)?),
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
    let (place, who) = placed(who)?;
    (out.subject, out.silent_subject) = subject(who)?;
    let (args, places) = arguments(rest)?;
    out.args = args;
    arrange(&mut out, place, &places);
    Ok(out)
}

/// Odna czastj prjedlozzenija.
fn clause(node: &Sexpr, tense: TenseMood) -> Read<Clause<Lexeme>> {
    let Some((head, rest)) = call(node) else {
        return Err(format!("`{node}` nje jest czastj prjedlozzenija"));
    };
    let inner = |tense| clause(only(head, rest)?, tense);
    if let Some(audible) = head.strip_prefix('_') {
        let mut items = vec![Atom(audible.into())];
        items.extend_from_slice(rest);
        let mut out = clause(&List(items), tense)?;
        out.silent_verb = true;
        return Ok(out);
    }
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
            let mut out = sentence(first)?.clauses;
            if let Some(first) = out.first_mut() {
                first.subordinator = subordinator(head);
            }
            for main in mains {
                out.extend(sentence(main)?.clauses);
            }
            out
        }
        // Sojuz stoit pjerjed posljednjej czastju, pjerjed drugimi jest zapjataja.
        Some((head, parts)) if conjunction(head).is_some() && parts.len() > 1 => {
            let mut out: Vec<Clause<Lexeme>> = vec![];
            for (i, part) in parts.iter().enumerate() {
                let mut part = sentence(part)?.clauses;
                if let Some(first) = part.first_mut().filter(|_| i + 1 == parts.len()) {
                    first.link = conjunction(head);
                }
                out.extend(part);
            }
            out
        }
        _ => vec![clause(node, TenseMood::Present)?],
    };
    Ok(Sentence {
        clauses,
        punctuation,
    })
}
