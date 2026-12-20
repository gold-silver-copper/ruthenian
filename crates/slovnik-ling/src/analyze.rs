//! Invert the core by compiling paradigms of probe stems into suffix substitutions.
//! The inverse is deliberately nondeterministic: only the forward function can
//! decide which substitutions apply at a particular seam.
use ruthenian_core::*;
use serde::{Deserialize, Serialize, Serializer};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

#[derive(Clone, Copy, Debug, PartialOrd, Ord, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pos {
    Noun,
    Adjective,
    Verb,
    Pronoun,
    Numeral,
    Adverb,
    Preposition,
    Particle,
    Conjunction,
    Other,
}

// Attested non-past cells outside the core's regular -tj classes.
const IRREGULAR: &[(&str, Person, &str)] = &[
    ("zzitj", Person::First, "zzivu"),
    ("plytj", Person::First, "plyvu"),
    ("idti", Person::First, "idu"),
    ("idti", Person::Third, "idjet"),
    ("hotjetj", Person::First, "hoczu"),
    ("hotjetj", Person::Second, "hoczesz"),
    ("njesti", Person::First, "njesu"),
    ("vjesti", Person::First, "vjedu"),
];

// Only these derivations return a stem which can take long adjective agreement.
fn derivation(form: &str) -> Option<fn(&str) -> String> {
    Some(match form {
        "comparative" => comparative,
        "superlative" => superlative,
        "present_active" => present_active_participle,
        "past_active" => past_active_participle,
        "present_passive" => present_passive_participle,
        "past_passive" => past_passive_participle,
        _ => return None,
    })
}

fn feature<S: Serializer, T: std::fmt::Debug>(v: &Option<T>, s: S) -> Result<S::Ok, S::Error> {
    v.as_ref().map(|t| format!("{t:?}")).serialize(s)
}

/// Adjective lemmas are stems, personal pronouns are cited in the nominative
/// of their number, and cardinal lemmas in the masculine nominative.
#[derive(Clone, Debug, PartialOrd, Ord, PartialEq, Eq, Serialize)]
pub struct MorphAnalysis {
    pub lemma: String,
    pub pos: Pos,
    pub form: String,
    #[serde(serialize_with = "feature")]
    pub case: Option<Case>,
    #[serde(serialize_with = "feature")]
    pub number: Option<Number>,
    #[serde(serialize_with = "feature")]
    pub gender: Option<Gender>,
    #[serde(serialize_with = "feature")]
    pub animacy: Option<Animacy>,
    #[serde(serialize_with = "feature")]
    pub person: Option<Person>,
    pub value: Option<u64>,
}
impl MorphAnalysis {
    fn new(lemma: &str, pos: Pos, form: &str) -> Self {
        Self {
            lemma: lemma.into(),
            pos,
            form: form.into(),
            case: None,
            number: None,
            gender: None,
            animacy: None,
            person: None,
            value: None,
        }
    }
    /// Replay the analysis, without trusting a cached surface.
    pub fn inflect(&self) -> Option<String> {
        let w = &self.lemma;
        let (c, n, g, a, p) = (
            self.case,
            self.number,
            self.gender,
            self.animacy,
            self.person,
        );
        let word = match self.form.as_str() {
            "noun" => noun(w, c?, n?),
            "long" => adjective(w, c?, n?, g?, a?),
            "short" => short_adjective(w, c?, n?, g?, a?),
            "invariant" => w.clone(),
            "present" => verb(w, p?, n?),
            "irregular_present" if n? == Number::Singular => {
                let person = p?;
                IRREGULAR
                    .iter()
                    .find(|&&(lemma, p, _)| w == lemma && p == person)?
                    .2
                    .into()
            }
            "imperative" => imperative(w, p?, n?),
            "copula" => bytj(p?, n?),
            "future" => future_auxiliary(p?, n?),
            "infinitive" if w == "njesti" => "njestj".into(),
            "infinitive" if matches!(w.as_str(), "idti" | "vjesti") => w.clone(),
            "infinitive" => infinitive(w),
            "l_participle"
                if w == "pomogtj" && g? == Gender::Masculine && n? == Number::Singular =>
            {
                w.strip_suffix("tj")?.into()
            }
            "l_participle" => l_participle(w, g?, n?),
            "present_gerund" => present_gerund(w),
            "past_gerund" => past_gerund(w),
            "personal" => pronoun(p?, n?, g?, c?),
            "clitic" => clitic_pronoun(p?, n?, g?, c?),
            "reflexive" => reflexive(c?),
            "clitic_reflexive" => clitic_reflexive(c?),
            "who" => format!("{}{}", w.strip_suffix("kto")?, who(c?)),
            "what" => format!("{}{}", w.strip_suffix("czto")?, what(c?)),
            "relative" => relative(c?, n?, g?),
            "that" => that(c?, n?, g?, a?),
            "this" => this(c?, n?, g?, a?),
            "pronominal"
                if n? == Number::Singular
                    && g? == Gender::Masculine
                    && (matches!(c?, Case::Nominative | Case::Vocative)
                        || (c? == Case::Accusative && a? == Animacy::Inanimate)) =>
            {
                match w.as_str() {
                    "moj" | "tvoj" | "svoj" | "nasz" | "vasz" | "czij" | "niczij" | "sam"
                    | "odin" | "vesj" | "vjesj" => w.clone(),
                    // The citation spellings of §5.5–6 retain y after velars.
                    "drug" | "kak" | "tak" | "nikak" | "njekak" | "wsjak" | "vsjak" => {
                        format!("{w}yj")
                    }
                    _ => pronominal(w, c?, n?, g?, a?),
                }
            }
            "pronominal" => pronominal(w, c?, n?, g?, a?),
            "cardinal" => numeral(self.value?, c?, g?, a?),
            "ordinal" => ordinal(self.value?),
            form => {
                let stem = derivation(form)?(w);
                match c {
                    Some(case) if !fallback::is_unreadable(&stem) => {
                        adjective(&stem, case, n?, g?, a?)
                    }
                    _ => stem,
                }
            }
        };
        (!fallback::is_unreadable(&word)).then_some(word)
    }
}

