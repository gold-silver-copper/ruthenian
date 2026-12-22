use ruthenian_ast::*;
use ruthenian_orthography::{Cyrillic, Ruthenian, to_cyrillic, to_latin};
use slovnik_ling::Lexicon;

/// Slovarj iz slovov, kotoryje drjevo samo jest napisalo.
fn lexicon(r: &RealizedText) -> Lexicon {
    let mut out = Lexicon::new();
    for t in &r.tokens {
        out.entry(t.lemma.clone()).or_default().push(t.pos);
    }
    out
}

fn check_sentence(s: &str) -> slovnik_ling::SyntaxReport {
    slovnik_ling::check_sentence(s, &known())
}

fn fix_sentence(s: &str) -> slovnik_ling::SyntaxFixReport {
    slovnik_ling::fix_sentence(s, &known())
}

fn known() -> Lexicon {
    use slovnik_ling::Pos::{Adjective, Noun, Verb};
    [
        ("dom", Noun),
        ("kniga", Noun),
        ("dobr", Adjective),
        ("czitatj", Verb),
    ]
    .map(|(w, pos)| (w.to_owned(), vec![pos]))
    .into()
}

fn assert_clean_and_idempotent(label: &str, r: &RealizedText) {
    let words = lexicon(r);
    let report = slovnik_ling::check_sentence(&r.latin, &words);
    assert!(
        report.issues.is_empty(),
        "[{label}] check_sentence failed for {:?}: {:?}",
        r.latin,
        report.issues
    );
    let fixed = slovnik_ling::fix_sentence(&r.latin, &words);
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
                than: None,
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

    // 5. Possessive determiners, genitive modifiers, PP modifiers and the vocative
    let mut c_rich = Clause::new(Predicate::Verbal {
        verb: Lexeme::verb("vidjetj'"),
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
}

/// Prose-complete AST laws: phonological euphony, participial NP modifiers, aspectual future,
/// relative clauses (`izze` / `kotoryj`), subordinate clauses (`czto`/`da`/`ibo`/`jesli` + 2P clitics),
/// full closed-loop verification of every Hramatyka & Biblija verse.
#[test]
fn law_prose_primitives_and_reader_closure() {
    let plain = RealizeConfig::default();
    let liturgical = RealizeConfig {
        register: Register::Liturgical,
        script: Script::Cyrillic,
        capitalize: true,
    };

    // 1. Euphony laws (Plain + Liturgical OCS interaction: `k gorodu` -> `ko gradu`)
    assert_eq!(euphonic_preposition("v", "tmi", Register::Plain), "vo");
    assert_eq!(euphonic_preposition("v", "domi", Register::Plain), "v");
    assert_eq!(euphonic_preposition("o", "uspjesi", Register::Plain), "ob");
    assert_eq!(euphonic_preposition("o", "jem", Register::Plain), "o");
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
            verb: Lexeme::verb("vidjetj'"),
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
                than: None,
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
}
