//! The structural guards this crate declares; see `README.md`.
//!
//! Law 8: **every guard has a verified failure witness.** Each names the minimal
//! mutation that must make it fail, and each was verified by applying that
//! mutation, observing the failure, and reverting. A guard that survives its own
//! witness is stale and must be fixed or deleted, not left in place looking
//! reassuring.
//!
//! `conformance.rs` holds the first guard — the engine against the corpus — and
//! is separate only because it is the one that runs the whole engine.

use ruthenian_core::fallback::{ABSENT, UNREADABLE, is_unreadable};
use ruthenian_core::{
    Adjective, Animacy, Case, Gender, Noun, Number, Person, adjective, bytj, clitic_pronoun,
    clitic_reflexive, comparative, future_auxiliary, imperative, infinitive, l_participle, noun,
    numeral, ordinal, past_active_participle, past_gerund, past_passive_participle, possessive,
    present_active_participle, present_gerund, present_passive_participle, pronominal, pronoun,
    pronoun_paradigm, reflexive, reflexive_possessive, relative, short_adjective, short_possessive,
    short_reflexive_possessive, superlative, that, this, verb, verb_paradigm, what, what_kind,
    which, who, whose,
};

mod support;
use support::{corpus, corpus_header, crate_dir};

/// Every `.rs` file under `src/`, as (path, text).
fn sources() -> Vec<(String, String)> {
    let dir = crate_dir().join("src");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("src/ exists") {
        let path = entry.expect("readable entry").path();
        if path.extension().is_some_and(|e| e == "rs") {
            let name = path
                .file_name()
                .expect("a file name")
                .to_string_lossy()
                .to_string();
            out.push((name, std::fs::read_to_string(&path).expect("readable")));
        }
    }
    assert!(out.len() >= 5, "expected the whole module set, got {out:?}");
    out
}

// --------------------------------------------------------------------------
// 3. corpus_row_count
//    Witness: delete a row from paradigms.tsv.
// --------------------------------------------------------------------------
/// The corpus has as many rows as it says. A refactor cannot quietly drop cells.
#[test]
fn corpus_row_count() {
    let recorded: usize = corpus_header("rows").parse().expect("a row count");
    assert_eq!(recorded, corpus().len(), "corpus row count drifted");
    // Spelled out as a sum so that adding a paradigm is a deliberate edit here
    // rather than a number that moves on its own.
    //
    // Counted by part of speech, so a paradigm cannot be added or lost without
    // a deliberate edit here. §3/§12.3: 13 nouns × 24. §4: 48 long + 42 short (the
    // long has no vocative, so six fewer). §5: 88 personal, 14 clitics, 6 + 2
    // reflexive, 44 possessive, 23 pronominal, 7 `tot`, 7 + 7 + 36 interrogative, 12 relative.
    // §6: 63 cardinals, 15 ordinals. §7: 23 non-past, 9 for the copula, 9 future, 6 imperative, 9 `l`-participle, 1 infinitive, and 8
    // derivations from §7.12, plus 7 periphrastic cells.
    let want = 13 * 24 // §3 & §12.3
        + 48 + 42 // §4
        + 88 + 14 + 6 + 2 + 44 + 23 + 7 + 7 + 7 + 36 + 12 // §5
        + 63 + 15 // §6
        + 23 + 9 + 9 + 6 + 9 + 1 + 8 + 7; // §7
    assert_eq!(recorded, want, "the corpus lost or gained a paradigm");
    let nouns = corpus().iter().filter(|r| r.pos == "noun").count();
    assert_eq!(nouns % 24, 0, "a nominal paradigm is 8 cases × 3 numbers");
}