fn paradigm(lemma: &str, pos: Pos) -> Vec<MorphAnalysis> {
    let mut out = Vec::new();
    let make = |f: &str| MorphAnalysis::new(lemma, pos, f);
    match pos {
        Pos::Noun => {
            let gender = if lemma.ends_with("j'") || lemma.ends_with('a') {
                Gender::Feminine
            } else if lemma.ends_with('o') || lemma.ends_with("je") {
                Gender::Neuter
            } else {
                Gender::Masculine
            };
            let animacy = if lemma.starts_with(char::is_uppercase) {
                Animacy::Animate
            } else {
                Animacy::Inanimate
            };
            for n in Number::ALL {
                for c in Case::ALL {
                    out.push(MorphAnalysis {
                        case: Some(c),
                        number: Some(n),
                        gender: Some(gender),
                        animacy: Some(animacy),
                        ..make("noun")
                    });
                }
            }
        }
        Pos::Adjective | Pos::Pronoun => {
            let forms: &[&str] = match (pos, lemma) {
                (Pos::Adjective, _) => {
                    out.extend([make("comparative"), make("superlative")]);
                    &["long", "short"]
                }
                (_, "tot") => &["that"],
                (_, "sjej") => &["this"],
                // §5.5–6: adjectival interrogatives and their prefixed relatives.
                (
                    _,
                    "kotor" | "kak" | "tak" | "drug" | "kazzd" | "nikak" | "njekak" | "wsjak"
                    | "vsjak",
                ) => &["pronominal", "long"],
                _ => &["pronominal"],
            };
            for a in Animacy::ALL {
                for g in Gender::ALL {
                    for n in Number::ALL {
                        for c in Case::ALL {
                            for f in forms {
                                out.push(MorphAnalysis {
                                    case: Some(c),
                                    number: Some(n),
                                    gender: Some(g),
                                    animacy: Some(a),
                                    ..make(f)
                                });
                            }
                        }
                    }
                }
            }
        }
        Pos::Verb => {
            for f in [
                "infinitive",
                "present_active",
                "past_active",
                "present_passive",
                "past_passive",
                "present_gerund",
                "past_gerund",
            ] {
                out.push(make(f));
            }
            for n in Number::ALL {
                for g in Gender::ALL {
                    out.push(MorphAnalysis {
                        number: Some(n),
                        gender: Some(g),
                        ..make("l_participle")
                    });
                }
                for p in Person::ALL {
                    for f in ["present", "imperative", "copula", "future"] {
                        if lemma == "bytj" || matches!(f, "present" | "imperative") {
                            out.push(MorphAnalysis {
                                number: Some(n),
                                person: Some(p),
                                ..make(f)
                            });
                        }
                    }
                }
            }
        }
        _ => {}
    }
    out
}

