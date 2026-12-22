use std::collections::BTreeSet;

use ruthenian_core::{Animacy, Case, Gender, Number, Person, adjective, noun, verb};
use ruthenian_orthography::Ruthenian;
use slovnik_ling::{
    DeriveStep, EastSlavicLang, Pos, TransducerLexicon, compound, derive_chain,
    generate_word_family, segment_slavic_word, transduce_east_slavic,
};

fn has_hushing_j_vowel(word: &str) -> bool {
    let low = word.to_ascii_lowercase();
    for h in ["szcz", "cz", "sz", "zz"] {
        let mut from = 0;
        while let Some(pos) = low[from..].find(h) {
            let after = from + pos + h.len();
            if let Some(rest) = low.get(after..)
                && let Some(after_j) = rest.strip_prefix('j')
                && after_j.chars().next().is_some_and(|c| "aeiouy".contains(c))
            {
                return true;
            }
            from = after;
        }
    }
    false
}

fn assert_legal_ruthenian_word(ctx: &str, word: &str) {
    assert!(!word.is_empty(), "[{ctx}] empty derived word");
    assert_ne!(word, "?", "[{ctx}] fallback '?' emitted");
    assert!(word.is_ascii(), "[{ctx}] non-ASCII word emitted: {word:?}");
    let low = word.to_ascii_lowercase();
    for forbidden in ['q', 'w', 'x'] {
        assert!(
            !low.contains(forbidden),
            "[{ctx}] forbidden letter {forbidden:?} in {word:?}"
        );
    }
    assert!(
        !has_hushing_j_vowel(word),
        "[{ctx}] illegal hushing+j+vowel in {word:?}"
    );
    let parse_target = word.trim_end_matches('\'');
    assert!(
        Ruthenian::parse(parse_target).is_ok(),
        "[{ctx}] Ruthenian::parse rejected {word:?}: {:?}",
        Ruthenian::parse(parse_target)
    );
}

