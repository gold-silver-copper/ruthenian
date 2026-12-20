use super::*;
use serde_json::json;

#[test]
fn full_evaluation() {
    let mut rows = Vec::new();
    for prefix in ["ba", "ve", "go", "da", "zu", "li", "mo", "na", "po", "ru"] {
        for (pos, endings) in [
            (
                "noun",
                &[
                    "dom", "konj", "Drug", "volk", "okno", "polje", "baba", "zemlja", "kostj'",
                    "Sluga'", "drug", "kostj",
                ][..],
            ),
            (
                "adj",
                &["dobryj", "milyj", "novyj", "jasnyj", "tihyj", "velikyj"][..],
            ),
            (
                "verb",
                &[
                    "pisatj", "darovatj", "dvinutj", "voditj", "letjetj", "pisatj'",
                ][..],
            ),
        ] {
            for ending in endings {
                let word = format!("{prefix}{}", ending.to_ascii_lowercase());
                let word = if ending.starts_with(char::is_uppercase) {
                    toggle_capital(&word)
                } else {
                    word
                };
                rows.push(json!({"word":word,"pos":pos,"lang_code":"qru"}).to_string());
            }
        }
    }
    rows.push(rows[0].clone());
    let run = |rows: &[String]| evaluate_corpus(rows.join("\n").as_bytes(), None).unwrap();
    let a = run(&rows);
    rows.reverse();
    assert_eq!(
        serde_json::to_value(&a).unwrap(),
        serde_json::to_value(run(&rows)).unwrap()
    );
    for (pos, part) in &a.results {
        let m = &part.citation_marked;
        let b = &part.bare_surface;
        eprintln!(
            "{pos}: {} held words, {} forms, marked {:?}, bare {:?}",
            m.held_out_words, m.held_out_forms, m.top1_accuracy, b.top1_accuracy
        );
        assert_eq!(part.unreadable_lemmas, 0);
        assert_eq!(
            m.train_words + m.held_out_words,
            if pos == "noun" { 120 } else { 60 }
        );
        assert_eq!(m.held_out_forms, b.held_out_forms);
        for score in [m, b] {
            assert!(score.top3_correct >= score.top1_correct);
            assert_eq!(
                score.miss_audit.values().map(|g| g.count).sum::<usize>(),
                score.held_out_forms - score.top1_correct
            );
            for group in score.miss_audit.values() {
                assert_eq!(group.witnesses.len(), group.count.min(50));
                assert!(group.witnesses.iter().all(|w| !w.explanation.is_empty()));
            }
        }
        assert!(m.top1_accuracy.unwrap() >= 95.0);
    }
}

#[test]
fn tables_join_by_tags_and_compact_rows_use_core() {
    let cells = Pos::Noun.cells();
    assert_eq!(cells.len(), 24);
    assert_eq!(Pos::Adjective.cells().len(), 288);
    assert_eq!(Pos::Verb.cells().len(), 23);
    let forms:Vec<_> = cells.iter().rev().map(|cell| {
        json!({"form":cell.form("dom"),"tags":cell.name().split('_').collect::<Vec<_>>()})
    }).collect();
    let rows = [
        json!({"word":"mir","lang_code":"qru","pos":"noun","forms":forms}),
        json!({"word":"mir","lang_code":"qru","pos":"noun"}),
        json!({"word":"Drug","lang_code":"qru","pos":"noun","forms":[forms[0]]}),
        json!({"word":"dom","lang_code":"pl","pos":"noun"}),
    ]
    .map(|row| row.to_string())
    .join("\n");
    let corpus = corpus::read(rows.as_bytes(), None).unwrap();
    let nouns = &corpus[&Pos::Noun];
    assert_eq!(nouns.complete_tables, 1);
    assert_eq!(nouns.words.len(), 2);
    for (row, source) in nouns.words.iter().zip(["Drug", "dom"]) {
        assert!(
            row.forms
                .iter()
                .zip(&cells)
                .all(|(f, c)| *f == c.form(source))
        );
    }
}

#[test]
fn stem_families_cannot_cross_splits() {
    for root in ["dom", "drug", "kost", "volk", "kon"] {
        let bucket = held(Pos::Noun, root);
        for ending in ["a", "j", "j'", "je", "ja'"] {
            assert_eq!(
                bucket,
                held(Pos::Noun, &toggle_capital(&format!("{root}{ending}")))
            );
        }
        assert_eq!(bucket, held(Pos::Adjective, &format!("{root}yj")));
        assert_eq!(bucket, held(Pos::Verb, &format!("{root}tj'")));
    }
}

#[test]
fn lost_bits_require_counterfactual_evidence() {
    use ruthenian_core::{Case, Number, Person};
    let acc = Cell::Noun(Case::Accusative, Number::Singular);
    let present = Cell::NonPast(Person::First, Number::Singular);
    for (lemma, other, cell, reason) in [
        ("Drug", "drug", acc, "animacy_ambiguity"),
        ("pisatj'", "pisatj", present, "class_mark_ambiguity"),
    ] {
        let word = Word {
            lemma: lemma.into(),
            forms: vec![],
        };
        let expected = cell.form(lemma);
        let predicted = cell.form(other);
        assert_ne!(expected, predicted);
        assert_eq!(
            diagnose(&word, cell, &expected, Some(&predicted), false, 0).0,
            reason
        );
        assert_eq!(
            diagnose(&word, cell, &expected, Some(&predicted), true, 4).0,
            "learner_limit"
        );
        assert_eq!(
            diagnose(&word, cell, &expected, None, false, 0).0,
            "rare_pattern"
        );
        assert_eq!(
            diagnose(&word, cell, "disagreement", None, true, 4).0,
            "spec_edge"
        );
    }
}