fn cardinal(value: u64) -> String {
    numeral(
        value,
        Case::Nominative,
        Gender::Masculine,
        Animacy::Inanimate,
    )
}
fn numerals(value: u64) -> Vec<MorphAnalysis> {
    let mut a = MorphAnalysis::new(&cardinal(value), Pos::Numeral, "ordinal");
    a.value = Some(value);
    let mut out = vec![a.clone()];
    a.form = "cardinal".into();
    for c in Case::ALL {
        for g in Gender::ALL {
            for anim in Animacy::ALL {
                out.push(MorphAnalysis {
                    case: Some(c),
                    gender: Some(g),
                    animacy: Some(anim),
                    ..a.clone()
                });
            }
        }
    }
    out
}

type Index = BTreeMap<String, Vec<MorphAnalysis>>;
static CLOSED: LazyLock<Index> = LazyLock::new(|| {
    let mut idx = Index::new();
    let mut add = |a: MorphAnalysis| {
        if let Some(word) = a.inflect() {
            idx.entry(word).or_default().push(a)
        }
    };
    for c in Case::ALL {
        for (lemma, f) in [
            ("sjebja", "reflexive"),
            ("sjebja", "clitic_reflexive"),
            ("kto", "who"),
            ("czto", "what"),
            ("nikto", "who"),
            ("niczto", "what"),
            ("njekto", "who"),
            ("njeczto", "what"),
        ] {
            add(MorphAnalysis {
                case: Some(c),
                ..MorphAnalysis::new(lemma, Pos::Pronoun, f)
            });
        }
        for n in Number::ALL {
            for g in Gender::ALL {
                let base = MorphAnalysis {
                    case: Some(c),
                    number: Some(n),
                    gender: Some(g),
                    ..MorphAnalysis::new("izze", Pos::Pronoun, "relative")
                };
                add(base.clone());
                for p in Person::ALL {
                    for f in ["personal", "clitic"] {
                        add(MorphAnalysis {
                            lemma: pronoun(p, n, g, Case::Nominative),
                            person: Some(p),
                            form: f.into(),
                            ..base.clone()
                        });
                    }
                }
            }
        }
    }
    for w in [
        "tot", "sjej", "t", "sj", "moj", "tvoj", "svoj", "nasz", "vasz", "kotor", "vesj", "vjesj",
        "vsj", "kak", "tak", "sam", "in", "drug", "odin", "kazzd", "nikak", "njekak", "wsjak",
        "vsjak", "czij", "niczij",
    ] {
        paradigm(w, Pos::Pronoun).into_iter().for_each(&mut add);
    }
    for (pos, words) in [
        (
            Pos::Conjunction,
            "i a no jesli czto cztoby kogda poka jako da",
        ),
        (Pos::Particle, "li by nje zze vot pustj nehaj da"),
        (Pos::Adverb, "tu tam zdjesj sjemo tamo dobro"),
        (Pos::Pronoun, "dvoje naju vaju"),
    ] {
        for w in words.split_whitespace() {
            add(MorphAnalysis::new(w, pos, "invariant"));
        }
    }
    for &(lemma, person, _) in IRREGULAR {
        add(MorphAnalysis {
            person: Some(person),
            number: Some(Number::Singular),
            ..MorphAnalysis::new(lemma, Pos::Verb, "irregular_present")
        });
    }
    for lemma in ["njesti", "idti", "vjesti"] {
        add(MorphAnalysis::new(lemma, Pos::Verb, "infinitive"));
    }
    add(MorphAnalysis {
        gender: Some(Gender::Masculine),
        number: Some(Number::Singular),
        ..MorphAnalysis::new("pomogtj", Pos::Verb, "l_participle")
    });
    paradigm("bytj", Pos::Verb).into_iter().for_each(&mut add);
    for value in (0..20)
        .chain((20..100).step_by(10))
        .chain((100..1000).step_by(100))
        .chain((1..=6).map(|n| 1000u64.pow(n)))
    {
        numerals(value).into_iter().for_each(&mut add);
    }
    idx
});