#[test]
fn law_derive_word_family_orthography_and_inflectability() {
    let seeds = [
        ("dom", Pos::Noun),
        ("kniga", Pos::Noun),
        ("polje", Pos::Noun),
        ("kostj", Pos::Noun),
        ("Drug", Pos::Noun),
        ("ruka", Pos::Noun),
        ("noga", Pos::Noun),
        ("duha", Pos::Noun),
        ("cvet", Pos::Noun),
        ("dobryj", Pos::Adjective),
        ("novyj", Pos::Adjective),
        ("sinij", Pos::Adjective),
        ("vjelikij", Pos::Adjective),
        ("russkij", Pos::Adjective),
        ("czitatj", Pos::Verb),
        ("pisatj'", Pos::Verb),
        ("govoritj", Pos::Verb),
        ("vidjetj'", Pos::Verb),
        ("njesti", Pos::Verb),
        ("djelatj", Pos::Verb),
    ];

    for (root, pos) in seeds {
        let family = generate_word_family(root, pos);
        assert!(
            !family.is_empty(),
            "empty word family for ({root}, {pos:?})"
        );
        for item in &family {
            let ctx = format!("{root}({pos:?}) {} -> {}", item.rule, item.word);
            assert_legal_ruthenian_word(&ctx, &item.word);
            match item.pos {
                Pos::Noun => {
                    let g = noun(&item.word, Case::Genitive, Number::Singular);
                    assert_legal_ruthenian_word(&format!("{ctx} [Gen.Sg]"), &g);
                }
                Pos::Adjective => {
                    let stem = item
                        .word
                        .strip_suffix("yj")
                        .or_else(|| item.word.strip_suffix("ij"))
                        .unwrap_or(&item.word);
                    let f = adjective(
                        stem,
                        Case::Nominative,
                        Number::Singular,
                        Gender::Feminine,
                        Animacy::Inanimate,
                    );
                    assert_legal_ruthenian_word(&format!("{ctx} [Adj.Nom.Sg.F]"), &f);
                }
                Pos::Verb => {
                    let v = verb(item.word.as_str(), Person::Third, Number::Singular);
                    assert_legal_ruthenian_word(&format!("{ctx} [Verb.3Sg]"), &v);
                }
                _ => {}
            }
        }
    }

    // Compound linker orthography across hard, soft, velar, and hushing stems.
    for (left, right) in [
        ("voda", "voz"),
        ("polje", "vod"),
        ("zemlja", "djel"),
        ("ruka", "pis"),
        ("svjet", "nos"),
        ("duha", "bor"),
    ] {
        let c = compound(left, right);
        assert_legal_ruthenian_word(&format!("compound({left},{right})"), &c);
    }

    // Segmentation recovers known roots from prefixed/suffixed derivatives.
    let known: BTreeSet<String> = ["dom", "knig", "ruk", "czit", "pis", "dobr"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    for (word, expected_root) in [
        ("domik", "dom"),
        ("domskij", "dom"),
        ("bezdomnyj", "dom"),
        ("knizzka", "knig"),
        ("ruczka", "ruk"),
        ("proczitatj", "czit"),
        ("perepisatj", "pis"),
        ("dobrota", "dobr"),
    ] {
        if let Some(seg) = segment_slavic_word(word, &known) {
            assert_eq!(
                seg.root, expected_root,
                "unexpected root for {word}: {seg:?}"
            );
        }
    }
}

#[test]
fn law_mt_east_slavic_purity_and_determinism() {
    let lex = TransducerLexicon::default();
    let samples = [
        (
            EastSlavicLang::Ru,
            "В начале сотворил Бог небо и землю. Из дома вышли два друга.",
        ),
        (
            EastSlavicLang::Uk,
            "У лісі стоїть новий дім. Два брати читають добру книгу.",
        ),
    ];

    for (lang, text) in samples {
        let r1 = transduce_east_slavic(text, lang, &lex);
        let r2 = transduce_east_slavic(text, lang, &lex);
        assert_eq!(r1, r2, "MT non-determinism for {lang:?}");
        assert!(
            r1.output.is_ascii(),
            "MT output for {lang:?} leaked non-ASCII: {:?}",
            r1.output
        );
        for tok in r1
            .output
            .split(|c: char| !c.is_ascii_alphabetic() && c != '\'')
        {
            if tok.is_empty() {
                continue;
            }
            assert_legal_ruthenian_word(&format!("mt({lang:?})"), tok);
        }
        assert!(r1.stats.total > 0, "MT reported 0 words for {lang:?}");
        assert_eq!(
            r1.stats.total,
            r1.stats.lexicon + r1.stats.morph_rule + r1.stats.fallback,
            "MT stats conservation law violated for {lang:?}"
        );
    }
}

#[test]
fn law_derive_chain_orthography_and_inflectability() {
    type ChainSpec<'a> = (&'a str, Pos, &'a [(&'a str, Pos)]);
    let chains: &[ChainSpec<'_>] = &[
        (
            "svjet",
            Pos::Noun,
            &[
                ("-i-", Pos::Verb),
                ("pro-", Pos::Verb),
                ("-nije", Pos::Noun),
            ],
        ),
        (
            "gorod",
            Pos::Noun,
            &[("-sk-", Pos::Adjective), ("-ostj", Pos::Noun)],
        ),
        (
            "pisatj'",
            Pos::Verb,
            &[("pjerje-", Pos::Verb), ("-tjelj", Pos::Noun)],
        ),
        (
            "dom",
            Pos::Noun,
            &[("-n-", Pos::Adjective), ("nje-", Pos::Adjective)],
        ),
    ];

    for &(root, pos, raw_steps) in chains {
        let steps: Vec<DeriveStep> = raw_steps
            .iter()
            .map(|(rule, target_pos)| DeriveStep {
                rule: (*rule).to_owned(),
                target_pos: *target_pos,
            })
            .collect();
        let chain = derive_chain(root, pos, &steps);
        assert_eq!(
            chain.len(),
            steps.len(),
            "derive_chain stopped early for {root}: {chain:?}"
        );
        for (i, item) in chain.iter().enumerate() {
            assert_eq!(item.step, i + 1);
            let ctx = format!("chain({root}) step {} {}", item.step, item.rule);
            assert_legal_ruthenian_word(&ctx, &item.word);
            match item.pos {
                Pos::Noun => {
                    let g = noun(&item.word, Case::Genitive, Number::Singular);
                    assert_legal_ruthenian_word(&format!("{ctx}[Gen.Sg]"), &g);
                }
                Pos::Adjective => {
                    let st = item
                        .word
                        .strip_suffix("yj")
                        .or_else(|| item.word.strip_suffix("ij"))
                        .unwrap_or(&item.word);
                    let f = adjective(
                        st,
                        Case::Nominative,
                        Number::Singular,
                        Gender::Feminine,
                        Animacy::Inanimate,
                    );
                    assert_legal_ruthenian_word(&format!("{ctx}[Adj.Nom.Sg.F]"), &f);
                }
                Pos::Verb => {
                    let v = verb(item.word.as_str(), Person::Third, Number::Singular);
                    assert_legal_ruthenian_word(&format!("{ctx}[Verb.3Sg]"), &v);
                }
                _ => {}
            }
        }
    }
}
