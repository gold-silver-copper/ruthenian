//! The engine against the committed corpus.
//!
//! The code is the authority on the language, and this corpus is its recorded
//! paradigm tables: every cell the grammar states, as a committed artifact. A
//! change of the engine that changes a cell fails here, so a form is changed on
//! purpose, in the corpus and the engine together, or not at all.

use ruthenian_core::{
    Animacy, Case, Gender, Number, Person, Sti, VerbLemma, adjective, bytj, clitic_pronoun,
    clitic_reflexive, conditional, future, future_auxiliary, imperative, infinitive, l_participle,
    noun, numeral, ordinal, past_active_participle, past_gerund, past_passive_participle, perfect,
    pluperfect, present_active_participle, present_gerund, present_passive_participle, pronominal,
    pronoun, reflexive, relative, short_adjective, that, verb, what, who,
};

mod support;
use support::{Row, corpus};

fn case_of(name: &str) -> Case {
    match name {
        "Nominative" => Case::Nominative,
        "Vocative" => Case::Vocative,
        "Accusative" => Case::Accusative,
        "Genitive" => Case::Genitive,
        "Ablative" => Case::Ablative,
        "Dative" => Case::Dative,
        "Instrumental" => Case::Instrumental,
        "Locative" => Case::Locative,
        other => panic!("unknown case in corpus: {other}"),
    }
}

fn person_of(name: &str) -> Person {
    match name {
        "First" => Person::First,
        "Second" => Person::Second,
        "Third" => Person::Third,
        other => panic!("unknown person in corpus: {other}"),
    }
}

fn gender_of(name: &str) -> Gender {
    match name {
        "Masculine" => Gender::Masculine,
        "Feminine" => Gender::Feminine,
        "Neuter" => Gender::Neuter,
        other => panic!("unknown gender in corpus: {other}"),
    }
}

fn number_of(name: &str) -> Number {
    match name {
        "Singular" => Number::Singular,
        "Dual" => Number::Dual,
        "Plural" => Number::Plural,
        other => panic!("unknown number in corpus: {other}"),
    }
}