// --------------------------------------------------------------------------
// 4. no_option_no_result
//    Witness: change any public signature to return Option<String>.
// --------------------------------------------------------------------------
/// The public API returns forms, never absence.
///
/// Law 4 is what makes the crate usable without an `unwrap` at every call site,
/// and it is only true if nothing leaks an `Option`. Internal code may use them
/// freely — `Nominal::read` does — which is why this looks at `pub fn` alone and
/// not at `pub(crate) fn`.
#[test]
fn no_option_no_result() {
    let mut offenders = Vec::new();
    for (name, text) in sources() {
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if !line.starts_with("pub fn") {
                continue;
            }
            if line.contains("Option<") || line.contains("Result<") {
                offenders.push(format!("{name}:{}: {line}", n + 1));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "the public API must be total (law 4):\n{}",
        offenders.join("\n")
    );
}

// --------------------------------------------------------------------------
// 5. every_fallback_exercised
//    Witness: add a fallback to src/fallback.rs without a test below.
// --------------------------------------------------------------------------
/// Every declared substitute is actually reachable and actually tested.
///
/// A fallback that nothing exercises is a claim, not a behaviour. Adding one
/// means adding a case here, which is the point: a substitute cannot enter the
/// crate quietly.
#[test]
fn every_fallback_exercised() {
    // §7.9: no regular present stem for the copula, and no passive.
    for derive in [
        present_active_participle,
        present_passive_participle,
        present_gerund,
        past_passive_participle,
    ] {
        assert_eq!(derive("Bytj"), ABSENT);
        assert_eq!(derive(""), UNREADABLE);
    }
    assert!(!is_unreadable(ABSENT));
    assert_eq!(past_active_participle("bytj"), "byvsz");

    // Unreadable citation forms.
    for bad in ["", "'", "''", "дом", "quiz", "a", "!"] {
        let got = noun(bad, Case::Nominative, Number::Singular);
        assert!(
            is_unreadable(&got),
            "an unreadable lemma {bad:?} must return the declared substitute, got {got:?}"
        );
    }
    // It is not a plausible Ruthenian word, so it cannot collide with a form.
    assert!(!UNREADABLE.chars().all(|c| c.is_ascii_alphabetic()));

    // §5.2 gives the reflexive no nominative: the citation form stands in.
    assert_eq!(reflexive(Case::Nominative), "sjebja");
    assert_eq!(reflexive(Case::Nominative), reflexive(Case::Accusative));

    // §5.1 has no vocative row: the nominative is used.
    for person in Person::ALL {
        for number in Number::ALL {
            for gender in Gender::ALL {
                assert_eq!(
                    pronoun(person, number, gender, Case::Vocative),
                    pronoun(person, number, gender, Case::Nominative),
                );
            }
        }
    }

    // §5.1a gives clitics for the accusative and dative, singular and plural.
    // Everywhere else the full form stands in — including the whole dual.
    for person in Person::ALL {
        for gender in Gender::ALL {
            for case in [Case::Genitive, Case::Instrumental, Case::Locative] {
                let full = pronoun(person, Number::Singular, gender, case);
                assert_eq!(clitic_pronoun(person, Number::Singular, gender, case), full);
            }
            for case in Case::ALL {
                let full = pronoun(person, Number::Dual, gender, case);
                assert_eq!(clitic_pronoun(person, Number::Dual, gender, case), full);
            }
        }
    }
    // §7.10 builds the third person and the first singular with a particle, so
    // the imperative there is the present indicative the particle attaches to.
    for w in ["czitatj", "govoritj"] {
        for number in Number::ALL {
            assert_eq!(
                imperative(w, Person::Third, number),
                verb(w, Person::Third, number),
            );
        }
        assert_eq!(
            imperative(w, Person::First, Number::Singular),
            verb(w, Person::First, Number::Singular),
        );
    }

    // §5.2's clitic reflexive is `sja` and `si` and nothing else.
    assert_eq!(clitic_reflexive(Case::Genitive), reflexive(Case::Genitive));

    // Each fallback named in src/fallback.rs's table must appear above. The
    // count is asserted so that documenting a new one without testing it fails.
    let text = std::fs::read_to_string(crate_dir().join("src/fallback.rs")).expect("readable");
    // Rows of the totality table, less its header. The separator row begins
    // `//! |---` and so is not counted.
    let declared = text
        .lines()
        .filter(|l| l.starts_with("//! | "))
        .count()
        .saturating_sub(1);
    assert_eq!(
        declared, 7,
        "src/fallback.rs declares {declared} fallbacks; update this guard and the table together."
    );
}

// --------------------------------------------------------------------------
// 6. paradigm_is_form
//    Witness: give paradigm() its own ending table instead of calling form().
// --------------------------------------------------------------------------
/// `paradigm()` and `form()` are one generation path (law 2).
/// Witness: give the third person `jego` in the ablative.
#[test]
fn a_person_has_one_accusative_and_ablative_apart_from_the_genitive() {
    let him = |person, case| pronoun(person, Number::Singular, Gender::Masculine, case);
    let rows = Person::ALL.map(|person| {
        [Case::Accusative, Case::Ablative, Case::Genitive].map(|case| him(person, case))
    });
    let others =
        [who, reflexive].map(|word| [Case::Accusative, Case::Ablative, Case::Genitive].map(word));
    for [accusative, ablative, genitive] in rows.into_iter().chain(others) {
        assert_eq!(accusative, ablative);
        assert_ne!(ablative, genitive);
        assert!(
            ablative.ends_with('a') && genitive.ends_with("go"),
            "{genitive}"
        );
    }
}

#[test]
fn paradigm_is_form() {
    for lemma in [
        "dom",
        "Konj",
        "Drug",
        "okno",
        "polje",
        "czudoviszcze",
        "taksi",
        "zzena",
        "nacija",
        "notczj'",
    ] {
        let n = Noun::new(lemma);
        let table = n.paradigm();
        assert_eq!(table.len(), 24, "{lemma}: 8 cases × 3 numbers");
        for (case, number, form) in table {
            assert_eq!(
                form,
                n.form(case, number),
                "{lemma} {case:?}.{number:?}: paradigm() disagrees with form()"
            );
            assert_eq!(form, noun(lemma, case, number), "{lemma}: and with noun()");
        }
    }

    // Every verb's table.
    for w in ["czitatj", "pisatj'", "govoritj", "vidjetj'"] {
        let table = verb_paradigm(w);
        assert_eq!(table.len(), 9, "{w}: 3 persons × 3 numbers");
        for (person, number, form) in table {
            assert_eq!(form, verb(w, person, number));
        }
    }

    // And every personal pronoun's table.
    for person in Person::ALL {
        for number in Number::ALL {
            for gender in Gender::ALL {
                let table = pronoun_paradigm(person, number, gender);
                assert_eq!(table.len(), 8, "eight cases");
                for (case, form) in table {
                    assert_eq!(form, pronoun(person, number, gender, case));
                }
            }
        }
    }

    // The same law for both adjective declensions.
    for stem in ["dobr", "dorog", "russk"] {
        let a = Adjective::new(stem);
        for animacy in Animacy::ALL {
            for (long, short) in [(a.long_paradigm(animacy), a.short_paradigm(animacy))] {
                assert_eq!(long.len(), 72, "{stem}: 8 cases × 3 numbers × 3 genders");
                assert_eq!(short.len(), 72);
                for (case, number, gender, form) in long {
                    assert_eq!(form, a.long(case, number, gender, animacy));
                    assert_eq!(form, adjective(stem, case, number, gender, animacy));
                }
                for (case, number, gender, form) in short {
                    assert_eq!(form, a.short(case, number, gender, animacy));
                    assert_eq!(form, short_adjective(stem, case, number, gender, animacy));
                }
            }
        }
    }
}

// --------------------------------------------------------------------------
// 7. totality_no_panic
//    Witness: remove a guard clause in Nominal::read, or unwrap in noun().
// --------------------------------------------------------------------------
/// No input panics, for any combination the types permit.
///
/// This is the guard that finds real bugs, because it is the only one that does
/// not know what the answer should be — only that there must be one.
#[test]
fn paradigm_totality() {
    // The DSL's ending tables mark unreachable cells with `-`, which is a
    // claim: "case resolution never sends a query here." This walks every
    // grammatical combination on lemmas covering all four sets, both
    // hardnesses and both animacies, and fails if any resolves onto a missing
    // cell — the only way `noun` can emit UNREADABLE on a readable lemma.
    let lemmas = [
        "dom",
        "Drug",
        "otjec",
        "Konj",
        "nozz",
        "nozzj", // II masculine
        "okno",
        "polje",
        "czudoviszcze",
        "Czudoviszcze",
        "taksi",
        "kenguru",
        "Kjenguru",
        "kafe", // II neuter
        "zzena",
        "kniga",
        "zjemlja",
        "nacija",
        "vrjemjeno",
        "imjeno",
        "Sluga'", // I
        "notczj'",
        "kostj'",
        "Myszj'", // III — the last animate, on a hushing stem
    ];
    for lemma in lemmas {
        for case in Case::ALL {
            for number in Number::ALL {
                let form = ruthenian_core::noun(lemma, case, number);
                assert!(
                    !is_unreadable(&form),
                    "{lemma} resolved {case:?} {number:?} onto a `-` cell"
                );
            }
        }
    }

    // The long adjective's table and the verb tables make the same claim.
    let dobr = Adjective::new("dobr");
    for case in Case::ALL {
        for number in Number::ALL {
            for gender in Gender::ALL {
                for animacy in [Animacy::Animate, Animacy::Inanimate] {
                    for form in [
                        dobr.long(case, number, gender, animacy),
                        dobr.short(case, number, gender, animacy),
                    ] {
                        assert!(
                            !is_unreadable(&form),
                            "dobr resolved {case:?} {number:?} {gender:?} onto a `-` cell"
                        );
                    }
                }
            }
        }
    }
    for lemma in ["czitatj", "govoritj", "pisatj'", "dvinutj", "njegodovatj"] {
        for person in Person::ALL {
            for number in Number::ALL {
                for form in [
                    ruthenian_core::verb(lemma, person, number),
                    ruthenian_core::imperative(lemma, person, number),
                ] {
                    assert!(
                        !is_unreadable(&form),
                        "{lemma} resolved {person:?} {number:?} onto a missing row"
                    );
                }
            }
        }
    }
}

#[test]
fn totality_no_panic() {
    let hostile = [
        "",
        "'",
        "''",
        "'''",
        "a",
        "j",
        "ja",
        "o",
        "je",
        "дом",
        "quiz",
        "!",
        " ",
        "\t",
        "\n",
        "dom'",
        "'dom",
        "d'o'm",
        "DOM",
        "DoM'",
        "zzena'",
        &"x".repeat(10_000),
        &"'".repeat(64),
        "\u{301}",
        "dom\u{301}",
    ];
    for word in hostile {
        for number in Number::ALL {
            for case in Case::ALL {
                let got = noun(word, case, number);
                assert!(
                    !got.is_empty(),
                    "noun({word:?}, {case:?}, {number:?}) returned an empty string; \
                     every cell has a form or the declared substitute"
                );
            }
        }
        // The bound form must agree, including on hostile input.
        let n = Noun::new(word);
        assert_eq!(n.paradigm().len(), 24);

        // And both adjective declensions, and the two derivations.
        for gender in Gender::ALL {
            for animacy in Animacy::ALL {
                for number in Number::ALL {
                    for case in Case::ALL {
                        assert!(!adjective(word, case, number, gender, animacy).is_empty());
                        assert!(!short_adjective(word, case, number, gender, animacy).is_empty());
                    }
                }
            }
        }
        assert!(!comparative(word).is_empty());
        assert!(!superlative(word).is_empty());
    }

    // The non-personal series, over both a hostile stem and the real ones.
    for s in ["t", "sj", "", "'", "дом", "!"] {
        for gender in Gender::ALL {
            for number in Number::ALL {
                for case in Case::ALL {
                    for animacy in Animacy::ALL {
                        assert!(!pronominal(s, case, number, gender, animacy).is_empty());
                    }
                    for animacy in Animacy::ALL {
                        assert!(!relative(case, number, gender, animacy).is_empty());
                        assert!(!that(case, number, gender, animacy).is_empty());
                        assert!(!this(case, number, gender, animacy).is_empty());
                    }
                }
            }
        }
    }
    for case in Case::ALL {
        assert!(!who(case).is_empty());
        assert!(!what(case).is_empty());
    }

    // Verbs, over hostile lemmas and real ones.
    for w in [
        "czitatj", "pisatj'", "govoritj", "", "'", "дом", "tj", "atj", "!",
    ] {
        for number in Number::ALL {
            for person in Person::ALL {
                assert!(!verb(w, person, number).is_empty());
                assert!(!imperative(w, person, number).is_empty());
            }
            for gender in Gender::ALL {
                assert!(!l_participle(w, gender, number).is_empty());
            }
        }
        assert!(!infinitive(w).is_empty());
        // §7.12's six derivations, on hostile lemmas too.
        for f in [
            present_active_participle,
            past_active_participle,
            present_passive_participle,
            past_passive_participle,
            present_gerund,
            past_gerund,
        ] {
            assert!(!f(w).is_empty(), "{w}");
        }
        assert_eq!(verb_paradigm(w).len(), 9);
    }
    for number in Number::ALL {
        for person in Person::ALL {
            assert!(!future_auxiliary(person, number).is_empty());
            assert!(!bytj(person, number).is_empty());
        }
    }

    // Numerals, over the whole u64 range's edges and a spread between.
    for v in [
        0u64,
        1,
        2,
        3,
        4,
        5,
        9,
        10,
        11,
        19,
        20,
        21,
        99,
        100,
        101,
        999,
        1_000,
        1_001,
        2_000,
        5_000,
        999_999,
        1_000_000,
        u64::MAX / 2,
        u64::MAX - 1,
        u64::MAX,
    ] {
        for gender in Gender::ALL {
            for animacy in Animacy::ALL {
                for case in Case::ALL {
                    let got = numeral(v, case, gender, animacy);
                    assert!(!got.is_empty(), "numeral({v}, {case:?})");
                    assert!(!got.contains("  "), "numeral({v}) has a doubled space");
                    assert!(!got.starts_with(' ') && !got.ends_with(' '), "numeral({v})");
                }
            }
        }
        assert!(!ordinal(v).is_empty(), "ordinal({v})");
    }

    // The pronouns take no word at all, so their totality is over the enums.
    for person in Person::ALL {
        for number in Number::ALL {
            for gender in Gender::ALL {
                for case in Case::ALL {
                    assert!(!pronoun(person, number, gender, case).is_empty());
                    assert!(!clitic_pronoun(person, number, gender, case).is_empty());
                }
            }
        }
    }
    for case in Case::ALL {
        assert!(!reflexive(case).is_empty());
        assert!(!clitic_reflexive(case).is_empty());
        for number in Number::ALL {
            for gender in Gender::ALL {
                for animacy in Animacy::ALL {
                    assert!(!reflexive_possessive(case, number, gender, animacy).is_empty());
                    assert!(!short_reflexive_possessive(case, number, gender, animacy).is_empty());
                    assert!(!whose(case, number, gender, animacy).is_empty());
                    assert!(!which(case, number, gender, animacy).is_empty());
                    assert!(!what_kind(case, number, gender, animacy).is_empty());
                    for person in Person::ALL {
                        for pn in Number::ALL {
                            for pg in Gender::ALL {
                                assert!(
                                    !possessive(person, pn, pg, case, number, gender, animacy)
                                        .is_empty()
                                );
                                assert!(
                                    !short_possessive(
                                        person, pn, pg, case, number, gender, animacy
                                    )
                                    .is_empty()
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

// --------------------------------------------------------------------------
// 8. output_is_lowercase
//    Witness: pass the lemma's own case through instead of folding it.
// --------------------------------------------------------------------------
/// Inflected output is always lowercase (§2.1).
///
/// A capital in a lemma means *animate*, not sentence-initial, so it must never
/// survive into a form. A text that needs a capital applies it afterwards.
#[test]
fn output_is_lowercase() {
    for lemma in ["Drug", "Konj", "Sluga'", "ZZENA", "Nacija"] {
        for number in Number::ALL {
            for case in Case::ALL {
                let got = noun(lemma, case, number);
                assert_eq!(
                    got,
                    got.to_lowercase(),
                    "{lemma} {case:?}.{number:?} = {got:?} is not lowercase"
                );
            }
        }
    }
    // And the capital still did its job: animacy reached the accusative.
    assert_eq!(noun("Drug", Case::Accusative, Number::Singular), "druga");
    assert_eq!(noun("drug", Case::Accusative, Number::Singular), "drug");
}

// --------------------------------------------------------------------------
// 9. no_dependencies
//    Witness: add any crates.io entry to Cargo.toml.
// --------------------------------------------------------------------------
/// Zero third-party dependencies. `ruthenian-orthography` by path, nothing else.
#[test]
fn no_dependencies() {
    let text = std::fs::read_to_string(crate_dir().join("Cargo.toml")).expect("readable");
    let deps = text
        .split("[dependencies]")
        .nth(1)
        .expect("a [dependencies] section");
    for line in deps.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        assert!(
            line.starts_with("ruthenian-orthography") && line.contains("path"),
            "third-party or non-path dependency: {line:?}"
        );
    }
}

// --------------------------------------------------------------------------
// 10. no_stored_derivable_state
//     Witness: add a `gender: Gender` field to Noun and set it in new().
// --------------------------------------------------------------------------
/// Law 3: derive state, never store it.
///
/// `Noun` holds the lemma and nothing else. A cached gender, declension or stem
/// is a field that can disagree with the lemma it came from, and its stale
/// branch becomes the bug.
#[test]
fn no_stored_derivable_state() {
    let text = std::fs::read_to_string(crate_dir().join("src/noun.rs")).expect("readable");
    let body = text
        .split("pub struct Noun {")
        .nth(1)
        .expect("Noun is declared")
        .split('}')
        .next()
        .expect("a struct body");
    let fields: Vec<&str> = body
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .collect();
    assert_eq!(
        fields,
        vec!["lemma: String,"],
        "Noun must hold the lemma and nothing else"
    );
}

// --------------------------------------------------------------------------
// 11. every_public_fn_has_a_doctest
//     Witness: delete the ``` block from any public function's doc comment.
// --------------------------------------------------------------------------
/// Every public function shows a real form.
///
/// The doc tests are a second, independent corpus: they are written from the
/// specification by hand, so a rule that satisfies the TSV but produces nonsense
/// elsewhere still fails here.
#[test]
fn every_public_fn_has_a_doctest() {
    let mut missing = Vec::new();
    for (name, text) in sources() {
        let lines: Vec<&str> = text.lines().collect();
        for (n, line) in lines.iter().enumerate() {
            if !line.trim_start().starts_with("pub fn") {
                continue;
            }
            // Walk back over the doc comment and attributes attached to it.
            let mut has_example = false;
            let mut i = n;
            while i > 0 {
                let prev = lines[i - 1].trim();
                if prev.starts_with("///") {
                    if prev.contains("```") {
                        has_example = true;
                    }
                } else if !prev.starts_with('#') || prev.is_empty() {
                    // Not a doc line and not an attribute: the comment block has
                    // ended, so stop rather than wandering into the item above.
                    break;
                }
                i -= 1;
            }
            if !has_example {
                missing.push(format!("{name}:{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "every public function carries a doc test showing a real form:\n{}",
        missing.join("\n")
    );
}

// --------------------------------------------------------------------------
// 12. grammar_types_are_exhaustive
//     Witness: drop a variant from Case::ALL.
// --------------------------------------------------------------------------
/// The `ALL` lists match the enums they enumerate.
///
/// `paradigm()` walks these, so a missing variant silently shrinks every table
/// in the crate — including the corpus check, which would then pass while
/// testing less.
#[test]
fn grammar_types_are_exhaustive() {
    assert_eq!(Case::ALL.len(), 8, "§3.1 gives eight cases");
    assert_eq!(Number::ALL.len(), 3, "§3.1 gives three numbers");
    assert_eq!(Gender::ALL.len(), 3);
    assert_eq!(Animacy::ALL.len(), 2);
    assert_eq!(Person::ALL.len(), 3);

    // No duplicates, which a copy-paste edit to an ALL list would introduce.
    let mut cases = Case::ALL.to_vec();
    cases.sort();
    cases.dedup();
    assert_eq!(cases.len(), 8);
}