// Each core rewrite inspects the end of the stem only. Probe every
// participating letter/digraph plus an unaffected seam (empty tail).
// An extra vowelless probe captures the monosyllabic verb branch.
static RULES: LazyLock<(Index, usize)> = LazyLock::new(|| {
    let mut rules = Index::new();
    let mut probe = |head: &str, tail: &str, pos, animate| {
        let word = format!("{head}{tail}");
        for mut a in paradigm(&word, pos) {
            let Some(surface) = a.inflect() else { continue };
            let surface = if a.form == "superlative" {
                surface.strip_prefix("naj").unwrap_or(&surface)
            } else {
                &surface
            };
            let Some(ending) = surface.strip_prefix(&head.to_ascii_lowercase()) else {
                continue;
            };
            a.lemma = tail.into();
            if animate {
                a.animacy = Some(Animacy::Animate);
            }
            rules.entry(ending.into()).or_default().push(a);
        }
    };
    for seam in ["", "j", "k", "g", "h", "c", "cz", "zz", "sz"] {
        probe("ra", seam, Pos::Adjective, false);
        for tail in ["", "j", "a", "ja", "o", "je", "j'", "a'", "ja'"] {
            for head in ["ram", "Ram"] {
                probe(head, &format!("{seam}{tail}"), Pos::Noun, head == "Ram");
            }
        }
    }
    for seam in [
        "", "j", "ov", "t", "d", "k", "g", "p", "b", "v", "m", "s", "z", "h", "cz", "zz", "sz",
    ] {
        for tail in ["tj", "atj", "atj'", "ovatj", "nutj", "itj", "jetj"] {
            for head in ["ra", "r"] {
                probe(head, &format!("{seam}{tail}"), Pos::Verb, false);
            }
        }
    }
    for v in rules.values_mut() {
        v.sort();
        v.dedup();
    }
    let longest = rules.keys().map(String::len).max().unwrap_or_default();
    (rules, longest)
});

// A cardinal spells out base-1000 digits with explicit descending scale
// markers. Reconstruct the value first, then check every agreement cell.
fn compound_values(surface: &str) -> BTreeSet<u64> {
    let mut vals = BTreeSet::from([(0u64, 0u64)]);
    for word in surface.split(' ') {
        let mut parts: BTreeSet<_> = CLOSED
            .get(word)
            .into_iter()
            .flatten()
            .filter_map(|a| a.value)
            .collect();
        for k in 1..=6 {
            let scale = 1000u64.pow(k);
            let name = cardinal(scale);
            if Number::ALL
                .into_iter()
                .any(|n| Case::ALL.into_iter().any(|c| noun(&name, c, n) == word))
            {
                parts.insert(scale);
            }
        }
        let mut next = BTreeSet::new();
        for (total, group) in vals {
            for &v in &parts {
                if v >= 1000 {
                    if let Some(t) = group
                        .max(1)
                        .checked_mul(v)
                        .and_then(|x| total.checked_add(x))
                    {
                        next.insert((t, 0));
                    }
                } else if group + v < 1000 {
                    next.insert((total, group + v));
                }
            }
        }
        vals = next;
    }
    vals.into_iter()
        .filter_map(|(t, g)| t.checked_add(g))
        .collect()
}

fn matches_rules(s: &str, mut visit: impl FnMut(&str, &MorphAnalysis)) {
    for (base, superlative) in
        std::iter::once((s, false)).chain(s.strip_prefix("naj").map(|x| (x, true)))
    {
        for len in 0..=base.len().min(RULES.1) {
            let Some((prefix, ending)) = base.split_at_checked(base.len() - len) else {
                continue;
            };
            for a in RULES.0.get(ending).into_iter().flatten() {
                if superlative != (a.form == "superlative") {
                    continue;
                }
                visit(prefix, a);
            }
        }
    }
}

