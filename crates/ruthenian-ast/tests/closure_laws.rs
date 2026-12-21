use ruthenian_ast::*;
use ruthenian_orthography::{Cyrillic, Ruthenian, to_cyrillic, to_latin};
use slovnik_ling::{check_sentence, fix_sentence};

fn assert_clean_and_idempotent(label: &str, r: &RealizedText) {
    let report = check_sentence(&r.latin);
    assert!(
        report.issues.is_empty(),
        "[{label}] check_sentence failed for {:?}: {:?}",
        r.latin,
        report.issues
    );
    let fixed = fix_sentence(&r.latin);
    assert!(
        !fixed.changed,
        "[{label}] fix_sentence mutated valid AST output {:?} -> {:?} ({:?})",
        r.latin, fixed.fixed, fixed.edits
    );

    // Every Cyrillic projection must round-trip cleanly back to Latin through ruthenian-orthography.
    for (lat_tok, cyr_tok) in r
        .latin
        .split_whitespace()
        .zip(r.cyrillic.split_whitespace())
    {
        let lat_word = lat_tok.trim_end_matches([',', '.', ';', ':', '!', '?']);
        let cyr_word = cyr_tok.trim_end_matches([',', '.', ';', ':', '!', '?']);
        if !lat_word.is_empty()
            && lat_word
                .chars()
                .all(|c| c.is_ascii_alphabetic() || c == '\'')
        {
            let parsed_lat = Ruthenian::parse(lat_word).unwrap_or_else(|e| {
                panic!("[{label}] invalid Ruthenian token {lat_word:?}: {e:?}")
            });
            let round_cyr = to_cyrillic(&parsed_lat);
            assert_eq!(
                round_cyr.as_str(),
                cyr_word,
                "[{label}] Cyrillic mismatch for {lat_word:?}"
            );
            let parsed_cyr = Cyrillic::parse(cyr_word)
                .unwrap_or_else(|e| panic!("[{label}] invalid Cyrillic token {cyr_word:?}: {e:?}"));
            assert_eq!(
                to_latin(&parsed_cyr).as_str(),
                lat_word,
                "[{label}] Cyrillic -> Latin round-trip mismatch for {cyr_word:?}"
            );
        }
    }
}

