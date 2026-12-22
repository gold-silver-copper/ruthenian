use std::collections::BTreeMap;

use ruthenian_core::{
    Animacy, Case, Gender, Number, Person, Sti, VerbLemma, adjective, bytj, clitic_pronoun,
    comparative, imperative, infinitive, l_participle, noun, past_active_participle,
    past_passive_participle, possessive, present_active_participle, present_passive_participle,
    pronoun, reflexive, short_adjective, superlative, that, this, verb,
};
use slovnik_ling::{Pos, analyze_form};

/// Every generated paradigm cell of representative nouns across all 3 declensions,
/// hard/soft stems, velar/hushing alternations, animate capitals, and marked `'` lemmas
/// must be recovered by `analyze_form` with the exact generating lemma and `(case, number)`.
#[test]
fn law_noun_paradigm_round_trip() {
    let lemmas = [
        // Declension I (hard, velar, soft, hushing, animate masculine marked)
        "zzena", "kniga", "ruka", "muha", "zjemlja", "dusza", "Sluga'",
        // Declension II masculine (hard, animate, velar, soft, hushing)
        "dom", "Drug", "bog", "konj", "nozz", "otjec",
        // Declension II neuter (hard, soft, hushing, -ije)
        "okno", "polje", "morje", "srdcje", "slovo",
        // Declension III (feminine marked `'`, hushing marked `'`, -ostj`)
        "kostj'", "notczj'", "myszj'", "radostj'",
    ];

    let mut failures = Vec::new();
    for &lemma in &lemmas {
        let known = BTreeMap::from([(lemma.to_string(), vec![Pos::Noun])]);
        for &number in &Number::ALL {
            for &case in &Case::ALL {
                let surface = noun(lemma, case, number);
                let analyses = analyze_form(&surface, Some(&known));
                let hit = analyses.iter().any(|a| {
                    a.pos == Pos::Noun
                        && a.lemma == lemma
                        && a.case == Some(case)
                        && a.number == Some(number)
                });
                if !hit {
                    failures.push(format!(
                        "noun({lemma:?}, {case:?}, {number:?}) = {surface:?} not recovered; got {:?}",
                        analyses
                            .iter()
                            .take(4)
                            .map(|a| (&a.lemma, a.pos, a.case, a.number, &a.form))
                            .collect::<Vec<_>>()
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "Noun inverse-morphology gaps ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Representative adjectives across hard, soft, velar, and hushing stems must round-trip
/// through `analyze_form` in long, short, comparative, and superlative forms.
#[test]
fn law_adjective_paradigm_round_trip() {
    let stems = ["dobr", "nov", "sinj", "vjelik", "suh", "horosz", "svjezz"];
    let mut failures = Vec::new();

    for &stem in &stems {
        let known = BTreeMap::from([(stem.to_string(), vec![Pos::Adjective])]);
        for &gender in &Gender::ALL {
            for &animacy in &Animacy::ALL {
                for &number in &Number::ALL {
                    for &case in &Case::ALL {
                        let long = adjective(stem, case, number, gender, animacy);
                        let analyses = analyze_form(&long, Some(&known));
                        let long_hit = analyses.iter().any(|a| {
                            a.pos == Pos::Adjective
                                && a.lemma == stem
                                && a.case == Some(case)
                                && a.number == Some(number)
                                && (number != Number::Singular || a.gender == Some(gender))
                        });
                        if !long_hit {
                            failures.push(format!(
                                "adjective({stem:?}, {case:?}, {number:?}, {gender:?}, {animacy:?}) = {long:?} not recovered"
                            ));
                        }

                        // Short forms in direct cases (Nominative/Accusative/Vocative)
                        if matches!(case, Case::Nominative | Case::Accusative | Case::Vocative) {
                            let short = short_adjective(stem, case, number, gender, animacy);
                            let s_analyses = analyze_form(&short, Some(&known));
                            let short_hit = s_analyses.iter().any(|a| {
                                a.pos == Pos::Adjective
                                    && a.lemma == stem
                                    && a.case == Some(case)
                                    && a.number == Some(number)
                            });
                            if !short_hit {
                                failures.push(format!(
                                    "short_adjective({stem:?}, {case:?}, {number:?}, {gender:?}, {animacy:?}) = {short:?} not recovered"
                                ));
                            }
                        }
                    }
                }
            }
        }

        // Comparative & superlative nominative singular forms
        let cmp = comparative(stem);
        let sup = superlative(stem);
        for (kind, derived) in [("comparative", cmp), ("superlative", sup)] {
            let form = adjective(
                &derived,
                Case::Nominative,
                Number::Singular,
                Gender::Masculine,
                Animacy::Inanimate,
            );
            let known_der = BTreeMap::from([(derived.clone(), vec![Pos::Adjective])]);
            let hit = analyze_form(&form, Some(&known_der)).iter().any(|a| {
                a.pos == Pos::Adjective
                    && a.lemma == derived
                    && a.case == Some(Case::Nominative)
                    && a.number == Some(Number::Singular)
            });
            if !hit {
                failures.push(format!("{kind}({stem:?}) -> {form:?} not recovered"));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Adjective inverse-morphology gaps ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Representative verbs across all 6 regular classes, hidden-stem verbs, irregular verbs,
/// and copula `bytj` must round-trip through `analyze_form` across infinitive, non-past,
/// l-participle, imperative, and participles.
#[test]
fn law_verb_paradigm_round_trip() {
    let regular_verbs = [
        "czitatj",  // class 1 (-atj)
        "njesti",   // consonant stem (-ti)
        "mogti",    // velar stem (-gti)
        "pjekti",   // velar stem (-kti)
        "risovatj", // class 2 (-ovatj)
        "dvinutj",  // class 3 (-nutj)
        "govoritj", // class 4 (-itj)
        "vidjetj",  // class 5 (-jetj)
        "pisatj'",  // class 6 marked (-atj')
        "idti",     // irregular
        "jesti",    // irregular
        "hotjetj",  // irregular
    ];

    let mut failures = Vec::new();
    for &lemma in &regular_verbs {
        let known = BTreeMap::from([(lemma.to_string(), vec![Pos::Verb])]);

        // Infinitive
        let inf = infinitive(lemma);
        if !analyze_form(&inf, Some(&known))
            .iter()
            .any(|a| a.pos == Pos::Verb && a.lemma == lemma && a.form == "infinitive")
        {
            failures.push(format!("infinitive({lemma:?}) = {inf:?} not recovered"));
        }

        // Non-past
        for &person in &Person::ALL {
            for &number in &Number::ALL {
                let surface = verb(lemma, person, number);
                let hit = analyze_form(&surface, Some(&known)).iter().any(|a| {
                    a.pos == Pos::Verb
                        && a.lemma == lemma
                        && a.person == Some(person)
                        && a.number == Some(number)
                });
                if !hit {
                    failures.push(format!(
                        "verb({lemma:?}, {person:?}, {number:?}) = {surface:?} not recovered"
                    ));
                }
            }
        }

        // L-participle
        for &gender in &Gender::ALL {
            for &number in &Number::ALL {
                let surface = l_participle(lemma, gender, number);
                let hit = analyze_form(&surface, Some(&known)).iter().any(|a| {
                    a.pos == Pos::Verb
                        && a.lemma == lemma
                        && a.form == "l_participle"
                        && a.number == Some(number)
                });
                if !hit {
                    failures.push(format!(
                        "l_participle({lemma:?}, {gender:?}, {number:?}) = {surface:?} not recovered"
                    ));
                }
            }
        }

        // Imperative (2nd all numbers, 1st dual/plural)
        for (person, number) in [
            (Person::Second, Number::Singular),
            (Person::Second, Number::Dual),
            (Person::Second, Number::Plural),
            (Person::First, Number::Dual),
            (Person::First, Number::Plural),
        ] {
            let surface = imperative(lemma, person, number);
            let hit = analyze_form(&surface, Some(&known)).iter().any(|a| {
                a.pos == Pos::Verb
                    && a.lemma == lemma
                    && a.form == "imperative"
                    && a.person == Some(person)
                    && a.number == Some(number)
            });
            if !hit {
                failures.push(format!(
                    "imperative({lemma:?}, {person:?}, {number:?}) = {surface:?} not recovered"
                ));
            }
        }

        // Active & passive participle stems (declined Nom.Sg.Masc)
        for (kind, stem) in [
            ("pres_act", present_active_participle(lemma)),
            ("past_act", past_active_participle(lemma)),
            ("pres_pass", present_passive_participle(lemma)),
            ("past_pass", past_passive_participle(lemma)),
        ] {
            if stem == "?" || stem.is_empty() {
                continue;
            }
            let form = adjective(
                &stem,
                Case::Nominative,
                Number::Singular,
                Gender::Masculine,
                Animacy::Inanimate,
            );
            let known_part = BTreeMap::from([(stem.clone(), vec![Pos::Adjective])]);
            if !analyze_form(&form, Some(&known_part))
                .iter()
                .any(|a| a.pos == Pos::Adjective && a.lemma == stem)
            {
                failures.push(format!("{kind}({lemma:?}) -> {form:?} not recovered"));
            }
        }
    }

    // Hidden-stem verbs (`zzitj`, `plytj`) and `-sti` hidden-consonant verbs (`pasti` D vs S, `vjesti` D)
    for lemma in ["zzitj", "plytj"] {
        let known = BTreeMap::from([(lemma.to_string(), vec![Pos::Verb])]);
        for &person in &Person::ALL {
            for &number in &Number::ALL {
                let surface = verb(lemma, person, number);
                let hit = analyze_form(&surface, Some(&known)).iter().any(|a| {
                    a.pos == Pos::Verb
                        && a.lemma == lemma
                        && a.person == Some(person)
                        && a.number == Some(number)
                });
                if !hit {
                    failures.push(format!(
                        "verb({lemma:?}, {person:?}, {number:?}) = {surface:?} not recovered"
                    ));
                }
            }
        }
    }
    for (lemma, sti) in [("pasti", Sti::D), ("pasti", Sti::S), ("vjesti", Sti::D)] {
        let known = BTreeMap::from([(lemma.to_string(), vec![Pos::Verb])]);
        for &person in &Person::ALL {
            for &number in &Number::ALL {
                let surface = verb(VerbLemma::Sti(lemma, sti), person, number);
                let hit = analyze_form(&surface, Some(&known)).iter().any(|a| {
                    a.pos == Pos::Verb
                        && a.lemma == lemma
                        && a.person == Some(person)
                        && a.number == Some(number)
                });
                if !hit {
                    failures.push(format!(
                        "verb(Sti({lemma:?}, {sti:?}), {person:?}, {number:?}) = {surface:?} not recovered"
                    ));
                }
            }
        }
    }

    // Copula `bytj`
    for &person in &Person::ALL {
        for &number in &Number::ALL {
            let surface = bytj(person, number);
            let hit = analyze_form(&surface, None).iter().any(|a| {
                a.pos == Pos::Verb
                    && a.lemma == "bytj"
                    && a.person == Some(person)
                    && a.number == Some(number)
            });
            if !hit {
                failures.push(format!(
                    "bytj({person:?}, {number:?}) = {surface:?} not recovered"
                ));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Verb inverse-morphology gaps ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Closed-class pronouns (personal, clitic, reflexive, demonstratives `sjej`/`tot`, possessives)
/// must round-trip cleanly through `analyze_form`.
#[test]
fn law_pronoun_paradigm_round_trip() {
    let mut failures = Vec::new();

    for &person in &Person::ALL {
        for &number in &Number::ALL {
            for &gender in &Gender::ALL {
                for &case in &Case::ALL {
                    let full = pronoun(person, number, gender, case);
                    if !analyze_form(&full, None).iter().any(|a| {
                        a.pos == Pos::Pronoun && a.case == Some(case) && a.number == Some(number)
                    }) {
                        failures.push(format!(
                            "pronoun({person:?}, {number:?}, {gender:?}, {case:?}) = {full:?} not recovered"
                        ));
                    }
                    if matches!(case, Case::Dative | Case::Accusative) {
                        let cl = clitic_pronoun(person, number, gender, case);
                        if !cl.is_empty()
                            && !analyze_form(&cl, None)
                                .iter()
                                .any(|a| a.pos == Pos::Pronoun && a.case == Some(case))
                        {
                            failures.push(format!(
                                "clitic_pronoun({person:?}, {number:?}, {gender:?}, {case:?}) = {cl:?} not recovered"
                            ));
                        }
                    }
                }
            }
        }
    }

    for &case in &Case::ALL {
        if case == Case::Nominative || case == Case::Vocative {
            continue;
        }
        let r = reflexive(case);
        if !analyze_form(&r, None)
            .iter()
            .any(|a| a.pos == Pos::Pronoun && a.case == Some(case))
        {
            failures.push(format!("reflexive({case:?}) = {r:?} not recovered"));
        }
        for &number in &Number::ALL {
            for &gender in &Gender::ALL {
                for (name, form) in [
                    ("this", this(case, number, gender, Animacy::Inanimate)),
                    ("that", that(case, number, gender, Animacy::Inanimate)),
                    (
                        "possessive",
                        possessive(
                            Person::First,
                            Number::Singular,
                            Gender::Masculine,
                            case,
                            number,
                            gender,
                            Animacy::Inanimate,
                        ),
                    ),
                ] {
                    if !analyze_form(&form, None).iter().any(|a| {
                        a.pos == Pos::Pronoun && a.case == Some(case) && a.number == Some(number)
                    }) {
                        failures.push(format!(
                            "{name}({case:?}, {number:?}, {gender:?}) = {form:?} not recovered"
                        ));
                    }
                }
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Pronoun inverse-morphology gaps ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn law_numeral_paradigm_and_ordinals() {
    use ruthenian_core::{numeral, ordinal};
    use ruthenian_orthography::Ruthenian;

    let nums = [
        0u64, 1, 2, 3, 4, 5, 6, 10, 11, 12, 19, 20, 21, 22, 40, 90, 100, 101, 200, 500, 1000, 1001,
        2000, 1_000_000,
    ];
    for &n in &nums {
        for &case in &Case::ALL {
            for &gender in &Gender::ALL {
                let form = numeral(n, case, gender, Animacy::Inanimate);
                assert!(
                    !form.is_empty() && form != "?",
                    "numeral({n}, {case:?}, {gender:?}) = {form:?}"
                );
                for word in form.split_whitespace() {
                    assert!(
                        Ruthenian::parse(word).is_ok(),
                        "numeral({n}, {case:?}, {gender:?}) invalid orthography token {word:?} in {form:?}"
                    );
                }
                if (1..=20).contains(&n) || matches!(n, 30 | 40 | 50 | 100 | 1000) {
                    let analyses = analyze_form(&form, None);
                    assert!(
                        analyses
                            .iter()
                            .any(|a| a.pos == Pos::Numeral && a.value == Some(n)),
                        "analyze_form failed to recover numeral {n} ({case:?}, {gender:?}) = {form:?}: {analyses:?}"
                    );
                }
            }
        }
        let ord = ordinal(n);
        assert!(!ord.is_empty() && ord != "?", "ordinal({n}) = {ord:?}");
        for word in ord.split_whitespace() {
            assert!(
                Ruthenian::parse(word).is_ok(),
                "ordinal({n}) invalid orthography token {word:?} in {ord:?}"
            );
        }
    }
}