/// Every cell of every paradigm the specification tabulates.
///
/// Reports **all** mismatches rather than stopping at the first, because one
/// wrong ending typically shows up in several cells and the shape of the set is
/// what identifies the rule at fault.
#[test]
fn conformance() {
    let rows = corpus();
    assert!(!rows.is_empty(), "the corpus is empty");

    let mut failures = Vec::new();
    let mut checked = 0usize;
    for Row {
        pos,
        lemma,
        features,
        form,
        section,
    } in &rows
    {
        let got = match pos.as_str() {
            "noun" => {
                let (case, number) = features
                    .split_once('.')
                    .expect("features are Case.Number for a noun");
                noun(lemma, case_of(case), number_of(number))
            }
            // Case.Number.Gender, optionally .Animate. Anything else is
            // inanimate, which is the unmarked value.
            "adjective" | "short_adjective" => {
                let f: Vec<&str> = features.split('.').collect();
                assert!(
                    (3..=4).contains(&f.len()),
                    "adjective features are Case.Number.Gender[.Animate], got {features:?}"
                );
                let animacy = match f.get(3) {
                    Some(&"Animate") => Animacy::Animate,
                    None => Animacy::Inanimate,
                    Some(other) => panic!("unknown animacy in corpus: {other}"),
                };
                let f = |w: fn(&str, Case, Number, Gender, Animacy) -> String| {
                    w(
                        lemma,
                        case_of(f[0]),
                        number_of(f[1]),
                        gender_of(f[2]),
                        animacy,
                    )
                };
                match pos.as_str() {
                    "adjective" => f(adjective),
                    _ => f(short_adjective),
                }
            }
            // Person.Number.Gender.Case
            "pronoun" | "clitic_pronoun" => {
                let f: Vec<&str> = features.split('.').collect();
                assert_eq!(f.len(), 4, "pronoun features are Person.Number.Gender.Case");
                let (p, n, g, c) = (
                    person_of(f[0]),
                    number_of(f[1]),
                    gender_of(f[2]),
                    case_of(f[3]),
                );
                match pos.as_str() {
                    "pronoun" => pronoun(p, n, g, c),
                    _ => clitic_pronoun(p, n, g, c),
                }
            }
            // The reflexive has no gender and no number (§5.2), so its only
            // feature is the case.
            // Case.Number.Gender on a stem given in the lemma column.
            "pronominal" => {
                let f: Vec<&str> = features.split('.').collect();
                assert_eq!(f.len(), 3, "pronominal features are Case.Number.Gender");
                pronominal(
                    lemma,
                    case_of(f[0]),
                    number_of(f[1]),
                    gender_of(f[2]),
                    Animacy::Inanimate,
                )
            }
            "that" => {
                let f: Vec<&str> = features.split('.').collect();
                that(
                    case_of(f[0]),
                    number_of(f[1]),
                    gender_of(f[2]),
                    Animacy::Inanimate,
                )
            }
            // Person.Number — there is one synthetic tense, so no third field.
            "verb" | "bytj" => {
                let f: Vec<&str> = features.split('.').collect();
                assert_eq!(f.len(), 2, "verb features are Person.Number");
                let (p, n) = (person_of(f[0]), number_of(f[1]));
                match pos.as_str() {
                    "verb" => verb(lemma, p, n),
                    _ => bytj(p, n),
                }
            }
            "perfect" | "pluperfect" => {
                let f: Vec<_> = features.split('.').collect();
                let (p, n, g) = (person_of(f[0]), number_of(f[1]), gender_of(f[2]));
                if pos == "perfect" {
                    perfect(lemma, p, n, g)
                } else {
                    pluperfect(lemma, p, n, g)
                }
            }
            "future" => {
                let f: Vec<_> = features.split('.').collect();
                future(lemma, person_of(f[0]), number_of(f[1]))
            }
            "conditional" => {
                let f: Vec<_> = features.split('.').collect();
                conditional(lemma, gender_of(f[0]), number_of(f[1]))
            }
            // Person.Number.Future — §7.8's auxiliary has no tense parameter.
            "future_auxiliary" => {
                let f: Vec<&str> = features.split('.').collect();
                future_auxiliary(person_of(f[0]), number_of(f[1]))
            }
            "imperative" => {
                let f: Vec<&str> = features.split('.').collect();
                imperative(lemma, person_of(f[0]), number_of(f[1]))
            }
            // Gender.Number
            "l_participle" => {
                let f: Vec<&str> = features.split('.').collect();
                l_participle(lemma, gender_of(f[0]), number_of(f[1]))
            }
            "infinitive" => infinitive(lemma),
            // The lemma column carries the value; the features carry the case.
            "numeral" => {
                let v: u64 = lemma.parse().expect("a numeral's value");
                numeral(v, case_of(features), Gender::Masculine, Animacy::Inanimate)
            }
            "ordinal" => {
                let v: u64 = lemma.parse().expect("an ordinal's value");
                let f: Vec<&str> = features.split('.').collect();
                adjective(
                    &ordinal(v),
                    case_of(f[0]),
                    number_of(f[1]),
                    gender_of(f[2]),
                    Animacy::Inanimate,
                )
            }
            // §7.12 — a derivation, so the only input is the lemma.
            "present_active_participle" => present_active_participle(lemma),
            "past_active_participle" => past_active_participle(lemma),
            "present_passive_participle" => present_passive_participle(lemma),
            "past_passive_participle" => past_passive_participle(lemma),
            "present_gerund" => present_gerund(lemma),
            "past_gerund" => past_gerund(lemma),
            "who" => who(case_of(features)),
            "what" => what(case_of(features)),
            "relative" => {
                let f: Vec<&str> = features.split('.').collect();
                relative(
                    case_of(f[0]),
                    number_of(f[1]),
                    gender_of(f[2]),
                    Animacy::Animate,
                )
            }
            "reflexive" => reflexive(case_of(features)),
            "clitic_reflexive" => clitic_reflexive(case_of(features)),
            // Milestones M5–M7 add their parts of speech here. An unknown `pos`
            // is a hard error rather than a skip, so a corpus row can never go
            // silently unchecked.
            other => panic!("no engine entry point for pos {other:?}"),
        };
        checked += 1;
        if &got != form {
            failures.push(format!(
                "  §{section} {lemma} {features}: expected {form:?}, got {got:?}"
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {checked} cells disagree with the specification:\n{}",
        failures.len(),
        failures.join("\n")
    );
    println!("{checked} cells conform");
}

/// Consonant stems keep -ti and take first-conjugation endings directly.
#[test]
fn consonant_infinitives() {
    use Number::*;
    use Person::*;
    for (lemma, stem) in [
        ("idti", "id"),
        ("sjesti", "sjed"),
        ("pasti", "pas"),
        ("mjesti", "mjet"),
        ("pljesti", "pljet"),
        ("klasti", "klad"),
        ("krasti", "krad"),
        ("njesti", "njes"),
        ("vjesti", "vjed"),
        ("vjezti", "vjez"),
        ("privjesti", "privjed"),
    ] {
        assert_eq!(infinitive(lemma), lemma);
        assert_eq!(verb(lemma, First, Singular), format!("{stem}u"));
        assert_eq!(verb(lemma, Second, Singular), format!("{stem}jesz"));
        assert_eq!(verb(lemma, Third, Plural), format!("{stem}ut"));
        assert_eq!(imperative(lemma, Second, Singular), format!("{stem}i"));
        assert_eq!(imperative(lemma, Third, Singular), format!("{stem}jet"));
    }
    assert_eq!(infinitive("idti"), "idti");
    assert_eq!(infinitive("prijdti"), ruthenian_core::fallback::UNREADABLE);
    assert_eq!(infinitive("priidti"), "priidti");
    assert_eq!(infinitive("mjetti"), ruthenian_core::fallback::UNREADABLE);
    assert_eq!(infinitive("vjedti"), ruthenian_core::fallback::UNREADABLE);
    assert_eq!(l_participle("idti", Gender::Masculine, Singular), "il");
    assert_eq!(l_participle("mjesti", Gender::Masculine, Singular), "mjel");
    assert_eq!(l_participle("vjesti", Gender::Feminine, Singular), "vjela");
    assert_eq!(l_participle("njesti", Gender::Feminine, Singular), "njesla");
    assert_eq!(present_active_participle("idti"), "iduszcz");
    assert_eq!(present_gerund("idti"), "idja");
    assert_eq!(present_passive_participle("njesti"), "njesjem");
    assert_eq!(past_passive_participle("vjesti"), "vjedjen");
    assert_eq!(past_passive_participle("njesti"), "njesjen");
    assert_eq!(infinitive("njestj"), "njesti");
    assert_eq!(infinitive("byti"), ruthenian_core::fallback::UNREADABLE);
}

/// A hidden v belongs only to the present stem.
#[test]
fn hidden_present_stems() {
    for (lemma, stem) in [("zzitj", "zziv"), ("plytj", "plyv")] {
        assert_eq!(
            verb(lemma, Person::First, Number::Singular),
            format!("{stem}u")
        );
        assert_eq!(
            imperative(lemma, Person::Second, Number::Singular),
            format!("{stem}i")
        );
        assert_eq!(present_active_participle(lemma), format!("{stem}uszcz"));
    }
    assert_eq!(past_active_participle("zzitj"), "zzivsz");
    assert_eq!(past_gerund("plytj"), "plyv");
}

/// A prefix commutes with conjugation, even on listed and monosyllabic roots.
#[test]
fn prefixed_roots() {
    for (prefix, root) in [
        ("na", "pitj"),
        ("roz", "bitj"),
        ("pjerje", "grjetj"),
        ("pri", "plytj"),
        ("pro", "zzitj"),
        ("pjerjeroz", "bitj"),
    ] {
        for (person, number, form) in ruthenian_core::verb_paradigm(root) {
            assert_eq!(
                verb(&format!("{prefix}{root}"), person, number),
                format!("{prefix}{form}")
            );
        }
    }
}

/// A prefix, one letter too, does not hide the root of an inherited verb.
#[test]
fn hidden_stems_under_every_prefix() {
    for (lemma, expected) in [
        ("zzitj", "zzivu"),
        ("ozzitj", "ozzivu"),
        ("vzzitj", "vzzivu"),
        ("oplytj", "oplyvu"),
        ("statj", "stanu"),
        ("vstatj", "vstanu"),
        ("pjerjestatj", "pjerjestanu"),
        ("sostatj", "sostanu"),
        ("obitj", "obiju"),
        ("solitj", "solju"),
        ("hvalitj", "hvalju"),
    ] {
        assert_eq!(
            verb(lemma, Person::First, Number::Singular),
            expected,
            "{lemma}"
        );
    }
}

/// Only class 2 replaces -ova; class 4 mutates the final labial.
#[test]
fn labial_mutation() {
    for (lemma, expected) in [
        ("lovitj", "lovlju"),
        ("vosstanovitj", "vosstanovlju"),
        ("njegodovatj", "njegoduju"),
        ("tjerjetj'", "tjeru"),
        ("plakatj'", "placzu"),
        ("dvigatj'", "dvizzu"),
    ] {
        assert_eq!(verb(lemma, Person::First, Number::Singular), expected);
    }
}

/// Past passive suffixes depend on the root and on whether a labial meets -jen.
#[test]
fn passive_stems() {
    for (lemma, expected) in [
        ("otkrytj", "otkryt"),
        ("prinjatj", "prinjat"),
        ("rozbitj", "rozbit"),
        ("ljubitj", "ljubljen"),
        ("vosstanovitj", "vosstanovljen"),
        ("objavitj", "objavljen"),
        ("propustitj", "propuszczen"),
        ("zamorozitj", "zamorozzen"),
        ("rozbuditj", "rozbudzzen"),
        ("kupitj", "kupljen"),
        ("kormitj", "kormljen"),
        ("vidjetj'", "vidjen"),
        ("poczitatj", "poczitan"),
    ] {
        assert_eq!(past_passive_participle(lemma), expected, "{lemma}");
    }
}

/// Velar infinitives keep -k/-g before -ti (pjekti, mogti, tjekti, bjerjegti, strigti),
/// so zero hidden-stem lookup is needed; positional 1st palatalization fires before front vowels.
#[test]
fn listed_consonants() {
    use Number::*;
    use Person::*;
    for (lemma, stem, front) in [
        ("mogti", "mog", "mozz"),
        ("pomogti", "pomog", "pomozz"),
        ("pjekti", "pjek", "pjecz"),
        ("tjekti", "tjek", "tjecz"),
        ("bjerjegti", "bjerjeg", "bjerjezz"),
        ("strigti", "strig", "strizz"),
    ] {
        assert_eq!(infinitive(lemma), lemma);
        assert_eq!(verb(lemma, First, Singular), format!("{stem}u"));
        assert_eq!(verb(lemma, Second, Singular), format!("{front}esz"));
        assert_eq!(verb(lemma, First, Dual), format!("{front}evje"));
        assert_eq!(verb(lemma, Third, Plural), format!("{stem}ut"));
        assert_eq!(imperative(lemma, Second, Singular), format!("{front}i"));
        assert_eq!(present_active_participle(lemma), format!("{stem}uszcz"));
        assert_eq!(present_passive_participle(lemma), format!("{front}em"));
        assert_eq!(past_passive_participle(lemma), format!("{front}en"));
    }
    assert_eq!(infinitive("notczj"), ruthenian_core::fallback::UNREADABLE);
    assert_eq!(infinitive("motczj"), ruthenian_core::fallback::UNREADABLE);
    assert_eq!(
        l_participle("pomogti", Gender::Masculine, Singular),
        "pomogl"
    );
    assert_eq!(l_participle("pjekti", Gender::Feminine, Singular), "pjekla");
    assert_eq!(
        l_participle("bjerjegti", Gender::Masculine, Singular),
        "bjerjegl"
    );
    // "Go" and "eat" are distinct in every cell.
    assert_eq!(infinitive("jesti"), "jesti");
    assert_eq!(verb("jesti", First, Singular), "jedu");
    assert_eq!(verb("jesti", Third, Singular), "jedjet");
    assert_eq!(l_participle("jesti", Gender::Masculine, Singular), "jel");
    assert_eq!(verb("idti", First, Singular), "idu");
    assert_eq!(verb("poidti", Third, Singular), "poidjet");
}

/// Pristavka stojit pjerjed cjeloj osnovoj `id-`, a nje pjerjed `j-`.
#[test]
fn prefixed_go() {
    use Number::Singular;
    use Person::{First, Third};
    for prefix in [
        "na", "pri", "po", "vo", "oto", "obo", "podo", "izo", "proizo", "vyna", "zna", "so",
        "vozo", "nizo",
    ] {
        let lemma = format!("{prefix}idti");
        assert_eq!(infinitive(&lemma), lemma);
        assert_eq!(verb(&lemma, First, Singular), format!("{prefix}idu"));
        assert_eq!(verb(&lemma, Third, Singular), format!("{prefix}idjet"));
        assert_eq!(
            l_participle(&lemma, Gender::Masculine, Singular),
            format!("{prefix}il")
        );
    }
}

/// `-jti` nje jest rusinskoje okonczanije.
#[test]
fn j_is_not_a_consonant_stem_before_ti() {
    use ruthenian_core::fallback::UNREADABLE;
    for lemma in ["najti", "prijti", "pojti", "dajti", "najtj"] {
        assert_eq!(infinitive(lemma), UNREADABLE, "{lemma}");
        assert_eq!(verb(lemma, Person::First, Number::Singular), UNREADABLE);
    }
}

/// Skrytyj soglasnyj stojit v oboju osnovu; `d` i `t` otpadajut pjerjed `l`.
#[test]
fn hidden_dental_is_a_lexical_input() {
    use Gender::Masculine;
    use Number::Singular;
    use Person::{First, Second};
    let fall = VerbLemma::Sti("pasti", Sti::D);
    assert_eq!(infinitive(fall), "pasti");
    assert_eq!(verb(fall, First, Singular), "padu");
    assert_eq!(imperative(fall, Second, Singular), "padi");
    assert_eq!(l_participle(fall, Masculine, Singular), "pal");
    assert_eq!(l_participle("pasti", Masculine, Singular), "pasl");
    assert_eq!(perfect(fall, First, Singular, Masculine), "jesm pal");
    assert_eq!(pluperfect(fall, First, Singular, Masculine), "jesm byl pal");
    assert_eq!(future(fall, First, Singular), "budu pasti");
    assert_eq!(conditional(fall, Masculine, Singular), "pal by");
    assert_eq!(present_active_participle(fall), "paduszcz");
    assert_eq!(present_passive_participle(fall), "padjem");
    assert_eq!(past_active_participle(fall), "padvsz");
    assert_eq!(past_passive_participle(fall), "padjen");
    assert_eq!(present_gerund(fall), "padja");
    assert_eq!(past_gerund(fall), "padv");
    assert_eq!(
        verb(VerbLemma::Sti("napasti", Sti::D), First, Singular),
        "napadu"
    );
    assert_eq!(
        verb(VerbLemma::Sti("vjesti", Sti::S), First, Singular),
        "vjesu"
    );
    assert_eq!(
        verb(VerbLemma::Sti("pasti", Sti::T), First, Singular),
        "patu"
    );
    for (lemma, c) in [("pasti", Sti::S), ("privjesti", Sti::D), ("mjesti", Sti::T)] {
        assert_eq!(
            ruthenian_core::verb_paradigm(VerbLemma::Sti(lemma, c)),
            ruthenian_core::verb_paradigm(lemma)
        );
    }
}

/// Jesli infinitiv njeljzja proczitatj, zamjena jest `?` dlja cjeloj formy.
#[test]
fn unreadable_compounds() {
    use ruthenian_core::fallback::UNREADABLE;
    let (p, n, g) = (Person::First, Number::Singular, Gender::Masculine);
    for invalid in [VerbLemma::Citation("najti"), VerbLemma::Sti("bytj", Sti::D)] {
        assert_eq!(perfect(invalid, p, n, g), UNREADABLE);
        assert_eq!(pluperfect(invalid, p, n, g), UNREADABLE);
        assert_eq!(conditional(invalid, g, n), UNREADABLE);
        assert_eq!(future(invalid, p, n), UNREADABLE);
    }
}