/// Combinatorial closure over all 30 typed §9.2 prepositions, numerals (1, 2, 3, 4, 5, 11, 21, 22),
/// definiteness, coordination (1+1 -> Dual, 3+ -> Plural), negative genitive, every TenseMood,
/// Wackernagel clitic combinations, and Plain vs Liturgical registers.
#[test]
fn law_ast_syntax_autofix_orthography_closure() {
    let plain = RealizeConfig::default();
    let liturgical = RealizeConfig {
        register: Register::Liturgical,
        script: Script::Cyrillic,
        capitalize: true,
    };

    // 1. All 33 Prep variants with definite & indefinite NPs in Plain and Liturgical registers
    for &prep in Prep::ALL {
        for with_det in [false, true] {
            let mut obj = Np::noun(Lexeme::noun("dom")).with_adj(Lexeme::adj("nov"));
            if with_det {
                obj = obj.with_det(Det::That);
            }
            let mut c = Clause::new(Predicate::Verbal {
                verb: Lexeme::verb("czitatj"),
                tense: TenseMood::Present,
                voice: Voice::Active,
                reflexive: false,
            });
            c.subject = Some(Np::noun(Lexeme::noun("Drug")));
            c.args
                .push((Role::Location, Arg::Pp(Pp { prep, object: obj })));

            for (reg_name, cfg) in [("plain", &plain), ("liturgical", &liturgical)] {
                let r = realize_clause(&c, &DirectLexicon, cfg);
                assert_clean_and_idempotent(
                    &format!("prep={prep:?} det={with_det} {reg_name}"),
                    &r,
                );
            }
        }
    }

    // 2. Numerals (1, 2, 3, 4, 5, 11, 21, 22) as subjects with present copula
    for n in [1u64, 2, 3, 4, 5, 11, 21, 22] {
        let mut c = Clause::new(Predicate::Verbal {
            verb: Lexeme::verb("bytj"),
            tense: TenseMood::Present,
            voice: Voice::Active,
            reflexive: false,
        });
        c.subject = Some(Np::noun(Lexeme::noun("dom")).with_numeral(NumSpec::Words(n)));
        let r = realize_clause(&c, &DirectLexicon, &plain);
        assert_clean_and_idempotent(&format!("numeral={n}"), &r);
    }

    // 3. Coordinated subjects: 1+1 -> Dual, 3+ -> Plural
    {
        let mut c_dual = Clause::new(Predicate::Verbal {
            verb: Lexeme::verb("bytj"),
            tense: TenseMood::Present,
            voice: Voice::Active,
            reflexive: false,
        });
        c_dual.subject = Some(Np::noun(Lexeme::noun("dom")).and(Np::noun(Lexeme::noun("gorod"))));
        assert_clean_and_idempotent(
            "coord_dual",
            &realize_clause(&c_dual, &DirectLexicon, &plain),
        );
        assert_clean_and_idempotent(
            "coord_dual_lit",
            &realize_clause(&c_dual, &DirectLexicon, &liturgical),
        );

        let mut c_pl = Clause::new(Predicate::Verbal {
            verb: Lexeme::verb("bytj"),
            tense: TenseMood::Present,
            voice: Voice::Active,
            reflexive: false,
        });
        c_pl.subject = Some(
            Np::noun(Lexeme::noun("dom"))
                .and(Np::noun(Lexeme::noun("gorod")))
                .and(Np::noun(Lexeme::noun("kniga"))),
        );
        assert_clean_and_idempotent(
            "coord_plural",
            &realize_clause(&c_pl, &DirectLexicon, &plain),
        );
    }

    // 4. Every TenseMood + polarity + clitic combinations
    let tenses = [
        TenseMood::Present,
        TenseMood::Future,
        TenseMood::Perfect,
        TenseMood::Pluperfect,
        TenseMood::Conditional,
    ];
    for &tense in &tenses {
        for &polarity in &[Polarity::Affirmative, Polarity::Negative] {
            for &interrogative in &[false, true] {
                let mut c = Clause::new(Predicate::Verbal {
                    verb: Lexeme::verb("czitatj"),
                    tense,
                    voice: Voice::Active,
                    reflexive: false,
                });
                c.subject = Some(Np::noun(Lexeme::noun("Drug")).with_det(Det::This));
                c.polarity = polarity;
                c.interrogative = interrogative;
                c.args.push((
                    Role::IndirectObject,
                    Arg::CliticPron {
                        person: Person::First,
                        number: Number::Singular,
                        gender: Gender::Masculine,
                    },
                ));
                c.args.push((
                    Role::DirectObject,
                    Arg::Np(Np::noun(Lexeme::noun("kniga")).with_adj(Lexeme::adj("dobr"))),
                ));
                let r = realize_clause(&c, &DirectLexicon, &plain);
                assert_clean_and_idempotent(
                    &format!("tense={tense:?} pol={polarity:?} q={interrogative}"),
                    &r,
                );
            }
        }
    }
}

/// Negative controls: mutating valid AST outputs with grammatical errors must be caught by
/// `check_sentence` and repaired back to clean Ruthenian by `fix_sentence`.
#[test]
fn law_planted_error_negative_controls() {
    let cases = [
        ("government_ablative", "iz domogo", "iz doma"),
        ("definiteness_long", "ta dobra kniga", "ta dobraja kniga"),
        ("dual_verb_agreement", "dva doma jesut", "dva doma jestje"),
        (
            "clitic_order_and_2p",
            "on czitajet sja mi knigu",
            "on mi sja czitajet knigu",
        ),
        ("clitic_sja_initial", "sja on myjet", "on sja myjet"),
    ];

    for (name, mutated, expected) in cases {
        let report = check_sentence(mutated);
        assert!(
            !report.issues.is_empty(),
            "[{name}] planted error {mutated:?} was NOT caught by check_sentence"
        );
        let fix = fix_sentence(mutated);
        assert!(
            fix.changed,
            "[{name}] fix_sentence did not change {mutated:?}"
        );
        assert_eq!(
            fix.fixed, expected,
            "[{name}] unexpected repair for {mutated:?}"
        );
        assert!(
            fix.remaining_issues.is_empty(),
            "[{name}] repair {:?} still has issues: {:?}",
            fix.fixed,
            fix.remaining_issues
        );
        assert!(
            check_sentence(&fix.fixed).issues.is_empty(),
            "[{name}] repaired sentence {:?} fails check_sentence",
            fix.fixed
        );
    }
}