pub fn analyze_form(
    surface: &str,
    known_lemmas: Option<&BTreeMap<String, Vec<Pos>>>,
) -> Vec<MorphAnalysis> {
    let s = surface.to_lowercase();
    if s.is_empty()
        || !s
            .bytes()
            .all(|b| b.is_ascii_lowercase() || matches!(b, b'\'' | b' '))
    {
        return Vec::new();
    }
    let mut out = CLOSED.get(&s).cloned().unwrap_or_default();
    if s.contains(' ') {
        if s.split(' ').count() <= 27 {
            for value in compound_values(&s) {
                out.extend(numerals(value));
            }
        }
    } else {
        if !crate::governed_cases(&s).is_empty() {
            out.push(MorphAnalysis::new(&s, Pos::Preposition, "invariant"));
        }
        matches_rules(&s, |prefix, a| {
            let mut cand = a.clone();
            cand.lemma.insert_str(0, prefix);
            if cand.pos == Pos::Noun && cand.animacy == Some(Animacy::Animate) {
                if let Some(first) = cand.lemma.get_mut(..1) {
                    first.make_ascii_uppercase();
                }
            }
            // The generic bare masculine probe can also match a vowel-final lemma.
            if cand.pos == Pos::Noun
                && a.lemma.is_empty()
                && (cand.lemma.ends_with(['a', 'o', 'j', '\'']) || cand.lemma.ends_with("je"))
            {
                return;
            }
            if cand.pos == Pos::Adjective && cand.lemma.ends_with('\'') {
                return;
            }
            // Invert the two seams independently. The final forward replay checks
            // both, including any mutation under the degree or participle suffix.
            if cand.form == "long" {
                matches_rules(&cand.lemma, |root, rule| {
                    if derivation(&rule.form).is_some() {
                        out.push(MorphAnalysis {
                            lemma: format!("{root}{}", rule.lemma),
                            case: cand.case,
                            number: cand.number,
                            gender: cand.gender,
                            animacy: cand.animacy,
                            ..rule.clone()
                        });
                    }
                });
            }
            out.push(cand);
        });
    }
    out.retain(|a| a.inflect().as_deref() == Some(s.as_str()));
    let rank = |a: &MorphAnalysis| {
        (
            !known_lemmas
                .and_then(|d| d.get(&a.lemma))
                .is_some_and(|v| v.contains(&a.pos)),
            a.lemma.ends_with('\'') || a.lemma.starts_with(char::is_uppercase),
        )
    };
    out.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.cmp(b)));
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(cells: impl IntoIterator<Item = MorphAnalysis>) {
        let mut groups = BTreeMap::new();
        for a in cells {
            groups
                .entry(a.inflect().unwrap())
                .or_insert_with(Vec::new)
                .push(a);
        }
        for (word, cells) in groups {
            let found = analyze_form(&word, None);
            for a in cells {
                assert!(found.contains(&a), "missing {a:?} for {word}");
            }
            assert!(found.iter().all(|a| a.inflect() == Some(word.clone())));
        }
    }
    #[test]
    fn nominal_inverse() {
        for l in [
            "dom", "Drug", "Konj", "otjec", "duh", "okno", "polje", "zzena", "ruka", "kniga",
            "zjemlja", "Sluga'", "noczj'", "myszj'",
        ] {
            check(paradigm(l, Pos::Noun));
        }
    }
    #[test]
    fn adjective_inverse() {
        for l in ["dobr", "vjelik", "tih", "svezz", "dolg", "otjec"] {
            check(paradigm(l, Pos::Adjective));
        }
    }
    #[test]
    fn verb_inverse() {
        for l in [
            "bytj", "czitatj", "carovatj", "dvinutj", "pitj", "jetj", "govoritj", "vidjetj",
            "pisatj'", "lovitj", "platitj", "ljubitj", "kupitj", "lomitj", "mogitj", "pjekitj",
            "kovatj'",
        ] {
            check(paradigm(l, Pos::Verb));
        }
    }
    #[test]
    fn closed_inverse() {
        check(CLOSED.values().flatten().cloned());
        for stem in ["vjesj", "odin", "in"] {
            check(paradigm(stem, Pos::Pronoun));
        }
        for n in [21, 432, 2000, 13701, u64::MAX] {
            check(numerals(n));
        }
    }
    fn require(word: &str, lemma: &str, pos: Pos, form: &str) -> MorphAnalysis {
        let a = analyze_form(word, None)
            .into_iter()
            .find(|a| a.lemma == lemma && a.pos == pos && a.form == form)
            .unwrap_or_else(|| panic!("missing {lemma} {pos:?} {form} for {word}"));
        assert_eq!(a.inflect().as_deref(), Some(word));
        a
    }
    #[test]
    fn derived_agreement() {
        for (word, lemma, form) in [
            ("dobrjejszij", "dobr", "comparative"),
            ("najdobrjejszij", "dobr", "superlative"),
            ("dorozzejszij", "dorog", "comparative"),
            ("tiszejszij", "tih", "comparative"),
            ("vjeliczejszij", "vjelik", "comparative"),
            ("poczitanyj", "poczitatj", "past_passive"),
            ("rjeszenyj", "rjeszitj", "past_passive"),
            ("bityj", "bitj", "past_passive"),
            ("czitajuszczij", "czitatj", "present_active"),
            ("czitavszij", "czitatj", "past_active"),
            ("czitajemyj", "czitatj", "present_passive"),
            ("vidimyj", "vidjetj", "present_passive"),
            ("poczitanuju", "poczitatj", "past_passive"),
        ] {
            let pos = if matches!(form, "comparative" | "superlative") {
                Pos::Adjective
            } else {
                Pos::Verb
            };
            assert!(require(word, lemma, pos, form).case.is_some());
        }
    }
    #[test]
    fn closed_pronouns_only() {
        for w in ["dom", "njego"] {
            assert!(!analyze_form(w, None).iter().any(|a| a.form == "pronominal"));
        }
        for (word, lemma, form) in [
            ("nikto", "nikto", "who"),
            ("nikoga", "nikto", "who"),
            ("niczto", "niczto", "what"),
            ("moj", "moj", "pronominal"),
            ("moja", "moj", "pronominal"),
            ("dvoje", "dvoje", "invariant"),
            ("drugyj", "drug", "pronominal"),
            ("nikakyj", "nikak", "pronominal"),
        ] {
            require(word, lemma, Pos::Pronoun, form);
        }
    }
    #[test]
    fn lexical_forms() {
        for (words, pos) in [
            (
                "iz ot s do pjerjed u bjez dlja k po v na o pri",
                Pos::Preposition,
            ),
            ("i a no jesli czto cztoby kogda jako da", Pos::Conjunction),
            ("li by nje zze vot pustj nehaj", Pos::Particle),
            ("tu tam zdjesj sjemo tamo dobro", Pos::Adverb),
        ] {
            for w in words.split_whitespace() {
                require(w, w, pos, "invariant");
            }
        }
    }
    #[test]
    fn irregular_verbs() {
        for (word, lemma, person) in [
            ("zzivu", "zzitj", Person::First),
            ("plyvu", "plytj", Person::First),
            ("idu", "idti", Person::First),
            ("idjet", "idti", Person::Third),
            ("hoczu", "hotjetj", Person::First),
            ("hoczesz", "hotjetj", Person::Second),
            ("njesu", "njesti", Person::First),
            ("vjedu", "vjesti", Person::First),
        ] {
            let a = require(word, lemma, Pos::Verb, "irregular_present");
            assert_eq!((a.person, a.number), (Some(person), Some(Number::Singular)));
        }
        require("hotisz", "hotjetj", Pos::Verb, "present");
        require("njestj", "njesti", Pos::Verb, "infinitive");
        require("pomog", "pomogtj", Pos::Verb, "l_participle");
    }
    #[test]
    fn ranking() {
        let known = BTreeMap::from([("Drug".to_string(), vec![Pos::Noun])]);
        let found = analyze_form("DRUGA", Some(&known));
        assert_eq!(found.first().unwrap().lemma, "Drug");
        assert!(analyze_form("?", None).is_empty());
    }
}
