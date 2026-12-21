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
        r.latin,
        fixed.fixed,
        fixed.edits
    );

    // Every Cyrillic projection must round-trip cleanly back to Latin through ruthenian-orthography.
    for (lat_tok, cyr_tok) in r.latin.split_whitespace().zip(r.cyrillic.split_whitespace()) {
        if lat_tok.chars().all(|c| c.is_ascii_alphabetic() || c == '\'') {
            let parsed_lat = Ruthenian::parse(lat_tok)
                .unwrap_or_else(|e| panic!("[{label}] invalid Ruthenian token {lat_tok:?}: {e:?}"));
            let round_cyr = to_cyrillic(&parsed_lat);
            assert_eq!(round_cyr.as_str(), cyr_tok, "[{label}] Cyrillic mismatch for {lat_tok:?}");
            let parsed_cyr = Cyrillic::parse(cyr_tok)
                .unwrap_or_else(|e| panic!("[{label}] invalid Cyrillic token {cyr_tok:?}: {e:?}"));
            assert_eq!(
                to_latin(&parsed_cyr).as_str(),
                lat_tok,
                "[{label}] Cyrillic -> Latin round-trip mismatch for {cyr_tok:?}"
            );
        }
    }
}

/// Combinatorial closure over all 30 typed §9.2 prepositions, numerals (1, 2, 3, 4, 5, 11, 21, 22),
/// definiteness, coordination (1+1 -> Dual, 3+ -> Plural), negative genitive, every TenseMood,
/// Wackernagel clitic combinations, and Plain vs Liturgical registers.
#[test]
fn law_ast_syntax_autofix_orthography_closure() {
    let all_preps = [
        Prep::Iz,
        Prep::Ot,
        Prep::Do,
        Prep::SFrom,
        Prep::U,
        Prep::Bjez,
        Prep::Dlja,
        Prep::Okolo,
        Prep::Protiv,
        Prep::Vmjesto,
        Prep::Kromje,
        Prep::Radi,
        Prep::K,
        Prep::PoAlong,
        Prep::Blagodarja,
        Prep::VInto,
        Prep::NaOnto,
        Prep::ZaInto,
        Prep::PodUnderInto,
        Prep::Czerjez,
        Prep::Pro,
        Prep::Skvozj,
        Prep::SWith,
        Prep::ZaBehind,
        Prep::PodUnder,
        Prep::Nad,
        Prep::Mjezzdu,
        Prep::Pjerjed,
        Prep::VIn,
        Prep::NaOn,
        Prep::O,
        Prep::Pri,
        Prep::PoAfter,
    ];

    let plain = RealizeConfig::default();
    let liturgical = RealizeConfig {
        register: Register::Liturgical,
        script: Script::Cyrillic,
        capitalize: true,
    };

    // 1. All 33 Prep variants with definite & indefinite NPs in Plain and Liturgical registers
    for &prep in &all_preps {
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
            c.args.push((Role::Location, Arg::Pp(Pp { prep, object: obj })));

            for (reg_name, cfg) in [("plain", &plain), ("liturgical", &liturgical)] {
                let r = realize_clause(&c, &DirectLexicon, cfg);
                assert_clean_and_idempotent(&format!("prep={prep:?} det={with_det} {reg_name}"), &r);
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
        assert_clean_and_idempotent("coord_dual", &realize_clause(&c_dual, &DirectLexicon, &plain));
        assert_clean_and_idempotent("coord_dual_lit", &realize_clause(&c_dual, &DirectLexicon, &liturgical));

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
        assert_clean_and_idempotent("coord_plural", &realize_clause(&c_pl, &DirectLexicon, &plain));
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
        ("clitic_order_and_2p", "on czitajet sja mi knigu", "on mi sja czitajet knigu"),
    ];

    for (name, mutated, expected) in cases {
        let report = check_sentence(mutated);
        assert!(
            !report.issues.is_empty(),
            "[{name}] planted error {mutated:?} was NOT caught by check_sentence"
        );
        let fix = fix_sentence(mutated);
        assert!(fix.changed, "[{name}] fix_sentence did not change {mutated:?}");
        assert_eq!(fix.fixed, expected, "[{name}] unexpected repair for {mutated:?}");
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