/// Meter optimization laws: optimality, monotonic sorting, cost agreement, token multiset
/// preservation, exact factorial count, and full syntactic validity of every candidate.
#[test]
fn law_meter_optimality_and_syntax_preservation() {
    let cfg = RealizeConfig::default();
    let mut clause = Clause::new(Predicate::Verbal {
        verb: Lexeme::verb("czitatj"),
        tense: TenseMood::Present,
        voice: Voice::Active,
        reflexive: false,
    });
    clause.subject = Some(Np::noun(Lexeme::noun("Drug")));
    clause.args.push((
        Role::IndirectObject,
        Arg::CliticPron {
            person: Person::First,
            number: Number::Singular,
            gender: Gender::Masculine,
        },
    ));
    clause.args.push((
        Role::DirectObject,
        Arg::Np(Np::noun(Lexeme::noun("kniga")).with_adj(Lexeme::adj("nov"))),
    ));
    clause.args.push((
        Role::Location,
        Arg::Pp(Pp {
            prep: Prep::VIn,
            object: Np::noun(Lexeme::noun("dom")),
        }),
    ));

    let base = realize_clause(&clause, &DirectLexicon, &cfg);
    let mut base_words: Vec<String> = base
        .latin
        .split_whitespace()
        .map(|w| w.to_ascii_lowercase())
        .collect();
    base_words.sort();

    let expected_perms = (1..=clause.slots().len().min(6)).product::<usize>();

    for foot in [
        Foot::Iamb,
        Foot::Trochee,
        Foot::Dactyl,
        Foot::Amphibrach,
        Foot::Anapest,
    ] {
        let spec = MeterSpec {
            foot,
            feet: 4,
            rhyme_tail: Some("omu".into()),
        };
        let res = optimize_meter(&clause, &DirectLexicon, &cfg, &spec);
        assert_eq!(res.permutations_evaluated, expected_perms);
        assert!(!res.candidates.is_empty());
        assert_eq!(res.best, res.candidates[0]);
        assert_eq!(res.best.cost, meter_cost(&res.best.realized, &spec));
        assert_eq!(
            res.best.scansion,
            scansion_marks(&scansion(&res.best.realized))
        );

        for pair in res.candidates.windows(2) {
            assert!(
                (pair[0].cost, &pair[0].realized.surface)
                    <= (pair[1].cost, &pair[1].realized.surface),
                "candidates not sorted for {foot:?}"
            );
        }

        for (i, cand) in res.candidates.iter().enumerate() {
            assert_eq!(cand.cost, meter_cost(&cand.realized, &spec));
            assert_clean_and_idempotent(&format!("meter_{foot:?}_cand_{i}"), &cand.realized);
            let mut words: Vec<String> = cand
                .realized
                .latin
                .split_whitespace()
                .map(|w| w.to_ascii_lowercase())
                .collect();
            words.sort();
            assert_eq!(
                words, base_words,
                "meter permutation changed token multiset for {foot:?} cand {i}"
            );
        }
    }
}

/// Optics / witness laws: completeness of empty query, monotone intersection of filters,
/// uniqueness of ast_path within a clause, and semantic invariance under clause reordering.
#[test]
fn law_optics_witness_invariants() {
    use std::collections::BTreeSet;
    let cfg = RealizeConfig::default();

    let mut c1 = Clause::new(Predicate::Verbal {
        verb: Lexeme::verb("czitatj"),
        tense: TenseMood::Perfect,
        voice: Voice::Active,
        reflexive: false,
    });
    c1.subject = Some(Np::noun(Lexeme::noun("Drug")).with_det(Det::This));
    c1.args.push((
        Role::DirectObject,
        Arg::Np(Np::noun(Lexeme::noun("kniga")).with_adj(Lexeme::adj("dobr"))),
    ));
    c1.args.push((
        Role::Location,
        Arg::Pp(Pp {
            prep: Prep::VIn,
            object: Np::noun(Lexeme::noun("dom")),
        }),
    ));

    let mut c2 = c1.clone();
    c2.order = ClauseOrder::Topicalized(Role::Location);

    let r1 = realize_clause(&c1, &DirectLexicon, &cfg);
    let r2 = realize_clause(&c2, &DirectLexicon, &cfg);

    let all1 = find_witnesses(std::slice::from_ref(&r1), &TokenQuery::default());
    assert_eq!(all1.len(), r1.tokens.len());

    // Unique ast_path per token within a clause.
    let paths1: BTreeSet<_> = all1.iter().map(|w| w.ast_path.as_str()).collect();
    assert_eq!(paths1.len(), all1.len(), "duplicate ast_path in {all1:?}");

    // Filter conjunction law: find(case & pos) == find(case) ∩ find(pos).
    let q_case = TokenQuery {
        case: Some(Case::Locative),
        ..Default::default()
    };
    let q_pos = TokenQuery {
        pos: Some(Pos::Noun),
        ..Default::default()
    };
    let q_both = TokenQuery {
        case: Some(Case::Locative),
        pos: Some(Pos::Noun),
        ..Default::default()
    };
    let w_case: BTreeSet<_> = find_witnesses(std::slice::from_ref(&r1), &q_case)
        .into_iter()
        .map(|w| w.ast_path)
        .collect();
    let w_pos: BTreeSet<_> = find_witnesses(std::slice::from_ref(&r1), &q_pos)
        .into_iter()
        .map(|w| w.ast_path)
        .collect();
    let w_both: BTreeSet<_> = find_witnesses(std::slice::from_ref(&r1), &q_both)
        .into_iter()
        .map(|w| w.ast_path)
        .collect();
    let expected_inter: BTreeSet<_> = w_case.intersection(&w_pos).cloned().collect();
    assert_eq!(w_both, expected_inter);
    assert!(!w_both.is_empty());

    // Clause reordering preserves the set of (ast_path, lemma, case, number, role) witnesses.
    let sig = |r: &RealizedText| -> BTreeSet<_> {
        find_witnesses(std::slice::from_ref(r), &TokenQuery::default())
            .into_iter()
            .map(|w| (w.ast_path, w.lemma, w.case, w.number, w.role))
            .collect()
    };
    assert_eq!(sig(&r1), sig(&r2));
}

/// Complex AST feature closure: passive voice, reflexives + clitics, copular predicates
/// (Adj/Np/Pp), imperatives, vocatives, genitive/PP NP modifiers, pronouns, possessives,
/// and multi-sentence documents.
#[test]
fn law_complex_clause_features_closure() {
    let plain = RealizeConfig::default();

    // 1. Passive voice across tenses
    for tense in [
        TenseMood::Present,
        TenseMood::Future,
        TenseMood::Perfect,
        TenseMood::Conditional,
    ] {
        let mut c = Clause::new(Predicate::Verbal {
            verb: Lexeme::verb("czitatj"),
            tense,
            voice: Voice::Passive,
            reflexive: false,
        });
        c.subject = Some(Np::noun(Lexeme::noun("kniga")).with_det(Det::This));
        let r = realize_clause(&c, &DirectLexicon, &plain);
        assert_clean_and_idempotent(&format!("passive_{tense:?}"), &r);
    }

    // 2. Reflexive verbal clauses with indirect-object clitic + negation + interrogative
    for polarity in [Polarity::Affirmative, Polarity::Negative] {
        for interrogative in [false, true] {
            let mut c = Clause::new(Predicate::Verbal {
                verb: Lexeme::verb("radovatj"),
                tense: TenseMood::Present,
                voice: Voice::Active,
                reflexive: true,
            });
            c.subject = Some(Np::noun(Lexeme::noun("Drug")));
            c.polarity = polarity;
            c.interrogative = interrogative;
            c.args.push((
                Role::IndirectObject,
                Arg::CliticPron {
                    person: Person::First,
                    number: Number::Singular,
                    gender: Gender::Masculine,
                },
            ));
            let r = realize_clause(&c, &DirectLexicon, &plain);
            assert_clean_and_idempotent(&format!("reflexive_{polarity:?}_q{interrogative}"), &r);
        }
    }

    // 3. Copular predicates (Adj, Np, Pp) across tenses
    let comps = [
        (
            "adj",
            CopulaComp::Adj(AdjMod {
                lemma: Lexeme::adj("dobr"),
                style: AdjStyle::Short,
            }),
        ),
        (
            "np",
            CopulaComp::Np(Np::noun(Lexeme::noun("Drug")).with_adj(Lexeme::adj("dobr"))),
        ),
        (
            "pp",
            CopulaComp::Pp(Pp {
                prep: Prep::VIn,
                object: Np::noun(Lexeme::noun("dom")),
            }),
        ),
    ];
    for (cname, comp) in comps {
        for tense in [
            TenseMood::Present,
            TenseMood::Future,
            TenseMood::Perfect,
            TenseMood::Conditional,
        ] {
            let mut c = Clause::new(Predicate::Copular {
                tense,
                complement: comp.clone(),
            });
            c.subject = Some(Np::noun(Lexeme::noun("Brat")));
            let r = realize_clause(&c, &DirectLexicon, &plain);
            assert_clean_and_idempotent(&format!("copular_{cname}_{tense:?}"), &r);
        }
    }

    // 4. Imperatives (singular, dual, plural; affirmative & negative)
    for num in [Number::Singular, Number::Dual, Number::Plural] {
        for polarity in [Polarity::Affirmative, Polarity::Negative] {
            let mut c = Clause::new(Predicate::Verbal {
                verb: Lexeme::verb("czitatj"),
                tense: TenseMood::Imperative,
                voice: Voice::Active,
                reflexive: false,
            });
            c.subject = Some(Np::new(Head::Pronoun {
                kind: PronKind::Personal(Person::Second),
                number: num,
                gender: Gender::Masculine,
            }));
            c.polarity = polarity;
            c.args
                .push((Role::DirectObject, Arg::Np(Np::noun(Lexeme::noun("kniga")))));
            let r = realize_clause(&c, &DirectLexicon, &plain);
            assert_clean_and_idempotent(&format!("imperative_{num:?}_{polarity:?}"), &r);
        }
    }

    // 5. Possessive determiners, genitive modifiers, PP modifiers, vocative, and Document
    let mut c_rich = Clause::new(Predicate::Verbal {
        verb: Lexeme::verb("vidjetj"),
        tense: TenseMood::Present,
        voice: Voice::Active,
        reflexive: false,
    });
    c_rich.vocative = Some(Np::noun(Lexeme::noun("Drug")));
    c_rich.subject = Some(
        Np::noun(Lexeme::noun("Brat"))
            .with_det(Det::Possessive {
                person: Person::First,
                poss_number: Number::Singular,
                poss_gender: Gender::Masculine,
            })
            .with_genitive(Np::noun(Lexeme::noun("gorod"))),
    );
    c_rich.args.push((
        Role::DirectObject,
        Arg::Np(
            Np::noun(Lexeme::noun("dom"))
                .with_det(Det::ReflexivePossessive)
                .with_pp(Pp {
                    prep: Prep::NaOn,
                    object: Np::noun(Lexeme::noun("gora")),
                }),
        ),
    ));
    let r_rich = realize_clause(&c_rich, &DirectLexicon, &plain);
    assert_clean_and_idempotent("rich_poss_gen_pp_voc", &r_rich);

    let doc = Document {
        sentences: vec![
            Sentence {
                clauses: vec![c_rich],
                punctuation: Punctuation::Exclamation,
            },
            Sentence {
                clauses: vec![Clause::new(Predicate::Copular {
                    tense: TenseMood::Present,
                    complement: CopulaComp::Adj(AdjMod {
                        lemma: Lexeme::adj("nov"),
                        style: AdjStyle::Short,
                    }),
                })],
                punctuation: Punctuation::Period,
            },
        ],
    };
    let rendered = realize_document(&doc, &DirectLexicon, &plain);
    assert!(rendered.latin.contains('!'));
    assert!(rendered.latin.ends_with('.'));
    assert!(!rendered.tokens.is_empty());
}

/// Prose-complete AST laws: phonological euphony, participial NP modifiers, aspectual future,
/// relative clauses (`izze` / `kotoryj`), subordinate clauses (`czto`/`da`/`ibo`/`jesli` + 2P clitics),
/// stanza meter/rhyme optimization, and full closed-loop verification of every Hramatyka & Biblija verse.
#[test]
fn law_prose_primitives_stanza_and_reader_closure() {
    let plain = RealizeConfig::default();
    let liturgical = RealizeConfig {
        register: Register::Liturgical,
        script: Script::Cyrillic,
        capitalize: true,
    };

    // 1. Euphony laws (Plain + Liturgical OCS interaction: `k gorodu` -> `ko gradu`)
    assert_eq!(euphonic_preposition("v", "tmi", Register::Plain), "vo");
    assert_eq!(euphonic_preposition("v", "domi", Register::Plain), "v");
    assert_eq!(euphonic_preposition("s", "mnoj", Register::Plain), "so");
    assert_eq!(euphonic_preposition("s", "slovom", Register::Plain), "so");
    assert_eq!(euphonic_preposition("k", "gorodu", Register::Plain), "k");
    assert_eq!(
        euphonic_preposition("k", "gradu", Register::Liturgical),
        "ko"
    );
    assert_eq!(euphonic_preposition("iz", "vsjeh", Register::Plain), "izo");
    assert_eq!(
        euphonic_preposition("czerjez", "slovo", Register::Liturgical),
        "czrjez"
    );
    assert_eq!(
        euphonic_preposition("pjerjed", "Bogom", Register::Liturgical),
        "prjed"
    );

    // 2. Participial NP modifiers across all 4 ParticipleKind variants
    for kind in [
        ParticipleKind::PresentActive,
        ParticipleKind::PastActive,
        ParticipleKind::PresentPassive,
        ParticipleKind::PastPassive,
    ] {
        let mut c = Clause::new(Predicate::Verbal {
            verb: Lexeme::verb("vidjetj"),
            tense: TenseMood::Present,
            voice: Voice::Active,
            reflexive: false,
        });
        c.subject = Some(
            Np::noun(Lexeme::noun("Drug"))
                .with_det(Det::That)
                .with_participle(Lexeme::verb("czitatj"), kind),
        );
        c.args
            .push((Role::DirectObject, Arg::Np(Np::noun(Lexeme::noun("kniga")))));
        let r = realize_clause(&c, &DirectLexicon, &plain);
        assert_clean_and_idempotent(&format!("participle_{kind:?}"), &r);
    }

    // 3. Aspect-aware future: Perfective (synthetic) vs Imperfective (analytic `budjet`)
    let make_fut = |aspect| {
        let mut c = Clause::new(Predicate::Verbal {
            verb: Lexeme::verb("czitatj").with_aspect(aspect),
            tense: TenseMood::Future,
            voice: Voice::Active,
            reflexive: false,
        });
        c.subject = Some(Np::noun(Lexeme::noun("Drug")));
        realize_clause(&c, &DirectLexicon, &plain)
    };
    let r_impf = make_fut(Aspect::Imperfective);
    let r_perf = make_fut(Aspect::Perfective);
    assert!(r_impf.latin.contains("budjet czitatj"), "{}", r_impf.latin);
    assert!(!r_perf.latin.contains("budjet"), "{}", r_perf.latin);
    assert_clean_and_idempotent("future_impf", &r_impf);
    assert_clean_and_idempotent("future_perf", &r_perf);

    // 4. Relative clauses (`izze` & `kotoryj`) + subordinate clauses with Wackernagel clitic `by`
    for pron in [RelPron::Izze, RelPron::Kotoryj] {
        let mut rel_body = Clause::new(Predicate::Verbal {
            verb: Lexeme::verb("czitatj"),
            tense: TenseMood::Present,
            voice: Voice::Active,
            reflexive: false,
        });
        rel_body
            .args
            .push((Role::DirectObject, Arg::Np(Np::noun(Lexeme::noun("kniga")))));
        let mut c = Clause::new(Predicate::Copular {
            tense: TenseMood::Present,
            complement: CopulaComp::Adj(AdjMod {
                lemma: Lexeme::adj("dobr"),
                style: AdjStyle::Short,
            }),
        });
        c.subject = Some(Np::noun(Lexeme::noun("Drug")).with_relative(RelClause {
            pron,
            role: Role::Subject,
            prep: None,
            clause: Box::new(rel_body),
        }));
        let r = realize_clause(&c, &DirectLexicon, &plain);
        assert!(r.latin.contains(", "), "missing comma in {}", r.latin);
        assert_clean_and_idempotent(&format!("rel_{pron:?}"), &r);
    }

    // Subordinator as 2P host (`Jesli by drug czital`)
    let mut cond_sub = Clause::new(Predicate::Verbal {
        verb: Lexeme::verb("czitatj"),
        tense: TenseMood::Conditional,
        voice: Voice::Active,
        reflexive: false,
    })
    .with_subordinator(SubConj::Jesli);
    cond_sub.subject = Some(Np::noun(Lexeme::noun("Drug")));
    let r_cond = realize_clause(&cond_sub, &DirectLexicon, &plain);
    assert!(r_cond.latin.starts_with("Jesli by "), "{}", r_cond.latin);
    assert_clean_and_idempotent("sub_cond_2p", &r_cond);

    // 5. All ReaderWorks (Hramatyka Quine + Bytije 1 + Psalom 22 + Ioann 1) in Plain & Liturgical
    for (reg_name, cfg) in [("plain", &plain), ("liturgical", &liturgical)] {
        let works = build_reader_works(cfg);
        assert_eq!(works.len(), 4);
        for work in &works {
            assert!(!work.verses.is_empty(), "empty work {}", work.id);
            for verse in &work.verses {
                assert_clean_and_idempotent(
                    &format!("{}/{}/{reg_name}", work.id, verse.ref_label),
                    &verse.realized,
                );
            }
            if work.id == "hramatyka_quine" {
                assert!(!work.rules.is_empty());
                for rule in &work.rules {
                    assert!(
                        !rule.witnesses.is_empty(),
                        "[{reg_name}] Quine rule {} found 0 self-citing witnesses",
                        rule.id
                    );
                }
            }
        }
    }

    // 6. Stanza meter & rhyme optimizer across all RhymeScheme variants
    let genesis_clauses: Vec<Clause<Lexeme>> = build_reader_works(&plain)
        .into_iter()
        .find(|w| w.id == "biblija_in_1")
        .unwrap()
        .verses
        .into_iter()
        .map(|v| v.clause)
        .collect();
    for rhyme in [
        RhymeScheme::None,
        RhymeScheme::Couplet,
        RhymeScheme::Alternate,
        RhymeScheme::Enclosed,
    ] {
        let spec = StanzaSpec {
            foot: Foot::Iamb,
            feet: 4,
            rhyme,
            rhyme_len: 2,
        };
        let res = optimize_stanza(&genesis_clauses, &DirectLexicon, &plain, &spec);
        assert_eq!(res.lines.len(), genesis_clauses.len());
        for (i, line) in res.lines.iter().enumerate() {
            assert_clean_and_idempotent(&format!("stanza_{rhyme:?}_line_{i}"), &line.realized);
        }
    }
}

/// Paninian Kornjeslov laws: all 8 axes and >=60 diagnostic roots derive non-empty legal
/// Ruthenian words, exact Cyrillic round-trips, inflections, derivatives, and counterfactual
/// ablation produces verified alternate roots and derivative trees.
#[test]
fn law_kornjeslov_diagnostic_basis_and_ablation() {
    use std::collections::BTreeSet;
    let ks = build_kornjeslov_showcase();
    assert_eq!(ks.axes.len(), 8);
    assert!(ks.entries.len() >= 60);

    let axis_ids: BTreeSet<&str> = ks.axes.iter().map(|a| a.id.as_str()).collect();
    let mut seen_ids = BTreeSet::new();
    for entry in &ks.entries {
        assert!(seen_ids.insert(entry.id.as_str()), "duplicate root id {}", entry.id);
        assert!(axis_ids.contains(entry.axis.as_str()), "unknown axis {}", entry.axis);
        assert!(!entry.ruthenian.is_empty(), "empty output for {}", entry.id);
        let bare = entry.ruthenian.trim_end_matches('\'');
        let parsed = Ruthenian::parse(bare)
            .unwrap_or_else(|e| panic!("invalid Ruthenian {} ({}): {e:?}", entry.id, entry.ruthenian));
        assert_eq!(to_cyrillic(&parsed).as_str(), entry.cyrillic.as_str());
        assert!(!entry.inflections.is_empty(), "no inflections for {}", entry.id);
        assert!(!entry.derivatives.is_empty(), "no derivatives for {}", entry.id);
        for d in &entry.derivatives {
            let db = d.word.trim_end_matches('\'');
            assert!(
                Ruthenian::parse(db).is_ok(),
                "invalid derivative {} for {}",
                d.word,
                entry.id
            );
        }
    }

    // Verify Option A yat (*ě -> je), velar -kti/-gti, Sanskrit darma/Deva', and real Wiktionary uk вовк.
    let by_id = |id: &str| ks.entries.iter().find(|e| e.id == id).unwrap();
    assert_eq!(by_id("yat_lis").ruthenian, "ljes");
    assert_eq!(by_id("yat_svit").ruthenian, "svjet");
    assert_eq!(by_id("yat_vira").ruthenian, "vjera");
    assert_eq!(by_id("yat_rika").ruthenian, "rjeka");
    assert_eq!(by_id("yat_snig").ruthenian, "snjeg");
    assert_eq!(by_id("nj_cvit").ruthenian, "cvjet");
    assert_eq!(by_id("add_pjeczj").ruthenian, "pjekti");
    assert_eq!(by_id("morph_moczj").ruthenian, "mogti");
    assert_eq!(by_id("sa_dharma").ruthenian, "darma");
    assert_eq!(by_id("sa_deva").ruthenian, "Deva'");
    assert!(
        by_id("nj_volk")
            .sisters
            .iter()
            .any(|s| s.lang == "uk" && s.form == "вовк"),
        "expected attested Wiktionary uk вовк"
    );

    // Counterfactual ablation: skipping `yat_to_je` on `*lěsъ` previews Ukrainian `lis` (not `ljes`),
    // and skipping `yat_to_je` on `*svěťa` previews `svitcza` (with zero override in baseline).
    let ljes = ablate_kornjeslov_root("yat_lis", &["yat_to_je".into()]).unwrap();
    assert_eq!(ljes.baseline, "ljes");
    assert_eq!(ljes.ablated, "lis");
    assert!(ljes.changed);
    assert!(!ljes.derivatives.is_empty());

    let sv = ablate_kornjeslov_root("yat_svjetcza", &["yat_to_je".into()]).unwrap();
    assert_eq!(sv.baseline, "svjetcza");
    assert_eq!(sv.ablated, "svitcza");
    assert!(sv.changed);

    // Non-PSL loan root is not ablatable via PSL ablation.
    assert!(ablate_kornjeslov_root("cls_natio", &[]).is_none());
}
